use crate::models::{JwtClaims, UserRole};
use salvo::http::header::{HeaderName, HeaderValue, AUTHORIZATION};
use salvo::prelude::*;

/// JWT 认证中间件
///
/// 从 Authorization 头中提取 Bearer Token，验证通过后注入 JwtClaims 到 Depot
#[handler]
pub async fn auth_middleware(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let jwt_util = crate::utils::global_jwt_util();

    let auth_header = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let token = if auth_header.starts_with("Bearer ") {
        &auth_header[7..]
    } else {
        return;
    };

    match jwt_util.validate_token(token) {
        Ok(claims) => {
            if let Ok(val) = HeaderValue::from_str(&claims.username) {
                res.headers_mut().insert(
                    HeaderName::from_static("x-auth-user"),
                    val,
                );
            }
            depot.inject(claims);
        }
        Err(e) => {
            tracing::debug!(target: "auth", error = %e, "JWT 验证失败");
        }
    }
}

/// 管理员角色检查中间件
#[handler]
pub async fn admin_only_middleware(_req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let result = depot.obtain::<JwtClaims>();

    match result {
        Ok(claims) if claims.role == UserRole::Admin => { /* 通过 */ }
        Ok(_) => {
            res.status_code(StatusCode::FORBIDDEN);
            res.render(Text::Json(
                serde_json::json!({
                    "code": 403,
                    "message": "权限不足，无法访问该资源",
                    "data": null
                }).to_string(),
            ));
        }
        Err(_) => {
            res.status_code(StatusCode::UNAUTHORIZED);
            res.render(Text::Json(
                serde_json::json!({
                    "code": 401,
                    "message": "请先登录",
                    "data": null
                }).to_string(),
            ));
        }
    }
}

/// 写入者角色检查中间件（Admin 或 User）
#[handler]
pub async fn writer_only_middleware(_req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let result = depot.obtain::<JwtClaims>();

    match result {
        Ok(claims) if claims.role == UserRole::Admin || claims.role == UserRole::User => { /* 通过 */ }
        Ok(_) => {
            res.status_code(StatusCode::FORBIDDEN);
            res.render(Text::Json(
                serde_json::json!({
                    "code": 403,
                    "message": "权限不足，无法访问该资源",
                    "data": null
                }).to_string(),
            ));
        }
        Err(_) => {
            res.status_code(StatusCode::UNAUTHORIZED);
            res.render(Text::Json(
                serde_json::json!({
                    "code": 401,
                    "message": "请先登录",
                    "data": null
                }).to_string(),
            ));
        }
    }
}
