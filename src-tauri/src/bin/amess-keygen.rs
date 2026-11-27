//! Local CLI utility to generate Ed25519 keypairs and sign offline aMess Pro license keys.
//!
//! Usage:
//!   cargo run --manifest-path src-tauri/Cargo.toml --bin amess-keygen -- genkey
//!   cargo run --manifest-path src-tauri/Cargo.toml --bin amess-keygen -- sign --key <PRIVATE_B64> --email user@example.com

use std::{
    env,
    time::{SystemTime, UNIX_EPOCH},
};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use ed25519_dalek::{Signer, SigningKey};
use rand::rngs::OsRng;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("genkey") => {
            let signing = SigningKey::generate(&mut OsRng);
            let priv_b64 = URL_SAFE_NO_PAD.encode(signing.to_bytes());
            let pub_b64 = URL_SAFE_NO_PAD.encode(signing.verifying_key().to_bytes());
            println!("PRIVATE_KEY={priv_b64}");
            println!("PUBLIC_KEY={pub_b64}");
        }
        Some("sign") => {
            let mut key_b64 = None;
            let mut email = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--key" => {
                        key_b64 = args.get(i + 1).cloned();
                        i += 2;
                    }
                    "--email" => {
                        email = args.get(i + 1).cloned();
                        i += 2;
                    }
                    _ => i += 1,
                }
            }
            let key_b64 = key_b64.expect("missing --key <PRIVATE_B64>");
            let email = email.expect("missing --email <EMAIL>");
            let raw = URL_SAFE_NO_PAD
                .decode(key_b64.trim())
                .expect("invalid base64url private key");
            let arr: [u8; 32] = raw.try_into().expect("private key must be 32 bytes");
            let signing = SigningKey::from_bytes(&arr);
            let issued_at = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let payload = serde_json::json!({
                "tier": "pro",
                "email": email,
                "issuedAt": issued_at
            });
            let payload_bytes = serde_json::to_vec(&payload).expect("serialize payload");
            let sig = signing.sign(&payload_bytes);
            println!(
                "AMESS-PRO-{}.{}",
                URL_SAFE_NO_PAD.encode(&payload_bytes),
                URL_SAFE_NO_PAD.encode(sig.to_bytes())
            );
        }
        _ => {
            eprintln!("Usage:");
            eprintln!("  amess-keygen genkey");
            eprintln!("  amess-keygen sign --key <PRIVATE_B64> --email <EMAIL>");
            std::process::exit(1);
        }
    }
}
