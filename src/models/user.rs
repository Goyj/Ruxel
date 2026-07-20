use salvo::oapi::ToSchema;
use serde::{Deserialize, Serialize};

/// 用户角色（等保要求：基于角色的访问控制 RBAC）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum UserRole {
    /// 超级管理员
    Admin,
    /// 普通用户
    User,
    /// 只读用户
    Viewer,
}

impl UserRole {
    /// 是否为管理员
    pub fn is_admin(&self) -> bool {
        matches!(self, UserRole::Admin)
    }

    /// 检查是否拥有写入权限
    pub fn can_write(&self) -> bool {
        matches!(self, UserRole::Admin | UserRole::User)
    }
}

/// 用户信息（内部存储）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    /// 用户唯一标识
    pub id: String,
    /// 用户名
    pub username: String,
    /// 密码哈希（使用 Argon2 加密）
    pub password_hash: String,
    /// 邮箱
    pub email: String,
    /// 用户角色
    pub role: UserRole,
    /// 账号是否启用
    pub enabled: bool,
    /// 创建时间
    pub created_at: i64,
    /// 更新时间
    pub updated_at: i64,
}

/// 注册请求
#[derive(Debug, Deserialize, ToSchema)]
pub struct RegisterRequest {
    /// 用户名（3-32字符，仅允许字母数字下划线）
    #[salvo(schema(min_length = 3, max_length = 32, pattern = r"^[a-zA-Z0-9_]+$"))]
    pub username: String,
    /// 密码（8-128字符，需包含大小写字母和数字）
    #[salvo(schema(min_length = 8, max_length = 128))]
    pub password: String,
    /// 邮箱
    pub email: String,
}

/// 登录请求
#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    /// 用户名
    pub username: String,
    /// 密码
    pub password: String,
}

/// 修改密码请求
#[derive(Debug, Deserialize, ToSchema)]
pub struct ChangePasswordRequest {
    /// 旧密码
    pub old_password: String,
    /// 新密码（8-128字符）
    #[salvo(schema(min_length = 8, max_length = 128))]
    pub new_password: String,
}

/// 更新用户信息请求（管理员操作）
#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateUserRequest {
    /// 邮箱
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// 用户角色
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<UserRole>,
    /// 是否启用
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

/// 公开的用户信息（不包含密码等敏感字段）
#[derive(Debug, Serialize, ToSchema)]
pub struct UserProfile {
    /// 用户 ID
    pub id: String,
    /// 用户名
    pub username: String,
    /// 邮箱
    pub email: String,
    /// 用户角色
    pub role: UserRole,
    /// 是否启用
    pub enabled: bool,
    /// 创建时间
    pub created_at: i64,
    /// 更新时间
    pub updated_at: i64,
}

impl From<&User> for UserProfile {
    fn from(u: &User) -> Self {
        Self {
            id: u.id.clone(),
            username: u.username.clone(),
            email: u.email.clone(),
            role: u.role.clone(),
            enabled: u.enabled,
            created_at: u.created_at,
            updated_at: u.updated_at,
        }
    }
}

/// JWT Claims
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwtClaims {
    /// 用户 ID
    pub sub: String,
    /// 用户名
    pub username: String,
    /// 用户角色
    pub role: UserRole,
    /// 过期时间
    pub exp: i64,
    /// 签发时间
    pub iat: i64,
}
