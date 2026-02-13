use hmac::{Hmac, Mac};
use sha1::Sha1;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::TotpError;

type HmacSha1 = Hmac<Sha1>;

/// Generate a TOTP code from a base32-encoded secret.
/// Returns the 6-digit code as a string.
pub fn generate_totp(secret_base32: &str) -> Result<String, TotpError> {
    let (code, _) = generate_totp_with_remaining(secret_base32)?;
    Ok(code)
}

/// Generate a TOTP code and return the seconds remaining until it expires.
pub fn generate_totp_with_remaining(secret_base32: &str) -> Result<(String, u32), TotpError> {
    let secret = base32::decode(base32::Alphabet::Rfc4648 { padding: false }, secret_base32)
        .or_else(|| base32::decode(base32::Alphabet::Rfc4648 { padding: true }, secret_base32))
        .ok_or(TotpError::InvalidSecret)?;

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock before unix epoch");

    let time_step = 30u64;
    let counter = now.as_secs() / time_step;
    let remaining = time_step - (now.as_secs() % time_step);

    let code = hotp(&secret, counter)?;
    Ok((code, remaining as u32))
}

fn hotp(secret: &[u8], counter: u64) -> Result<String, TotpError> {
    let mut mac =
        HmacSha1::new_from_slice(secret).map_err(|_| TotpError::InvalidSecret)?;
    mac.update(&counter.to_be_bytes());
    let result = mac.finalize().into_bytes();

    let offset = (result[19] & 0x0f) as usize;
    let code = ((result[offset] as u32 & 0x7f) << 24)
        | ((result[offset + 1] as u32) << 16)
        | ((result[offset + 2] as u32) << 8)
        | (result[offset + 3] as u32);

    let code = code % 1_000_000;
    Ok(format!("{code:06}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hotp_rfc() {
        // RFC 4226 test vector: secret = "12345678901234567890", counter = 0
        // Expected: 755224
        let secret = b"12345678901234567890";
        let code = hotp(secret, 0).unwrap();
        assert_eq!(code, "755224");
    }

    #[test]
    fn test_generate_totp_valid() {
        // Just verify it returns a 6-digit string without error
        let secret = "JBSWY3DPEHPK3PXP"; // base32 of "Hello!"
        let result = generate_totp(secret);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 6);
    }

    #[test]
    fn test_invalid_secret() {
        let result = generate_totp("!!!invalid!!!");
        assert!(result.is_err());
    }
}
