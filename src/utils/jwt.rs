use crate::config::AppConfig;
use crate::error::AppError;
use crate::models::JwtClaims;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use std::sync::Arc;

/// JWT 工具
pub struct JwtUtil {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    expiration: i64,
}

impl JwtUtil {
    /// 创建 JWT 工具实例
    pub fn new(config: &AppConfig) -> Self {
        let secret = config.jwt_secret.as_bytes();
        Self {
            encoding_key: EncodingKey::from_secret(secret),
            decoding_key: DecodingKey::from_secret(secret),
            expiration: config.jwt_expiration,
        }
    }

    /// 生成 JWT Token
    pub fn generate_token(&self, claims: JwtClaims) -> Result<String, AppError> {
        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| AppError::JwtError(format!("生成令牌失败: {e}")))
    }

    /// 验证并解析 JWT Token
    pub fn validate_token(&self, token: &str) -> Result<JwtClaims, AppError> {
        let token_data = decode::<JwtClaims>(
            token,
            &self.decoding_key,
            &Validation::default(),
        )
        .map_err(|e| {
            let msg = match e.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => "令牌已过期".to_string(),
                jsonwebtoken::errors::ErrorKind::InvalidToken => "无效的令牌".to_string(),
                _ => format!("令牌验证失败: {e}"),
            };
            AppError::Unauthorized(msg)
        })?;
        Ok(token_data.claims)
    }

    /// 获取过期时间配置
    pub fn expiration(&self) -> i64 {
        self.expiration
    }
}

/// 通过 Arc 共享的 JWT 工具
pub type SharedJwtUtil = Arc<JwtUtil>;
