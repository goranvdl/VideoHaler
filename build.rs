use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    let manifest = fs::read_to_string("Cargo.toml").unwrap();
    let name = manifest
        .lines()
        .find_map(|s| s.strip_prefix("product = "))
        .expect("product in Cargo.toml")
        .trim_matches('"');
    assert!(name.chars().all(|c| c.is_ascii_alphanumeric()));
    println!("cargo:rerun-if-changed=Cargo.toml");
    let version = env!("CARGO_PKG_VERSION");
    let file = version.replace('.', ",");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let icon = env::current_dir().unwrap().join("assets/VideoHaler.ico");
    let src = out.join("resources.rc");
    let res = out.join("resources.res");
    println!("cargo:rerun-if-changed=assets/VideoHaler.ico");
    println!("cargo:rustc-env=PRODUCT={name}");
    fs::write(
        &src,
        format!(
            r#"#pragma code_page(65001)
1 ICON "{}"
1 VERSIONINFO
FILEVERSION {file},0
PRODUCTVERSION {file},0
FILEOS 0x40004
FILETYPE 1
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904b0"
  BEGIN
   VALUE "ProductName", "{name}\0"
   VALUE "FileDescription", "{name}\0"
   VALUE "ProductVersion", "{version}\0"
   VALUE "FileVersion", "{version}.0\0"
   VALUE "OriginalFilename", "{name}.exe\0"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x409, 1200
 END
END
"#,
            icon.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();
    assert!(
        Command::new("rc.exe")
            .args(["/nologo", "/fo"])
            .arg(&res)
            .arg(&src)
            .status()
            .expect("Windows SDK rc.exe nodig op PATH")
            .success()
    );
    println!("cargo:rustc-link-arg-bin={name}={}", res.display());
}
