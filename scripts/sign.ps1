# Tanda tangan dengan sertifikat code signing publik milik Anda (token/HSM, sudah ada di cert store).
param(
    [Parameter(Mandatory)][string]$Thumbprint,
    [Parameter(Mandatory)][string]$TimestampUrl,   # server RFC 3161 dari CA Anda
    [string]$Exe = "target\release\phy-island.exe"
)
$ErrorActionPreference = "Stop"
signtool sign /sha1 $Thumbprint /fd SHA256 /tr $TimestampUrl /td SHA256 /d phyIsland $Exe
if ($LASTEXITCODE) { throw "signtool sign gagal" }
signtool verify /pa /all /v $Exe
if ($LASTEXITCODE) { throw "signtool verify gagal" }
if ((Get-AuthenticodeSignature $Exe).Status -ne "Valid") { throw "Authenticode tidak Valid" }
$hash = (Get-FileHash $Exe -Algorithm SHA256).Hash.ToLower()
"$hash  $(Split-Path $Exe -Leaf)" | Set-Content -Encoding ascii (Join-Path (Split-Path $Exe) "SHA256SUMS.txt")
