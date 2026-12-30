param(
    [string]$Version = "latest",
    [string]$Repo = "lx8s8/applook",
    [string]$File = "",
    [string]$AppFile = "",
    [string]$ThumbFile = "",
    [switch]$SkipQuickLookCheck,
    [switch]$SkipPlugin,
    [switch]$SkipDesktopApp,
    [switch]$SkipThumbnails,
    [switch]$SkipExplorerRestart,
    [switch]$EnableRustyFilesQuickLook,
    [switch]$NoLaunchApp
)

$ErrorActionPreference = "Stop"

try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
} catch {}

$isZh = [System.Globalization.CultureInfo]::CurrentUICulture.Name.StartsWith("zh", [System.StringComparison]::OrdinalIgnoreCase)
function T([string]$s) { [regex]::Unescape($s) }
function Say([string]$zh, [string]$en, [string]$Color = "") {
    $msg = if ($isZh) { $zh } else { $en }
    if ($Color) { Write-Host $msg -ForegroundColor $Color } else { Write-Host $msg }
}

function Test-IsAdministrator {
    try {
        $id = [Security.Principal.WindowsIdentity]::GetCurrent()
        $principal = New-Object Security.Principal.WindowsPrincipal($id)
        return $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    } catch {
        return $false
    }
}

function Start-UnelevatedProcess([string]$FilePath) {
    if ([string]::IsNullOrWhiteSpace($FilePath) -or -not (Test-Path $FilePath)) {
        return
    }
    if (Test-IsAdministrator) {
        # Ensure Explorer shell is up before delegating an unelevated launch
        $exp = Get-Process -Name "explorer" -ErrorAction SilentlyContinue
        if (-not $exp) {
            Start-Process "explorer.exe"
            Start-Sleep -Milliseconds 1200
        }
        Start-Process -FilePath "explorer.exe" -ArgumentList ('"' + $FilePath + '"')
    } else {
        Start-Process -FilePath $FilePath
    }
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
    try {
        $running = Get-Process -Name "QuickLook" -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($running -and $running.Path) { return $running.Path }
    } catch {}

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

function Get-ReleaseAssetUrl([string]$AssetName) {
    if ($Version -eq "latest") {
        return "https://github.com/$Repo/releases/latest/download/$AssetName"
    }
    return "https://github.com/$Repo/releases/download/$Version/$AssetName"
}

function New-StartMenuShortcut([string]$ShortcutPath, [string]$TargetPath, [string]$WorkingDir, [string]$Description) {
    $shell = New-Object -ComObject WScript.Shell
    $sc = $shell.CreateShortcut($ShortcutPath)
    $sc.TargetPath = $TargetPath
    $sc.WorkingDirectory = $WorkingDir
    $sc.IconLocation = "$TargetPath,0"
    $sc.Description = $Description
    $sc.Save()
}

$isAdmin = Test-IsAdministrator
if ($isAdmin) {
    Say (T '! \u63d0\u793a\uff1aAppLook \u4ec5\u9700\u666e\u901a\u7528\u6237\u6743\u9650\u5373\u53ef\u5b89\u88c5\uff0c\u65e0\u9700\u7ba1\u7406\u5458\u6743\u9650\u3002\u811a\u672c\u5c06\u4ee5\u666e\u901a\u6743\u9650\u542f\u52a8 QuickLook / AppLook\uff0c\u907f\u514d RustyFiles \u7ba1\u9053\u901a\u4fe1\u88ab\u62e6\u622a\u3002') "! Note: AppLook installs per-user and does not need Administrator privileges. QuickLook/AppLook will be launched unelevated so RustyFiles can connect." "Yellow"
}

if (-not $SkipQuickLookCheck -and -not $SkipPlugin) {
    $qlExe = Find-QuickLookExe
    $qlStore = Get-AppxPackage -Name "*QuickLook*" -ErrorAction SilentlyContinue
    if (-not $qlExe -and -not $qlStore) {
        Say (T '==> \u672a\u68c0\u6d4b\u5230 QL-Win/QuickLook\uff0c\u5c1d\u8bd5\u901a\u8fc7 winget \u81ea\u52a8\u5b89\u88c5...') "==> QL-Win/QuickLook not found, attempting install via winget..."
        if (Get-Command winget -ErrorAction SilentlyContinue) {
            winget install -e --id QL-Win.QuickLook --accept-package-agreements --accept-source-agreements
        } else {
            Say (T '\u8bf7\u5148\u5b89\u88c5 QL-Win/QuickLook: https://github.com/QL-Win/QuickLook/releases') "Please install QL-Win/QuickLook first: https://github.com/QL-Win/QuickLook/releases" "Yellow"
        }
    }
}

$tmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("applook_win_" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $tmpDir -Force | Out-Null

$installedAppExe = $null
$restartPath = $null
$qlWasElevatedLocked = $false

try {
    # 1. Install QuickLook.Plugin.AppLook
    if (-not $SkipPlugin) {
        $pluginFile = $File
        if ([string]::IsNullOrWhiteSpace($pluginFile)) {
            $url = Get-ReleaseAssetUrl "QuickLook.Plugin.AppLook.qlplugin"
            $pluginFile = Join-Path $tmpDir "QuickLook.Plugin.AppLook.qlplugin"
            Say ((T '==> \u6b63\u5728\u4e0b\u8f7d QuickLook.Plugin.AppLook ') + "($Version)...") "==> Downloading QuickLook.Plugin.AppLook ($Version)..."
            Invoke-WebRequest -Uri $url -OutFile $pluginFile -UseBasicParsing
        } elseif (-not (Test-Path $pluginFile)) {
            throw "Local file not found: $pluginFile"
        }

        $wasRunning = Get-Process -Name "QuickLook" -ErrorAction SilentlyContinue
        if ($wasRunning) {
            try { $restartPath = ($wasRunning | Select-Object -First 1).Path } catch {}
            Say (T '==> \u6b63\u5728\u505c\u6b62 QuickLook \u4ee5\u4fbf\u66f4\u65b0\u63d2\u4ef6...') "==> Stopping QuickLook to update plugin..."
            try {
                $wasRunning | Stop-Process -Force -ErrorAction Stop
                Start-Sleep -Milliseconds 600
            } catch {
                $qlWasElevatedLocked = $true
                Say (T '! \u68c0\u6d4b\u5230 QuickLook \u6b63\u4ee5\u7ba1\u7406\u5458\u6743\u9650\u8fd0\u884c\uff0c\u666e\u901a\u7ec8\u7aef\u65e0\u6cd5\u81ea\u52a8\u5173\u95ed\u5b83\u3002\u8bf7\u5728\u53f3\u4e0b\u89d2\u6258\u76d8\u53f3\u952e\u9000\u51fa QuickLook \u540e\u91cd\u65b0\u4ee5\u666e\u901a\u6743\u9650\u542f\u52a8\u3002') "! QuickLook is running as Administrator and could not be stopped from a standard shell. Please quit it from the tray and relaunch it normally." "Yellow"
            }
        }

        $pluginRoot = Resolve-QuickLookPluginDir
        $targetDir = Join-Path $pluginRoot "QuickLook.Plugin.AppLook"
        New-Item -ItemType Directory -Path $pluginRoot -Force | Out-Null
        if (Test-Path $targetDir) {
            try {
                Remove-Item -Recurse -Force $targetDir -ErrorAction Stop
            } catch {
                if ($qlWasElevatedLocked) {
                    Say (T '! \u63d2\u4ef6\u76ee\u5f55\u88ab\u7ba1\u7406\u5458\u6743\u9650\u7684 QuickLook \u5360\u7528\uff0c\u8df3\u8fc7\u8986\u76d6\u66f4\u65b0\uff08\u8bf7\u5148\u9000\u51fa QuickLook \u518d\u91cd\u8bd5\uff09\u3002') "! Plugin folder is locked by elevated QuickLook; skipped overwrite (quit QuickLook and retry)." "Yellow"
                } else {
                    throw
                }
            }
        }
        if (-not (Test-Path $targetDir)) {
            New-Item -ItemType Directory -Path $targetDir -Force | Out-Null
            $zipCopy = Join-Path $tmpDir "plugin.zip"
            Copy-Item $pluginFile $zipCopy -Force
            Expand-Archive -Path $zipCopy -DestinationPath $targetDir -Force
            Get-ChildItem -Path $targetDir -Recurse -File -ErrorAction SilentlyContinue | Unblock-File -ErrorAction SilentlyContinue
            Say ((T '\u2713 \u63d2\u4ef6\u5df2\u5b89\u88c5\u81f3: ') + $targetDir) ("OK: Plugin installed to: " + $targetDir) "Green"
        }
    }

    # 2. Install Standalone Windows Desktop App (AppLook.exe)
    if (-not $SkipDesktopApp) {
        try {
            $appZip = $AppFile
            if ([string]::IsNullOrWhiteSpace($appZip)) {
                $appUrl = Get-ReleaseAssetUrl "AppLook-Windows-App.zip"
                $appZip = Join-Path $tmpDir "AppLook-Windows-App.zip"
                Say ((T '==> \u6b63\u5728\u4e0b\u8f7d Windows \u72ec\u7acb\u684c\u9762\u7a0b\u5e8f AppLook ') + "($Version)...") "==> Downloading Windows standalone AppLook desktop app ($Version)..."
                Invoke-WebRequest -Uri $appUrl -OutFile $appZip -UseBasicParsing
            } elseif (-not (Test-Path $appZip)) {
                throw "Local app bundle not found: $appZip"
            }

            $runningApp = Get-Process -Name "AppLook" -ErrorAction SilentlyContinue
            if ($runningApp) {
                try {
                    $runningApp | Stop-Process -Force -ErrorAction Stop
                    Start-Sleep -Milliseconds 400
                } catch {}
            }

            $appInstallDir = Join-Path $env:LOCALAPPDATA "AppLook\App"
            if (Test-Path $appInstallDir) {
                Remove-Item -Recurse -Force $appInstallDir -ErrorAction SilentlyContinue
            }
            New-Item -ItemType Directory -Path $appInstallDir -Force | Out-Null
            Expand-Archive -Path $appZip -DestinationPath $appInstallDir -Force
            Get-ChildItem -Path $appInstallDir -Recurse -File -ErrorAction SilentlyContinue | Unblock-File -ErrorAction SilentlyContinue

            $appExe = Join-Path $appInstallDir "AppLook.exe"
            if (Test-Path $appExe) {
                $installedAppExe = $appExe

                # Start Menu shortcut so AppLook appears in Start Menu & app launchers
                $startMenuDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
                New-Item -ItemType Directory -Path $startMenuDir -Force | Out-Null
                $shortcutPath = Join-Path $startMenuDir "AppLook.lnk"
                New-StartMenuShortcut $shortcutPath $appExe $appInstallDir "AppLook"

                # Register HKCU Applications\AppLook.exe for "Open With -> AppLook"
                New-Item -Path "HKCU:\Software\Classes\Applications\AppLook.exe\shell\open\command" -Force | Out-Null
                Set-ItemProperty -Path "HKCU:\Software\Classes\Applications\AppLook.exe" -Name "FriendlyAppName" -Value "AppLook"
                Set-ItemProperty -Path "HKCU:\Software\Classes\Applications\AppLook.exe\shell\open\command" -Name "(default)" -Value ('"' + $appExe + '" "%1"')

                # Register HKCU Apps & Features entry (no admin needed)
                $uninstKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\AppLook"
                New-Item -Path $uninstKey -Force | Out-Null
                Set-ItemProperty -Path $uninstKey -Name "DisplayName" -Value "AppLook"
                Set-ItemProperty -Path $uninstKey -Name "DisplayIcon" -Value "$appExe,0"
                Set-ItemProperty -Path $uninstKey -Name "InstallLocation" -Value $appInstallDir
                Set-ItemProperty -Path $uninstKey -Name "Publisher" -Value "AppLook Contributors"
                Set-ItemProperty -Path $uninstKey -Name "NoModify" -Value 1 -Type DWord
                Set-ItemProperty -Path $uninstKey -Name "NoRepair" -Value 1 -Type DWord
                try {
                    $verInfo = (Get-Item $appExe).VersionInfo.FileVersion
                    if ($verInfo) { Set-ItemProperty -Path $uninstKey -Name "DisplayVersion" -Value $verInfo }
                } catch {}

                Say ((T '\u2713 \u72ec\u7acb\u7a0b\u5e8f AppLook \u5df2\u5b89\u88c5\u81f3: ') + $appExe) ("OK: Standalone AppLook installed to: " + $appExe) "Green"
            }
        } catch {
            Say ((T '! \u72ec\u7acb\u684c\u9762\u7a0b\u5e8f\u5b89\u88c5\u8df3\u8fc7\uff08\u4e0d\u5f71\u54cd\u7a7a\u683c\u9884\u89c8\uff09\uff1a') + $_.Exception.Message) ("! Standalone desktop app skipped (Spacebar preview still works): " + $_.Exception.Message) "Yellow"
        }
    }

    # 3. Install & Register Windows Shell Thumbnail Provider (with ExecutionPolicy Bypass!)
    if (-not $SkipThumbnails) {
        try {
            $thumbZip = $ThumbFile
            if ([string]::IsNullOrWhiteSpace($thumbZip)) {
                $thumbUrl = Get-ReleaseAssetUrl "AppLook-Windows-Thumbnails.zip"
                $thumbZip = Join-Path $tmpDir "AppLook-Windows-Thumbnails.zip"
                Say (T '==> \u6b63\u5728\u4e0b\u8f7d\u5e76\u6ce8\u518c Windows \u7f29\u7565\u56fe\u6269\u5c55...') "==> Downloading and registering Windows thumbnail extension..."
                Invoke-WebRequest -Uri $thumbUrl -OutFile $thumbZip -UseBasicParsing
            } elseif (-not (Test-Path $thumbZip)) {
                throw "Local thumbnails bundle not found: $thumbZip"
            }

            $thumbDir = Join-Path $tmpDir "thumbs"
            Expand-Archive -Path $thumbZip -DestinationPath $thumbDir -Force
            Get-ChildItem -Path $thumbDir -Recurse -File -ErrorAction SilentlyContinue | Unblock-File -ErrorAction SilentlyContinue

            # Also keep a copy of the thumb DLL inside AppLook\App\shell so the standalone app can repair/re-register offline
            if ($installedAppExe) {
                $shellCopyDir = Join-Path (Split-Path -Parent $installedAppExe) "shell"
                New-Item -ItemType Directory -Path $shellCopyDir -Force | Out-Null
                Get-ChildItem -Path $thumbDir -Filter "applook_thumb*.dll" -ErrorAction SilentlyContinue | ForEach-Object {
                    Copy-Item $_.FullName -Destination $shellCopyDir -Force
                }
            }

            $regScript = Join-Path $thumbDir "register-windows-thumbnails.ps1"
            if (Test-Path $regScript) {
                # Use child powershell.exe with -ExecutionPolicy Bypass so default Restricted policy never blocks irm|iex installs
                $psExe = Join-Path $env:SystemRoot "System32\WindowsPowerShell\v1.0\powershell.exe"
                if (-not (Test-Path $psExe)) { $psExe = "powershell.exe" }
                $regArgs = @("-NoProfile", "-ExecutionPolicy", "Bypass", "-File", $regScript)
                if (-not $SkipExplorerRestart) {
                    $regArgs += "-ClearCache"
                }
                & $psExe @regArgs
                if ($LASTEXITCODE -ne 0) {
                    throw "register-windows-thumbnails.ps1 exited with code $LASTEXITCODE"
                }
            }
        } catch {
            Say ((T '! \u7f29\u7565\u56fe\u6269\u5c55\u6ce8\u518c\u8df3\u8fc7\uff08\u4e0d\u5f71\u54cd\u7a7a\u683c\u9884\u89c8\uff09\uff1a') + $_.Exception.Message) ("! Thumbnail extension skipped (Spacebar preview still works): " + $_.Exception.Message) "Yellow"
        }
    }

    # 4. Restart QuickLook unelevated so standard-user Explorer & RustyFiles can connect to its pipe
    if (-not $SkipPlugin -and -not $qlWasElevatedLocked) {
        $qlTarget = if ($restartPath -and (Test-Path $restartPath)) { $restartPath } else { Find-QuickLookExe }
        if ($qlTarget) {
            Say (T '==> \u6b63\u5728\u4ee5\u666e\u901a\u6743\u9650\u542f\u52a8 QuickLook...') "==> Starting QuickLook (standard user integrity)..."
            Start-UnelevatedProcess $qlTarget
        }
    }

    # 5. Detect RustyFiles settings and guide (or auto-enable when requested)
    $rfSettings = Join-Path $env:APPDATA "rustyfiles\settings.toml"
    if (Test-Path $rfSettings) {
        try {
            $rfText = [System.IO.File]::ReadAllText($rfSettings, [System.Text.Encoding]::UTF8)
            if ($rfText -match '(?m)^\s*space_quicklook\s*=\s*false\b') {
                if ($EnableRustyFilesQuickLook) {
                    $updated = [regex]::Replace($rfText, '(?m)^(\s*space_quicklook\s*=\s*)false\b', '${1}true')
                    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
                    [System.IO.File]::WriteAllText($rfSettings, $updated, $utf8NoBom)
                    Say (T '\u2713 \u5df2\u81ea\u52a8\u5f00\u542f RustyFiles \u7684 space_quicklook = true\uff08\u82e5 RustyFiles \u6b63\u5728\u8fd0\u884c\uff0c\u8bf7\u91cd\u542f RustyFiles \u751f\u6548\uff09\u3002') "OK: Enabled space_quicklook = true in RustyFiles settings.toml (restart RustyFiles if running)." "Green"
                } else {
                    Say (T '! \u68c0\u6d4b\u5230 RustyFiles \u5c1a\u672a\u5f00\u542f\u300cSpace opens QuickLook\u300d\uff08\u5f53\u524d\u6309\u7a7a\u683c\u4ecd\u4f1a\u8c03\u7528 RustyFiles \u81ea\u5e26 DirectLook\uff09\u3002') "! RustyFiles detected with space_quicklook = false (Spacebar currently opens built-in DirectLook)." "Yellow"
                    Say (T '  \u8bf7\u5728 RustyFiles\u300c\u8bbe\u7f6e \u203a DirectLook\u300d\u5f00\u542f\u300cSpace opens QuickLook\u300d\uff0c\u6216\u5728 AppLook \u684c\u9762\u7a0b\u5e8f\u300cWindows \u96c6\u6210\u4e0e\u8bca\u65ad\u300d\u4e2d\u4e00\u952e\u5f00\u542f\u3002') "  Enable 'Space opens QuickLook' in RustyFiles Settings > DirectLook, or click one-click enable inside AppLook > Windows Integration." "Yellow"
                }
            }
        } catch {}
    }

    if ($installedAppExe -and -not $NoLaunchApp) {
        Say (T '==> \u6b63\u5728\u542f\u52a8 AppLook...') "==> Launching AppLook..."
        Start-UnelevatedProcess $installedAppExe
    }

    Say (T '\u2713 \u5b8c\u6210\uff01\u73b0\u5728\u53ef\u4ee5\u4ece\u5f00\u59cb\u83dc\u5355\u542f\u52a8 AppLook \u72ec\u7acb\u7a0b\u5e8f\uff0c\u4e5f\u53ef\u5728 RustyFiles \u6216\u8d44\u6e90\u7ba1\u7406\u5668\u67e5\u770b\u5e94\u7528\u56fe\u6807\u7f29\u7565\u56fe\u5e76\u6309\u7a7a\u683c\u9884\u89c8\u3002') "Done! Launch AppLook from the Start Menu, or preview packages with Spacebar & app thumbnails in Explorer / RustyFiles." "Green"
}
finally {
    Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue
}
