param([Parameter(Mandatory)][string]$Name,[Parameter(Mandatory)][string]$Executable,
      [Parameter(Mandatory)][string]$ArgumentsPath,[Parameter(Mandatory)][string]$ReportDirectory)
$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
. (Join-Path $PSScriptRoot 'measure-libtest.ps1')
$record=Join-Path $ReportDirectory ($Name+'.command.json')
if(Test-Path -LiteralPath $record){throw 'Existing prebuilt run preserved; no replay'}
$arguments=@(Get-Content -LiteralPath $ArgumentsPath -Raw|ConvertFrom-Json)
$hash=(Get-FileHash -LiteralPath $Executable -Algorithm SHA256).Hash.ToLowerInvariant()
$listPath=Join-Path $ReportDirectory ($Name+'.list.log')
& $Executable @arguments --list --format terse 1> $listPath 2> (Join-Path $ReportDirectory ($Name+'.list.stderr.log'))
if($LASTEXITCODE -ne 0){throw 'Prebuilt test enumeration failed'}
$names=@(Get-Content -LiteralPath $listPath|ForEach-Object {if($_ -cmatch '^(\S+): test$'){$Matches[1]}})
if(-not $names.Count -or @($names|Sort-Object -Unique).Count -ne $names.Count){throw 'Invalid/duplicate test list'}
$command=Invoke-LoggedLibtest -Name $Name -Executable $Executable -Arguments (@($arguments)+@('--test-threads=1')) -ReportDirectory $ReportDirectory
$command.kind='prebuilt-libtest';$command.imageSha256=$hash;$command.selectedTests=$names;$command.testList=[IO.Path]::GetFileName($listPath)
if((Get-FileHash -LiteralPath $Executable -Algorithm SHA256).Hash.ToLowerInvariant() -cne $hash){throw 'Prebuilt image changed'}
[IO.File]::WriteAllText($record,($command|ConvertTo-Json -Depth 12),[Text.UTF8Encoding]::new($false))
$rows=@($command.testArrival.results)
$summary=[regex]::Matches([IO.File]::ReadAllText((Join-Path $ReportDirectory $command.stdout)),
 'test result: ok\. ([0-9]+) passed; 0 failed; ([0-9]+) ignored; 0 measured; [0-9]+ filtered out;')
if($command.exitCode -ne 0 -or $summary.Count -ne 1 -or [int]$summary[0].Groups[1].Value -eq 0 -or
   $rows.Count -ne $names.Count -or @($rows|ForEach-Object {$_.name}|Sort-Object -Unique).Count -ne $rows.Count -or
   (Compare-Object ($names|Sort-Object) (@($rows|ForEach-Object {$_.name})|Sort-Object)) -or
   @($rows|Where-Object {$_.outcome -ceq 'ok'}).Count -ne [int]$summary[0].Groups[1].Value -or
   @($rows|Where-Object {$_.outcome -ceq 'ignored'}).Count -ne [int]$summary[0].Groups[2].Value){throw 'Incomplete/failed prebuilt test results'}
