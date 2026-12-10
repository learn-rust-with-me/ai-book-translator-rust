[CmdletBinding()]
param([switch]$BootstrapLock,[switch]$Format,[switch]$Installer,[string]$InnoCompiler,[string]$PdfiumSha256)
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root
function Run-Native([string]$Exe,[string[]]$Arguments) {
    & $Exe @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Exe failed ($LASTEXITCODE)" }
}
$noticeRel='third-party-notices/webpki-roots-1.0.12/CDLA-Permissive-2.0.txt'
$noticeSha='e271993808fec50ab29350b39539cdec611a9103f827e0aa26d61da70e2d33f8'
function Assert-CaNotice([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) { throw 'Missing CA data notice' }
    if ((Get-Item -LiteralPath $Path).Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Unsafe CA data notice' }
    if ((Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash -ine $noticeSha) { throw 'CA data notice checksum mismatch' }
}
Assert-CaNotice (Join-Path $root $noticeRel)
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'Install Rust via rustup and MSVC C++ Build Tools first.' }
if (-not (Test-Path -LiteralPath 'Cargo.lock')) {
    if (-not $BootstrapLock) { throw 'Cargo.lock missing. Run once with -BootstrapLock, review and keep Cargo.lock.' }
    Run-Native 'cargo' @('generate-lockfile')
}
# Formatting is opt-in; review the diff before release.
if ($Format) { Run-Native 'cargo' @('fmt','--all') }
Run-Native 'cargo' @('fmt','--all','--','--check')
Run-Native 'cargo' @('check','--workspace','--locked')
Run-Native 'cargo' @('test','--workspace','--locked')
Run-Native 'cargo' @('build','--release','--locked','--workspace','--target','x86_64-pc-windows-msvc')
$stage=Join-Path $root 'dist/windows-staging'
if (Test-Path -LiteralPath $stage) { throw 'dist/windows-staging already exists; move/remove this old build staging directory yourself.' }
New-Item -ItemType Directory -Path $stage | Out-Null
foreach ($name in @('ai-book-translator.exe','translator-desktop.exe')) {
    Copy-Item -LiteralPath (Join-Path $root "target/x86_64-pc-windows-msvc/release/$name") -Destination $stage
}
foreach ($name in @('README.md','DEPLOYMENT.md','SECURITY.md')) { Copy-Item -LiteralPath (Join-Path $root $name) -Destination $stage }
# Carry the exact CA data license into the portable ZIP and installer staging.
Copy-Item -LiteralPath (Join-Path $root 'third-party-notices') -Destination $stage -Recurse
Assert-CaNotice (Join-Path $stage $noticeRel)
# Carry original notices for all six committed path-vendored packages.
$vendorNotices=@(
    'cosmic-text-font-probe/LICENSE-APACHE',
    'cosmic-text-font-probe/LICENSE-MIT',
    'cryoglyph/LICENSE-APACHE',
    'cryoglyph/LICENSE-MIT',
    'cryoglyph/LICENSE-ZLIB',
    'fontdb-ttc-probe/LICENSE',
    'fontdb-ttc-probe/TTF-PARSER-LICENSE-MIT',
    'fontdb-ttc-probe/TTF-PARSER-LICENSE-APACHE',
    'gpu-allocator/LICENSE-APACHE',
    'gpu-allocator/LICENSE-MIT',
    'iced_winit-font-probe/LICENSE',
    'mundy/license.txt'
)
foreach ($rel in $vendorNotices) {
    $source=Join-Path $root "vendor/$rel"
    $dest=Join-Path $stage "third-party-notices/vendor/$rel"
    if (-not (Test-Path -LiteralPath $source -PathType Leaf) -or ((Get-Item -LiteralPath $source).Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw 'Missing or unsafe vendor notice' }
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $dest) | Out-Null
    Copy-Item -LiteralPath $source -Destination $dest
    if ((Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash -ne (Get-FileHash -LiteralPath $dest -Algorithm SHA256).Hash) { throw 'Vendor notice copy mismatch' }
}
if ($PdfiumSha256) {
    $dll=Join-Path $root 'native/pdfium.dll'
    if ($PdfiumSha256 -notmatch '^[A-Fa-f0-9]{64}$' -or -not (Test-Path -LiteralPath $dll)) { throw 'Provide native/pdfium.dll and trusted publisher SHA-256.' }
    if ((Get-FileHash -LiteralPath $dll -Algorithm SHA256).Hash -ne $PdfiumSha256) { throw 'PDFium checksum mismatch' }
    New-Item -ItemType Directory -Path (Join-Path $stage 'native') | Out-Null
    Copy-Item -LiteralPath $dll -Destination (Join-Path $stage 'native/pdfium.dll')
}
Set-Content -LiteralPath (Join-Path $stage 'portable.marker') -Value 'portable' -Encoding ascii
$zip=Join-Path $root 'dist/AI-Book-Translator-0.9.5-win-x64-portable.zip'
if (Test-Path -LiteralPath $zip) { throw 'Portable artifact already exists; move it before building.' }
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip
Get-FileHash -LiteralPath $zip -Algorithm SHA256 | Format-List
if ($Installer) {
    if (-not $InnoCompiler) { throw 'Specify trusted Inno Setup 6 ISCC.exe absolute path via -InnoCompiler.' }
    if (-not [IO.Path]::IsPathRooted($InnoCompiler) -or -not (Test-Path -LiteralPath $InnoCompiler -PathType Leaf)) { throw 'Invalid ISCC path' }
    Remove-Item -LiteralPath (Join-Path $stage 'portable.marker')
    Set-Content -LiteralPath (Join-Path $stage 'installed.marker') -Value 'installed' -Encoding ascii
    Run-Native $InnoCompiler @((Join-Path $root 'deploy/windows/installer.iss'))
    Get-FileHash -LiteralPath (Join-Path $root 'dist/AI-Book-Translator-0.9.5-win-x64-setup.exe') -Algorithm SHA256 | Format-List
}
Write-Host 'Unsigned development artifacts. Run security gates and native smoke tests before distribution.'
