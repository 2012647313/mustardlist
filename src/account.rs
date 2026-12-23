//! 本机账户安全模块：负责用户名与密码的输入校验，
//! 以及基于 Argon2 的密码哈希生成与校验。
//! 账户只保存在本地 SQLite 中，本模块不接触界面与数据库连接。

use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};
use thiserror::Error;

/// 用户名允许的最大字符数。
pub const MAX_USERNAME_CHARS: usize = 32;
/// 密码允许的最小字符数。
pub const MIN_PASSWORD_CHARS: usize = 8;
/// 密码允许的最大字节数，避免超长输入拖慢哈希计算。
pub const MAX_PASSWORD_BYTES: usize = 128;

/// 账户输入校验与密码哈希过程中可能出现的错误。
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AccountError {
    #[error("Username cannot be empty")]
    EmptyUsername,
    #[error("Username is too long")]
    UsernameTooLong,
    #[error("Username contains control characters")]
    InvalidUsername,
    #[error("Password must be at least 8 characters")]
    PasswordTooShort,
    #[error("Password is too long")]
    PasswordTooLong,
    #[error("Passwords do not match")]
    PasswordMismatch,
    #[error("Password hashing failed")]
    Hash,
}

/// 校验并规范化用户名：去除首尾空白，限制长度并拒绝控制字符。
///
/// 返回去除首尾空白后的用户名，供创建账户时落库。
pub fn validate_username(username: &str) -> Result<String, AccountError> {
    let trimmed = username.trim();
    if trimmed.is_empty() {
        return Err(AccountError::EmptyUsername);
    }
    if trimmed.chars().count() > MAX_USERNAME_CHARS {
        return Err(AccountError::UsernameTooLong);
    }
    if trimmed.chars().any(char::is_control) {
        return Err(AccountError::InvalidUsername);
    }
    Ok(trimmed.to_owned())
}

/// 校验密码长度：按字符数限制下限、按字节数限制上限。
pub fn validate_password(password: &str) -> Result<(), AccountError> {
    if password.len() > MAX_PASSWORD_BYTES {
        return Err(AccountError::PasswordTooLong);
    }
    if password.chars().count() < MIN_PASSWORD_CHARS {
        return Err(AccountError::PasswordTooShort);
    }
    Ok(())
}

/// 生成 Argon2 PHC 格式的密码哈希字符串（每次使用新的随机盐）。
///
/// 使用 argon2 crate 的默认参数（Argon2id），只返回哈希字符串，不保存明文密码。
pub fn hash_password(password: &str) -> Result<String, AccountError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|_| AccountError::Hash)
}

/// 校验明文密码与已存储的 PHC 哈希是否匹配。
///
/// 哈希格式损坏或内容不合法时直接返回 `false`，不向调用方暴露细节。
pub fn verify_password(password: &str, stored_hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(stored_hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

/// 创建账户前的整体校验：校验用户名、密码与确认密码，
/// 校验通过后返回规范化用户名与密码哈希，任一环节失败都不返回部分结果。
pub fn prepare_new_account(
    username: &str,
    password: &str,
    confirmation: &str,
) -> Result<(String, String), AccountError> {
    let username = validate_username(username)?;
    validate_password(password)?;
    if password != confirmation {
        return Err(AccountError::PasswordMismatch);
    }
    let password_hash = hash_password(password)?;
    Ok((username, password_hash))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashed_password_verifies_only_for_the_original_secret() {
        let hash = hash_password("correct horse battery").expect("hash is generated");

        assert!(verify_password("correct horse battery", &hash));
        assert!(!verify_password("wrong password", &hash));
        assert!(!verify_password("correct horse battery", "not-a-phc-hash"));
    }

    #[test]
    fn same_password_produces_different_hashes() {
        let first = hash_password("same-secret-123").expect("hash is generated");
        let second = hash_password("same-secret-123").expect("hash is generated");

        assert_ne!(first, second);
    }

    #[test]
    fn username_and_password_rules_are_enforced() {
        assert_eq!(validate_username("  Alice  ").as_deref(), Ok("Alice"));
        assert_eq!(validate_username("   "), Err(AccountError::EmptyUsername));
        assert_eq!(
            validate_username("a".repeat(MAX_USERNAME_CHARS + 1).as_str()),
            Err(AccountError::UsernameTooLong)
        );
        assert_eq!(
            validate_username("bad\nname"),
            Err(AccountError::InvalidUsername)
        );
        assert_eq!(
            validate_password("short"),
            Err(AccountError::PasswordTooShort)
        );
        assert_eq!(
            validate_password("a".repeat(MAX_PASSWORD_BYTES + 1).as_str()),
            Err(AccountError::PasswordTooLong)
        );
        assert_eq!(validate_password("long-enough"), Ok(()));
    }

    #[test]
    fn prepare_new_account_rejects_mismatched_confirmation() {
        assert_eq!(
            prepare_new_account("Alice", "password-one", "password-two"),
            Err(AccountError::PasswordMismatch)
        );
    }
}
