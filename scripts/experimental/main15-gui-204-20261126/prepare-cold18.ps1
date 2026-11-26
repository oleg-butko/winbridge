$ErrorActionPreference='Stop'
$stage='K:/_proj-26/winbridge/.winbridge/updater/staging/main15-post-chain-cold18-204-20261126';$from='K:/VMs/shared/WinBridge/desktop-restart-binding-204-20261126/cold18-scripts'
if(Test-Path -LiteralPath $stage){throw 'Existing preparation preserved'}
[void][IO.Directory]::CreateDirectory($stage)
$hashes=ConvertFrom-Json -AsHashtable -InputObject @'
{"session-runtime.ps1": "bfe2d75eab019ebfb1c35b6d9343ab2830068b965581b31c99b45f80aa2fd7dd", "test-windows-test-launcher.ps1": "d31ab50ada1ce0c8e0fd5322b5c31c923095487c5b0cfc63129eb0d1224c9548"}
'@
foreach($name in $hashes.Keys){$f=Join-Path $from $name;if((Get-FileHash -LiteralPath $f -Algorithm SHA256).Hash.ToLowerInvariant() -cne $hashes[$name]){throw 'Reviewed script changed'};$to=Join-Path $stage $name;[IO.File]::Copy($f,$to,$false);$tokens=$null;$errors=$null;[void][Management.Automation.Language.Parser]::ParseFile($to,[ref]$tokens,[ref]$errors);if($errors.Count){throw ($errors|Out-String)}}
Write-Output 'Cold18 harness parsed; no test process started'
