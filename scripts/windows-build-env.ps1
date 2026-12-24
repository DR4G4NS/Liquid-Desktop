# Shared setup for native Cargo, package assembly, and portable launchers.
# Dot-source this from a build script to update only the current process.
$taskCargoBin = Join-Path $env:USERPROFILE '.cargo/bin'
if (Test-Path $taskCargoBin) { $env:PATH = "$taskCargoBin;$env:PATH" }
$taskVsWhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
if (Test-Path $taskVsWhere) {
    $taskVsPath = & $taskVsWhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if ($taskVsPath) {
        # The DevShell cmdlet round-trips the inherited environment through an
        # OEM code page. Read SET as UTF-16 to keep Unicode profile and tool paths.
        & {
            $taskSetup = [System.Diagnostics.ProcessStartInfo]::new()
            $taskSetup.FileName = Join-Path ([Environment]::SystemDirectory) 'cmd.exe'
            $taskSetup.UseShellExecute = $false
            $taskSetup.CreateNoWindow = $true
            $taskSetup.RedirectStandardOutput = $true
            $taskSetup.StandardOutputEncoding = [Text.Encoding]::Unicode
            # SET uses newlines as separators. Do not re-interpret a line in an
            # inherited multi-line value as another variable from the toolchain.
            foreach ($taskKey in @($taskSetup.EnvironmentVariables.Keys)) {
                if ($taskSetup.EnvironmentVariables[$taskKey] -match '[\r\n]') {
                    $taskSetup.EnvironmentVariables.Remove($taskKey)
                }
            }
            # VsDevCmd expands PATH on CMD command lines. Supply just the OS
            # tools to the batch file and merge the caller's search path in
            # PowerShell so a long runner PATH cannot overflow CMD's buffer.
            $taskSystem = [Environment]::SystemDirectory
            $taskSetup.EnvironmentVariables['PATH'] = "$taskSystem;$env:SystemRoot;$taskSystem\Wbem;$taskSystem\WindowsPowerShell\v1.0"
            $taskSetup.EnvironmentVariables.Remove('__VSCMD_PREINIT_PATH')
            $taskSetup.EnvironmentVariables['LIQUID_VS_INIT'] = Join-Path $taskVsPath 'Common7/Tools/VsDevCmd.bat'
            $taskSetup.Arguments = '/d /s /u /c ""%LIQUID_VS_INIT%" -no_logo -arch=amd64 -host_arch=amd64 >nul && set"'
            $taskProcess = [System.Diagnostics.Process]::Start($taskSetup)
            try {
                $taskVars = $taskProcess.StandardOutput.ReadToEnd()
                $taskProcess.WaitForExit()
                if ($taskProcess.ExitCode -ne 0) { throw 'Visual Studio build environment failed.' }
                foreach ($taskLine in ($taskVars -split "\r?\n")) {
                    if ($taskLine -notmatch '^([^=]+)=(.*)$') { continue }
                    if ($Matches[1] -eq 'PATH') {
                        $env:PATH = "$($Matches[2]);$env:PATH"
                    } elseif ($Matches[1] -notin 'LIQUID_VS_INIT', '__VSCMD_PREINIT_PATH') {
                        [Environment]::SetEnvironmentVariable($Matches[1], $Matches[2], 'Process')
                    }
                }
            } finally {
                $taskProcess.Dispose()
            }
        }
        $taskCmake = Join-Path $taskVsPath 'Common7/IDE/CommonExtensions/Microsoft/CMake/CMake/bin'
        $env:PATH = "$taskCmake;$env:PATH"
    }
}

# Repeated calls in the same PowerShell process must not grow the search path.
$taskSeen = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
$env:PATH = ($env:PATH.Split(';') | Where-Object { $_ -and $taskSeen.Add($_) }) -join ';'
