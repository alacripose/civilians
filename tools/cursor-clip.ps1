# Cursor and clip recorder: one kept probe, not a one-line shell call.
#
# It never moves the pointer. It samples GetCursorPos, GetClipCursor and the foreground window at
# the start, at the end and every second while a command runs. It runs up to five short attempts
# and keeps the first undisturbed one. A disturbed attempt is named disturbed-by-owner; it is not
# a failure. A clip change is owned by the foreground window at the change; a change from our own
# window or from no window is a fault.
#
#   powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/cursor-clip.ps1 `
#     -Name probe-nolock -Command "node tools/probe-nolock.mjs" -Log "docs/evidence/probe-nolock.json"
param(
    [Parameter(Mandatory = $true)][string]$Name,
    [Parameter(Mandatory = $true)][string]$Command,
    [string]$Env = '',
    [string]$Log = '',
    [int]$Attempts = 5,
    [int]$PollMs = 1000
)

$ErrorActionPreference = 'Stop'
trap {
    Write-Output ("FAIL line " + $_.InvocationInfo.ScriptLineNumber + ": " + $_.Exception.Message)
    Write-Output ("AT " + $_.InvocationInfo.Line.Trim())
    exit 2
}
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
Add-Type -Path (Join-Path $PSScriptRoot 'cursor-api.cs')

function Get-Pointer {
    $p = New-Object 'CursorApi+POINT'
    [CursorApi]::GetCursorPos([ref]$p) | Out-Null
    return $p
}

function Get-Clip {
    $r = New-Object 'CursorApi+RECT'
    [CursorApi]::GetClipCursor([ref]$r) | Out-Null
    return $r
}

function Get-ClipKey($r) {
    return "$($r.Left),$($r.Top),$($r.Right),$($r.Bottom)"
}

function Get-Foreground {
    $h = [CursorApi]::GetForegroundWindow()
    if ($null -eq $h -or $h -eq [IntPtr]::Zero) {
        return [ordered]@{ hwnd = 0; title = ''; pid = 0; process = '' }
    }
    $text = New-Object System.Text.StringBuilder 256
    [CursorApi]::GetWindowText($h, $text, 256) | Out-Null
    [uint32]$procId = 0
    [CursorApi]::GetWindowThreadProcessId($h, [ref]$procId) | Out-Null
    $name = ''
    try { $name = (Get-Process -Id $procId -ErrorAction Stop).ProcessName } catch { $name = '' }
    return [ordered]@{ hwnd = $h.ToInt64(); title = $text.ToString(); pid = $procId; process = $name }
}

$width = [CursorApi]::GetSystemMetrics(0)
$height = [CursorApi]::GetSystemMetrics(1)

if ($Env) {
    foreach ($pair in $Env.Split(';')) {
        if (-not $pair) { continue }
        $k, $v = $pair.Split('=', 2)
        Set-Item -Path "Env:$k" -Value $v
    }
}

$ourWindow = 0
try { $ourWindow = [CursorApi]::GetConsoleWindow().ToInt64() } catch { $ourWindow = 0 }
if ($ourWindow -eq 0) {
    try { $ourWindow = (Get-Process -Id $PID -ErrorAction Stop).MainWindowHandle.ToInt64() } catch { $ourWindow = 0 }
}

$all = New-Object System.Collections.Generic.List[object]
$chosen = $null
$chosenIndex = 0
$failureCode = $null
$clipFaultAny = $false
$lastAttempt = $null

for ($i = 1; $i -le [Math]::Max(1, $Attempts); $i++) {
    $before = Get-Pointer
    $beforeKey = Get-ClipKey (Get-Clip)
    $fgStart = Get-Foreground

    $samples = New-Object System.Collections.Generic.List[object]
    $clips = New-Object System.Collections.Generic.List[string]
    $clips.Add($beforeKey) | Out-Null
    $clipEvents = New-Object System.Collections.Generic.List[object]
    $clipEvents.Add([ordered]@{ at_ms = 0; clip = $beforeKey; foreground = $fgStart }) | Out-Null

    $logPath = ''
    $errPath = ''
    if ($Log) {
        $logPath = Join-Path $root $Log
        $errPath = $logPath + '.err.txt'
        Remove-Item $logPath -Force -ErrorAction SilentlyContinue
        Remove-Item $errPath -Force -ErrorAction SilentlyContinue
    }
    # A Process object, not Start-Process: its ExitCode survives WaitForExit (measured: Start-Process
    # -PassThru returns a null ExitCode unless -Wait is also given, and -Wait cannot be used while sampling).
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = 'cmd.exe'
    $psi.Arguments = '/d /c ' + $Command
    $psi.WorkingDirectory = $root
    $psi.UseShellExecute = $false
    $psi.CreateNoWindow = $true
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.StandardOutputEncoding = [System.Text.Encoding]::UTF8
    $psi.StandardErrorEncoding = [System.Text.Encoding]::UTF8
    $proc = New-Object System.Diagnostics.Process
    $proc.StartInfo = $psi
    $null = $proc.Start()
    $stdoutTask = $proc.StandardOutput.ReadToEndAsync()
    $stderrTask = $proc.StandardError.ReadToEndAsync()

    $maxJump = 0.0
    $lastSampleAt = 0
    $started = Get-Date
    while (-not $proc.HasExited) {
        $p = Get-Pointer
        $r = Get-Clip
        $key = Get-ClipKey $r
        if (-not $clips.Contains($key)) {
            $clips.Add($key) | Out-Null
            $clipEvents.Add([ordered]@{
                at_ms      = [int]((Get-Date) - $started).TotalMilliseconds
                clip       = $key
                foreground = (Get-Foreground)
            }) | Out-Null
        }
        $dx = $p.X - $before.X
        $dy = $p.Y - $before.Y
        $jump = [Math]::Sqrt($dx * $dx + $dy * $dy)
        if ($jump -gt $maxJump) { $maxJump = $jump }
        $ms = [int]((Get-Date) - $started).TotalMilliseconds
        if ($ms - $lastSampleAt -ge $PollMs) {
            $samples.Add([ordered]@{
                at_ms      = $ms
                pointer    = @($p.X, $p.Y)
                clip       = $key
                foreground = (Get-Foreground)
            }) | Out-Null
            $lastSampleAt = $ms
        }
        Start-Sleep -Milliseconds 25
    }
    $proc.WaitForExit()
    $stdoutText = $stdoutTask.Result
    $stderrText = $stderrTask.Result
    $utf8 = New-Object System.Text.UTF8Encoding($false)
    if ($logPath) {
        [System.IO.File]::WriteAllText($logPath, $stdoutText, $utf8)
        if ($stderrText) {
            [System.IO.File]::WriteAllText($errPath, $stderrText, $utf8)
        } else {
            Remove-Item $errPath -Force -ErrorAction SilentlyContinue
        }
    } else {
        if ($stdoutText) { Write-Output $stdoutText }
        if ($stderrText) { Write-Output $stderrText }
    }
    $exitCode = $proc.ExitCode
    Start-Sleep -Milliseconds 100
    $after = Get-Pointer
    $clipAfter = Get-Clip
    $afterKey = Get-ClipKey $clipAfter
    $fgAfter = Get-Foreground
    $samples.Add([ordered]@{
        at_ms      = [int]((Get-Date) - $started).TotalMilliseconds
        pointer    = @($after.X, $after.Y)
        clip       = $afterKey
        foreground = $fgAfter
    }) | Out-Null

    $foreignIds = New-Object System.Collections.Generic.List[long]
    $disturbances = 0
    foreach ($s in $samples) {
        if ($s.pointer[0] -ne $before.X -or $s.pointer[1] -ne $before.Y) {
            $disturbances++
            $h = [long]$s.foreground.hwnd
            if (-not $foreignIds.Contains($h)) { $foreignIds.Add($h) | Out-Null }
        }
    }

    $clipFault = $false
    $clipOwner = $fgStart
    $clipOwnerAt = 0
    $ownerSeen = $false
    foreach ($e in $clipEvents) {
        if ($e.at_ms -eq 0) { continue }
        if (-not $ownerSeen) { $clipOwner = $e.foreground; $clipOwnerAt = $e.at_ms; $ownerSeen = $true }
        $h = [long]$e.foreground.hwnd
        if ($h -eq 0 -or ($ourWindow -ne 0 -and $h -eq $ourWindow)) { $clipFault = $true }
    }
    if ($clipFault) { $clipFaultAny = $true }

    $pointerEqual = ($after.X -eq $before.X -and $after.Y -eq $before.Y)
    $undisturbed = ($pointerEqual -and $disturbances -eq 0)
    $class = if ($undisturbed) { 'undisturbed' } else { 'disturbed-by-owner' }

    # Built one key at a time: Windows PowerShell 5.1 rejects this many values in one ordered literal.
    $attempt = [ordered]@{}
    $attempt['attempt'] = $i
    $attempt['pointer_before'] = @($before.X, $before.Y)
    $attempt['pointer_after'] = @($after.X, $after.Y)
    $attempt['pointer_equal'] = $pointerEqual
    $attempt['pointer_max_jump'] = [Math]::Round($maxJump, 1)
    $attempt['disturbances'] = $disturbances
    $attempt['foreign_window_ids'] = $foreignIds.ToArray()
    $attempt['classifier'] = $class
    $attempt['clip_before'] = $beforeKey
    $attempt['clip_after'] = $afterKey
    $attempt['clip_distinct'] = $clips.ToArray()
    $attempt['clip_changes'] = $clips.Count - 1
    $attempt['clip_stayed_full'] = ($clips.Count -eq 1)
    $attempt['clip_unchanged'] = ($clips.Count -eq 1)
    $attempt['clip_events'] = $clipEvents.ToArray()
    $attempt['clip_owner'] = $clipOwner
    $attempt['clip_owner_at_ms'] = $clipOwnerAt
    $attempt['clip_fault'] = $clipFault
    $attempt['foreground_start'] = $fgStart
    $attempt['foreground_after'] = $fgAfter
    $attempt['samples'] = $samples.ToArray()
    $attempt['exit_code'] = $exitCode
    $attempt['exit_source'] = 'process'
    $attempt['log'] = $Log
    $attempt['log_error_path'] = ''
    if ($Log -and $errPath -and (Test-Path $errPath) -and ((Get-Item $errPath).Length -gt 0)) {
        $attempt['log_error_path'] = $Log + '.err.txt'
    }

    $all.Add($attempt) | Out-Null
    $lastAttempt = $attempt
    # A failed child is never a kept attempt, even when Ala's pointer happened to stay still.
    if ($exitCode -ne 0) { $failureCode = $exitCode; break }
    if ($undisturbed -and $null -eq $chosen) { $chosen = $attempt; $chosenIndex = $i }
    if ($undisturbed) { break }
}

$winner = if ($null -ne $chosen) { $chosen } else { $lastAttempt }
$clipChanges = 0
$allClipEvents = New-Object System.Collections.Generic.List[object]
$firstClipOwner = $null
$firstClipAt = 0
$allClips = New-Object System.Collections.Generic.List[string]
foreach ($a in $all) {
    $clipChanges += [int]$a['clip_changes']
    foreach ($c in $a['clip_distinct']) {
        if (-not $allClips.Contains([string]$c)) { $allClips.Add([string]$c) | Out-Null }
    }
    foreach ($e in $a['clip_events']) {
        if ($e['at_ms'] -eq 0) { continue }
        $allClipEvents.Add([ordered]@{
            attempt = $a['attempt']
            at_ms = $e['at_ms']
            clip = $e['clip']
            foreground = $e['foreground']
        }) | Out-Null
        if ($null -eq $firstClipOwner) { $firstClipOwner = $e['foreground']; $firstClipAt = $e['at_ms'] }
    }
}
if ($null -eq $firstClipOwner) { $firstClipOwner = $all[0]['foreground_start']; $firstClipAt = 0 }
$out = [ordered]@{}
$out['name'] = $Name
$out['command'] = $Command
$out['env'] = $Env
$out['screen'] = @($width, $height)
$out['attempts'] = $all.ToArray()
$out['chosen'] = $chosenIndex
$out['classifier'] = $winner.classifier
$out['pointer_before'] = $winner.pointer_before
$out['pointer_after'] = $winner.pointer_after
$out['pointer_equal'] = $winner.pointer_equal
$out['pointer_max_jump'] = $winner.pointer_max_jump
$out['disturbances'] = $winner.disturbances
$out['foreign_window_ids'] = $winner.foreign_window_ids
$out['clip_before'] = $all[0]['clip_before']
$out['clip_after'] = $lastAttempt['clip_after']
$out['clip_distinct'] = $allClips.ToArray()
$out['clip_changes'] = $clipChanges
$out['clip_stayed_full'] = ($clipChanges -eq 0)
$out['clip_unchanged'] = ($clipChanges -eq 0)
$out['clip_owner'] = $firstClipOwner
$out['clip_owner_at_ms'] = $firstClipAt
$out['clip_events'] = $allClipEvents.ToArray()
$out['clip_fault'] = $clipFaultAny
$out['clip_fault_any'] = $clipFaultAny
$out['foreground_start'] = $winner.foreground_start
$out['foreground_after'] = $winner.foreground_after
$out['our_window_id'] = $ourWindow
$out['exit_code'] = $winner.exit_code
$out['exit_source'] = 'process'
$out['log'] = $Log
$out['log_error_path'] = $winner['log_error_path']
$out['restored_cursor'] = $false
$outPath = Join-Path $root ("docs/evidence/cursor-" + $Name + '.json')
$json = $out | ConvertTo-Json -Depth 12
[System.IO.File]::WriteAllText($outPath, $json, (New-Object System.Text.UTF8Encoding($false)))
$json

if ($null -ne $failureCode -and $failureCode -ne 0) { exit $failureCode }
if ($clipFaultAny) { exit 1 }
if ($null -ne $chosen) { exit 0 }
exit 0
