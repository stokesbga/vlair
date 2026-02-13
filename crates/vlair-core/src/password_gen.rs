use rand::Rng;

const UPPERCASE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWERCASE: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
const DIGITS: &[u8] = b"0123456789";
const SYMBOLS: &[u8] = b"!@#$%^&*()-_=+[]{};:',.<>?/|~`";
const AMBIGUOUS: &[u8] = b"0O1lI";

#[derive(Debug, Clone)]
pub struct PasswordGenConfig {
    pub length: usize,
    pub uppercase: bool,
    pub lowercase: bool,
    pub digits: bool,
    pub symbols: bool,
    pub exclude_ambiguous: bool,
}

impl Default for PasswordGenConfig {
    fn default() -> Self {
        PasswordGenConfig {
            length: 20,
            uppercase: true,
            lowercase: true,
            digits: true,
            symbols: true,
            exclude_ambiguous: false,
        }
    }
}

pub fn generate_password(config: &PasswordGenConfig) -> String {
    let mut charset = Vec::new();

    if config.uppercase {
        charset.extend_from_slice(UPPERCASE);
    }
    if config.lowercase {
        charset.extend_from_slice(LOWERCASE);
    }
    if config.digits {
        charset.extend_from_slice(DIGITS);
    }
    if config.symbols {
        charset.extend_from_slice(SYMBOLS);
    }

    if config.exclude_ambiguous {
        charset.retain(|c| !AMBIGUOUS.contains(c));
    }

    if charset.is_empty() {
        // Fallback: use lowercase + digits if nothing selected
        charset.extend_from_slice(LOWERCASE);
        charset.extend_from_slice(DIGITS);
    }

    let mut rng = rand::thread_rng();
    let password: String = (0..config.length)
        .map(|_| {
            let idx = rng.gen_range(0..charset.len());
            charset[idx] as char
        })
        .collect();

    password
}

/// Estimate password strength on a 0-4 scale.
/// 0 = very weak, 1 = weak, 2 = fair, 3 = strong, 4 = very strong
pub fn estimate_strength(password: &str) -> u8 {
    let len = password.len();
    let has_upper = password.chars().any(|c| c.is_ascii_uppercase());
    let has_lower = password.chars().any(|c| c.is_ascii_lowercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_symbol = password.chars().any(|c| !c.is_alphanumeric());

    let char_classes = [has_upper, has_lower, has_digit, has_symbol]
        .iter()
        .filter(|&&b| b)
        .count();

    if len < 6 {
        return 0;
    }
    if len < 8 {
        return 1;
    }

    match (len, char_classes) {
        (_, 1) => 1,
        (8..=11, 2) => 2,
        (8..=11, 3..) => 3,
        (12..=15, 2) => 3,
        (12..=15, 3..) => 4,
        (16.., 2..) => 4,
        _ => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_default() {
        let config = PasswordGenConfig::default();
        let pw = generate_password(&config);
        assert_eq!(pw.len(), 20);
    }

    #[test]
    fn test_generate_digits_only() {
        let config = PasswordGenConfig {
            length: 10,
            uppercase: false,
            lowercase: false,
            digits: true,
            symbols: false,
            exclude_ambiguous: false,
        };
        let pw = generate_password(&config);
        assert_eq!(pw.len(), 10);
        assert!(pw.chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn test_exclude_ambiguous() {
        let config = PasswordGenConfig {
            length: 1000,
            uppercase: true,
            lowercase: true,
            digits: true,
            symbols: false,
            exclude_ambiguous: true,
        };
        let pw = generate_password(&config);
        assert!(!pw.contains('0'));
        assert!(!pw.contains('O'));
        assert!(!pw.contains('1'));
        assert!(!pw.contains('l'));
        assert!(!pw.contains('I'));
    }

    #[test]
    fn test_strength() {
        assert_eq!(estimate_strength("abc"), 0);
        assert_eq!(estimate_strength("abcdefg"), 1);
        assert!(estimate_strength("Abcdef1!asdfqwer") >= 3);
    }
}
