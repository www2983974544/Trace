use sha2::{Digest, Sha256};

pub const MIN_PASSWORD_LEN: usize = 4;
const PBKDF2_ITERATIONS: u32 = 100_000;
const SALT_LEN: usize = 16;
const HASH_PREFIX: &str = "pbkdf2_sha256";

fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    const BLOCK_SIZE: usize = 64;
    let mut key_block = [0u8; BLOCK_SIZE];
    if key.len() > BLOCK_SIZE {
        let hashed = Sha256::digest(key);
        key_block[..32].copy_from_slice(&hashed);
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }

    let mut o_pad = [0x5cu8; BLOCK_SIZE];
    let mut i_pad = [0x36u8; BLOCK_SIZE];
    for i in 0..BLOCK_SIZE {
        o_pad[i] ^= key_block[i];
        i_pad[i] ^= key_block[i];
    }

    let mut inner = Sha256::new();
    inner.update(i_pad);
    inner.update(data);
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(o_pad);
    outer.update(inner_hash);
    let outer_hash = outer.finalize();

    let mut out = [0u8; 32];
    out.copy_from_slice(&outer_hash);
    out
}

fn pbkdf2_hmac_sha256(password: &[u8], salt: &[u8], iterations: u32) -> [u8; 32] {
    let mut block_input = Vec::with_capacity(salt.len() + 4);
    block_input.extend_from_slice(salt);
    block_input.extend_from_slice(&1u32.to_be_bytes());

    let mut u = hmac_sha256(password, &block_input);
    let mut result = u;
    for _ in 1..iterations {
        u = hmac_sha256(password, &u);
        for (dst, src) in result.iter_mut().zip(u.iter()) {
            *dst ^= *src;
        }
    }
    result
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn decode_hex(hex: &str) -> Option<Vec<u8>> {
    let bytes = hex.as_bytes();
    if bytes.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.chunks_exact(2) {
        let hi = hex_val(pair[0])?;
        let lo = hex_val(pair[1])?;
        out.push((hi << 4) | lo);
    }
    Some(out)
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub fn hash_password(password: &str) -> Result<String, String> {
    if password.chars().count() < MIN_PASSWORD_LEN {
        return Err(format!("密码长度至少需要 {MIN_PASSWORD_LEN} 位"));
    }

    let mut salt = [0u8; SALT_LEN];
    getrandom::getrandom(&mut salt)
        .map_err(|e| format!("生成安全随机盐失败：{e}"))?;

    let derived = pbkdf2_hmac_sha256(password.as_bytes(), &salt, PBKDF2_ITERATIONS);
    Ok(format!(
        "{HASH_PREFIX}${PBKDF2_ITERATIONS}${}${}",
        encode_hex(&salt),
        encode_hex(&derived)
    ))
}

pub fn verify_password(password: &str, encoded: &str) -> bool {
    let mut parts = encoded.split('$');
    let Some(algo) = parts.next() else {
        return false;
    };
    let Some(iter_str) = parts.next() else {
        return false;
    };
    let Some(salt_hex) = parts.next() else {
        return false;
    };
    let Some(hash_hex) = parts.next() else {
        return false;
    };
    if parts.next().is_some() || algo != HASH_PREFIX {
        return false;
    }

    let Ok(iterations) = iter_str.parse::<u32>() else {
        return false;
    };
    if iterations == 0 || iterations > 1_000_000 {
        return false;
    }

    let Some(salt) = decode_hex(salt_hex) else {
        return false;
    };
    let Some(expected) = decode_hex(hash_hex) else {
        return false;
    };
    if salt.is_empty() || expected.len() != 32 {
        return false;
    }

    let actual = pbkdf2_hmac_sha256(password.as_bytes(), &salt, iterations);
    constant_time_eq(&actual, &expected)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_and_verifies_ascii_unicode_and_symbols() {
        for pw in ["1234", "Trace#2026!", "密码测试-01"] {
            let encoded = hash_password(pw).unwrap();
            assert!(encoded.starts_with("pbkdf2_sha256$100000$"));
            assert!(verify_password(pw, &encoded));
            assert!(!verify_password("wrong-pass", &encoded));
        }
    }

    #[test]
    fn uses_unique_random_salt_each_time() {
        let h1 = hash_password("same-secret").unwrap();
        let h2 = hash_password("same-secret").unwrap();
        assert_ne!(h1, h2);
        assert!(verify_password("same-secret", &h1));
        assert!(verify_password("same-secret", &h2));
    }

    #[test]
    fn rejects_short_passwords_and_malformed_hashes() {
        assert!(hash_password("").is_err());
        assert!(hash_password("123").is_err());
        assert!(!verify_password("1234", ""));
        assert!(!verify_password("1234", "plain$1$ab$cd"));
        assert!(!verify_password("1234", "pbkdf2_sha256$0$aa$bb"));
        assert!(!verify_password("1234", "pbkdf2_sha256$10$zzzz$00"));
    }
}
