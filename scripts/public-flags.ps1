# Houd persoonlijke paden uit de Rust-diagnostiek in een openbare binary.
# CARGO_ENCODED_RUSTFLAGS vervangt de MSVC-instelling van .cargo/config.toml.
$flags = @('-C','target-feature=+crt-static')
foreach ($dir in @($env:USERPROFILE,$env:CARGO_HOME,$env:CARGO_TARGET_DIR,(Split-Path $PSScriptRoot))) {
    if ($dir) {
        $flags += "--remap-path-prefix=$dir=/build"
        $flags += "--remap-path-prefix=$($dir.Replace('\','/'))=/build"
    }
}
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
