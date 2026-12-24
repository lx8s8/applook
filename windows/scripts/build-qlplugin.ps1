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
    Write-Host "==> 编译 Rust applook-core ($TargetTriple)" -ForegroundColor Cyan
    Push-Location $RootDir
    try {
        cargo build --release -p applook-core --target $TargetTriple
        $dllSrc = Join-Path $RootDir "target\$TargetTriple\release\applook_core.dll"
        $archOut = Join-Path $NativeDir $ArchName
        New-Item -ItemType Directory -Force -Path $archOut | Out-Null
        Copy-Item $dllSrc (Join-Path $archOut "applook_core.dll") -Force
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

$OutDir = Join-Path $ProjDir "bin\Release"
$StageDir = Join-Path $DistDir "stage"
if (Test-Path $StageDir) { Remove-Item $StageDir -Recurse -Force }
New-Item -ItemType Directory -Force -Path $StageDir | Out-Null

# 复制产物，剔除 QuickLook 宿主已自带的 QuickLook.Common.dll 与调试符号
Get-ChildItem -Path $OutDir | Where-Object {
    $_.Name -notin @("QuickLook.Common.dll", "QuickLook.Common.pdb", "QuickLook.Plugin.AppLook.pdb") -and
    $_.Extension -notin @(".pdb", ".xml")
} | ForEach-Object {
    Copy-Item $_.FullName -Destination $StageDir -Recurse -Force
}

$ZipPath = Join-Path $DistDir "QuickLook.Plugin.AppLook.zip"
$PluginPath = Join-Path $DistDir "QuickLook.Plugin.AppLook.qlplugin"
if (Test-Path $ZipPath) { Remove-Item $ZipPath -Force }
if (Test-Path $PluginPath) { Remove-Item $PluginPath -Force }

Compress-Archive -Path "$StageDir\*" -DestinationPath $ZipPath -Force
Move-Item $ZipPath $PluginPath -Force
Remove-Item $StageDir -Recurse -Force

Write-Host "==> 打包完成: $PluginPath" -ForegroundColor Green
Write-Host "安装方法: 运行 QuickLook 后选中该 .qlplugin 文件按空格键点击 Install。"
