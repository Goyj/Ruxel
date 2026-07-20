use crate::common::{ApiResponse, PaginatedData};
use crate::error::AppError;
use crate::models::{JwtClaims, UpdateUserRequest, UserProfile, UserRole};
use salvo::prelude::*;

// ==================== 用户列表（管理员） ====================

/// 获取用户列表（分页）
#[handler]
pub async fn list_users(req: &mut Request) -> Result<String, AppError> {
    let page: u64 = req.query("page").unwrap_or("0").parse().unwrap_or(0);
    let page_size: u64 = req.query("page_size").unwrap_or("20").parse().unwrap_or(20).min(100);

    let repo = crate::utils::global_user_repo();
    let (users, total) = repo.list(page, page_size).await?;
    let profiles: Vec<UserProfile> = users.iter().map(UserProfile::from).collect();

    Ok(serde_json::to_string(&ApiResponse::success(PaginatedData {
        items: profiles,
        total,
        page,
        page_size,
    }))?)
}

// ==================== 获取单个用户 ====================

/// 获取指定用户信息
#[handler]
pub async fn get_user(req: &mut Request, depot: &mut Depot) -> Result<String, AppError> {
    let user_id: String = req.param::<String>("id").unwrap_or_default();

    if let Ok(claims) = depot.obtain::<JwtClaims>() {
        if claims.role != UserRole::Admin && claims.sub != user_id {
            return Err(AppError::Forbidden("只允许查看自己的信息".to_string()));
        }
    }

    let repo = crate::utils::global_user_repo();
    let user = repo
        .find_by_id(&user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("用户不存在".to_string()))?;

    Ok(serde_json::to_string(&ApiResponse::success(UserProfile::from(&user)))?)
}

// ==================== 更新用户（管理员） ====================

/// 更新用户信息
#[handler]
pub async fn update_user(req: &mut Request, depot: &mut Depot) -> Result<String, AppError> {
    let user_id: String = req.param::<String>("id").unwrap_or_default();
    let payload: UpdateUserRequest = req.parse_json().await?;

    if let Ok(claims) = depot.obtain::<JwtClaims>() {
        if claims.sub == user_id {
            if payload.enabled == Some(false) {
                return Err(AppError::BadRequest("不能禁用自己的账户".to_string()));
            }
            if let Some(ref role) = payload.role {
                if role != &UserRole::Admin {
                    return Err(AppError::BadRequest("不能降级自己的管理员角色".to_string()));
                }
            }
        }
    }

    let repo = crate::utils::global_user_repo();
    let updated = repo.update(&user_id, &payload).await?;
    let profile = UserProfile::from(&updated);

    tracing::info!(target: "audit.user", user_id = %user_id, action = "update", "用户信息已更新");

    Ok(serde_json::to_string(&ApiResponse::success_msg("用户更新成功", profile))?)
}

// ==================== 删除用户（管理员） ====================

/// 删除用户
#[handler]
pub async fn delete_user(req: &mut Request, depot: &mut Depot) -> Result<String, AppError> {
    let user_id: String = req.param::<String>("id").unwrap_or_default();

    if let Ok(claims) = depot.obtain::<JwtClaims>() {
        if claims.sub == user_id {
            return Err(AppError::BadRequest("不能删除自己的账户".to_string()));
        }
    }

    let repo = crate::utils::global_user_repo();
    repo.delete(&user_id).await?;

    tracing::info!(target: "audit.user", user_id = %user_id, action = "delete", "用户已删除");

    Ok(serde_json::to_string(&ApiResponse::ok_msg("用户删除成功"))?)
}
