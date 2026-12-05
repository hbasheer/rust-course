use ring::rand::{SecureRandom, SystemRandom};
use ring::signature::{ED25519, Ed25519KeyPair, KeyPair, UnparsedPublicKey};
use ring::{digest, hmac};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    let hash = digest::digest(&digest::SHA256, b"hello"); // same input, same hash, every time
    println!("sha256(hello) = {}", hex(hash.as_ref()));

    let key = hmac::Key::new(hmac::HMAC_SHA256, b"server-secret");
    let tag = hmac::sign(&key, b"user=7");
    println!("hmac verifies: {}", hmac::verify(&key, b"user=7", tag.as_ref()).is_ok());
    println!("tampered message verifies: {}", hmac::verify(&key, b"user=8", tag.as_ref()).is_ok());

    let rng = SystemRandom::new();
    let mut token = [0u8; 32];
    rng.fill(&mut token).unwrap(); // cryptographically secure random bytes
    println!("random token: {} hex chars", hex(&token).len());

    let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
    let pair = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
    let sig = pair.sign(b"release v1.2");
    let public = UnparsedPublicKey::new(&ED25519, pair.public_key().as_ref());
    println!("signature verifies: {}", public.verify(b"release v1.2", sig.as_ref()).is_ok());
    println!("wrong message verifies: {}", public.verify(b"release v1.3", sig.as_ref()).is_ok());
}
