param(
    [hashtable[]]$Shots,
    [string]$OutDir,
    [string]$Repo
)
$ErrorActionPreference = 'Stop'

function Find-AppBrowser {
    foreach ($name in 'brave.exe', 'msedge.exe') {
        foreach ($hive in 'HKCU:', 'HKLM:') {
            $key = "$hive\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\$name"
            $exe = (Get-ItemProperty $key -ErrorAction SilentlyContinue).'(default)'
            if ($exe -and (Test-Path $exe)) { return $exe }
        }
    }
}

$Port = 25581
$DebugPort = 9333
$RunDir = Join-Path $PSScriptRoot 'run'
if (-not $OutDir) { $OutDir = Join-Path $RunDir 'shots' }
New-Item -ItemType Directory -Force $OutDir | Out-Null

if (-not $Shots) {
    $Shots = @(
        @{ Name = 'launcher' }
        @{ Name = 'launcher-light'; Scheme = 'light' }
    )
}

$browserExe = Find-AppBrowser
if (-not $browserExe) { throw 'No Chromium browser found (Brave or Edge).' }

$script:callId = 0
function Send-Cdp($socket, [string]$method, $params = @{}) {
    $script:callId++
    $mine = $script:callId
    $json = @{ id = $mine; method = $method; params = $params } | ConvertTo-Json -Depth 6 -Compress
    $bytes = [Text.Encoding]::UTF8.GetBytes($json)
    $socket.SendAsync([ArraySegment[byte]]::new($bytes), 'Text', $true, [Threading.CancellationToken]::None).Wait()
    $buffer = [byte[]]::new(1MB)
    while ($true) {
        $stream = [IO.MemoryStream]::new()
        do {
            $got = $socket.ReceiveAsync([ArraySegment[byte]]::new($buffer), [Threading.CancellationToken]::None).Result
            $stream.Write($buffer, 0, $got.Count)
        } until ($got.EndOfMessage)
        $reply = [Text.Encoding]::UTF8.GetString($stream.ToArray()) | ConvertFrom-Json
        if ($reply.id -eq $mine) { return $reply.result }
    }
}

Push-Location (Join-Path $PSScriptRoot 'app')
try {
    cargo build --release --quiet
    if ($LASTEXITCODE -ne 0) { throw "The page launcher did not build (cargo exited with $LASTEXITCODE)." }
} finally { Pop-Location }
$serveArgs = @('--serve', $Port)
if ($Repo) { $serveArgs += @('--repo', "`"$Repo`"") }
$server = Start-Process (Join-Path $PSScriptRoot 'app\target\release\launcher.exe') -PassThru -ArgumentList $serveArgs
$browser = Start-Process $browserExe -PassThru -ArgumentList '--headless=new', "--remote-debugging-port=$DebugPort",
    "--user-data-dir=`"$(Join-Path $RunDir 'capture-profile')`"", '--hide-scrollbars', '--enable-unsafe-swiftshader', 'about:blank'
try {
    $target = $null
    foreach ($try in 1..60) {
        try { $target = Invoke-RestMethod "http://localhost:$DebugPort/json/new?about:blank" -Method Put; break }
        catch { Start-Sleep -Milliseconds 250 }
    }
    if (-not $target) { throw 'The browser did not open its DevTools port.' }
    foreach ($try in 1..60) {
        try { $null = Invoke-WebRequest "http://localhost:$Port/api/ping" -UseBasicParsing -TimeoutSec 2; break }
        catch { Start-Sleep -Milliseconds 250 }
    }
    $socket = [Net.WebSockets.ClientWebSocket]::new()
    $socket.ConnectAsync([Uri]$target.webSocketDebuggerUrl, [Threading.CancellationToken]::None).Wait()
    $null = Send-Cdp $socket 'Page.enable'

    foreach ($shot in $Shots) {
        $path = if ($shot.Path) { $shot.Path } else { '/' }
        $width, $height = ($(if ($shot.Size) { $shot.Size } else { '1100,760' })).Split(',')
        $scheme = if ($shot.Scheme) { $shot.Scheme } else { 'dark' }
        $scale = if ($shot.Scale) { [double]$shot.Scale } else { 1 }
        $null = Send-Cdp $socket 'Emulation.setDeviceMetricsOverride' @{ width = [int]$width; height = [int]$height; deviceScaleFactor = $scale; mobile = $false }
        $null = Send-Cdp $socket 'Emulation.setEmulatedMedia' @{ features = @(@{ name = 'prefers-color-scheme'; value = $scheme }) }
        $url = if ($shot.Url) { $shot.Url } else { "http://localhost:$Port$path" }
        if (-not $shot.Stay) { $null = Send-Cdp $socket 'Page.navigate' @{ url = $url } }
        $ready = $false
        foreach ($try in 1..480) {
            Start-Sleep -Milliseconds 250
            $condition = if ($shot.Until) { $shot.Until } else { "document.documentElement.dataset.ready === '1'" }
            $state = Send-Cdp $socket 'Runtime.evaluate' @{ expression = $condition }
            if ($state.result.value) { $ready = $true; break }
        }
        if ($shot.Eval) { $null = Send-Cdp $socket 'Runtime.evaluate' @{ expression = $shot.Eval; awaitPromise = $true } }
        Start-Sleep -Milliseconds $(if ($shot.Wait) { [int]$shot.Wait } else { 300 })
        $picture = @{ format = 'png' }
        if ($shot.Clip) {
            $pad = [int]$shot.Pad
            $found = (Send-Cdp $socket 'Runtime.evaluate' @{ expression = "JSON.stringify(document.querySelector('$($shot.Clip)')?.getBoundingClientRect() ?? null)" }).result.value
            if (-not $found) { throw "Nothing on the page matches the Clip selector $($shot.Clip)" }
            $box = $found | ConvertFrom-Json
            $picture.clip = @{ x = $box.x - $pad; y = $box.y - $pad; width = $box.width + 2 * $pad; height = $box.height + 2 * $pad; scale = 1 }
        }
        $png = Send-Cdp $socket 'Page.captureScreenshot' $picture
        $file = Join-Path $OutDir "$($shot.Name).png"
        [IO.File]::WriteAllBytes($file, [Convert]::FromBase64String($png.data))
        Write-Host "$file$(if (-not $ready) { '  (the page never said it was ready)' })"
    }
} finally {
    Stop-Process -Id $browser.Id -Force -ErrorAction SilentlyContinue
    Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue
}
