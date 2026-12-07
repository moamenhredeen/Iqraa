# Registers Iqraa's AppUserModelID for the current user so Windows shows toasts
# from dev builds as "Iqraa" with the Iqraa icon. No admin rights needed.
# Undo with scripts/dev-unregister.ps1. An installer will do this for releases.
$ErrorActionPreference = 'Stop'
$key = 'HKCU:\Software\Classes\AppUserModelId\Iqraa.Reader'
$icon = (Resolve-Path (Join-Path $PSScriptRoot '..\assets\iqraa.png')).Path

New-Item -Path $key -Force | Out-Null
New-ItemProperty -Path $key -Name 'DisplayName' -Value 'Iqraa' -PropertyType String -Force | Out-Null
New-ItemProperty -Path $key -Name 'IconUri' -Value $icon -PropertyType String -Force | Out-Null

Write-Host "Registered $key"
Get-ItemProperty -Path $key | Select-Object DisplayName, IconUri | Format-List
