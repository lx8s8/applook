//! Windows Shell COM `IThumbnailProvider` 原生实现（支持 `IInitializeWithStream` + `IInitializeWithFile`）
//! 通过 HKCU 每用户注册即可在 Windows Explorer 与 RustyFiles 中为 APK / AAB / IPA / HAP / MSIX / DEB 显示透明圆角真图标+格式角标。

#![cfg(windows)]

use std::ffi::{c_void, OsString};
use std::fs::{self, File};
use std::io::Write;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::ptr;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

use crate::render_thumb::{badge_for_path, compose_thumbnail_bgra};

type HResult = i32;
type HBitmap = *mut c_void;

const S_OK: HResult = 0;
const S_FALSE: HResult = 1;
const E_NOINTERFACE: HResult = 0x8000_4002_u32 as i32;
const E_POINTER: HResult = 0x8000_4003_u32 as i32;
const E_FAIL: HResult = 0x8000_4005_u32 as i32;
const E_INVALIDARG: HResult = 0x8007_0057_u32 as i32;
const CLASS_E_NOAGGREGATION: HResult = 0x8004_0110_u32 as i32;
const CLASS_E_CLASSNOTAVAILABLE: HResult = 0x8004_0111_u32 as i32;
const WTSAT_ARGB: u32 = 2;
const MAX_STREAM_COPY_BYTES: usize = 256 << 20;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

/// AppLook Windows Thumbnail Provider 固定 CLSID: `{A79C6F91-6639-4988-AAD3-F5EBB529D8E6}`
const CLSID_APPLOOK_THUMB: Guid = Guid {
    data1: 0xA79C_6F91,
    data2: 0x6639,
    data3: 0x4988,
    data4: [0xAA, 0xD3, 0xF5, 0xEB, 0xB5, 0x29, 0xD8, 0xE6],
};

const IID_IUNKNOWN: Guid = Guid {
    data1: 0x0000_0000,
    data2: 0x0000,
    data3: 0x0000,
    data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

const IID_ICLASSFACTORY: Guid = Guid {
    data1: 0x0000_0001,
    data2: 0x0000,
    data3: 0x0000,
    data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

/// `{e357fccd-a995-4576-b01f-234630154e96}`
const IID_ITHUMBNAILPROVIDER: Guid = Guid {
    data1: 0xE357_FCCD,
    data2: 0xA995,
    data3: 0x4576,
    data4: [0xB0, 0x1F, 0x23, 0x46, 0x30, 0x15, 0x4E, 0x96],
};

/// `{b7d14566-0509-4cce-a71f-0a554233bd9b}`
const IID_IINITIALIZEWITHFILE: Guid = Guid {
    data1: 0xB7D1_4566,
    data2: 0x0509,
    data3: 0x4CCE,
    data4: [0xA7, 0x1F, 0x0A, 0x55, 0x42, 0x33, 0xBD, 0x9B],
};

/// `{b824b49d-22ac-4161-ac8a-9916e8fa3f7f}`
const IID_IINITIALIZEWITHSTREAM: Guid = Guid {
    data1: 0xB824_B49D,
    data2: 0x22AC,
    data3: 0x4161,
    data4: [0xAC, 0x8A, 0x99, 0x16, 0xE8, 0xFA, 0x3F, 0x7F],
};

static DLL_REF_COUNT: AtomicU32 = AtomicU32::new(0);

// ----------------- 极简 Win32 GDI / OLE32 FFI -----------------

#[repr(C)]
struct BitmapInfoHeader {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}

#[repr(C)]
struct StatStg {
    pwcs_name: *mut u16,
    type_: u32,
    cb_size: u64,
    mtime: u64,
    ctime: u64,
    atime: u64,
    grf_mode: u32,
    grf_locks_supported: u32,
    clsid: Guid,
    grf_state_bits: u32,
    reserved: u32,
}

#[repr(C)]
struct IStreamVtbl {
    query_interface: unsafe extern "system" fn(*mut IStream, *const Guid, *mut *mut c_void) -> HResult,
    add_ref: unsafe extern "system" fn(*mut IStream) -> u32,
    release: unsafe extern "system" fn(*mut IStream) -> u32,
    read: unsafe extern "system" fn(*mut IStream, *mut c_void, u32, *mut u32) -> HResult,
    write: *const c_void,
    seek: unsafe extern "system" fn(*mut IStream, i64, u32, *mut u64) -> HResult,
    set_size: *const c_void,
    copy_to: *const c_void,
    commit: *const c_void,
    revert: *const c_void,
    lock_region: *const c_void,
    unlock_region: *const c_void,
    stat: unsafe extern "system" fn(*mut IStream, *mut StatStg, u32) -> HResult,
}

#[repr(C)]
struct IStream {
    vtbl: *const IStreamVtbl,
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateDIBSection(
        hdc: *mut c_void,
        pbmi: *const BitmapInfoHeader,
        usage: u32,
        ppv_bits: *mut *mut c_void,
        h_section: *mut c_void,
        offset: u32,
    ) -> HBitmap;
}

#[link(name = "ole32")]
extern "system" {
    fn CoTaskMemFree(pv: *mut c_void);
}

// ----------------- COM Vtable 定义 -----------------

#[repr(C)]
struct ThumbnailProviderVtbl {
    query_interface: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    get_thumbnail: unsafe extern "system" fn(*mut c_void, u32, *mut HBitmap, *mut u32) -> HResult,
}

#[repr(C)]
struct InitializeWithFileVtbl {
    query_interface: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    initialize: unsafe extern "system" fn(*mut c_void, *const u16, u32) -> HResult,
}

#[repr(C)]
struct InitializeWithStreamVtbl {
    query_interface: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    initialize: unsafe extern "system" fn(*mut c_void, *mut IStream, u32) -> HResult,
}

#[repr(C)]
struct ClassFactoryVtbl {
    query_interface: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    create_instance: unsafe extern "system" fn(*mut c_void, *mut c_void, *const Guid, *mut *mut c_void) -> HResult,
    lock_server: unsafe extern "system" fn(*mut c_void, i32) -> HResult,
}

// ----------------- AppLookThumbProvider 多接口 COM 对象 -----------------

#[repr(C)]
struct ThumbProviderObj {
    vtbl_thumb: *const ThumbnailProviderVtbl,
    vtbl_file: *const InitializeWithFileVtbl,
    vtbl_stream: *const InitializeWithStreamVtbl,
    ref_count: AtomicU32,
    target_path: Mutex<Option<(PathBuf, bool)>>, // (路径, 是否为需要清理的临时文件)
}

impl Drop for ThumbProviderObj {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.target_path.lock() {
            if let Some((path, is_temp)) = guard.take() {
                if is_temp {
                    let _ = fs::remove_file(path);
                }
            }
        }
        DLL_REF_COUNT.fetch_sub(1, Ordering::AcqRel);
    }
}

static THUMB_VTBL: ThumbnailProviderVtbl = ThumbnailProviderVtbl {
    query_interface: thumb_qi,
    add_ref: thumb_add_ref,
    release: thumb_release,
    get_thumbnail: thumb_get_thumbnail,
};

static FILE_VTBL: InitializeWithFileVtbl = InitializeWithFileVtbl {
    query_interface: file_qi,
    add_ref: file_add_ref,
    release: file_release,
    initialize: file_initialize,
};

static STREAM_VTBL: InitializeWithStreamVtbl = InitializeWithStreamVtbl {
    query_interface: stream_qi,
    add_ref: stream_add_ref,
    release: stream_release,
    initialize: stream_initialize,
};

#[inline]
unsafe fn obj_from_file_ptr(this: *mut c_void) -> *mut ThumbProviderObj {
    (this as *mut u8).sub(std::mem::size_of::<usize>()) as *mut ThumbProviderObj
}

#[inline]
unsafe fn obj_from_stream_ptr(this: *mut c_void) -> *mut ThumbProviderObj {
    (this as *mut u8).sub(std::mem::size_of::<usize>() * 2) as *mut ThumbProviderObj
}

unsafe fn common_qi(obj: *mut ThumbProviderObj, riid: *const Guid, ppv: *mut *mut c_void) -> HResult {
    if ppv.is_null() || riid.is_null() {
        return E_POINTER;
    }
    *ppv = ptr::null_mut();
    let iid = *riid;
    let out_ptr: *mut c_void = if iid == IID_IUNKNOWN || iid == IID_ITHUMBNAILPROVIDER {
        obj as *mut c_void
    } else if iid == IID_IINITIALIZEWITHFILE {
        (&mut (*obj).vtbl_file as *mut *const InitializeWithFileVtbl) as *mut c_void
    } else if iid == IID_IINITIALIZEWITHSTREAM {
        (&mut (*obj).vtbl_stream as *mut *const InitializeWithStreamVtbl) as *mut c_void
    } else {
        return E_NOINTERFACE;
    };
    (*obj).ref_count.fetch_add(1, Ordering::Relaxed);
    *ppv = out_ptr;
    S_OK
}

unsafe fn common_add_ref(obj: *mut ThumbProviderObj) -> u32 {
    (*obj).ref_count.fetch_add(1, Ordering::Relaxed) + 1
}

unsafe fn common_release(obj: *mut ThumbProviderObj) -> u32 {
    let prev = (*obj).ref_count.fetch_sub(1, Ordering::AcqRel);
    if prev == 1 {
        drop(Box::from_raw(obj));
        0
    } else {
        prev - 1
    }
}

unsafe extern "system" fn thumb_qi(this: *mut c_void, riid: *const Guid, ppv: *mut *mut c_void) -> HResult {
    common_qi(this as *mut ThumbProviderObj, riid, ppv)
}
unsafe extern "system" fn thumb_add_ref(this: *mut c_void) -> u32 {
    common_add_ref(this as *mut ThumbProviderObj)
}
unsafe extern "system" fn thumb_release(this: *mut c_void) -> u32 {
    common_release(this as *mut ThumbProviderObj)
}

unsafe extern "system" fn file_qi(this: *mut c_void, riid: *const Guid, ppv: *mut *mut c_void) -> HResult {
    common_qi(obj_from_file_ptr(this), riid, ppv)
}
unsafe extern "system" fn file_add_ref(this: *mut c_void) -> u32 {
    common_add_ref(obj_from_file_ptr(this))
}
unsafe extern "system" fn file_release(this: *mut c_void) -> u32 {
    common_release(obj_from_file_ptr(this))
}

unsafe extern "system" fn stream_qi(this: *mut c_void, riid: *const Guid, ppv: *mut *mut c_void) -> HResult {
    common_qi(obj_from_stream_ptr(this), riid, ppv)
}
unsafe extern "system" fn stream_add_ref(this: *mut c_void) -> u32 {
    common_add_ref(obj_from_stream_ptr(this))
}
unsafe extern "system" fn stream_release(this: *mut c_void) -> u32 {
    common_release(obj_from_stream_ptr(this))
}

unsafe extern "system" fn file_initialize(this: *mut c_void, psz_path: *const u16, _mode: u32) -> HResult {
    if psz_path.is_null() {
        return E_INVALIDARG;
    }
    let obj = obj_from_file_ptr(this);
    let mut len = 0usize;
    while *psz_path.add(len) != 0 && len < 32768 {
        len += 1;
    }
    let slice = std::slice::from_raw_parts(psz_path, len);
    let path = PathBuf::from(OsString::from_wide(slice));
    if let Ok(mut guard) = (*obj).target_path.lock() {
        if let Some((old, true)) = guard.take() {
            let _ = fs::remove_file(old);
        }
        *guard = Some((path, false));
        S_OK
    } else {
        E_FAIL
    }
}

unsafe extern "system" fn stream_initialize(this: *mut c_void, pstream: *mut IStream, _mode: u32) -> HResult {
    if pstream.is_null() {
        return E_INVALIDARG;
    }
    let obj = obj_from_stream_ptr(this);
    let vtbl = (*pstream).vtbl;

    // 1. 通过 IStream::Stat 获取原始文件名（保留扩展名供 applook-core 判断格式）
    let mut stat: StatStg = std::mem::zeroed();
    let mut file_name = String::from("package.apk");
    if ((*vtbl).stat)(pstream, &mut stat, 0) == S_OK {
        if !stat.pwcs_name.is_null() {
            let mut len = 0usize;
            while *stat.pwcs_name.add(len) != 0 && len < 4096 {
                len += 1;
            }
            let raw = OsString::from_wide(std::slice::from_raw_parts(stat.pwcs_name, len));
            CoTaskMemFree(stat.pwcs_name as *mut c_void);
            if let Some(name) = PathBuf::from(raw).file_name().and_then(|n| n.to_str()) {
                if !name.is_empty() {
                    file_name = name.to_string();
                }
            }
        }
        if stat.cb_size as usize > MAX_STREAM_COPY_BYTES {
            return E_FAIL;
        }
    }

    // 2. 重置流游标并安全拷贝至临时文件
    let mut _new_pos = 0u64;
    let _ = ((*vtbl).seek)(pstream, 0, 0, &mut _new_pos);

    static SEQ: AtomicU32 = AtomicU32::new(1);
    let unique = SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_path = std::env::temp_dir().join(format!(
        "applook_thumb_{}_{}_{}",
        std::process::id(),
        unique,
        file_name
    ));
    let Ok(mut out) = File::create(&tmp_path) else {
        return E_FAIL;
    };

    let mut buf = vec![0u8; 64 * 1024];
    let mut total = 0usize;
    loop {
        let mut read_bytes = 0u32;
        let hr = ((*vtbl).read)(pstream, buf.as_mut_ptr() as *mut c_void, buf.len() as u32, &mut read_bytes);
        if hr < 0 {
            drop(out);
            let _ = fs::remove_file(&tmp_path);
            return E_FAIL;
        }
        if read_bytes == 0 {
            break;
        }
        total += read_bytes as usize;
        if total > MAX_STREAM_COPY_BYTES || out.write_all(&buf[..read_bytes as usize]).is_err() {
            drop(out);
            let _ = fs::remove_file(&tmp_path);
            return E_FAIL;
        }
    }
    drop(out);

    if let Ok(mut guard) = (*obj).target_path.lock() {
        if let Some((old, true)) = guard.take() {
            let _ = fs::remove_file(old);
        }
        *guard = Some((tmp_path, true));
        S_OK
    } else {
        let _ = fs::remove_file(&tmp_path);
        E_FAIL
    }
}

unsafe extern "system" fn thumb_get_thumbnail(
    this: *mut c_void,
    cx: u32,
    phbmp: *mut HBitmap,
    pdw_alpha: *mut u32,
) -> HResult {
    if phbmp.is_null() || pdw_alpha.is_null() {
        return E_POINTER;
    }
    *phbmp = ptr::null_mut();
    *pdw_alpha = WTSAT_ARGB;

    let obj = this as *mut ThumbProviderObj;
    let path = match (*obj).target_path.lock() {
        Ok(g) => match g.as_ref() {
            Some((p, _)) => p.clone(),
            None => return E_FAIL,
        },
        Err(_) => return E_FAIL,
    };

    let res = std::panic::catch_unwind(|| {
        let size = cx.clamp(32, 512);
        let icon_png = applook_core::extract_icon_png(&path, size).ok().flatten();
        let (badge_txt, badge_rgb) = badge_for_path(&path);
        let bgra = compose_thumbnail_bgra(icon_png.as_deref(), badge_txt, badge_rgb, size);
        create_argb_hbitmap(size, &bgra)
    });

    match res {
        Ok(Some(hbmp)) => {
            *phbmp = hbmp;
            *pdw_alpha = WTSAT_ARGB;
            S_OK
        }
        _ => E_FAIL,
    }
}

unsafe fn create_argb_hbitmap(size: u32, bgra: &[u8]) -> Option<HBitmap> {
    let bmi = BitmapInfoHeader {
        bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
        bi_width: size as i32,
        // 负高度表示 Top-Down DIB，与内存行顺序一致
        bi_height: -(size as i32),
        bi_planes: 1,
        bi_bit_count: 32,
        bi_compression: 0, // BI_RGB
        bi_size_image: bgra.len() as u32,
        bi_x_pels_per_meter: 0,
        bi_y_pels_per_meter: 0,
        bi_clr_used: 0,
        bi_clr_important: 0,
    };
    let mut bits: *mut c_void = ptr::null_mut();
    let hbmp = CreateDIBSection(ptr::null_mut(), &bmi, 0, &mut bits, ptr::null_mut(), 0);
    if hbmp.is_null() || bits.is_null() {
        return None;
    }
    ptr::copy_nonoverlapping(bgra.as_ptr(), bits as *mut u8, bgra.len());
    Some(hbmp)
}

// ----------------- IClassFactory 与 DLL 导出入口 -----------------

#[repr(C)]
struct ClassFactoryObj {
    vtbl: *const ClassFactoryVtbl,
    ref_count: AtomicU32,
}

static FACTORY_VTBL: ClassFactoryVtbl = ClassFactoryVtbl {
    query_interface: cf_qi,
    add_ref: cf_add_ref,
    release: cf_release,
    create_instance: cf_create_instance,
    lock_server: cf_lock_server,
};

unsafe extern "system" fn cf_qi(this: *mut c_void, riid: *const Guid, ppv: *mut *mut c_void) -> HResult {
    if ppv.is_null() || riid.is_null() {
        return E_POINTER;
    }
    *ppv = ptr::null_mut();
    let iid = *riid;
    if iid == IID_IUNKNOWN || iid == IID_ICLASSFACTORY {
        cf_add_ref(this);
        *ppv = this;
        S_OK
    } else {
        E_NOINTERFACE
    }
}

unsafe extern "system" fn cf_add_ref(this: *mut c_void) -> u32 {
    (*(this as *mut ClassFactoryObj))
        .ref_count
        .fetch_add(1, Ordering::Relaxed)
        + 1
}

unsafe extern "system" fn cf_release(this: *mut c_void) -> u32 {
    let cf = this as *mut ClassFactoryObj;
    let prev = (*cf).ref_count.fetch_sub(1, Ordering::AcqRel);
    if prev == 1 {
        drop(Box::from_raw(cf));
        DLL_REF_COUNT.fetch_sub(1, Ordering::AcqRel);
        0
    } else {
        prev - 1
    }
}

unsafe extern "system" fn cf_create_instance(
    _this: *mut c_void,
    punk_outer: *mut c_void,
    riid: *const Guid,
    ppv: *mut *mut c_void,
) -> HResult {
    if !punk_outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }
    DLL_REF_COUNT.fetch_add(1, Ordering::Relaxed);
    let obj = Box::into_raw(Box::new(ThumbProviderObj {
        vtbl_thumb: &THUMB_VTBL,
        vtbl_file: &FILE_VTBL,
        vtbl_stream: &STREAM_VTBL,
        ref_count: AtomicU32::new(1),
        target_path: Mutex::new(None),
    }));
    let hr = common_qi(obj, riid, ppv);
    common_release(obj);
    hr
}

unsafe extern "system" fn cf_lock_server(_this: *mut c_void, f_lock: i32) -> HResult {
    if f_lock != 0 {
        DLL_REF_COUNT.fetch_add(1, Ordering::Relaxed);
    } else {
        DLL_REF_COUNT.fetch_sub(1, Ordering::AcqRel);
    }
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const Guid,
    riid: *const Guid,
    ppv: *mut *mut c_void,
) -> HResult {
    if rclsid.is_null() || ppv.is_null() {
        return E_POINTER;
    }
    if *rclsid != CLSID_APPLOOK_THUMB {
        *ppv = ptr::null_mut();
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    DLL_REF_COUNT.fetch_add(1, Ordering::Relaxed);
    let cf = Box::into_raw(Box::new(ClassFactoryObj {
        vtbl: &FACTORY_VTBL,
        ref_count: AtomicU32::new(1),
    }));
    let hr = cf_qi(cf as *mut c_void, riid, ppv);
    cf_release(cf as *mut c_void);
    hr
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HResult {
    if DLL_REF_COUNT.load(Ordering::Acquire) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}
