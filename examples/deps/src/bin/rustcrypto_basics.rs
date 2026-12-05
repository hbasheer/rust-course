use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    let hash = Sha256::digest(b"hello");
    println!("sha256(hello) = {}", hex(&hash));

    let mut hasher = Sha256::new(); // incremental hashing for large input
    hasher.update(b"hel");
    hasher.update(b"lo");
    println!("same in two parts: {}", hex(&hasher.finalize()) == hex(&hash));

    let mut mac = Hmac::<Sha256>::new_from_slice(b"server-secret").unwrap();
    mac.update(b"user=7");
    let tag = mac.finalize().into_bytes();
    let mut check = Hmac::<Sha256>::new_from_slice(b"server-secret").unwrap();
    check.update(b"user=7");
    println!("hmac verifies (constant time): {}", check.verify_slice(&tag).is_ok());

    let argon2 = Argon2::default();
    let stored = argon2.hash_password(b"correct horse").unwrap().to_string(); // random salt included in the string
    println!("stored hash starts with: {}", &stored[..9]);
    let parsed = PasswordHash::new(&stored).unwrap();
    println!("right password: {}", argon2.verify_password(b"correct horse", &parsed).is_ok());
    println!("wrong password: {}", argon2.verify_password(b"hunter2", &parsed).is_ok());

    let n: u32 = rand::random_range(1..=6); // a dice roll
    println!("dice in range: {}", (1..=6).contains(&n));
}
