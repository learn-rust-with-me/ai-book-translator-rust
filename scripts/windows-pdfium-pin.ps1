# Compatibility fixture pin observed in successful native run 48103967033.
# This is not a production native-binary approval.
function Get-AbtWindowsPdfiumPin {
    [pscustomobject]@{
        name = 'pdfium-win-x64.tgz'
        id = 281345329
        size = 3068321
        digest = 'sha256:0289ee5f6beaa001c1fa0fc96dfdbc2f0238cd4b1cfc72a75ac473fa191dfbe6'
        browser_download_url = 'https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F7350/pdfium-win-x64.tgz'
    }
}

function Assert-AbtWindowsPdfiumAsset {
    param([Parameter(Mandatory = $true)]$Asset)
    $pin = Get-AbtWindowsPdfiumPin
    if ($Asset.name -cne $pin.name) { throw 'PDFium asset name mismatch' }
    if ($Asset.id -ne $pin.id) { throw 'PDFium asset ID mismatch' }
    if ($Asset.size -ne $pin.size) { throw 'PDFium asset size mismatch' }
    if ($Asset.digest -cne $pin.digest) { throw 'PDFium publisher digest mismatch' }
    if ($Asset.browser_download_url -isnot [string] -or
        $Asset.browser_download_url.Replace('/chromium/7350/', '/chromium%2F7350/') -cne $pin.browser_download_url) {
        throw 'PDFium asset URL mismatch'
    }
}

function Assert-AbtWindowsPdfiumArchive {
    param([Parameter(Mandatory = $true)][string]$Path)
    $pin = Get-AbtWindowsPdfiumPin
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) { throw 'PDFium archive missing' }
    if ((Get-Item -LiteralPath $Path).Length -ne $pin.size) { throw 'PDFium archive size mismatch' }
    if ((Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash -ine $pin.digest.Substring(7)) {
        throw 'PDFium archive digest mismatch'
    }
}
