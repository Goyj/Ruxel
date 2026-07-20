pub mod jwt;
pub mod password;

use crate::db::user_repo::UserRepository;
use crate::utils::jwt::SharedJwtUtil;
use std::sync::OnceLock;

/// 全局用户仓库（数据库实现）
static GLOBAL_USER_REPO: OnceLock<UserRepository> = OnceLock::new();
/// 全局 JWT 工具实例
static GLOBAL_JWT_UTIL: OnceLock<SharedJwtUtil> = OnceLock::new();

/// 初始化全局应用状态（由 main.rs 调用）
pub fn init_app_state(user_repo: UserRepository, jwt_util: SharedJwtUtil) {
    GLOBAL_USER_REPO
        .set(user_repo)
        .unwrap_or_else(|_| panic!("UserRepository 已初始化"));
    GLOBAL_JWT_UTIL
        .set(jwt_util)
        .unwrap_or_else(|_| panic!("JwtUtil 已初始化"));
}

/// 获取全局用户仓库（异步数据库操作）
pub fn global_user_repo() -> &'static UserRepository {
    GLOBAL_USER_REPO
        .get()
        .expect("UserRepository 未初始化，请先调用 init_app_state()")
}

/// 获取全局 JWT 工具
pub fn global_jwt_util() -> &'static SharedJwtUtil {
    GLOBAL_JWT_UTIL
        .get()
        .expect("JwtUtil 未初始化，请先调用 init_app_state()")
}
