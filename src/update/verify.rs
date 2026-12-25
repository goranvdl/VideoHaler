//! De sleutel komt uit de geïnstalleerde applicatie. Een update kan geen sleutel kiezen.
use pgp::{
    composed::{Deserializable, DetachedSignature, SignedPublicKey},
    crypto::hash::HashAlgorithm,
    packet::SignatureType,
    types::KeyDetails,
};
use sha2::{Digest, Sha256};
use std::{fs, io::Read, path::Path};

const KEY: &str = include_str!("../../assets/keys/yt-dlp.asc");
const PIN: &str = "AC0CBBE6848D6A873464AF4E57CF65933B5A7581";
const BAD_KEY: &str = "De vaste ondertekeningssleutel van yt-dlp is ongeldig.";
const BAD_SIG: &str = "De OpenPGP-handtekening van de update is ongeldig.";
const BAD_LIST: &str = "In de ondertekende lijst ontbreekt een unieke SHA-256 voor yt-dlp.exe.";
const BAD_EXE: &str = "De controlesom van yt-dlp.exe klopt niet.";
const REPAIR: &str = "yt-dlp ontbreekt of is beschadigd. Voer de installatie opnieuw uit.";
pub(super) const MAX_EXE: u64 = 64 * 1024 * 1024;
pub(super) const MAX_MANIFEST: u64 = 128 * 1024;
pub(super) const MAX_SIG: u64 = 16 * 1024;

pub(super) fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn manifest_hash(bytes: &[u8]) -> Result<String, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| BAD_LIST)?;
    let mut entries = text.lines().filter_map(|line| {
        let (hash, name) = line.split_once(' ')?;
        matches!(name, " yt-dlp.exe" | "*yt-dlp.exe").then_some(hash)
    });
    let hash = entries.next().ok_or(BAD_LIST)?;
    if entries.next().is_some() || hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(BAD_LIST.into());
    }
    Ok(hash.to_ascii_lowercase())
}

fn check_signature(
    public_key: &str,
    pin: &str,
    manifest: &[u8],
    signature: &[u8],
) -> Result<String, String> {
    let (key, _) = SignedPublicKey::from_string(public_key).map_err(|_| BAD_KEY)?;
    if !key.fingerprint().to_string().eq_ignore_ascii_case(pin) {
        return Err(BAD_KEY.into());
    }
    key.verify_bindings().map_err(|_| BAD_KEY)?;
    let mut packets = DetachedSignature::from_bytes_many(signature).map_err(|_| BAD_SIG)?;
    let sig = packets.next().ok_or(BAD_SIG)?.map_err(|_| BAD_SIG)?;
    if packets.next().is_some()
        || sig.signature.typ() != Some(SignatureType::Binary)
        || !matches!(
            sig.signature.hash_alg(),
            Some(HashAlgorithm::Sha256 | HashAlgorithm::Sha384 | HashAlgorithm::Sha512)
        )
    {
        return Err(BAD_SIG.into());
    }
    sig.verify(&key, manifest).map_err(|_| BAD_SIG)?;
    manifest_hash(manifest)
}

pub(super) fn signed_hash(manifest: &[u8], signature: &[u8]) -> Result<String, String> {
    check_signature(KEY, PIN, manifest, signature)
}

pub(super) fn regular(path: &Path, directory: bool) -> bool {
    let Ok(meta) = path.symlink_metadata() else {
        return false;
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    if directory {
        meta.is_dir()
    } else {
        meta.is_file()
    }
}

pub(super) fn read_limited(reader: impl Read, max: u64) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader.take(max + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    Ok(bytes)
}

pub(super) fn read_file(path: &Path, max: u64) -> Result<Vec<u8>, String> {
    // OneDrive Files On-Demand kan in een ontwikkelmap een reparse point zijn.
    // Voor de beheerde updates weigeren we omleidingen uitdrukkelijk.
    let file = fs::File::open(path).map_err(|_| REPAIR)?;
    read_limited(file, max).map_err(|_| REPAIR.into())
}

pub(super) fn check_binary(bytes: &[u8], expected: &str) -> Result<(), String> {
    if digest(bytes) != expected {
        return Err(BAD_EXE.into());
    }
    // PE-handtekening en IMAGE_FILE_MACHINE_AMD64. Lezen na de hashcontrole.
    let data = bytes.get(60..64).ok_or(BAD_EXE)?;
    let offset = u32::from_le_bytes(data.try_into().map_err(|_| BAD_EXE)?) as usize;
    if !bytes.starts_with(b"MZ") || bytes.get(offset..offset + 6) != Some(b"PE\0\0\x64\x86") {
        return Err("De ondertekende download is geen Windows x64-programma.".into());
    }
    Ok(())
}

/// De releasebouw en de updater gebruiken dezelfde verificatie.
pub fn verify_release(manifest: &Path, signature: &Path, binary: &Path) -> Result<String, String> {
    let hash = signed_hash(
        &read_file(manifest, MAX_MANIFEST)?,
        &read_file(signature, MAX_SIG)?,
    )?;
    check_binary(&read_file(binary, MAX_EXE)?, &hash)?;
    Ok(hash)
}

#[cfg(test)]
mod tests {
    use super::*;
    const SUMS: &[u8] = include_bytes!("../../tests/update/SHA2-256SUMS");
    const SIG: &[u8] = include_bytes!("../../tests/update/SHA2-256SUMS.sig");

    #[test]
    fn official_release_and_tampering() {
        assert_eq!(
            signed_hash(SUMS, SIG).unwrap(),
            "4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6"
        );
        let mut bad = SIG.to_vec();
        *bad.last_mut().unwrap() ^= 1;
        assert!(signed_hash(SUMS, &bad).is_err());
        assert!(signed_hash(&SUMS[1..], SIG).is_err());
        assert!(signed_hash(SUMS, &SIG[..10]).is_err());
        assert!(signed_hash(SUMS, &[SIG, SIG].concat()).is_err());
    }

    #[test]
    fn test_key_cannot_sign_releases() {
        const TEST_KEY: &str = include_str!("../../tests/update/test.asc");
        const TEST_PIN: &str = "252756692574474A7003ABD75D95A7E0651BF3A8";
        const TEST_DATA: &[u8] = include_bytes!("../../tests/update/fake.sums");
        const TEST_SIG: &[u8] = include_bytes!("../../tests/update/fake.sig");
        let hash = check_signature(TEST_KEY, TEST_PIN, TEST_DATA, TEST_SIG).unwrap();
        assert_eq!(hash, digest(b"Fake engine"));
        assert!(check_signature(TEST_KEY, PIN, TEST_DATA, TEST_SIG).is_err());
        assert!(signed_hash(TEST_DATA, TEST_SIG).is_err());
        assert!(check_binary(b"Fake engine", &hash).is_err());
    }

    #[test]
    fn exact_asset_only() {
        let h = "a".repeat(64);
        for name in [
            "yt-dlp_x86.exe",
            "Yt-dlp.exe",
            "dir/yt-dlp.exe",
            "yt-dlp.exe ",
        ] {
            assert!(manifest_hash(format!("{h}  {name}\n").as_bytes()).is_err());
        }
        let line = format!("{h} *yt-dlp.exe\n");
        assert_eq!(manifest_hash(line.as_bytes()).unwrap(), h);
        assert!(manifest_hash(line.repeat(2).as_bytes()).is_err());
        assert!(read_limited(SUMS, 20).is_err());
    }
}
