use navera_installer_core::crypto::sha256_file;
use navera_installer_core::payload::pack_files;
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 5 {
        eprintln!("Usage: navera-pack <stub_setup.exe> <navera-app.exe> <output_setup.exe> <version>");
        std::process::exit(1);
    }
    let stub = PathBuf::from(&args[1]);
    let app = PathBuf::from(&args[2]);
    let out = PathBuf::from(&args[3]);
    let version = &args[4];

    let files = vec![("navera-app.exe".to_string(), app.as_path())];
    let manifest = pack_files(&stub, &out, version, &files).expect("Packing failed");
    let hash = sha256_file(&out).expect("Hashing failed");

    let sum_path = out.with_extension("sha256.txt");
    let file_name = out.file_name().unwrap().to_string_lossy();
    fs::write(&sum_path, format!("{hash}  {file_name}\n")).expect("Write SHA256 failed");
    println!("Packed Navera v{} ({} entries) -> {} [SHA256: {}]", manifest.version, manifest.entries.len(), out.display(), hash);
}
