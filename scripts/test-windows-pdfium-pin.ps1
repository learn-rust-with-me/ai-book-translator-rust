$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'windows-pdfium-pin.ps1')

function Assert-Rejected([scriptblock]$Check, [string]$ExpectedMessage) {
    try {
        & $Check
    } catch {
        if ($_.Exception.Message -cne $ExpectedMessage) { throw }
        return
    }
    throw "Unexpectedly accepted invalid input: $ExpectedMessage"
}

# Independent expected record from the successful Windows runner log.
$known = [pscustomobject]@{
    name = 'pdfium-win-x64.tgz'
    id = 281345329
    size = 3068321
    digest = 'sha256:0289ee5f6beaa001c1fa0fc96dfdbc2f0238cd4b1cfc72a75ac473fa191dfbe6'
    browser_download_url = 'https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F7350/pdfium-win-x64.tgz'
}
Assert-AbtWindowsPdfiumAsset $known
$unencoded = $known.PSObject.Copy()
$unencoded.browser_download_url = $known.browser_download_url.Replace('%2F', '/')
Assert-AbtWindowsPdfiumAsset $unencoded
$cases = @(
    @{ Field = 'name'; Value = 'unexpected.tgz'; Message = 'PDFium asset name mismatch' }
    @{ Field = 'id'; Value = 281345330; Message = 'PDFium asset ID mismatch' }
    @{ Field = 'size'; Value = 3068322; Message = 'PDFium asset size mismatch' }
    @{ Field = 'digest'; Value = ('sha256:' + ('0' * 64)); Message = 'PDFium publisher digest mismatch' }
    @{ Field = 'digest'; Value = $null; Message = 'PDFium publisher digest mismatch' }
    @{ Field = 'browser_download_url'; Value = 'https://example.invalid/pdfium-win-x64.tgz'; Message = 'PDFium asset URL mismatch' }
    @{ Field = 'browser_download_url'; Value = $null; Message = 'PDFium asset URL mismatch' }
)
foreach ($case in $cases) {
    $candidate = $known.PSObject.Copy()
    $candidate.($case.Field) = $case.Value
    Assert-Rejected { Assert-AbtWindowsPdfiumAsset $candidate } $case.Message
}
$root = Join-Path ([System.IO.Path]::GetTempPath()) ('abt-pin-test-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $root | Out-Null
try {
    $path = Join-Path $root 'synthetic.tgz'
    Assert-Rejected { Assert-AbtWindowsPdfiumArchive $path } 'PDFium archive missing'
    [System.IO.File]::WriteAllBytes($path, [byte[]]::new(1))
    Assert-Rejected { Assert-AbtWindowsPdfiumArchive $path } 'PDFium archive size mismatch'
    [System.IO.File]::WriteAllBytes($path, [byte[]]::new($known.size))
    Assert-Rejected { Assert-AbtWindowsPdfiumArchive $path } 'PDFium archive digest mismatch'
} finally {
    Remove-Item -LiteralPath $root -Recurse -Force
}
Write-Host 'ABT-WINDOWS-PDFIUM-PIN-SELFTEST: 2 accepted metadata cases; 10 rejected metadata/archive cases'
