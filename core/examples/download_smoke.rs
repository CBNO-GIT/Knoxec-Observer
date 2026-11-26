//! Test van hervatten en controlesom tegen een lokale server.
use scribe_core::{download::*, Error};
use sha2::{Digest, Sha256};

#[tokio::main]
async fn main() {
    let data = std::fs::read("/tmp/range_data.bin").unwrap();
    let sha = hex::encode(Sha256::digest(&data));
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("sub/model.bin");
    std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
    // Simuleer een afgebroken download: 1 MB staat er al.
    std::fs::write(dir.path().join("sub/model.bin.part"), &data[..1_000_000]).unwrap();
    let c = http_client().unwrap();
    let hosts = vec!["127.0.0.1".to_string()];
    let mut last = 0;
    download_file(&c, "http://127.0.0.1:11556/m", &dest, Some(&sha), &hosts, |p| last = p.downloaded).await.unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), data);
    assert!(!dir.path().join("sub/model.bin.part").exists());
    println!("hervat + gelijk: ok (laatste voortgang {last})");

    // Opnieuw aanroepen doet niets (al compleet).
    download_file(&c, "http://127.0.0.1:11556/m", &dest, Some(&sha), &hosts, |_| panic!("mag niet downloaden")).await.unwrap();
    println!("idempotent: ok");

    // Verkeerde controlesom: fout en geen bestand over.
    let dest2 = dir.path().join("bad.bin");
    let r = download_file(&c, "http://127.0.0.1:11556/m", &dest2, Some(&"0".repeat(64)), &hosts, |_| {}).await;
    assert!(matches!(r, Err(Error::Checksum { .. })), "{r:?}");
    assert!(!dest2.exists() && !dir.path().join("bad.bin.part").exists());
    println!("verkeerde sha: ok");

    // Niet-toegestane host
    let r = download_file(&c, "https://example.com/x", &dir.path().join("x"), None, &hosts, |_| {}).await;
    assert!(matches!(r, Err(Error::HostNotAllowed(_))));
    println!("host-blokkade: ok");
}
