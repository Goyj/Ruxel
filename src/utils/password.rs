use crate::error::AppError;
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};

/// 密码哈希工具（使用 Argon2id 算法）
/// 符合等保三级密码安全要求
pub struct PasswordUtil;

impl PasswordUtil {
    /// 对密码进行哈希处理
    pub fn hash(password: &str) -> Result<String, AppError> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| AppError::Internal(format!("密码哈希失败: {e}")))?;
        Ok(hash.to_string())
    }

    /// 验证密码
    pub fn verify(password: &str, hash: &str) -> Result<bool, AppError> {
        let parsed_hash = PasswordHash::new(hash)
            .map_err(|e| AppError::Internal(format!("密码哈希解析失败: {e}")))?;

        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok())
    }

    /// 验证密码复杂度（等保要求）
    /// - 长度至少 8 位
    /// - 至少包含一个大写字母
    /// - 至少包含一个小写字母
    /// - 至少包含一个数字
    pub fn validate_strength(password: &str) -> Result<(), AppError> {
        if password.len() < 8 {
            return Err(AppError::BadRequest("密码长度至少为8位".to_string()));
        }
        if password.len() > 128 {
            return Err(AppError::BadRequest("密码长度不能超过128位".to_string()));
        }
        let has_uppercase = password.chars().any(|c| c.is_uppercase());
        let has_lowercase = password.chars().any(|c| c.is_lowercase());
        let has_digit = password.chars().any(|c| c.is_ascii_digit());

        if !has_uppercase || !has_lowercase || !has_digit {
            return Err(AppError::BadRequest(
                "密码必须包含大写字母、小写字母和数字".to_string(),
            ));
        }
        Ok(())
    }

    /// 验证用户名格式（等保要求：防止注入）
    pub fn validate_username(username: &str) -> Result<(), AppError> {
        if username.len() < 3 || username.len() > 32 {
            return Err(AppError::BadRequest("用户名长度需在3-32位之间".to_string()));
        }
        if !username
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(AppError::BadRequest(
                "用户名仅允许字母、数字和下划线".to_string(),
            ));
        }
        Ok(())
    }

    /// 验证邮箱格式
    pub fn validate_email(email: &str) -> Result<(), AppError> {
        if email.is_empty() || email.len() > 256 {
            return Err(AppError::BadRequest("邮箱地址无效".to_string()));
        }
        if !email.contains('@') || !email.contains('.') {
            return Err(AppError::BadRequest("邮箱地址格式不正确".to_string()));
        }
        Ok(())
    }
}
