use aes_gcm::{
    aead::{Aead, KeyInit, OsRng},
    Aes256Gcm, Nonce,
};
use argon2::Argon2;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::error::CryptoError;

/// KDF parameters stored in the vault header for reproducibility.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KdfParams {
    pub algorithm: String,
    pub salt: String, // base64-encoded 32-byte salt
    pub m_cost: u32,
    pub t_cost: u32,
    pub p_cost: u32,
}

impl KdfParams {
    pub fn new_default() -> Self {
        let mut salt = [0u8; 32];
        rand::rngs::OsRng.fill_bytes(&mut salt);
        KdfParams {
            algorithm: "argon2id".to_string(),
            salt: base64_encode(&salt),
            m_cost: 65536, // 64 MB
            t_cost: 3,
            p_cost: 4,
        }
    }

    pub fn salt_bytes(&self) -> Result<Vec<u8>, CryptoError> {
        base64_decode(&self.salt)
            .map_err(|e| CryptoError::KeyDerivation(format!("invalid salt: {e}")))
    }
}

/// An encrypted blob: nonce + ciphertext, both base64-encoded.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedBlob {
    pub nonce: String,      // base64-encoded 12-byte nonce
    pub ciphertext: String, // base64-encoded ciphertext
}

/// The 256-bit master key derived from the user's password.
/// Zeroized on drop to prevent secret leakage.
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct MasterKey {
    key: [u8; 32],
}

impl MasterKey {
    /// Derive a master key from a password using Argon2id with the given parameters.
    pub fn derive(password: &[u8], params: &KdfParams) -> Result<Self, CryptoError> {
        let salt = params.salt_bytes()?;
        let argon2 = Argon2::new(
            argon2::Algorithm::Argon2id,
            argon2::Version::V0x13,
            argon2::Params::new(params.m_cost, params.t_cost, params.p_cost, Some(32))
                .map_err(|e| CryptoError::KeyDerivation(e.to_string()))?,
        );

        let mut key = [0u8; 32];
        argon2
            .hash_password_into(password, &salt, &mut key)
            .map_err(|e| CryptoError::KeyDerivation(e.to_string()))?;

        Ok(MasterKey { key })
    }

    /// Encrypt plaintext with AES-256-GCM. `aad` is additional authenticated data
    /// (typically the entry UUID) to prevent ciphertext substitution attacks.
    pub fn encrypt(&self, plaintext: &[u8], aad: &[u8]) -> Result<EncryptedBlob, CryptoError> {
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| CryptoError::Encryption(e.to_string()))?;

        let mut nonce_bytes = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        let payload = aes_gcm::aead::Payload {
            msg: plaintext,
            aad,
        };

        let ciphertext = cipher
            .encrypt(nonce, payload)
            .map_err(|e| CryptoError::Encryption(e.to_string()))?;

        Ok(EncryptedBlob {
            nonce: base64_encode(&nonce_bytes),
            ciphertext: base64_encode(&ciphertext),
        })
    }

    /// Decrypt an encrypted blob with AES-256-GCM.
    pub fn decrypt(&self, blob: &EncryptedBlob, aad: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| CryptoError::Encryption(e.to_string()))?;

        let nonce_bytes =
            base64_decode(&blob.nonce).map_err(|_| CryptoError::Decryption)?;
        let ciphertext =
            base64_decode(&blob.ciphertext).map_err(|_| CryptoError::Decryption)?;

        let nonce = Nonce::from_slice(&nonce_bytes);
        let payload = aes_gcm::aead::Payload {
            msg: ciphertext.as_slice(),
            aad,
        };

        cipher
            .decrypt(nonce, payload)
            .map_err(|_| CryptoError::Decryption)
    }
}

fn base64_encode(data: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(data)
}

fn base64_decode(s: &str) -> Result<Vec<u8>, base64::DecodeError> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_params() -> KdfParams {
        // Use minimal params for fast tests
        let mut salt = [0u8; 32];
        rand::rngs::OsRng.fill_bytes(&mut salt);
        KdfParams {
            algorithm: "argon2id".to_string(),
            salt: base64_encode(&salt),
            m_cost: 1024, // 1 MB for tests
            t_cost: 1,
            p_cost: 1,
        }
    }

    #[test]
    fn test_round_trip() {
        let params = test_params();
        let key = MasterKey::derive(b"test_password", &params).unwrap();
        let plaintext = b"hello, vault!";
        let aad = b"entry-id-123";

        let blob = key.encrypt(plaintext, aad).unwrap();
        let decrypted = key.decrypt(&blob, aad).unwrap();
        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn test_wrong_password() {
        let params = test_params();
        let key1 = MasterKey::derive(b"correct_password", &params).unwrap();
        let key2 = MasterKey::derive(b"wrong_password", &params).unwrap();

        let blob = key1.encrypt(b"secret data", b"aad").unwrap();
        assert!(key2.decrypt(&blob, b"aad").is_err());
    }

    #[test]
    fn test_wrong_aad() {
        let params = test_params();
        let key = MasterKey::derive(b"password", &params).unwrap();

        let blob = key.encrypt(b"secret data", b"correct-aad").unwrap();
        assert!(key.decrypt(&blob, b"wrong-aad").is_err());
    }

    #[test]
    fn test_tampered_ciphertext() {
        let params = test_params();
        let key = MasterKey::derive(b"password", &params).unwrap();

        let mut blob = key.encrypt(b"secret data", b"aad").unwrap();
        // Tamper with ciphertext
        let mut ct = base64_decode(&blob.ciphertext).unwrap();
        if let Some(byte) = ct.first_mut() {
            *byte ^= 0xff;
        }
        blob.ciphertext = base64_encode(&ct);
        assert!(key.decrypt(&blob, b"aad").is_err());
    }
}
