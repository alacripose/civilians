# Cursor and clip recorder for a run: one kept probe, not a one-line shell call.
#
# A headed browser that clicks the canvas requests the pointer lock, and Windows then clips the
# cursor to the page. This script samples GetCursorPos and GetClipCursor while a command runs, so
# the run's own numbers say whether the pointer moved and whether the clip stayed the screen. It
# also records the foreground window at each clip change, so a clip from another window is named
# and not blamed on the run.
#
#   powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/cursor-clip.ps1 `
#     -Name capture-audio-headless -Command "node tools/capture.mjs" `
#     -Env "CIV_AUDIO=1;CIV_URL=http://127.0.0.1:4173;CIV_AUDIO_PATH=/?perf=90&nolock" `
#     -Log "docs/evidence/phase8-audio-headless.json" -WaitIdle 2
#
# It writes docs/evidence/cursor-<Name>.json and restores the before pointer if the run moved it.
param(
    [Parameter(Mandatory = $true)][string]$Name,
    [Parameter(Mandatory = $true)][string]$Command,
    [string]$Env = '',
    [string]$Log = '',
    [int]$WaitIdle = 0,
    [int]$WaitMax = 30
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
$full = "0,0,$width,$height"

if ($Env) {
    foreach ($pair in $Env.Split(';')) {
        if (-not $pair) { continue }
        $k, $v = $pair.Split('=', 2)
        Set-Item -Path "Env:$k" -Value $v
    }
}

# Wait for the pointer to be still and the clip to be the screen before the run starts. A run taken
# while the owner is moving the mouse cannot show a before-equals-after pointer; the wait and the
# idle fields below make that condition visible instead of assumed.
$idleWaitMs = 0
$idleReady = $false
$idleStart = Get-Date
if ($WaitIdle -gt 0) {
    $last = Get-Pointer
    $changed = Get-Date
    while (((Get-Date) - $changed).TotalSeconds -lt $WaitIdle -and ((Get-Date) - $idleStart).TotalSeconds -lt $WaitMax) {
        Start-Sleep -Milliseconds 100
        $p = Get-Pointer
        $r = Get-Clip
        if ($p.X -ne $last.X -or $p.Y -ne $last.Y -or (Get-ClipKey $r) -ne $full) {
            $last = $p
            $changed = Get-Date
        }
    }
    $idleWaitMs = [int]((Get-Date) - $idleStart).TotalMilliseconds
    $idleReady = (((Get-Date) - $changed).TotalSeconds -ge $WaitIdle)
}

$before = Get-Pointer
$clipBefore = Get-Clip
$beforeKey = Get-ClipKey $clipBefore
$fgStart = Get-Foreground

$stamp = [guid]::NewGuid().ToString('N')
$exitFile = Join-Path $env:TEMP ("civ-cursor-" + $stamp + '.exit')
$cmdFile = Join-Path $env:TEMP ("civ-cursor-" + $stamp + '.cmd')
$exitFile = $exitFile.Replace([char]47, [char]92)
$cmdFile = $cmdFile.Replace([char]47, [char]92)
Remove-Item $exitFile -Force -ErrorAction SilentlyContinue
$cmdLines = @('@echo off', $Command, 'set "code=%errorlevel%"', 'echo %code% > "' + $exitFile + '"', 'exit /b %code%')
$cmdLines | Set-Content -Path $cmdFile -Encoding ascii

$logPath = ''
$errPath = ''
if ($Log) {
    $logPath = Join-Path $root $Log
    $errPath = $logPath + '.err.txt'
    Remove-Item $logPath -Force -ErrorAction SilentlyContinue
    Remove-Item $errPath -Force -ErrorAction SilentlyContinue
    $proc = Start-Process -FilePath $cmdFile `
        -WorkingDirectory $root -NoNewWindow -PassThru `
        -RedirectStandardOutput $logPath -RedirectStandardError $errPath
} else {
    $proc = Start-Process -FilePath $cmdFile `
        -WorkingDirectory $root -NoNewWindow -PassThru
}

$clips = New-Object System.Collections.Generic.List[string]
$clips.Add($beforeKey) | Out-Null
$clipEvents = New-Object System.Collections.Generic.List[object]
$clipEvents.Add([ordered]@{ at_ms = 0; clip = $beforeKey; foreground = $fgStart }) | Out-Null
$maxJump = 0.0
$polls = 0
$started = Get-Date
while (-not $proc.HasExited) {
    $p = Get-Pointer
    $r = Get-Clip
    $key = Get-ClipKey $r
    if (-not $clips.Contains($key)) {
        $clips.Add($key) | Out-Null
        $clipEvents.Add([ordered]@{
            at_ms     = [int]((Get-Date) - $started).TotalMilliseconds
            clip      = $key
            foreground = (Get-Foreground)
        }) | Out-Null
    }
    $dx = $p.X - $before.X
    $dy = $p.Y - $before.Y
    $jump = [Math]::Sqrt($dx * $dx + $dy * $dy)
    if ($jump -gt $maxJump) { $maxJump = $jump }
    $polls += 1
    Start-Sleep -Milliseconds 25
}
$proc.WaitForExit()
Start-Sleep -Milliseconds 100
$after = Get-Pointer
$clipAfter = Get-Clip
$afterKey = Get-ClipKey $clipAfter
$fgAfter = Get-Foreground

$exitCode = $null
$exitSource = 'missing'
$raw = ''
if (Test-Path $exitFile) {
    $raw = "$(Get-Content $exitFile -Raw)".Trim()
    if ($raw -match '^-?\d+$') {
        $exitCode = [int]$raw
        $exitSource = 'child'
    }
}
Remove-Item $exitFile -Force -ErrorAction SilentlyContinue
Remove-Item $cmdFile -Force -ErrorAction SilentlyContinue

$restored = $false  # the recorder never moves the owner cursor

$badClip = 0
foreach ($c in $clips) {
    if ($c -ne $full) { $badClip += 1 }
}
$clipStayedFull = ($badClip -eq 0)

$logRef = ''
$errRef = ''
if ($logPath) {
    $logRef = $Log
    if (Test-Path $errPath) { $errRef = $Log + '.err.txt' }
}
$out = [ordered]@{
    name             = $Name
    command          = $Command
    env              = $Env
    screen           = @($width, $height)
    idle_wait_ms     = $idleWaitMs
    idle_ready       = $idleReady
    pointer_before   = @($before.X, $before.Y)
    pointer_after    = @($after.X, $after.Y)
    pointer_equal    = ($after.X -eq $before.X -and $after.Y -eq $before.Y)
    pointer_max_jump = [Math]::Round($maxJump, 1)
    clip_before      = $beforeKey
    clip_after       = $afterKey
    clip_distinct    = @($clips)
    clip_changes     = $clips.Count - 1
    clip_stayed_full = $clipStayedFull
    clip_events_json = ($clipEvents | ConvertTo-Json -Depth 8 -Compress)
    foreground_start = $fgStart
    foreground_after = $fgAfter
    polls            = $polls
    started          = $started.ToString('o')
    exit_code        = $exitCode
    exit_source      = $exitSource
    log              = $logRef
    log_error        = $errRef
    restored_cursor  = $restored
}
$outPath = Join-Path $root ("docs/evidence/cursor-" + $Name + '.json')
$out | ConvertTo-Json -Depth 8 | Set-Content -Path $outPath -Encoding utf8
$out | ConvertTo-Json -Depth 8

if ($null -eq $exitCode) { exit 1 }
if ($exitCode -ne 0) { exit $exitCode }
exit 0


