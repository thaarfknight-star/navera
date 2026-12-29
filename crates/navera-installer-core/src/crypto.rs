use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;
use std::path::Path;

pub fn sha256_bytes(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{:02x}", b)).collect()
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut f = File::open(path).map_err(|e| format!("Failed to open {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    Ok(digest.iter().map(|b| format!("{:02x}", b)).collect())
}

pub fn verify_minisign(public_key_b64: &str, sig_str: &str, payload: &[u8]) -> Result<(), String> {
    let pk = minisign_verify::PublicKey::from_base64(public_key_b64)
        .map_err(|e| format!("Invalid public key: {e}"))?;
    let sig = minisign_verify::Signature::decode(sig_str)
        .map_err(|e| format!("Invalid signature: {e}"))?;
    pk.verify(payload, &sig, false)
        .map_err(|e| format!("Signature verification failed: {e}"))
}
