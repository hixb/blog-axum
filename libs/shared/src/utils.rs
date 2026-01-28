use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use bcrypt::{hash, verify, DEFAULT_COST};
use std::cmp::max;

/// Hash password using bcrypt (for backward compatibility)
pub fn hash_password_bcrypt(password: &str) -> Result<String, bcrypt::BcryptError> {
    hash(password, DEFAULT_COST)
}

/// Verify password against bcrypt hash
pub fn verify_password_bcrypt(password: &str, hash: &str) -> Result<bool, bcrypt::BcryptError> {
    verify(password, hash)
}

/// Hash password using Argon2 (recommended for new implementations)
pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2.hash_password(password.as_bytes(), &salt)?;

    Ok(password_hash.to_string())
}

/// Verify password against Argon2 hash
pub fn verify_password(password: &str, hash: &str) -> Result<bool, argon2::password_hash::Error> {
    let parsed_hash = PasswordHash::new(hash)?;
    let argon2 = Argon2::default();

    Ok(argon2
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok())
}

/// Generate URL-friendly slug from title
pub fn slugify(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            c if c.is_alphanumeric() => c,
            c if c.is_whitespace() => '-',
            _ => '_',
        })
        .collect::<String>()
        .split("-")
        .filter(|s| !s.is_empty())
        .collect::<Vec<&str>>()
        .join("-")
}

/// Truncate text to specified length with ellipsis
pub fn truncate(text: &str, max_length: usize) -> String {
    if text.len() <= max_length {
        text.to_string()
    } else {
        format!("{}...", &text[..max_length.saturating_sub(3)])
    }
}

/// Extract excerpt from content (first paragraph or N characters)
pub fn extract_excerpt(content: &str, max_length: usize) -> String {
    let first_para = content.split("\n\n").next().unwrap_or(content);

    truncate(first_para, max_length)
}

/// Calculate reading time in minutes
pub fn calculate_reading_time(content: &str) -> u32 {
    const WORDS_PRE_MINUTE: u32 = 200;
    let word_count = content.split_whitespace().count() as u32;

    (word_count / WORDS_PRE_MINUTE).max(1)
}

/// Sanitize HTML content (basic implementation)
pub fn sanitize_html(html: &str) -> String {
    // Basic HTML sanitization - in production, use a proper library like ammonia
    html.replace("<script", "&lt;script")
        .replace("</script>", "&lt;/script&gt;")
        .replace("javascript:", "")
        .replace("onerror=", "")
        .replace("onclick=", "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slugify() {
        assert_eq!(slugify("Hello World"), "hello-world");
        assert_eq!(slugify("Rust Programming!"), "rust-programming_");
        assert_eq!(slugify("  Multiple   Spaces  "), "multiple-spaces");
    }

    #[test]
    fn test_truncate() {
        assert_eq!(truncate("Hello", 10), "Hello");
        assert_eq!(truncate("Hello World", 8), "Hello...");
    }

    #[test]
    fn test_password_hashing() {
        let password = "test123456";
        let hash = hash_password(password).unwrap();

        assert!(verify_password(password, &hash).unwrap());
        assert!(!verify_password("wrongpassword", &hash).unwrap());
    }

    #[test]
    fn test_reading_time() {
        let content = "word ".repeat(400);
        assert_eq!(calculate_reading_time(&content), 2);
    }
}
