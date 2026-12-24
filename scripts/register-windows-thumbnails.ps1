param(
    [string]$DllPath = "",
    [switch]$Unregister
)

$ErrorActionPreference = "Stop"
$Clsid = "{A79C6F91-6639-4988-AAD3-F5EBB529D8E6}"
$ThumbIid = "{E357FCCD-A995-4576-B01F-234630154E96}"
$Extensions = @(".apk", ".aab", ".apkm", ".apks", ".xapk", ".aar", ".ipa", ".tipa", ".hap", ".hsp", ".deb", ".msix", ".appx", ".msixbundle", ".appxbundle", ".nupkg")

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
$DestDll = Join-Path $InstallDir "applook_thumb.dll"
Copy-Item -Path $ResolvedDll -Destination $DestDll -Force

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

[AppLookShellNotify]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)
Say ((T '\u2713 \u5df2\u4e3a ') + $Extensions.Count + (T ' \u79cd\u5e94\u7528\u5305\u6ce8\u518c\u7f29\u7565\u56fe\u6269\u5c55\uff1a') + $DestDll) ("OK: Registered AppLook Thumbnail Provider for " + $Extensions.Count + " formats: " + $DestDll)
Say (T '\u63d0\u793a\uff1a\u82e5\u8d44\u6e90\u7ba1\u7406\u5668\u5df2\u6709\u65e7\u56fe\u6807\u7f13\u5b58\uff0c\u91cd\u542f\u4e00\u6b21 Explorer \u6216\u5237\u65b0\u6587\u4ef6\u5939\u5373\u53ef\u770b\u5230\u5e26\u89d2\u6807\u7684\u9ad8\u6e05\u5e94\u7528\u56fe\u6807\u3002') "Tip: Refresh the folder (or restart Explorer once) to see package thumbnails with format badges."
