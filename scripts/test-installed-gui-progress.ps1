$ErrorActionPreference='Stop'
$path=Join-Path $PSScriptRoot 'test-windows-installed-update-desktop.ps1'
$errors=$null
$tree=[Management.Automation.Language.Parser]::ParseFile($path,[ref]$null,[ref]$errors)
if($errors){throw ($errors|Out-String)}
$func=$tree.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -ceq 'Register-UpdateProgress'},$true)
. ([scriptblock]::Create($func.Extent.Text))
$seen=@{revision=-1; rank=-1; stages=[Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)}
$cases=@(
 @($null,'starting_supervisor','',$true),
 @($null,'building_fresh_updater','',$true),
 @($null,'starting_supervisor','',$false),
 @($null,'building_fresh_updater','',$false),
 @($null,'continuing','',$false),
 @(0,'starting_supervisor','',$true),
 @(7,'preparing_candidate','building-candidate',$true),
 @(7,'','',$false),
 @(7,'preparing_candidate','building-candidate',$false),
 @(6,'preparing_desktop','older',$false),
 @(7,'preparing_candidate','verifying-artifacts',$true),
 @(7,'preparing_candidate','building-candidate',$false),
 @(10,'preparing_candidate','checking-production-support',$true),
 @(10,'preparing_desktop','',$true),
 @(10,'historical','',$false),
 @(10,'preparing_desktop','',$false),
 @(11,'','',$true),
 @(11,'','',$false))
foreach($c in $cases){
 $actual=Register-UpdateProgress $seen $c[0] $c[1] $c[2]
 if($actual -ne $c[3]){throw "Unexpected result $actual for $c"}
}
"Passed $($cases.Count) transitions"
