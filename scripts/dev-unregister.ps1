# Removes the registration made by scripts/dev-register.ps1 (and nothing else).
$key = 'HKCU:\Software\Classes\AppUserModelId\Iqraa.Reader'
if (Test-Path $key) {
    Remove-Item -Path $key -Recurse
    Write-Host "Removed $key"
} else {
    Write-Host "Nothing to remove: $key does not exist"
}
