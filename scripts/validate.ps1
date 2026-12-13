$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')

function Invoke-Checked([scriptblock] $Command) {
    & $Command
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

Write-Host '==> cargo fmt'
Invoke-Checked { cargo fmt --all -- --check }
Write-Host '==> plugin contracts'
Invoke-Checked { cargo run -p amigo-plugin-check -- validate --workspace --plugins plugins }
Write-Host '==> architecture dependencies'
# python3 can resolve to the Windows Store alias, which exits 9009 instead of running.
$python = Get-Command python3, python -All -ErrorAction SilentlyContinue |
    Where-Object {
        # Windows PowerShell 5.1 turns native stderr into errors under Stop, so probe with Continue.
        $ErrorActionPreference = 'Continue'
        & $_.Source -c 'import sys; sys.exit(sys.version_info[0] != 3)' 2>$null
        $LASTEXITCODE -eq 0
    } |
    Select-Object -First 1
if (-not $python) { throw 'Python 3 is required for architecture dependency lint' }
Invoke-Checked { & $python.Source scripts/architecture-lint.py }
Write-Host '==> workspace check'
Invoke-Checked { cargo check --workspace --all-targets }
Write-Host '==> game launcher without NPR/Tauri/playground'
Invoke-Checked { cargo check -p amigo-launcher --no-default-features --features game }
Write-Host '==> clippy critical crates'
Invoke-Checked { cargo clippy -p amigo-runtime -p amigo-plugin-api -p amigo-plugin-index -p amigo-plugin-loader -p amigo-render-api -p amigo-scripting-rhai -p amigo-font -p amigo-render-wgpu -p amigo-runtime-bundles -p amigo-app -p amigo-scene --all-targets -- -D warnings }
Write-Host '==> contract tests'
Invoke-Checked { cargo test -p amigo-plugin-api -p amigo-plugin-index -p amigo-plugin-loader -p amigo-render-api -p amigo-scripting-rhai }
