# Regenerates the Iqraa icon files from assets/iqraa.svg (needs ImageMagick 7: `magick`).
# Outputs are committed, so building Iqraa does not need ImageMagick.
$ErrorActionPreference = 'Stop'
$assets = Join-Path $PSScriptRoot '..\assets'
$svg = Join-Path $assets 'iqraa.svg'

magick -background none $svg -resize 256x256 (Join-Path $assets 'iqraa.png')
magick -background none $svg -define icon:auto-resize=256,64,48,32,24,16 (Join-Path $assets 'iqraa.ico')
# Raw 32x32 RGBA (4096 bytes) for the tray and window icon, no decoder needed at runtime.
magick -background none $svg -resize 32x32 -depth 8 ('rgba:' + (Join-Path $assets 'iqraa-32.rgba'))

Get-ChildItem $assets | Select-Object Name, Length
