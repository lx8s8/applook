<#
.SYNOPSIS
  AppLook Windows (QL-Win/QuickLook) 一键安装脚本

.DESCRIPTION
  自动检测 QL-Win/QuickLook（未安装时可选通过 winget 安装），从 GitHub Releases 下载最新版
  QuickLook.Plugin.AppLook.qlplugin 并部署到 QuickLook 插件目录，同时重启 QuickLook 使其立即生效。

.EXAMPLE
  # 在线一键安装最新版
  irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex

.EXAMPLE
  # 安装本地已下载的 .qlplugin 文件
  .\scripts\install-windows.ps1 -File .\QuickLook.Plugin.AppLook.qlplugin
#>
param(
    [string]$Version = "latest",
    [string]$Repo = "lx8s8/applook",
    [string]$File = "",
    [switch]$SkipQuickLookCheck,
    [switch]$SkipThumbnails
)

$ErrorActionPreference = "Stop"

$isZh = [System.Globalization.CultureInfo]::CurrentUICulture.Name.StartsWith("zh", [System.StringComparison]::OrdinalIgnoreCase)
function Say([string]$zh, [string]$en) {
    if ($isZh) { Write-Host $zh } else { Write-Host $en }
}

# 1. 检测 QL-Win/QuickLook 插件目录（同时兼容桌面版与 Microsoft Store 版）
function Resolve-QuickLookPluginDir {
    $desktopRoaming = Join-Path $env:APPDATA "pooi.moe\QuickLook\QuickLook.Plugin"
    $storePackages = Get-ChildItem -Path (Join-Path $env:LOCALAPPDATA "Packages") -Filter "21090PaddyXu.QuickLook_*" -Directory -ErrorAction SilentlyContinue
    if ($storePackages) {
        $storeRoaming = Join-Path $storePackages[0].FullName "LocalCache\Roaming\pooi.moe\QuickLook\QuickLook.Plugin"
        return $storeRoaming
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
        Say "==> 未检测到 QL-Win/QuickLook，尝试通过 winget 自动安装..." "==> QL-Win/QuickLook not found, attempting install via winget..."
        if (Get-Command winget -ErrorAction SilentlyContinue) {
            winget install -e --id QL-Win.QuickLook --accept-package-agreements --accept-source-agreements
        } else {
            Say "请先安装 QL-Win/QuickLook: https://github.com/QL-Win/QuickLook/releases" "Please install QL-Win/QuickLook first: https://github.com/QL-Win/QuickLook/releases"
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
        Say "==> 正在下载 QuickLook.Plugin.AppLook ($Version)..." "==> Downloading QuickLook.Plugin.AppLook ($Version)..."
        Invoke-WebRequest -Uri $url -OutFile $pluginFile -UseBasicParsing
    } elseif (-not (Test-Path $pluginFile)) {
        throw "Local file not found: $pluginFile"
    }

    # 若 QuickLook 正在运行，先暂停以便覆盖 DLL，安装完再自动拉起
    $wasRunning = Get-Process -Name "QuickLook" -ErrorAction SilentlyContinue
    $restartPath = $null
    if ($wasRunning) {
        $restartPath = ($wasRunning | Select-Object -First 1).Path
        Say "==> 正在停止 QuickLook 以便更新插件..." "==> Stopping QuickLook to update plugin..."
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

    # .qlplugin 本质为标准 ZIP，直接解压至插件目录
    $zipCopy = Join-Path $tmpDir "plugin.zip"
    Copy-Item $pluginFile $zipCopy -Force
    Expand-Archive -Path $zipCopy -DestinationPath $targetDir -Force

    Say "✓ 插件已安装至: $targetDir" "✓ Plugin installed to: $targetDir"

    # 可选自动安装并注册 Windows Explorer / RustyFiles 缩略图扩展（免管理员 HKCU 注册）
    if (-not $SkipThumbnails) {
        try {
            $thumbUrl = if ($Version -eq "latest") {
                "https://github.com/$Repo/releases/latest/download/AppLook-Windows-Thumbnails.zip"
            } else {
                "https://github.com/$Repo/releases/download/$Version/AppLook-Windows-Thumbnails.zip"
            }
            $thumbZip = Join-Path $tmpDir "AppLook-Windows-Thumbnails.zip"
            $thumbDir = Join-Path $tmpDir "thumbs"
            Say "==> 正在下载并注册 Windows 缩略图扩展..." "==> Downloading and registering Windows thumbnail extension..."
            Invoke-WebRequest -Uri $thumbUrl -OutFile $thumbZip -UseBasicParsing
            Expand-Archive -Path $thumbZip -DestinationPath $thumbDir -Force
            $regScript = Join-Path $thumbDir "register-windows-thumbnails.ps1"
            if (Test-Path $regScript) {
                & $regScript
            }
        } catch {
            Say "⚠ 缩略图扩展注册跳过（不影响空格预览）：$($_.Exception.Message)" "⚠ Thumbnail extension skipped (Spacebar preview still works): $($_.Exception.Message)"
        }
    }

    if ($restartPath -and (Test-Path $restartPath)) {
        Say "==> 正在重启 QuickLook..." "==> Restarting QuickLook..."
        Start-Process -FilePath $restartPath
    } else {
        $found = Find-QuickLookExe
        if ($found) {
            Start-Process -FilePath $found
        }
    }

    Say "✓ 完成！现在可以在 RustyFiles 或资源管理器中选中 .apk/.aab/.ipa/.hap 按空格预览。" `
        "✓ Done! Select any .apk/.aab/.ipa/.hap in RustyFiles or Explorer and press Spacebar to preview."
}
finally {
    Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue
}
