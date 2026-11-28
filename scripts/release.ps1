param(
    [switch]$Force,
    [string]$Notes = "Плановое обновление Onyx."
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Set-Location $root
$env:PATH = "C:\tools\git\bin;" + $env:PATH

$Owner = "REDTY12"
$Repo = "ONYX"
$utf8 = New-Object System.Text.UTF8Encoding($false)

function Get-VersionParts($path) {
    $content = [System.IO.File]::ReadAllText($path, [System.Text.Encoding]::UTF8)
    $match = [regex]::Match($content, 'version\s*=\s*"(\d+)\.(\d+)\.(\d+)"')
    if (-not $match.Success) { throw "Не найдена версия в $path" }
    return @{
        Major = [int]$match.Groups[1].Value
        Minor = [int]$match.Groups[2].Value
        Patch = [int]$match.Groups[3].Value
    }
}

function Set-Version($path, $version) {
    $content = [System.IO.File]::ReadAllText($path, [System.Text.Encoding]::UTF8)
    $updated = [regex]::Replace($content, 'version\s*=\s*"\d+\.\d+\.\d+"', "version = `"$version`"", 1)
    [System.IO.File]::WriteAllText($path, $updated, $utf8)
}

Write-Output "[1/6] Повышение версии"
$mainToml = Join-Path $root "Cargo.toml"
$installerToml = Join-Path $root "installer\Cargo.toml"
$parts = Get-VersionParts $mainToml
$newVersion = "$($parts.Major).$($parts.Minor).$($parts.Patch + 1)"
Set-Version $mainToml $newVersion
Set-Version $installerToml $newVersion
$tag = "v$newVersion"
Write-Output "      Новая версия: $newVersion"

Write-Output "[2/6] Сборка релиза"
$env:PATH = "$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained;$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin;$env:PATH"
Get-Process -Name onyx -ErrorAction SilentlyContinue | Stop-Process -Force
& cmd /c "build_release.bat"
if ($LASTEXITCODE -ne 0) { throw "Сборка браузера завершилась ошибкой" }
& cmd /c "installer\build_installer.bat"
if ($LASTEXITCODE -ne 0) { throw "Сборка установщика завершилась ошибкой" }

Write-Output "[3/6] Подготовка dist"
$dist = Join-Path $root "dist"
New-Item -ItemType Directory -Force -Path $dist | Out-Null
Copy-Item (Join-Path $root "target\release\onyx.exe") (Join-Path $dist "onyx.exe") -Force
Copy-Item (Join-Path $root "target\release\WebView2Loader.dll") (Join-Path $dist "WebView2Loader.dll") -Force
Copy-Item (Join-Path $root "installer\target\release\Onyx-Setup.exe") (Join-Path $dist "Onyx-Setup.exe") -Force

$portable = Join-Path $dist "Onyx-Portable-x64.zip"
if (Test-Path $portable) { Remove-Item $portable -Force }
$stage = Join-Path $env:TEMP "onyx-portable-release"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force -Path $stage | Out-Null
Copy-Item (Join-Path $dist "onyx.exe") (Join-Path $stage "onyx.exe") -Force
Copy-Item (Join-Path $dist "WebView2Loader.dll") (Join-Path $stage "WebView2Loader.dll") -Force
Copy-Item (Join-Path $root "assets\onyx.ico") (Join-Path $stage "onyx.ico") -Force
$readme = "Onyx Browser $newVersion (portable)`r`n`r`nЗапуск: onyx.exe`r`nТребуется Microsoft Edge WebView2 Runtime.`r`n"
[System.IO.File]::WriteAllText((Join-Path $stage "README.txt"), $readme, $utf8)
$now = Get-Date
Get-ChildItem $stage -Recurse | ForEach-Object { $_.LastWriteTime = $now }
Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory($stage, $portable, [System.IO.Compression.CompressionLevel]::Optimal, $false)

Write-Output "[4/6] Манифест update.json"
$manifest = [ordered]@{
    version = $newVersion
    tag = $tag
    download = "https://github.com/$Owner/$Repo/releases/latest/download/onyx.exe"
    setup = "https://github.com/$Owner/$Repo/releases/latest/download/Onyx-Setup.exe"
    portable = "https://github.com/$Owner/$Repo/releases/latest/download/Onyx-Portable-x64.zip"
    force = [bool]$Force
    notes = $Notes
    published_at = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
}
[System.IO.File]::WriteAllText((Join-Path $root "update.json"), ($manifest | ConvertTo-Json -Depth 4), $utf8)

Write-Output "[5/6] Git commit и push"
& git add -A
& git -c user.name="$Owner" -c user.email="$Owner@users.noreply.github.com" commit -m "release: $tag" | Out-Null
& git push origin main
if ($LASTEXITCODE -ne 0) { throw "git push завершился ошибкой" }

Write-Output "[6/6] Публикация релиза"
$body = $Notes
if ($Force) { $body = "[force]`n`n" + $Notes }
$gh = Get-Command gh -ErrorAction SilentlyContinue
if ($gh) {
    & gh release create $tag (Join-Path $dist "onyx.exe") (Join-Path $dist "Onyx-Setup.exe") $portable (Join-Path $root "update.json") --title "Onyx Browser $tag" --notes $body
} else {
    $cred = ("protocol=https`nhost=github.com`n`n" | & git credential fill 2>$null)
    $token = ($cred | Where-Object { $_ -like "password=*" }) -replace "^password=", ""
    if ([string]::IsNullOrWhiteSpace($token)) { throw "Нет токена GitHub и нет gh: авторизуйтесь через git credential или установите gh" }
    $headers = @{ Authorization = "Bearer $token"; "User-Agent" = "onyx-release"; Accept = "application/vnd.github+json" }
    $payload = @{ tag_name = $tag; target_commitish = "main"; name = "Onyx Browser $tag"; body = $body; draft = $false; prerelease = $false } | ConvertTo-Json -Depth 3
    $payloadPath = Join-Path $env:TEMP "onyx_release_payload.json"
    [System.IO.File]::WriteAllText($payloadPath, $payload, $utf8)
    $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Owner/$Repo/releases" -Method Post -Headers $headers -Body ([System.IO.File]::ReadAllBytes($payloadPath)) -ContentType "application/json"
    $assets = @(
        (Join-Path $dist "onyx.exe"),
        (Join-Path $dist "Onyx-Setup.exe"),
        $portable,
        (Join-Path $root "update.json")
    )
    foreach ($asset in $assets) {
        $name = Split-Path $asset -Leaf
        $uri = "https://uploads.github.com/repos/$Owner/$Repo/releases/$($release.id)/assets?name=$name"
        Invoke-RestMethod -Uri $uri -Method Post -Headers $headers -Body ([System.IO.File]::ReadAllBytes($asset)) -ContentType "application/octet-stream" | Out-Null
        Write-Output "      Загружен $name"
    }
    Write-Output "      Релиз: $($release.html_url)"
}

Write-Output "Готово: $tag"
