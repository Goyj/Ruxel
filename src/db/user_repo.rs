use crate::db::DbPool;
use crate::error::AppError;
use crate::models::{UpdateUserRequest, User, UserRole};

/// 数据库用户仓库 — 替换原内存 UserStore
#[derive(Clone)]
pub struct UserRepository {
    pool: DbPool,
}

impl UserRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &DbPool {
        &self.pool
    }

    // ========== 查询方法 ==========

    /// 通过用户名查找用户
    pub async fn find_by_username(&self, username: &str) -> Result<Option<User>, AppError> {
        match &self.pool {
            DbPool::Postgres(pool) => {
                let row = sqlx::query(
                    "SELECT id, username, password_hash, email, role, enabled, created_at, updated_at \
                     FROM users WHERE username = $1",
                )
                .bind(username)
                .fetch_optional(pool)
                .await
                .map_err(|e| AppError::Internal(format!("数据库查询失败: {e}")))?;

                Ok(row.map(|r| self.row_to_user_pg(&r)))
            }
            DbPool::Mysql(pool) => {
                let row = sqlx::query(
                    "SELECT id, username, password_hash, email, role, enabled, created_at, updated_at \
                     FROM users WHERE username = ?",
                )
                .bind(username)
                .fetch_optional(pool)
                .await
                .map_err(|e| AppError::Internal(format!("数据库查询失败: {e}")))?;

                Ok(row.map(|r| self.row_to_user_mysql(&r)))
            }
        }
    }

    /// 通过 ID 查找用户
    pub async fn find_by_id(&self, id: &str) -> Result<Option<User>, AppError> {
        match &self.pool {
            DbPool::Postgres(pool) => {
                let row = sqlx::query(
                    "SELECT id, username, password_hash, email, role, enabled, created_at, updated_at \
                     FROM users WHERE id = $1",
                )
                .bind(id)
                .fetch_optional(pool)
                .await
                .map_err(|e| AppError::Internal(format!("数据库查询失败: {e}")))?;

                Ok(row.map(|r| self.row_to_user_pg(&r)))
            }
            DbPool::Mysql(pool) => {
                let row = sqlx::query(
                    "SELECT id, username, password_hash, email, role, enabled, created_at, updated_at \
                     FROM users WHERE id = ?",
                )
                .bind(id)
                .fetch_optional(pool)
                .await
                .map_err(|e| AppError::Internal(format!("数据库查询失败: {e}")))?;

                Ok(row.map(|r| self.row_to_user_mysql(&r)))
            }
        }
    }

    /// 检查用户名是否已存在
    pub async fn username_exists(&self, username: &str) -> Result<bool, AppError> {
        match &self.pool {
            DbPool::Postgres(pool) => {
                let row = sqlx::query("SELECT 1 as cnt FROM users WHERE username = $1")
                    .bind(username)
                    .fetch_optional(pool)
                    .await
                    .map_err(|e| AppError::Internal(format!("数据库查询失败: {e}")))?;
                Ok(row.is_some())
            }
            DbPool::Mysql(pool) => {
                let row = sqlx::query("SELECT 1 as cnt FROM users WHERE username = ?")
                    .bind(username)
                    .fetch_optional(pool)
                    .await
                    .map_err(|e| AppError::Internal(format!("数据库查询失败: {e}")))?;
                Ok(row.is_some())
            }
        }
    }

    /// 检查邮箱是否已存在
    pub async fn email_exists(&self, email: &str) -> Result<bool, AppError> {
        match &self.pool {
            DbPool::Postgres(pool) => {
                let row = sqlx::query("SELECT 1 as cnt FROM users WHERE email = $1")
                    .bind(email)
                    .fetch_optional(pool)
                    .await
                    .map_err(|e| AppError::Internal(format!("数据库查询失败: {e}")))?;
                Ok(row.is_some())
            }
            DbPool::Mysql(pool) => {
                let row = sqlx::query("SELECT 1 as cnt FROM users WHERE email = ?")
                    .bind(email)
                    .fetch_optional(pool)
                    .await
                    .map_err(|e| AppError::Internal(format!("数据库查询失败: {e}")))?;
                Ok(row.is_some())
            }
        }
    }

    /// 分页列出用户
    pub async fn list(&self, page: u64, page_size: u64) -> Result<(Vec<User>, u64), AppError> {
        let offset = page * page_size;

        match &self.pool {
            DbPool::Postgres(pool) => {
                let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
                    .fetch_one(pool)
                    .await
                    .map_err(|e| AppError::Internal(format!("数据库查询失败: {e}")))?;

                let rows = sqlx::query(
                    "SELECT id, username, password_hash, email, role, enabled, created_at, updated_at \
                     FROM users ORDER BY created_at DESC LIMIT $1 OFFSET $2",
                )
                .bind(page_size as i64)
                .bind(offset as i64)
                .fetch_all(pool)
                .await
                .map_err(|e| AppError::Internal(format!("数据库查询失败: {e}")))?;

                let users: Vec<User> = rows.iter().map(|r| self.row_to_user_pg(r)).collect();
                Ok((users, total as u64))
            }
            DbPool::Mysql(pool) => {
                let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
                    .fetch_one(pool)
                    .await
                    .map_err(|e| AppError::Internal(format!("数据库查询失败: {e}")))?;

                let rows = sqlx::query(
                    "SELECT id, username, password_hash, email, role, enabled, created_at, updated_at \
                     FROM users ORDER BY created_at DESC LIMIT ? OFFSET ?",
                )
                .bind(page_size as i64)
                .bind(offset as i64)
                .fetch_all(pool)
                .await
                .map_err(|e| AppError::Internal(format!("数据库查询失败: {e}")))?;

                let users: Vec<User> = rows.iter().map(|r| self.row_to_user_mysql(r)).collect();
                Ok((users, total as u64))
            }
        }
    }

    /// 统计管理员数量
    pub async fn count_admins(&self) -> Result<i64, AppError> {
        match &self.pool {
            DbPool::Postgres(pool) => {
                let count: i64 = sqlx::query_scalar(
                    "SELECT COUNT(*) FROM users WHERE role = 'admin' AND enabled = TRUE",
                )
                .fetch_one(pool)
                .await
                .map_err(|e| AppError::Internal(format!("数据库查询失败: {e}")))?;
                Ok(count)
            }
            DbPool::Mysql(pool) => {
                let count: i64 = sqlx::query_scalar(
                    "SELECT COUNT(*) FROM users WHERE role = 'admin' AND enabled = TRUE",
                )
                .fetch_one(pool)
                .await
                .map_err(|e| AppError::Internal(format!("数据库查询失败: {e}")))?;
                Ok(count)
            }
        }
    }

    // ========== 写入方法 ==========

    /// 创建用户（返回创建后的完整用户信息）
    pub async fn create(&self, user: &User) -> Result<User, AppError> {
        // 前置检查
        if self.username_exists(&user.username).await? {
            return Err(AppError::Conflict(format!("用户名 '{}' 已存在", user.username)));
        }
        if self.email_exists(&user.email).await? {
            return Err(AppError::Conflict(format!("邮箱 '{}' 已被注册", user.email)));
        }

        let role_str = role_to_str(&user.role);

        match &self.pool {
            DbPool::Postgres(pool) => {
                let row = sqlx::query(
                    "INSERT INTO users (id, username, password_hash, email, role, enabled, created_at, updated_at) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
                     RETURNING id, username, password_hash, email, role, enabled, created_at, updated_at",
                )
                .bind(&user.id)
                .bind(&user.username)
                .bind(&user.password_hash)
                .bind(&user.email)
                .bind(&role_str)
                .bind(user.enabled)
                .bind(user.created_at)
                .bind(user.updated_at)
                .fetch_one(pool)
                .await
                .map_err(|e| AppError::Internal(format!("创建用户失败: {e}")))?;

                tracing::info!(target: "audit.user", username = %user.username, action = "create", "用户创建成功");
                Ok(self.row_to_user_pg(&row))
            }
            DbPool::Mysql(pool) => {
                sqlx::query(
                    "INSERT INTO users (id, username, password_hash, email, role, enabled, created_at, updated_at) \
                     VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                )
                .bind(&user.id)
                .bind(&user.username)
                .bind(&user.password_hash)
                .bind(&user.email)
                .bind(&role_str)
                .bind(user.enabled)
                .bind(user.created_at)
                .bind(user.updated_at)
                .execute(pool)
                .await
                .map_err(|e| AppError::Internal(format!("创建用户失败: {e}")))?;

                // MySQL 不支持 RETURNING，需要回查
                let created = self
                    .find_by_id(&user.id)
                    .await?
                    .ok_or_else(|| AppError::Internal("创建用户后查询失败".to_string()))?;

                tracing::info!(target: "audit.user", username = %user.username, action = "create", "用户创建成功");
                Ok(created)
            }
        }
    }

    /// 更新用户信息
    pub async fn update(&self, id: &str, req: &UpdateUserRequest) -> Result<User, AppError> {
        let existing = self
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("用户不存在".to_string()))?;

        let new_email = req.email.clone().unwrap_or(existing.email);
        let new_role = req.role.clone().unwrap_or(existing.role);
        let new_enabled = req.enabled.unwrap_or(existing.enabled);
        let now = time::OffsetDateTime::now_utc().unix_timestamp();
        let role_str = role_to_str(&new_role);

        match &self.pool {
            DbPool::Postgres(pool) => {
                let row = sqlx::query(
                    "UPDATE users SET email = $1, role = $2, enabled = $3, updated_at = $4 \
                     WHERE id = $5 \
                     RETURNING id, username, password_hash, email, role, enabled, created_at, updated_at",
                )
                .bind(&new_email)
                .bind(&role_str)
                .bind(new_enabled)
                .bind(now)
                .bind(id)
                .fetch_optional(pool)
                .await
                .map_err(|e| AppError::Internal(format!("更新用户失败: {e}")))?;

                let updated = row
                    .map(|r| self.row_to_user_pg(&r))
                    .ok_or_else(|| AppError::NotFound("用户不存在".to_string()))?;

                tracing::info!(target: "audit.user", user_id = %id, action = "update", "用户更新成功");
                Ok(updated)
            }
            DbPool::Mysql(pool) => {
                let result = sqlx::query(
                    "UPDATE users SET email = ?, role = ?, enabled = ?, updated_at = ? WHERE id = ?",
                )
                .bind(&new_email)
                .bind(&role_str)
                .bind(new_enabled)
                .bind(now)
                .bind(id)
                .execute(pool)
                .await
                .map_err(|e| AppError::Internal(format!("更新用户失败: {e}")))?;

                if result.rows_affected() == 0 {
                    return Err(AppError::NotFound("用户不存在".to_string()));
                }

                let updated = self.find_by_id(id).await?.unwrap();
                tracing::info!(target: "audit.user", user_id = %id, action = "update", "用户更新成功");
                Ok(updated)
            }
        }
    }

    /// 修改密码
    pub async fn change_password(&self, id: &str, new_password_hash: &str) -> Result<(), AppError> {
        let now = time::OffsetDateTime::now_utc().unix_timestamp();

        match &self.pool {
            DbPool::Postgres(pool) => {
                let result = sqlx::query(
                    "UPDATE users SET password_hash = $1, updated_at = $2 WHERE id = $3",
                )
                .bind(new_password_hash)
                .bind(now)
                .bind(id)
                .execute(pool)
                .await
                .map_err(|e| AppError::Internal(format!("修改密码失败: {e}")))?;

                if result.rows_affected() == 0 {
                    return Err(AppError::NotFound("用户不存在".to_string()));
                }
            }
            DbPool::Mysql(pool) => {
                let result = sqlx::query(
                    "UPDATE users SET password_hash = ?, updated_at = ? WHERE id = ?",
                )
                .bind(new_password_hash)
                .bind(now)
                .bind(id)
                .execute(pool)
                .await
                .map_err(|e| AppError::Internal(format!("修改密码失败: {e}")))?;

                if result.rows_affected() == 0 {
                    return Err(AppError::NotFound("用户不存在".to_string()));
                }
            }
        }

        tracing::info!(target: "audit.user", user_id = %id, action = "change_password", "密码已修改");
        Ok(())
    }

    /// 删除用户
    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        // 获取被删除用户的角色，检查管理员数量
        let user = self
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("用户不存在".to_string()))?;

        if user.role == UserRole::Admin && user.enabled {
            let admin_count = self.count_admins().await?;
            if admin_count <= 1 {
                return Err(AppError::Forbidden("不允许删除最后一个管理员账户".to_string()));
            }
        }

        match &self.pool {
            DbPool::Postgres(pool) => {
                let result = sqlx::query("DELETE FROM users WHERE id = $1")
                    .bind(id)
                    .execute(pool)
                    .await
                    .map_err(|e| AppError::Internal(format!("删除用户失败: {e}")))?;

                if result.rows_affected() == 0 {
                    return Err(AppError::NotFound("用户不存在".to_string()));
                }
            }
            DbPool::Mysql(pool) => {
                let result = sqlx::query("DELETE FROM users WHERE id = ?")
                    .bind(id)
                    .execute(pool)
                    .await
                    .map_err(|e| AppError::Internal(format!("删除用户失败: {e}")))?;

                if result.rows_affected() == 0 {
                    return Err(AppError::NotFound("用户不存在".to_string()));
                }
            }
        }

        tracing::info!(target: "audit.user", user_id = %id, username = %user.username, action = "delete", "用户已删除");
        Ok(())
    }

    // ========== 内部辅助方法 ==========

    /// PostgreSQL Row → User
    fn row_to_user_pg(&self, row: &sqlx::postgres::PgRow) -> User {
        use sqlx::Row;
        let role_str: String = row.get("role");
        User {
            id: row.get("id"),
            username: row.get("username"),
            password_hash: row.get("password_hash"),
            email: row.get("email"),
            role: str_to_role(&role_str),
            enabled: row.get("enabled"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }
    }

    /// MySQL Row → User
    fn row_to_user_mysql(&self, row: &sqlx::mysql::MySqlRow) -> User {
        use sqlx::Row;
        let role_str: String = row.get("role");
        // MySQL 可能返回 i8 作为 boolean
        let enabled: i8 = row.get("enabled");
        User {
            id: row.get("id"),
            username: row.get("username"),
            password_hash: row.get("password_hash"),
            email: row.get("email"),
            role: str_to_role(&role_str),
            enabled: enabled != 0,
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }
    }
}

// ========== 辅助函数 ==========

fn role_to_str(role: &UserRole) -> String {
    match role {
        UserRole::Admin => "admin".to_string(),
        UserRole::User => "user".to_string(),
        UserRole::Viewer => "viewer".to_string(),
    }
}

fn str_to_role(s: &str) -> UserRole {
    match s {
        "admin" => UserRole::Admin,
        "user" => UserRole::User,
        _ => UserRole::Viewer,
    }
}
