$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
$source='K:\VMs\shared\WinBridge\production-observer-fix-204-20261124\Start-Production-Update.ps1'
if((Get-FileHash $source -Algorithm SHA256).Hash.ToLowerInvariant() -cne '84527e76cbe8092d7238d0e41b6b7df2701b3aad2913dd57be190371c7cc43b2'){throw 'Fixed observer source changed'}
$code=Get-Content $source -Raw
$tokens=$null;$errors=$null;$ast=[Management.Automation.Language.Parser]::ParseInput($code,[ref]$tokens,[ref]$errors)
if($errors.Count){throw 'Fixed observer parse failed'}
$assignment=$ast.Find({param($n) $n -is [Management.Automation.Language.AssignmentStatementAst] -and $n.Left.Extent.Text -ceq '$waitingCommittedConfirmation'},$true)
$fatal=$ast.Find({param($n) $n -is [Management.Automation.Language.IfStatementAst] -and $n.Clauses[0].Item1.Extent.Text.Contains("`$op.phase -ceq 'indeterminate'")},$true)
if(-not $assignment -or -not $fatal){throw 'Actual classifier missing'}
$classify=[ScriptBlock]::Create('param($op)'+"`n"+$assignment.Extent.Text+"`nreturn ("+$fatal.Clauses[0].Item1.Extent.Text+')')
$dir='K:\_proj-26\winbridge\.winbridge\updater\staging\production-transition-ce59138-204\operation'
$waiting=$null
foreach($f in Get-ChildItem $dir -Filter 'read-*.json'|Sort-Object Name -Descending){
 try{$v=Get-Content $f.FullName -Raw|ConvertFrom-Json}catch{continue}
 if($v.operation.key -ceq 'standard-84401376-5e1a-4098-8ce4-a5ebae442cc7' -and $v.operation.phase -ceq 'historical' -and $v.operation.update.phase -ceq 'committed' -and $v.operation.error){$waiting=$v.operation;break}
}
if(-not $waiting){throw 'Actual false-refusal record missing'}
if((& $classify $waiting)){throw 'Actual committed waiting record still terminates observation'}
$unknown=$waiting|ConvertTo-Json -Depth 30|ConvertFrom-Json;$unknown.phase='indeterminate'
if(-not (& $classify $unknown)){throw 'Unknown mutation stopped failing closed'}
$other=$waiting|ConvertTo-Json -Depth 30|ConvertFrom-Json;$other.update.phase='failed_before_cutover'
if(-not (& $classify $other)){throw 'Other failure became a wait'}
$gate=$ast.Find({param($n) $n -is [Management.Automation.Language.IfStatementAst] -and $n.Clauses[0].Item1.Extent.Text.StartsWith('$projection.updateId')},$true)
if(-not $gate -or -not $gate.Clauses[0].Item1.Extent.Text.Contains("`$view.record.phase -ceq 'keeper'")){throw 'Keeper gate missing'}
$ready=[ScriptBlock]::Create('param($projection,$report,$target,$view) return ('+$gate.Clauses[0].Item1.Extent.Text+')')
$r='K:\_proj-26\winbridge\runtime';$id='d6e48074-f995-422a-9ef0-b86e42d47de6'
$raw=& (Join-Path $r 'winbridge-update.exe') --config (Join-Path $r 'winbridge-update.local.json') journal supervisor-status $id
if($LASTEXITCODE -ne 0){throw 'Keeper inspection unavailable'}
$view=($raw -join "`n")|ConvertFrom-Json
$projection=Get-Content (Join-Path $r 'update-state/desktop-status.json') -Raw|ConvertFrom-Json
$report=@{updateId=$id};$target='ce59138b91e03c6fadb53dc141be1d682a5827f1'
if(-not (& $ready $projection $report $target $view)){throw 'Actual final keeper confirmation rejected'}
$notRetired=$view|ConvertTo-Json -Depth 30|ConvertFrom-Json;$notRetired.record.phase='active'
if((& $ready $projection $report $target $notRetired)){throw 'Ready allowed before keeper retirement'}
$refused=$false
try{& ([ScriptBlock]::Create($code))}catch{if($_.Exception.Message -notlike 'Open the shortcut from Explorer*'){throw};$refused=$true}
if(-not $refused){throw 'Actual inherited Job was not refused'}
$result=@{passed=$true;actualWaitingRecord=$true;committedWaitContinues=$true;indeterminateFailsClosed=$true;otherFailureFailsClosed=$true;readyRequiresKeeper=$true;inheritedJobRefused=$true;newUpdateIssued=$false;appSourceUnchanged=$true}
$path='K:\VMs\shared\WinBridge\production-ce59138-204-20261124\observer-fix-validation.json'
if(Test-Path $path){throw 'Existing proof retained'}
[IO.File]::WriteAllText($path,($result|ConvertTo-Json),[Text.UTF8Encoding]::new($false));$result|ConvertTo-Json -Compress
