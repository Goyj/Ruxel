use serde::{Deserialize, Serialize};
use std::env;

/// 数据库类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DatabaseType {
    Postgres,
    Mysql,
}

impl DatabaseType {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "mysql" | "mariadb" => DatabaseType::Mysql,
            _ => DatabaseType::Postgres,
        }
    }
}

/// 应用配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// 服务器监听地址
    pub server_addr: String,
    /// JWT 密钥
    pub jwt_secret: String,
    /// JWT 过期时间（秒）
    pub jwt_expiration: i64,
    /// 速率限制：每分钟最大请求数
    pub rate_limit_per_minute: u32,
    /// 请求体最大大小（字节）
    pub max_body_size: u64,
    /// 是否强制 HTTPS
    pub force_https: bool,
    /// 允许的跨域来源
    pub allowed_origins: Vec<String>,
    /// 数据库连接 URL
    pub database_url: String,
    /// 数据库类型（postgres / mysql）
    pub database_type: DatabaseType,
    /// 数据库最大连接数
    pub database_max_connections: u32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            server_addr: env::var("SERVER_ADDR").unwrap_or_else(|_| "0.0.0.0:7878".to_string()),
            jwt_secret: env::var("JWT_SECRET").unwrap_or_else(|_| "ruxel-api-secret-key-change-in-production".to_string()),
            jwt_expiration: env::var("JWT_EXPIRATION")
                .unwrap_or_else(|_| "86400".to_string())
                .parse()
                .unwrap_or(86400),
            rate_limit_per_minute: env::var("RATE_LIMIT_PER_MINUTE")
                .unwrap_or_else(|_| "120".to_string())
                .parse()
                .unwrap_or(120),
            max_body_size: env::var("MAX_BODY_SIZE")
                .unwrap_or_else(|_| "10485760".to_string()) // 10MB
                .parse()
                .unwrap_or(10_485_760),
            force_https: env::var("FORCE_HTTPS")
                .unwrap_or_else(|_| "false".to_string())
                .parse()
                .unwrap_or(false),
            allowed_origins: env::var("ALLOWED_ORIGINS")
                .unwrap_or_else(|_| "http://localhost:3000,http://localhost:5173".to_string())
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            database_url: env::var("DATABASE_URL").unwrap_or_else(|_| {
                "mysql://root:e71a5abd4e07@localhost:3306/ruxel".to_string()
            }),
            database_type: DatabaseType::from_str(
                &env::var("DATABASE_TYPE").unwrap_or_else(|_| "mysql".to_string()),
            ),
            database_max_connections: env::var("DATABASE_MAX_CONNECTIONS")
                .unwrap_or_else(|_| "10".to_string())
                .parse()
                .unwrap_or(10),
        }
    }
}

impl AppConfig {
    /// 从环境变量加载配置
    pub fn from_env() -> Self {
        Self::default()
    }
}
