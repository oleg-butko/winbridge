# Opt-in updater-dev only. Cargo compilation stays sequential under the normal leases.
$script:PrebuiltLibtestScript=Join-Path $PSScriptRoot 'run-prebuilt-libtest.ps1'
function Measure-PrebuiltTestPair {
    $entries=@();$imagePins=@();$children=@()
    try {
        foreach($name in @('updater-unit-tests','worker-update-control')){
            $spec=@($profile.tests|Where-Object {$_.name -ceq $name})
            if($spec.Count -ne 1){throw 'Missing/duplicate paired profile entry'}
            $compile=$name+'-compile'
            Measure-Cargo $compile (@($spec[0].arguments)+@('--no-run','--message-format=json'))
            $target=if($name -ceq 'updater-unit-tests'){'winbridge_update'}else{'winbridge_worker'}
            $artifacts=@(Get-Content -LiteralPath (Join-Path $ReportDirectory ($compile+'.jsonl'))|ForEach-Object {
                try{$value=$_|ConvertFrom-Json}catch{return}
                if($value.reason -ceq 'compiler-artifact' -and $value.executable -and
                   $value.target.name -ceq $target -and @($value.target.kind) -ccontains 'lib' -and $value.profile.test){$value}
            })
            if($artifacts.Count -ne 1){throw 'Ambiguous compiled libtest artifact'}
            $image=$artifacts[0].executable;Assert-WorkflowCachePath $image
            $imagePins+=,[IO.File]::Open($image,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
            $arguments=if($name -ceq 'updater-unit-tests'){@()}else{@('update_control::tests')}
            $argsPath=Join-Path $ReportDirectory ($name+'.arguments.json')
            [IO.File]::WriteAllText($argsPath,(ConvertTo-Json -InputObject @($arguments)),[Text.UTF8Encoding]::new($false))
            $entries+=@{name=$name;image=$image;compile=$compile;arguments=$argsPath}
        }
        $timer=[Diagnostics.Stopwatch]::StartNew();$started=[DateTime]::UtcNow.ToString('o')
        foreach($entry in $entries){
            $quoted=@('-NoProfile','-NonInteractive','-File',('"'+$script:PrebuiltLibtestScript+'"'),
                      '-Name',$entry.name,'-Executable',('"'+$entry.image+'"'),'-ArgumentsPath',('"'+$entry.arguments+'"'),
                      '-ReportDirectory',('"'+$ReportDirectory+'"'))
            $process=Start-Process -FilePath 'pwsh.exe' -ArgumentList $quoted -PassThru -NoNewWindow `
                -RedirectStandardOutput (Join-Path $ReportDirectory ($entry.name+'.progress.log')) `
                -RedirectStandardError (Join-Path $ReportDirectory ($entry.name+'.runner.stderr.log'))
            $children+=@{process=$process;entry=$entry;printed=0}
            Write-Output ('Compiler experiment: '+$entry.name+' prebuilt PID='+$process.Id)
        }
        do {
            $alive=$false
            foreach($child in $children){
                $lines=@(Get-Content -LiteralPath (Join-Path $ReportDirectory ($child.entry.name+'.progress.log')) -ErrorAction SilentlyContinue)
                if($lines.Count -gt $child.printed){$lines[$child.printed..($lines.Count-1)]|Write-Output;$child.printed=$lines.Count}
                if(-not $child.process.HasExited){$alive=$true}
            }
            if($alive){Start-Sleep -Milliseconds 250}
        }while($alive)
        $timer.Stop();$report.parallelTestWindow=@{startedAt=$started;elapsedMs=$timer.ElapsedMilliseconds}
        $failed=$false
        foreach($child in $children){
            $child.process.WaitForExit()
            $path=Join-Path $ReportDirectory ($child.entry.name+'.command.json')
            if(Test-Path -LiteralPath $path){
                $row=Get-Content -LiteralPath $path -Raw|ConvertFrom-Json -AsHashtable
                $row.compileCommand=$child.entry.compile;$report.commands+=$row
            }else{$failed=$true}
            if($child.process.ExitCode -ne 0){$failed=$true}
        }
        if($failed){throw 'Prebuilt pair failed; both child processes finished; inspect retained logs'}
    }finally{
        # On a start/read failure, still wait for every accepted child before releasing pins/leases.
        foreach($child in $children){$child.process.WaitForExit();$child.process.Dispose()}
        foreach($pin in $imagePins){$pin.Dispose()}
    }
}
