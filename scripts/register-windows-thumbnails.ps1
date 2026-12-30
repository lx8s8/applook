param(
    [string]$DllPath = "",
    [switch]$Unregister,
    [switch]$ClearCache
)

$ErrorActionPreference = "Stop"
$Clsid = "{A79C6F91-6639-4988-AAD3-F5EBB529D8E6}"
$ThumbIid = "{E357FCCD-A995-4576-B01F-234630154E96}"
$Extensions = @(".apk", ".aab", ".apkm", ".apks", ".xapk", ".aar", ".ipa", ".tipa", ".hap", ".hsp", ".deb", ".pkg", ".nsp", ".xci", ".exfat", ".ffpfsc", ".xex", ".msix", ".appx", ".msixbundle", ".appxbundle", ".nupkg")

$isZh = [System.Globalization.CultureInfo]::CurrentUICulture.Name.StartsWith("zh", [System.StringComparison]::OrdinalIgnoreCase)
function T([string]$s) { [regex]::Unescape($s) }
function Say([string]$zh, [string]$en) {
    if ($isZh) { Write-Host $zh } else { Write-Host $en }
}

Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class AppLookShellNotify {
    [DllImport("shell32.dll")]
    public static extern void SHChangeNotify(int wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);
}
"@ -ErrorAction SilentlyContinue

function Refresh-ShellCache([bool]$restartExplorer) {
    [AppLookShellNotify]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)
    if (Get-Command ie4uinit.exe -ErrorAction SilentlyContinue) {
        try { & ie4uinit.exe -show | Out-Null } catch {}
    }
    if ($restartExplorer) {
        Say (T '==> \u6b63\u5728\u6e05\u7406 Windows \u7f29\u7565\u56fe\u7f13\u5b58\u5e76\u91cd\u542f\u8d44\u6e90\u7ba1\u7406\u5668...') "==> Clearing Windows thumbnail cache and restarting Explorer..."
        Get-Process -Name "explorer" -ErrorAction SilentlyContinue | Stop-Process -Force
        Start-Sleep -Milliseconds 700
        $cacheDir = Join-Path $env:LOCALAPPDATA "Microsoft\Windows\Explorer"
        Get-ChildItem -Path $cacheDir -Filter "thumbcache_*.db" -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue
        Start-Process "explorer.exe"
    }
}

if ($Unregister) {
    foreach ($ext in $Extensions) {
        foreach ($p in @(
            "HKCU:\Software\Classes\$ext\ShellEx\$ThumbIid",
            "HKCU:\Software\Classes\SystemFileAssociations\$ext\ShellEx\$ThumbIid"
        )) {
            if (Test-Path $p) {
                $val = (Get-ItemProperty -Path $p -ErrorAction SilentlyContinue)."(default)"
                if ($val -eq $Clsid) {
                    Remove-Item -Path $p -Force -ErrorAction SilentlyContinue
                }
            }
        }
    }
    $progThumb = "HKCU:\Software\Classes\AppLook.Package\ShellEx\$ThumbIid"
    if (Test-Path $progThumb) {
        Remove-Item -Path $progThumb -Force -ErrorAction SilentlyContinue
    }
    Remove-Item -Path "HKCU:\Software\Classes\CLSID\$Clsid" -Recurse -Force -ErrorAction SilentlyContinue
    Refresh-ShellCache ([bool]$ClearCache)
    Say (T '\u2713 \u5df2\u5378\u8f7d AppLook Windows \u7f29\u7565\u56fe\u6269\u5c55\u5e76\u5237\u65b0\u56fe\u6807\u7f13\u5b58\u3002') "OK: AppLook Windows Thumbnail Extension unregistered."
    exit 0
}

if ([string]::IsNullOrWhiteSpace($DllPath)) {
    $arch = if ($env:PROCESSOR_ARCHITECTURE -eq "ARM64") { "arm64" } else { "x64" }
    $cand1 = Join-Path $PSScriptRoot "applook_thumb_$arch.dll"
    $cand2 = Join-Path $PSScriptRoot "applook_thumb.dll"
    if (Test-Path $cand1) { $DllPath = $cand1 }
    elseif (Test-Path $cand2) { $DllPath = $cand2 }
    else { throw "applook_thumb DLL not found; specify path via -DllPath" }
}

$ResolvedDll = (Resolve-Path $DllPath).Path
$InstallDir = Join-Path $env:LOCALAPPDATA "AppLook\ShellThumbnail"
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

# Clean stale versioned DLLs if unlocked
Get-ChildItem -Path $InstallDir -Filter "applook_thumb*.dll" -ErrorAction SilentlyContinue | ForEach-Object {
    try { Remove-Item $_.FullName -Force -ErrorAction Stop } catch {}
}

$DestDll = Join-Path $InstallDir "applook_thumb.dll"
try {
    Copy-Item -Path $ResolvedDll -Destination $DestDll -Force -ErrorAction Stop
} catch {
    # Previous DLL still loaded by Explorer/dllhost: copy to a fresh filename so upgrade succeeds immediately
    $stamp = [DateTime]::UtcNow.ToString("yyyyMMddHHmmss")
    $DestDll = Join-Path $InstallDir "applook_thumb_$stamp.dll"
    Copy-Item -Path $ResolvedDll -Destination $DestDll -Force
}

# Critical for Windows 10/11 AppContainer dllhost.exe thumbnail isolation sandbox:
# Grant ALL APPLICATION PACKAGES (S-1-15-2-1) Read & Execute on the DLL folder and Switch cover cache folder (no admin needed under HKCU/LocalAppData)
try {
    & icacls.exe $InstallDir /grant "*S-1-15-2-1:(OI)(CI)(RX)" /T /Q | Out-Null
    $SwitchCacheDir = Join-Path $env:LOCALAPPDATA "AppLook\cache\switch"
    New-Item -ItemType Directory -Force -Path $SwitchCacheDir | Out-Null
    & icacls.exe $SwitchCacheDir /grant "*S-1-15-2-1:(OI)(CI)(RX)" /T /Q | Out-Null
} catch {}

$ClsidKey = "HKCU:\Software\Classes\CLSID\$Clsid"
New-Item -Path $ClsidKey -Force | Out-Null
Set-ItemProperty -Path $ClsidKey -Name "(default)" -Value "AppLook Package Thumbnail Provider"

$InprocKey = "$ClsidKey\InprocServer32"
New-Item -Path $InprocKey -Force | Out-Null
Set-ItemProperty -Path $InprocKey -Name "(default)" -Value $DestDll
Set-ItemProperty -Path $InprocKey -Name "ThreadingModel" -Value "Apartment"

# Register on AppLook.Package ProgID so file associations with QuickLook do not override our thumbnail provider
# ThumbnailCutoff = 1 (16x16, same as Windows video) keeps cover thumbnails visible down to small icon zoom sizes
$progThumbKey = "HKCU:\Software\Classes\AppLook.Package\ShellEx\$ThumbIid"
New-Item -Path $progThumbKey -Force | Out-Null
Set-ItemProperty -Path $progThumbKey -Name "(default)" -Value $Clsid
New-Item -Path "HKCU:\Software\Classes\AppLook.Package" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\Classes\AppLook.Package" -Name "Treatment" -Value 0 -Type DWord
Set-ItemProperty -Path "HKCU:\Software\Classes\AppLook.Package" -Name "ThumbnailCutoff" -Value 1 -Type DWord

foreach ($ext in $Extensions) {
    $extRoot = "HKCU:\Software\Classes\$ext"
    New-Item -Path $extRoot -Force | Out-Null
    Set-ItemProperty -Path $extRoot -Name "Treatment" -Value 0 -Type DWord
    Set-ItemProperty -Path $extRoot -Name "ThumbnailCutoff" -Value 1 -Type DWord

    $extKey = "$extRoot\ShellEx\$ThumbIid"
    New-Item -Path $extKey -Force | Out-Null
    Set-ItemProperty -Path $extKey -Name "(default)" -Value $Clsid

    $sfaRoot = "HKCU:\Software\Classes\SystemFileAssociations\$ext"
    New-Item -Path $sfaRoot -Force | Out-Null
    Set-ItemProperty -Path $sfaRoot -Name "Treatment" -Value 0 -Type DWord
    Set-ItemProperty -Path $sfaRoot -Name "ThumbnailCutoff" -Value 1 -Type DWord

    $sfaKey = "$sfaRoot\ShellEx\$ThumbIid"
    New-Item -Path $sfaKey -Force | Out-Null
    Set-ItemProperty -Path $sfaKey -Name "(default)" -Value $Clsid
}

Refresh-ShellCache ([bool]$ClearCache)
Say ((T '\u2713 \u5df2\u4e3a ') + $Extensions.Count + (T ' \u79cd\u5e94\u7528\u5305\u6ce8\u518c\u7f29\u7565\u56fe\u6269\u5c55\uff1a') + $DestDll) ("OK: Registered AppLook Thumbnail Provider for " + $Extensions.Count + " formats: " + $DestDll)
if (-not $ClearCache) {
    Say (T '\u63d0\u793a\uff1a\u5c06\u8d44\u6e90\u7ba1\u7406\u5668\u5207\u6362\u4e3a\u3010\u4e2d/\u5927/\u8d85\u5927\u56fe\u6807\u3011\u89c6\u56fe\uff1b\u82e5\u4ecd\u663e\u793a\u65e7\u7f13\u5b58\u56fe\u6807\uff0c\u8bf7\u91cd\u542f\u8d44\u6e90\u7ba1\u7406\u5668\u5e76\u6e05\u7406 thumbcache_*.db\u3002') "Tip: Switch Explorer to Medium/Large/Extra Large Icons. If old icons remain cached, restart Explorer to rebuild thumbcache."
}
