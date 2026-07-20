use salvo::http::StatusCode;
use salvo::Writer;
use thiserror::Error;

use crate::common::{ApiResponse, EmptyResponse};

/// 应用错误类型
/// 统一错误定义，遵循等保要求：对外不泄露系统内部细节
#[derive(Debug, Error)]
pub enum AppError {
    /// 认证错误
    #[error("认证失败: {0}")]
    Unauthorized(String),

    /// 权限不足
    #[error("权限不足: {0}")]
    Forbidden(String),

    /// 资源未找到
    #[error("资源未找到: {0}")]
    NotFound(String),

    /// 请求参数错误
    #[error("参数错误: {0}")]
    BadRequest(String),

    /// 资源冲突（如重复创建）
    #[error("资源冲突: {0}")]
    Conflict(String),

    /// 内部服务器错误
    #[error("内部错误: {0}")]
    Internal(String),

    /// 请求过于频繁
    #[error("请求过于频繁, 请稍后重试")]
    TooManyRequests,

    /// 请求体过大
    #[error("请求体超过允许的最大大小")]
    PayloadTooLarge,

    /// JWT 相关错误
    #[error("{0}")]
    JwtError(String),

    /// 密码错误
    #[error("密码错误")]
    InvalidPassword,

    /// 用户不存在
    #[error("用户不存在")]
    UserNotFound,
}

impl AppError {
    /// 获取对应的 HTTP 状态码
    pub fn status_code(&self) -> StatusCode {
        match self {
            AppError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            AppError::Forbidden(_) => StatusCode::FORBIDDEN,
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::Conflict(_) => StatusCode::CONFLICT,
            AppError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::TooManyRequests => StatusCode::TOO_MANY_REQUESTS,
            AppError::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            AppError::JwtError(_) => StatusCode::UNAUTHORIZED,
            AppError::InvalidPassword => StatusCode::BAD_REQUEST,
            AppError::UserNotFound => StatusCode::NOT_FOUND,
        }
    }
}

impl From<salvo::http::ParseError> for AppError {
    fn from(e: salvo::http::ParseError) -> Self {
        AppError::BadRequest(format!("请求参数解析失败: {e}"))
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        AppError::Internal(format!("数据序列化失败: {e}"))
    }
}

/// 实现 Writer trait，使 AppError 可以作为 Handler 的返回类型
#[salvo::async_trait]
impl Writer for AppError {
    async fn write(self, _req: &mut salvo::Request, _depot: &mut salvo::Depot, res: &mut salvo::Response) {
        let status = self.status_code();

        // 等保要求：不暴露内部错误细节，仅返回通用消息
        let external_msg = match &self {
            AppError::Internal(_) => "内部服务器错误，请稍后重试".to_string(),
            AppError::NotFound(_) => "请求的资源不存在".to_string(),
            other => other.to_string(),
        };

        let body = ApiResponse::<EmptyResponse> {
            code: 1,
            message: external_msg,
            data: None,
        };

        res.status_code(status);
        res.render(salvo::writing::Json(body));
    }
}
