use crate::common::{ApiResponse, HealthResponse};
use salvo::prelude::*;
use time::OffsetDateTime;

/// 健康检查接口
/// 用于监控系统状态，验证服务是否正常运行
#[handler]
pub async fn health_check() -> String {
    let resp = HealthResponse {
        status: "UP".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        timestamp: OffsetDateTime::now_utc().unix_timestamp(),
    };
    serde_json::to_string(&ApiResponse::success(resp)).unwrap_or_default()
}

/// 根路径，API 欢迎信息
#[handler]
pub async fn index() -> &'static str {
    r#"{"name":"Ruxel API","version":"0.1.0","description":"Secure RESTful API built with Salvo Framework"}"#
}
