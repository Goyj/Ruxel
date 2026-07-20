use crate::common::{ApiResponse, LoginResponse};
use crate::error::AppError;
use crate::models::{ChangePasswordRequest, JwtClaims, LoginRequest, RegisterRequest, User, UserProfile, UserRole};
use crate::utils::password::PasswordUtil;
use salvo::prelude::*;
use time::OffsetDateTime;
use uuid::Uuid;

// ==================== 用户注册 ====================

/// 用户注册
#[handler]
pub async fn register(req: &mut Request) -> Result<String, AppError> {
    let payload: RegisterRequest = req.parse_json().await?;

    PasswordUtil::validate_username(&payload.username)?;
    PasswordUtil::validate_email(&payload.email)?;
    PasswordUtil::validate_strength(&payload.password)?;

    let repo = crate::utils::global_user_repo();
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let password_hash = PasswordUtil::hash(&payload.password)?;

    let user = User {
        id: Uuid::new_v4().to_string(),
        username: payload.username.clone(),
        password_hash,
        email: payload.email,
        role: UserRole::Viewer,
        enabled: true,
        created_at: now,
        updated_at: now,
    };

    let created = repo.create(&user).await?;
    let profile = UserProfile::from(&created);

    tracing::info!(target: "audit.user", username = %profile.username, action = "register", "新用户注册成功");

    Ok(serde_json::to_string(&ApiResponse::success_msg("注册成功", profile))?)
}

// ==================== 用户登录 ====================

/// 用户登录
#[handler]
pub async fn login(req: &mut Request) -> Result<String, AppError> {
    let payload: LoginRequest = req.parse_json().await?;

    let repo = crate::utils::global_user_repo();
    let jwt_util = crate::utils::global_jwt_util();

    let user = repo
        .find_by_username(&payload.username)
        .await?
        .ok_or_else(|| AppError::Unauthorized("用户名或密码错误".to_string()))?;

    if !user.enabled {
        return Err(AppError::Unauthorized("账户已被禁用，请联系管理员".to_string()));
    }

    let valid = PasswordUtil::verify(&payload.password, &user.password_hash)?;
    if !valid {
        tracing::warn!(target: "audit.login", username = %payload.username, "登录失败：密码错误");
        return Err(AppError::Unauthorized("用户名或密码错误".to_string()));
    }

    let now = OffsetDateTime::now_utc();
    let claims = JwtClaims {
        sub: user.id.clone(),
        username: user.username.clone(),
        role: user.role.clone(),
        exp: (now + time::Duration::seconds(jwt_util.expiration())).unix_timestamp(),
        iat: now.unix_timestamp(),
    };

    let token = jwt_util.generate_token(claims)?;

    tracing::info!(target: "audit.login", username = %user.username, role = ?user.role, "用户登录成功");

    let resp = LoginResponse {
        access_token: token,
        token_type: "Bearer".to_string(),
        expires_in: jwt_util.expiration(),
    };
    Ok(serde_json::to_string(&ApiResponse::success(resp))?)
}

// ==================== 获取当前用户信息 ====================

/// 获取当前用户信息
#[handler]
pub async fn me(_req: &mut Request, depot: &mut Depot) -> Result<String, AppError> {
    let claims = depot
        .obtain::<JwtClaims>()
        .map_err(|_| AppError::Unauthorized("请先登录".to_string()))?;

    let repo = crate::utils::global_user_repo();
    let user = repo
        .find_by_id(&claims.sub)
        .await?
        .ok_or_else(|| AppError::NotFound("用户不存在".to_string()))?;

    Ok(serde_json::to_string(&ApiResponse::success(UserProfile::from(&user)))?)
}

// ==================== 修改密码 ====================

/// 修改当前用户密码
#[handler]
pub async fn change_password(req: &mut Request, depot: &mut Depot) -> Result<String, AppError> {
    let payload: ChangePasswordRequest = req.parse_json().await?;
    let claims = depot
        .obtain::<JwtClaims>()
        .map_err(|_| AppError::Unauthorized("请先登录".to_string()))?;

    let repo = crate::utils::global_user_repo();
    let user = repo
        .find_by_id(&claims.sub)
        .await?
        .ok_or_else(|| AppError::NotFound("用户不存在".to_string()))?;

    let valid = PasswordUtil::verify(&payload.old_password, &user.password_hash)?;
    if !valid {
        return Err(AppError::BadRequest("旧密码错误".to_string()));
    }

    PasswordUtil::validate_strength(&payload.new_password)?;

    if payload.old_password == payload.new_password {
        return Err(AppError::BadRequest("新密码不能与旧密码相同".to_string()));
    }

    let new_hash = PasswordUtil::hash(&payload.new_password)?;
    repo.change_password(&claims.sub, &new_hash).await?;

    tracing::info!(target: "audit.user", username = %claims.username, action = "change_password", "密码修改成功");

    Ok(serde_json::to_string(&ApiResponse::ok_msg("密码修改成功"))?)
}
