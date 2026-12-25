fn main() -> Result<(), String> {
    let paths = std::env::args_os()
        .skip(1)
        .map(std::path::PathBuf::from)
        .collect::<Vec<_>>();
    let [manifest, signature, binary] = paths.as_slice() else {
        return Err("Gebruik: verify SHA2-256SUMS SHA2-256SUMS.sig yt-dlp.exe".into());
    };
    println!(
        "{}",
        videohaler::update::verify_release(manifest, signature, binary)?
    );
    Ok(())
}
