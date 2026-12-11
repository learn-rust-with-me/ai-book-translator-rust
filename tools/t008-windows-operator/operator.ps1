[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('Build','Inspect')][string]$Mode,
    [Parameter(Mandatory)][string]$CompanionRoot,
    [Parameter(Mandatory)][string]$EvidenceDirectory,
    [string]$CandidateRoot,
    [string]$VerifierRoot,
    [string]$InnoCompiler,
    [string]$TransferDirectory,
    [string]$TrustedPortableRecordSha256,
    [string]$TrustedInstallerRecordSha256
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if ($PSVersionTable.PSVersion.Major -lt 7 -or -not $IsWindows) { throw 'Windows PowerShell 7+ required' }
$PSNativeCommandUseErrorActionPreference = $false
$candidateSha = '904fe94cbcd6cdc07852601a943e3ad8c55b496e'
$toolSha = 'ea15979b6b9e8c305fd2dd8b87288b23cec83a10'
$verifierSha = '8ed787260774975d0de6f1e261f852d63546778f'
$toolLock = 'e8a489f9ad90cf1e42398f76575994e797e18ade45b16ef9895cdc34187c9858'
function Invoke-Checked([string]$Exe, [string[]]$Arguments) {
    $result = & $Exe @Arguments
    if ($LASTEXITCODE -ne 0) { throw 'Native command failed; retain local console diagnostics' }
    return $result
}
function Get-Digest([string]$Path) {
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}
function Assert-Hash([string]$Actual,[string]$Expected) {
    if ($Expected -cnotmatch '^[a-f0-9]{64}$' -or $Actual -cne $Expected) { throw 'SHA-256 mismatch' }
}
function Assert-Ordinary([string]$Path,[switch]$SingleLink) {
    $item = Get-Item -LiteralPath $Path -Force
    if ($item.PSIsContainer) { throw 'Expected regular file' }
    $p = $item
    while ($null -ne $p) {
        if ($p.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Reparse point rejected' }
        if ($p -is [IO.FileInfo]) { $p = $p.Directory } else { $p = $p.Parent }
    }
    if ($SingleLink) {
        $links = @(Invoke-Checked 'fsutil.exe' @('hardlink','list',$item.FullName))
        if ($links.Count -ne 1 -or $links[0] -notmatch '^\\[^\\]') { throw 'Cannot establish single NTFS link' }
    }
}
function Assert-Checkout([string]$Root,[string]$Sha,[string]$Tree,[string]$LockPath,[string]$LockHash) {
    if ((Invoke-Checked 'git' @('-C',$Root,'rev-parse','HEAD')) -cne $Sha) { throw 'Wrong checkout SHA' }
    if ((Invoke-Checked 'git' @('-C',$Root,'rev-parse','HEAD^{tree}')) -cne $Tree) { throw 'Wrong checkout tree' }
    if (@(Invoke-Checked 'git' @('-C',$Root,'status','--porcelain','--untracked-files=no')).Count -ne 0) { throw 'Dirty tracked checkout' }
    Assert-Hash (Get-Digest (Join-Path $Root $LockPath)) $LockHash
}
function Write-NewJson([string]$Name,$Value) {
    $path = Join-Path $EvidenceDirectory $Name
    $bytes = [Text.Encoding]::UTF8.GetBytes(($Value | ConvertTo-Json -Depth 10) + [Environment]::NewLine)
    $stream = [IO.File]::Open($path,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
    try { $stream.Write($bytes,0,$bytes.Length) } finally { $stream.Dispose() }
}
function Assert-Observation($Report,[string]$Kind,[string]$Status) {
    if ($Report.schema -ne 1 -or $Report.candidate -cne $candidateSha -or
        $Report.kind -cne $Kind -or $Report.status -cne $Status -or
        $Report.operator_package_status -cne 'NOT_RUN' -or $Report.operator_uat_executed -ne 0 -or
        $Report.merge_authorized -ne $false -or $Report.release_authorized -ne $false) { throw 'Unexpected observation' }
}
function Assert-Companion {
    Assert-Checkout $CompanionRoot $toolSha '096898a8e2d3c0d77834cb4c2910dc7ae7fbe0aa' 'tools/t008-package-verifier/Cargo.lock' $toolLock
}
function Assert-Candidate {
    Assert-Checkout $CandidateRoot $candidateSha 'b2157293aae2eee023c58316d17a7e4082747bd6' 'Cargo.lock' '982f589e909363f90e2fb65506f854254fbf95fb5c9c7fc5cd2b13b00556d8d3'
}
function Assert-Verifier {
    Assert-Checkout $VerifierRoot $verifierSha 'f2b3094cf17a8a293f9a25b2e7406169fc504c43' 'tools/t008-package-verifier/Cargo.lock' $toolLock
}
function Build-Tool([string]$Root,[string]$Binary) {
    $manifest = Join-Path $Root 'tools/t008-package-verifier/Cargo.toml'
    Invoke-Checked 'cargo' @('test','--locked','--manifest-path',$manifest) | Out-Host
    Invoke-Checked 'cargo' @('build','--locked','--manifest-path',$manifest,'--bin',$Binary) | Out-Host
    $source = Join-Path $Root "tools/t008-package-verifier/target/debug/$Binary.exe"
    Assert-Ordinary $source
    $hash = Get-Digest $source
    $dest = Join-Path $EvidenceDirectory "$Binary.exe"
    [IO.File]::Copy($source,$dest,$false)
    Assert-Ordinary $dest -SingleLink
    Assert-Hash (Get-Digest $source) $hash
    Assert-Hash (Get-Digest $dest) $hash
    return $dest
}
$CompanionRoot = (Resolve-Path -LiteralPath $CompanionRoot).Path
if ($Mode -eq 'Build') {
    $CandidateRoot = (Resolve-Path -LiteralPath $CandidateRoot).Path
    $VerifierRoot = (Resolve-Path -LiteralPath $VerifierRoot).Path
    $InnoCompiler = (Resolve-Path -LiteralPath $InnoCompiler).Path
    Assert-Ordinary $InnoCompiler
    Assert-Candidate
    Assert-Verifier
    if ((Test-Path -LiteralPath (Join-Path $CandidateRoot 'dist')) -or (Test-Path -LiteralPath (Join-Path $CandidateRoot 'target'))) { throw 'Fresh candidate build required' }
} else {
    $TransferDirectory = (Resolve-Path -LiteralPath $TransferDirectory).Path
    foreach ($digest in @($TrustedPortableRecordSha256,$TrustedInstallerRecordSha256)) {
        if ($digest -cnotmatch '^[a-f0-9]{64}$') { throw 'Supply independently retained lowercase record digest' }
    }
}
Assert-Companion
$EvidenceDirectory = [IO.Path]::GetFullPath($EvidenceDirectory)
if (Test-Path -LiteralPath $EvidenceDirectory) { throw 'Evidence directory must not exist' }
New-Item -ItemType Directory -Path $EvidenceDirectory | Out-Null
$companion = Build-Tool $CompanionRoot 'abt-operator-packages'
Assert-Companion
$names = @('AI-Book-Translator-0.9.5-win-x64-portable.zip','AI-Book-Translator-0.9.5-win-x64-setup.exe')
$kinds = @('windows-portable','windows-installer')
$observations = @()
if ($Mode -eq 'Build') {
    $verifier = Build-Tool $VerifierRoot 'abt-package-verifier'
    Assert-Verifier
    $preflight = (Invoke-Checked $companion @('preflight',$CandidateRoot)) | ConvertFrom-Json
    if ($preflight.status -cne 'PREFLIGHT_ONLY' -or $preflight.candidate -cne $candidateSha) { throw 'Preflight rejected' }
    # Child PowerShell prevents frozen packager location changes in this process.
    Invoke-Checked 'pwsh' @('-NoProfile','-File',(Join-Path $CandidateRoot 'scripts/build-windows.ps1'),'-Installer','-InnoCompiler',$InnoCompiler) | Out-Host
    Assert-Candidate
    $cli = Get-Digest (Join-Path $CandidateRoot 'target/x86_64-pc-windows-msvc/release/ai-book-translator.exe')
    $desktop = Get-Digest (Join-Path $CandidateRoot 'target/x86_64-pc-windows-msvc/release/translator-desktop.exe')
    for ($i=0; $i -lt 2; $i++) {
        $record = Join-Path $EvidenceDirectory ($kinds[$i]+'.abt-record')
        $package = Join-Path $CandidateRoot ('dist/'+$names[$i])
        Assert-Ordinary $package -SingleLink
        $report = (Invoke-Checked $companion @('capture',$kinds[$i],$CandidateRoot,$record)) | ConvertFrom-Json
        Assert-Observation $report $kinds[$i] 'BUILD_DIGESTS_CAPTURED_ONLY'
        Assert-Hash (Get-Digest $record) $report.record_sha256
        Assert-Hash (Get-Digest $package) $report.package_sha256
        Assert-Hash $cli $report.cli_sha256
        Assert-Hash $desktop $report.desktop_sha256
        if ($report.size -ne (Get-Item -LiteralPath $package).Length) { throw 'Size mismatch' }
        $observations += $report
    }
} else {
    $trusted = @($TrustedPortableRecordSha256,$TrustedInstallerRecordSha256)
    for ($i=0; $i -lt 2; $i++) {
        $record = Join-Path $TransferDirectory ($kinds[$i]+'.abt-record')
        $package = Join-Path $TransferDirectory $names[$i]
        Assert-Ordinary $record -SingleLink
        Assert-Ordinary $package -SingleLink
        Assert-Hash (Get-Digest $record) $trusted[$i]
        $report = (Invoke-Checked $companion @('inspect',$record,$trusted[$i],$package)) | ConvertFrom-Json
        if ($i -eq 0) { $status='STATIC_ARCHIVE_VERIFIED_ONLY'; $count=30; $controls=2 }
        else { $status='INSTALLER_HASH_ONLY'; $count=0; $controls=1 }
        Assert-Observation $report $kinds[$i] $status
        if ($report.file_count -ne $count -or $report.negative_controls -ne $controls) { throw 'Unexpected inventory or negative controls' }
        Assert-Hash (Get-Digest $package) $report.package_sha256
        Assert-Hash $report.record_sha256 $trusted[$i]
        $observations += $report
    }
}
Assert-Companion
if ($Mode -eq 'Build') { Assert-Candidate; Assert-Verifier }
$rust = @(Invoke-Checked 'rustc' @('-Vv'))
$cargo = @(Invoke-Checked 'cargo' @('-V'))
$summary = [ordered]@{
    schema=1; scope='WINDOWS_OPERATOR_OBSERVATIONS_ONLY'; mode=$Mode
    utc=[DateTime]::UtcNow.ToString('o'); os_version=[Environment]::OSVersion.Version.ToString()
    architecture=[Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
    rustc=$rust; cargo=$cargo; candidate=$candidateSha; companion=$toolSha; verifier=$verifierSha
    companion_binary_sha256=(Get-Digest $companion); packages=$observations
    operator_package_status='NOT_RUN'; operator_uat_executed=0
    merge_authorized=$false; release_authorized=$false
}
if ($Mode -eq 'Build') {
    $summary['verifier_binary_sha256'] = Get-Digest $verifier
    $summary['inno_file_version'] = (Get-Item -LiteralPath $InnoCompiler).VersionInfo.FileVersion
}
Write-NewJson 'observations.json' $summary
Write-Host 'ABT-T008-WINDOWS-OPERATOR-OBSERVATIONS-ONLY'
