<#
.SYNOPSIS
  注册或卸载 AppLook Windows 资源管理器 / RustyFiles 缩略图扩展（免管理员权限，HKCU 每用户注册）

.EXAMPLE
  .\register-windows-thumbnails.ps1
  .\register-windows-thumbnails.ps1 -Unregister
#>
param(
    [string]$DllPath = "",
    [switch]$Unregister
)

$ErrorActionPreference = "Stop"
$Clsid = "{A79C6F91-6639-4988-AAD3-F5EBB529D8E6}"
$ThumbIid = "{E357FCCD-A995-4576-B01F-234630154E96}"
$Extensions = @(".apk", ".aab", ".apkm", ".apks", ".xapk", ".aar", ".ipa", ".tipa", ".hap", ".hsp", ".deb", ".msix", ".appx", ".msixbundle", ".appxbundle", ".nupkg")

$isZh = [System.Globalization.CultureInfo]::CurrentUICulture.Name.StartsWith("zh", [System.StringComparison]::OrdinalIgnoreCase)
function Say([string]$zh, [string]$en) { if ($isZh) { Write-Host $zh } else { Write-Host $en } }

Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class AppLookShellNotify {
    [DllImport("shell32.dll")]
    public static extern void SHChangeNotify(int wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);
}
"@ -ErrorAction SilentlyContinue

if ($Unregister) {
    foreach ($ext in $Extensions) {
        $p = "HKCU:\Software\Classes\$ext\ShellEx\$ThumbIid"
        if (Test-Path $p) {
            $val = (Get-ItemProperty -Path $p -ErrorAction SilentlyContinue)."(default)"
            if ($val -eq $Clsid) {
                Remove-Item -Path $p -Force -ErrorAction SilentlyContinue
            }
        }
    }
    Remove-Item -Path "HKCU:\Software\Classes\CLSID\$Clsid" -Recurse -Force -ErrorAction SilentlyContinue
    [AppLookShellNotify]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)
    Say "✓ 已卸载 AppLook Windows 缩略图扩展并刷新图标缓存。" "✓ AppLook Windows Thumbnail Extension unregistered."
    exit 0
}

if ([string]::IsNullOrWhiteSpace($DllPath)) {
    $arch = if ($env:PROCESSOR_ARCHITECTURE -eq "ARM64") { "arm64" } else { "x64" }
    $cand1 = Join-Path $PSScriptRoot "applook_thumb_$arch.dll"
    $cand2 = Join-Path $PSScriptRoot "applook_thumb.dll"
    if (Test-Path $cand1) { $DllPath = $cand1 }
    elseif (Test-Path $cand2) { $DllPath = $cand2 }
    else { throw "未找到 applook_thumb DLL，请通过 -DllPath 指定路径" }
}

$ResolvedDll = (Resolve-Path $DllPath).Path
$InstallDir = Join-Path $env:LOCALAPPDATA "AppLook\ShellThumbnail"
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
$DestDll = Join-Path $InstallDir "applook_thumb.dll"
Copy-Item -Path $ResolvedDll -Destination $DestDll -Force

# 注册 HKCU COM CLSID（InprocServer32，ThreadingModel=Apartment，支持 dllhost 进程隔离）
$ClsidKey = "HKCU:\Software\Classes\CLSID\$Clsid"
New-Item -Path $ClsidKey -Force | Out-Null
Set-ItemProperty -Path $ClsidKey -Name "(default)" -Value "AppLook Package Thumbnail Provider"

$InprocKey = "$ClsidKey\InprocServer32"
New-Item -Path $InprocKey -Force | Out-Null
Set-ItemProperty -Path $InprocKey -Name "(default)" -Value $DestDll
Set-ItemProperty -Path $InprocKey -Name "ThreadingModel" -Value "Apartment"

foreach ($ext in $Extensions) {
    $extKey = "HKCU:\Software\Classes\$ext\ShellEx\$ThumbIid"
    New-Item -Path $extKey -Force | Out-Null
    Set-ItemProperty -Path $extKey -Name "(default)" -Value $Clsid
}

# 刷新 Windows Shell 文件关联与缩略图缓存
[AppLookShellNotify]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)
Say "✓ 已为 $($Extensions.Count) 种应用包注册缩略图扩展：$DestDll" "✓ Registered AppLook Thumbnail Provider for $($Extensions.Count) formats: $DestDll"
Say "提示：若资源管理器已有旧图标缓存，重启一次 Explorer 或刷新文件夹即可看到带角标的高清应用图标。" "Tip: Refresh the folder (or restart Explorer once) to see package thumbnails with format badges."
