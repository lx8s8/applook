param(
    [string]$Version = "latest",
    [string]$Repo = "lx8s8/applook",
    [string]$File = "",
    [switch]$SkipQuickLookCheck,
    [switch]$SkipThumbnails,
    [switch]$SkipExplorerRestart
)

$ErrorActionPreference = "Stop"

try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
} catch {}

$isZh = [System.Globalization.CultureInfo]::CurrentUICulture.Name.StartsWith("zh", [System.StringComparison]::OrdinalIgnoreCase)
function T([string]$s) { [regex]::Unescape($s) }
function Say([string]$zh, [string]$en) {
    if ($isZh) { Write-Host $zh } else { Write-Host $en }
}

function Resolve-QuickLookPluginDir {
    $desktopRoaming = Join-Path $env:APPDATA "pooi.moe\QuickLook\QuickLook.Plugin"
    $storePackages = Get-ChildItem -Path (Join-Path $env:LOCALAPPDATA "Packages") -Filter "21090PaddyXu.QuickLook_*" -Directory -ErrorAction SilentlyContinue
    if ($storePackages) {
        return (Join-Path $storePackages[0].FullName "LocalCache\Roaming\pooi.moe\QuickLook\QuickLook.Plugin")
    }
    return $desktopRoaming
}

function Find-QuickLookExe {
    $running = Get-Process -Name "QuickLook" -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($running -and $running.Path) { return $running.Path }

    $candidates = @(
        (Join-Path $env:LOCALAPPDATA "Programs\QuickLook\QuickLook.exe"),
        (Join-Path $env:ProgramFiles "QuickLook\QuickLook.exe"),
        (Join-Path ${env:ProgramFiles(x86)} "QuickLook\QuickLook.exe")
    )
    foreach ($c in $candidates) {
        if ($c -and (Test-Path $c)) { return $c }
    }
    return $null
}

if (-not $SkipQuickLookCheck) {
    $qlExe = Find-QuickLookExe
    $qlStore = Get-AppxPackage -Name "*QuickLook*" -ErrorAction SilentlyContinue
    if (-not $qlExe -and -not $qlStore) {
        Say (T '==> \u672a\u68c0\u6d4b\u5230 QL-Win/QuickLook\uff0c\u5c1d\u8bd5\u901a\u8fc7 winget \u81ea\u52a8\u5b89\u88c5...') "==> QL-Win/QuickLook not found, attempting install via winget..."
        if (Get-Command winget -ErrorAction SilentlyContinue) {
            winget install -e --id QL-Win.QuickLook --accept-package-agreements --accept-source-agreements
        } else {
            Say (T '\u8bf7\u5148\u5b89\u88c5 QL-Win/QuickLook: https://github.com/QL-Win/QuickLook/releases') "Please install QL-Win/QuickLook first: https://github.com/QL-Win/QuickLook/releases"
        }
    }
}

$tmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("applook_win_" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $tmpDir -Force | Out-Null

try {
    $pluginFile = $File
    if ([string]::IsNullOrWhiteSpace($pluginFile)) {
        $url = if ($Version -eq "latest") {
            "https://github.com/$Repo/releases/latest/download/QuickLook.Plugin.AppLook.qlplugin"
        } else {
            "https://github.com/$Repo/releases/download/$Version/QuickLook.Plugin.AppLook.qlplugin"
        }
        $pluginFile = Join-Path $tmpDir "QuickLook.Plugin.AppLook.qlplugin"
        Say ((T '==> \u6b63\u5728\u4e0b\u8f7d QuickLook.Plugin.AppLook ') + "($Version)...") "==> Downloading QuickLook.Plugin.AppLook ($Version)..."
        Invoke-WebRequest -Uri $url -OutFile $pluginFile -UseBasicParsing
    } elseif (-not (Test-Path $pluginFile)) {
        throw "Local file not found: $pluginFile"
    }

    $wasRunning = Get-Process -Name "QuickLook" -ErrorAction SilentlyContinue
    $restartPath = $null
    if ($wasRunning) {
        $restartPath = ($wasRunning | Select-Object -First 1).Path
        Say (T '==> \u6b63\u5728\u505c\u6b62 QuickLook \u4ee5\u4fbf\u66f4\u65b0\u63d2\u4ef6...') "==> Stopping QuickLook to update plugin..."
        $wasRunning | Stop-Process -Force
        Start-Sleep -Milliseconds 600
    }

    $pluginRoot = Resolve-QuickLookPluginDir
    $targetDir = Join-Path $pluginRoot "QuickLook.Plugin.AppLook"
    New-Item -ItemType Directory -Path $pluginRoot -Force | Out-Null
    if (Test-Path $targetDir) {
        Remove-Item -Recurse -Force $targetDir
    }
    New-Item -ItemType Directory -Path $targetDir -Force | Out-Null

    $zipCopy = Join-Path $tmpDir "plugin.zip"
    Copy-Item $pluginFile $zipCopy -Force
    Expand-Archive -Path $zipCopy -DestinationPath $targetDir -Force

    Say ((T '\u2713 \u63d2\u4ef6\u5df2\u5b89\u88c5\u81f3: ') + $targetDir) ("OK: Plugin installed to: " + $targetDir)

    if (-not $SkipThumbnails) {
        try {
            $thumbUrl = if ($Version -eq "latest") {
                "https://github.com/$Repo/releases/latest/download/AppLook-Windows-Thumbnails.zip"
            } else {
                "https://github.com/$Repo/releases/download/$Version/AppLook-Windows-Thumbnails.zip"
            }
            $thumbZip = Join-Path $tmpDir "AppLook-Windows-Thumbnails.zip"
            $thumbDir = Join-Path $tmpDir "thumbs"
            Say (T '==> \u6b63\u5728\u4e0b\u8f7d\u5e76\u6ce8\u518c Windows \u7f29\u7565\u56fe\u6269\u5c55...') "==> Downloading and registering Windows thumbnail extension..."
            Invoke-WebRequest -Uri $thumbUrl -OutFile $thumbZip -UseBasicParsing
            Expand-Archive -Path $thumbZip -DestinationPath $thumbDir -Force
            $regScript = Join-Path $thumbDir "register-windows-thumbnails.ps1"
            if (Test-Path $regScript) {
                if ($SkipExplorerRestart) {
                    & $regScript
                } else {
                    & $regScript -ClearCache
                }
            }
        } catch {
            Say ((T '! \u7f29\u7565\u56fe\u6269\u5c55\u6ce8\u518c\u8df3\u8fc7\uff08\u4e0d\u5f71\u54cd\u7a7a\u683c\u9884\u89c8\uff09\uff1a') + $_.Exception.Message) ("! Thumbnail extension skipped (Spacebar preview still works): " + $_.Exception.Message)
        }
    }

    if ($restartPath -and (Test-Path $restartPath)) {
        Say (T '==> \u6b63\u5728\u91cd\u542f QuickLook...') "==> Restarting QuickLook..."
        Start-Process -FilePath $restartPath
    } else {
        $found = Find-QuickLookExe
        if ($found) {
            Start-Process -FilePath $found
        }
    }

    Say (T '\u2713 \u5b8c\u6210\uff01\u73b0\u5728\u53ef\u4ee5\u5728 RustyFiles \u6216\u8d44\u6e90\u7ba1\u7406\u5668\uff08\u4e2d/\u5927/\u8d85\u5927\u56fe\u6807\u89c6\u56fe\uff09\u67e5\u770b\u5e94\u7528\u56fe\u6807\u7f29\u7565\u56fe\uff0c\u6309\u7a7a\u683c\u9884\u89c8\u3002') "Done! Switch to Medium/Large Icons in Explorer or RustyFiles to see app thumbnails, and press Spacebar to preview."
}
finally {
    Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue
}
