[CmdletBinding()]
param(
  [string]$WixDirectory,
  [string]$NsisDirectory
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$repository = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).Path
$installer = $PSScriptRoot
$icon = Join-Path $repository 'desktop\icons\icon.ico'
$license = Join-Path $repository 'LICENSE'

Push-Location -LiteralPath $repository
try {
  $metadata = cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
  $desktop = $metadata.packages | Where-Object name -EQ 'soundtrack-desktop'
  $version = $desktop.version
  $release = Join-Path $metadata.target_directory 'release'
  $binary = Join-Path $release 'soundtrack-desktop.exe'
  $msi = Join-Path $release 'bundle\msi'
  $nsis = Join-Path $release 'bundle\nsis'
  $candle = if ($WixDirectory) { Join-Path $WixDirectory 'candle.exe' } else { (Get-Command candle.exe).Source }
  $light = if ($WixDirectory) { Join-Path $WixDirectory 'light.exe' } else { (Get-Command light.exe).Source }
  $makensis = if ($NsisDirectory) { Join-Path $NsisDirectory 'makensis.exe' } else { (Get-Command makensis.exe).Source }

  cargo build --release --locked -p soundtrack-desktop
  New-Item -ItemType Directory -Force -Path $msi, $nsis | Out-Null
  $wixObject = Join-Path $release 'SoundTrack.wixobj'
  $licenseRtf = Join-Path $release 'SoundTrack-license.rtf'
  $rtfBody = [IO.File]::ReadAllText($license).Replace('\', '\\').Replace('{', '\{').Replace('}', '\}')
  $rtfBody = $rtfBody -replace '\r?\n', '\par '
  [IO.File]::WriteAllText($licenseRtf, "{\rtf1\ansi $rtfBody}")
  & $candle -nologo -arch x64 "-dVersion=$version" "-dBinaryPath=$binary" "-dIconPath=$icon" "-dLicensePath=$licenseRtf" -out $wixObject (Join-Path $installer 'SoundTrack.wxs')
  & $light -nologo -ext WixUIExtension -out (Join-Path $msi "SoundTrack_${version}_x64_en-US.msi") $wixObject

  $setup = Join-Path $nsis "SoundTrack_${version}_x64-setup.exe"
  & $makensis /V2 "/DVERSION=$version" "/DOUTPUT=$setup" "/DAPP_ICON=$icon" "/DLICENSE_FILE=$license" "/DDESKTOP_EXE=$binary" (Join-Path $installer 'SoundTrack.nsi')
}
finally {
  Pop-Location
}
