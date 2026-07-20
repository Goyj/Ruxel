use salvo::oapi::ToSchema;
use serde::{Deserialize, Serialize};

/// 统一 API 响应格式
/// 符合 RESTful API 最佳实践
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ApiResponse<T: Serialize> {
    /// 状态码，0 表示成功，非 0 表示错误
    pub code: i32,
    /// 响应消息
    pub message: String,
    /// 响应数据
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
}

impl<T: Serialize> ApiResponse<T> {
    /// 成功响应
    pub fn success(data: T) -> Self {
        Self {
            code: 0,
            message: "success".to_string(),
            data: Some(data),
        }
    }

    /// 成功响应（带自定义消息）
    pub fn success_msg(message: impl Into<String>, data: T) -> Self {
        Self {
            code: 0,
            message: message.into(),
            data: Some(data),
        }
    }
}

/// 分页响应数据
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PaginatedData<T: Serialize> {
    /// 数据列表
    pub items: Vec<T>,
    /// 总条数
    pub total: u64,
    /// 当前页码 (从 0 开始)
    pub page: u64,
    /// 每页条数
    pub page_size: u64,
}

/// 空响应（用于无数据返回的成功场景）
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct EmptyResponse;

impl ApiResponse<EmptyResponse> {
    /// 无数据的成功响应
    pub fn ok() -> Self {
        Self {
            code: 0,
            message: "success".to_string(),
            data: None,
        }
    }

    /// 无数据的消息响应
    pub fn ok_msg(message: impl Into<String>) -> Self {
        Self {
            code: 0,
            message: message.into(),
            data: None,
        }
    }
}

/// 登录响应
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct LoginResponse {
    /// JWT 访问令牌
    pub access_token: String,
    /// 令牌类型
    pub token_type: String,
    /// 过期时间（秒）
    pub expires_in: i64,
}

/// 健康检查响应
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct HealthResponse {
    /// 服务状态
    pub status: String,
    /// 服务版本
    pub version: String,
    /// 服务器时间
    pub timestamp: i64,
}
