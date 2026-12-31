# Installs the `rexkit` command on Windows:
#   irm https://raw.githubusercontent.com/ZBGC/rexkit/main/install.ps1 | iex
#
# REXKIT_INSTALL_DIR  where to put it. %LOCALAPPDATA%\Programs\rexkit if you don't say
# REXKIT_DOWNLOAD     another address or directory to get it from, such as an older release
& {
  $ErrorActionPreference = 'Stop'
  $ProgressPreference = 'SilentlyContinue' # it makes downloads slow
  $from = if ($env:REXKIT_DOWNLOAD) { $env:REXKIT_DOWNLOAD } else { 'https://github.com/ZBGC/rexkit/releases/latest/download' }
  $dir = if ($env:REXKIT_INSTALL_DIR) { $env:REXKIT_INSTALL_DIR } else { "$env:LOCALAPPDATA\Programs\rexkit" }
  $file = 'rexkit-windows-x86_64.tar.gz' # Windows on Arm runs it too

  $temp = Join-Path ([IO.Path]::GetTempPath()) "rexkit-$([Guid]::NewGuid())"
  New-Item -ItemType Directory $temp | Out-Null
  try {
    foreach ($name in $file, "$file.sha256") {
      if (Test-Path $from) { Copy-Item "$from\$name" $temp }
      else { Invoke-WebRequest -UseBasicParsing "$from/$name" -OutFile "$temp\$name" }
    }
    $expected = ((Get-Content "$temp\$file.sha256" -Raw) -split '\s+')[0]
    if ((Get-FileHash "$temp\$file" -Algorithm SHA256).Hash -ne $expected) { throw 'The download is damaged. Try again.' }

    # Git's tar can come first on the PATH, and reads C: as another computer.
    & "$env:SystemRoot\System32\tar.exe" -xzf "$temp\$file" -C $temp rexkit.exe
    if ($LASTEXITCODE) { throw "Can't unpack the download." }
    New-Item -ItemType Directory -Force $dir | Out-Null
    # Windows can't replace a running exe, only rename it, and blocks with pictures keep rexkit running.
    Remove-Item -Force "$dir\rexkit.exe.old*" -ErrorAction SilentlyContinue
    if (Test-Path "$dir\rexkit.exe") { Move-Item "$dir\rexkit.exe" "$dir\rexkit.exe.old-$([Guid]::NewGuid())" }
    Copy-Item -Force "$temp\rexkit.exe" "$dir\rexkit.exe"
  } finally { Remove-Item -Recurse -Force $temp }

  Write-Output "Installed $(& "$dir\rexkit.exe" --version) in $dir"
  $path = [Environment]::GetEnvironmentVariable('Path', 'User')
  if (($path -split ';') -notcontains $dir) {
    [Environment]::SetEnvironmentVariable('Path', "$path;$dir".TrimStart(';'), 'User')
    Write-Output 'Added it to your PATH. Open a new terminal to use it.'
  }
  Write-Output 'Start with: rexkit new my-block'
}
