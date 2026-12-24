<#
.SYNOPSIS
    一键编译并打包 Windows QuickLook 插件 (.qlplugin)
.PARAMETER Arch
    目标架构: x64 | arm64 | both (默认 x64)
#>
param(
    [ValidateSet("x64", "arm64", "both")]
    [string]$Arch = "x64"
)

$ErrorActionPreference = "Stop"
$RootDir = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$WinDir = Join-Path $RootDir "windows"
$ProjDir = Join-Path $WinDir "QuickLook.Plugin.AppLook"
$NativeDir = Join-Path $ProjDir "native"
$DistDir = Join-Path $WinDir "dist"

New-Item -ItemType Directory -Force -Path $NativeDir | Out-Null
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

function Build-RustDll([string]$TargetTriple, [string]$ArchName) {
    Write-Host "==> 编译 Rust applook-core & applook-win-thumb ($TargetTriple)" -ForegroundColor Cyan
    Push-Location $RootDir
    try {
        cargo build --release -p applook-core -p applook-win-thumb --target $TargetTriple
        if ($LASTEXITCODE -ne 0) { throw "cargo build ($TargetTriple) 失败，退出码: $LASTEXITCODE" }
        $dllSrc = Join-Path $RootDir "target\$TargetTriple\release\applook_core.dll"
        if (-not (Test-Path $dllSrc)) { throw "未找到生成的 DLL: $dllSrc" }
        $archOut = Join-Path $NativeDir $ArchName
        New-Item -ItemType Directory -Force -Path $archOut | Out-Null
        Copy-Item $dllSrc (Join-Path $archOut "applook_core.dll") -Force

        $thumbSrc = Join-Path $RootDir "target\$TargetTriple\release\applook_thumb.dll"
        if (Test-Path $thumbSrc) {
            Copy-Item $thumbSrc (Join-Path $DistDir "applook_thumb_$ArchName.dll") -Force
        }
    } finally {
        Pop-Location
    }
}

if ($Arch -eq "x64" -or $Arch -eq "both") {
    Build-RustDll "x86_64-pc-windows-msvc" "x64"
}
if ($Arch -eq "arm64" -or $Arch -eq "both") {
    Build-RustDll "aarch64-pc-windows-msvc" "arm64"
}

Write-Host "==> 编译 WPF 插件 (QuickLook.Plugin.AppLook)" -ForegroundColor Cyan
dotnet build (Join-Path $ProjDir "QuickLook.Plugin.AppLook.csproj") -c Release
if ($LASTEXITCODE -ne 0) { throw "dotnet build 失败，退出码: $LASTEXITCODE" }

$OutDir = Join-Path $ProjDir "bin\Release"
$StageDir = Join-Path $DistDir "stage"
if (Test-Path $StageDir) { Remove-Item $StageDir -Recurse -Force }
New-Item -ItemType Directory -Force -Path $StageDir | Out-Null

# 复制产物，剔除 QuickLook 宿主已自带的 QuickLook.Common.dll 与调试符号
Get-ChildItem -Path $OutDir | Where-Object {
    $_.Name -notin @("QuickLook.Common.dll", "QuickLook.Common.pdb", "QuickLook.Plugin.AppLook.pdb", "QuickLook.Plugin.Metadata.Base.config", "native") -and
    $_.Extension -notin @(".pdb", ".xml")
} | ForEach-Object {
    Copy-Item $_.FullName -Destination $StageDir -Recurse -Force
}

# 显式放入标准插件元数据与全部架构的 Rust 原生 DLL
Copy-Item (Join-Path $ProjDir "QuickLook.Plugin.Metadata.Base.config") (Join-Path $StageDir "QuickLook.Plugin.Metadata.config") -Force
Copy-Item $NativeDir -Destination $StageDir -Recurse -Force

Write-Host "==> 即将打包的文件清单:" -ForegroundColor Cyan
Get-ChildItem -Path $StageDir -Recurse -File | ForEach-Object { Write-Host "  $($_.FullName.Substring($StageDir.Length + 1)) ($($_.Length) bytes)" }

$ZipPath = Join-Path $DistDir "QuickLook.Plugin.AppLook.zip"
$PluginPath = Join-Path $DistDir "QuickLook.Plugin.AppLook.qlplugin"
if (Test-Path $ZipPath) { Remove-Item $ZipPath -Force }
if (Test-Path $PluginPath) { Remove-Item $PluginPath -Force }

Compress-Archive -Path "$StageDir\*" -DestinationPath $ZipPath -Force
if (-not (Test-Path $ZipPath)) { throw "打包失败，未生成 $ZipPath" }
Move-Item $ZipPath $PluginPath -Force
Remove-Item $StageDir -Recurse -Force

# 打包 Windows Explorer / RustyFiles 缩略图 COM 扩展包（含免管理员 HKCU 注册脚本）
$ThumbStage = Join-Path $DistDir "thumb-stage"
if (Test-Path $ThumbStage) { Remove-Item $ThumbStage -Recurse -Force }
New-Item -ItemType Directory -Force -Path $ThumbStage | Out-Null
foreach ($a in @("x64", "arm64")) {
    $tdll = Join-Path $DistDir "applook_thumb_$a.dll"
    if (Test-Path $tdll) { Move-Item $tdll (Join-Path $ThumbStage "applook_thumb_$a.dll") -Force }
}
Copy-Item (Join-Path $RootDir "scripts\register-windows-thumbnails.ps1") $ThumbStage -Force
$ThumbZip = Join-Path $DistDir "AppLook-Windows-Thumbnails.zip"
if (Test-Path $ThumbZip) { Remove-Item $ThumbZip -Force }
Compress-Archive -Path "$ThumbStage\*" -DestinationPath $ThumbZip -Force
Remove-Item $ThumbStage -Recurse -Force

Write-Host "==> 打包完成: $PluginPath & $ThumbZip" -ForegroundColor Green
Write-Host "安装方法: 运行 QuickLook 后选中该 .qlplugin 文件按空格键点击 Install。"
