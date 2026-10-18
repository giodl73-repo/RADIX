$ErrorActionPreference='Stop'
$env:CARGO_INCREMENTAL='0'
$env:CARGO_PROFILE_DEV_DEBUG='0'
$env:CARGO_PROFILE_TEST_DEBUG='0'
$env:CARGO_TARGET_DIR='C:/src/MISER/target/read-facade'
function Invoke-CargoCheck($Label, $Arguments) {
  & cargo +1.95.0 @Arguments *> "target/exp010-$Label.log"
  if($LASTEXITCODE) {Get-Content "target/exp010-$Label.log" -Tail 50; exit 1}
  Write-Output "$Label passed"
}
Invoke-CargoCheck 'root-fmt' @('fmt','--check')
Invoke-CargoCheck 'root-clippy' @('clippy','--all-targets','--locked','-j','1','--','-D','warnings')
Invoke-CargoCheck 'root-test' @('test','--locked','-j','1')
Invoke-CargoCheck 'root-check' @('run','--locked','-j','1','--','check','.')
foreach($Probe in @('icelines','icelines-read','icelines-query-read')) {
  $Manifest="adapters/$Probe/Cargo.toml"
  Invoke-CargoCheck "$Probe-fmt" @('fmt','--manifest-path',$Manifest,'--check')
  Invoke-CargoCheck "$Probe-clippy" @('clippy','--manifest-path',$Manifest,'--all-targets','--locked','-j','1','--','-D','warnings')
  Invoke-CargoCheck "$Probe-test" @('test','--manifest-path',$Manifest,'--locked','-j','1')
}
