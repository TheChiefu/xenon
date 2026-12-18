$bindings = "$PSScriptRoot\bindings"
if (Test-Path $bindings) { Remove-Item $bindings -Recurse -Force }
$env:TS_RS_EXPORT_DIR = $bindings
$env:TS_RS_LARGE_INT = "number"
cargo test --manifest-path "$PSScriptRoot\Cargo.toml" --features ts_bindings
