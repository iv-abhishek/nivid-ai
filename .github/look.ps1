# Starts the installed app and writes down what Windows does with it. It judges nothing.
param([string]$App, [string]$Work, [string]$Name, [int]$Port, [switch]$Trust)
$pictures = Join-Path $Work "pictures"
New-Item -ItemType Directory -Force $pictures | Out-Null
"== $Name =="
if ($Trust) {
  # Windows takes the rights of an administrator away from this start.
  runas.exe "/trustlevel:0x20000" "`"$App`""
  for ($i = 0; $i -lt 40 -and -not $p; $i++) { Start-Sleep -Milliseconds 250; $p = Get-Process (Split-Path $App -LeafBase) -ErrorAction SilentlyContinue | Select-Object -First 1 }
  if (-not $p) { "The app did not start"; return }
} else { $p = Start-Process $App -PassThru }
Start-Sleep -Seconds 15
$p.Refresh()
if ($p.HasExited) { "The app ended with code $($p.ExitCode)" } else { "The app runs. Window: '$($p.MainWindowTitle)' $($p.MainWindowHandle)" }
Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | ForEach-Object { "$($_.ProcessId) of $($_.ParentProcessId): $($_.CommandLine)" }
"Listening: " + ((Get-NetTCPConnection -State Listen -ErrorAction SilentlyContinue | Where-Object LocalPort -eq $Port | ForEach-Object { "$($_.LocalAddress):$($_.LocalPort) by $($_.OwningProcess)" }) -join ", ")
curl.exe -sS --max-time 5 "http://127.0.0.1:$Port/json/list"
$global:LASTEXITCODE = 0
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$i = New-Object System.Drawing.Bitmap $b.Width, $b.Height
[System.Drawing.Graphics]::FromImage($i).CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
$i.Save((Join-Path $pictures "$Name.png"))
Get-WinEvent -FilterHashtable @{ LogName = "Application"; Level = 1, 2; StartTime = (Get-Date).AddMinutes(-1) } -ErrorAction SilentlyContinue | ForEach-Object { "Event: $($_.Message)" }
if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
Start-Sleep -Seconds 3
