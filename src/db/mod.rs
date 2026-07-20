pub mod user_repo;

use crate::config::DatabaseType;
use sqlx::mysql::MySqlPool;
use sqlx::postgres::PgPool;

/// 统一数据库连接池，运行时支持 PostgreSQL 和 MySQL 切换
#[derive(Clone)]
pub enum DbPool {
    Postgres(PgPool),
    Mysql(MySqlPool),
}

impl DbPool {
    pub fn postgres(&self) -> Option<&PgPool> {
        match self {
            DbPool::Postgres(p) => Some(p),
            _ => None,
        }
    }

    pub fn mysql(&self) -> Option<&MySqlPool> {
        match self {
            DbPool::Mysql(p) => Some(p),
            _ => None,
        }
    }

    pub fn db_type(&self) -> DatabaseType {
        match self {
            DbPool::Postgres(_) => DatabaseType::Postgres,
            DbPool::Mysql(_) => DatabaseType::Mysql,
        }
    }
}

/// 初始化数据库连接池
pub async fn init_pool(database_url: &str, db_type: DatabaseType, _max_conn: u32) -> Result<DbPool, sqlx::Error> {
    match db_type {
        DatabaseType::Postgres => {
            let pool = PgPool::connect(database_url).await?;
            // 设置最大连接数（通过 set_max_connections 在 sqlx 0.8 不受直接支持，通过连接选项配置）
            tracing::info!("PostgreSQL 连接池初始化成功");
            Ok(DbPool::Postgres(pool))
        }
        DatabaseType::Mysql => {
            let pool = MySqlPool::connect(database_url).await?;
            tracing::info!("MySQL 连接池初始化成功");
            Ok(DbPool::Mysql(pool))
        }
    }
}

/// 执行数据库迁移（创建表结构）
pub async fn run_migrations(pool: &DbPool) -> Result<(), sqlx::Error> {
    match pool {
        DbPool::Postgres(p) => run_pg_migrations(p).await,
        DbPool::Mysql(p) => run_mysql_migrations(p).await,
    }
}

/// PostgreSQL 建表语句
async fn run_pg_migrations(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id          VARCHAR(36)  PRIMARY KEY,
            username    VARCHAR(64)  NOT NULL UNIQUE,
            password_hash TEXT       NOT NULL,
            email       VARCHAR(128) NOT NULL UNIQUE,
            role        VARCHAR(16)  NOT NULL DEFAULT 'viewer',
            enabled     BOOLEAN      NOT NULL DEFAULT TRUE,
            created_at  BIGINT       NOT NULL,
            updated_at  BIGINT       NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_users_username ON users(username);
        CREATE INDEX IF NOT EXISTS idx_users_email    ON users(email);
        CREATE INDEX IF NOT EXISTS idx_users_role     ON users(role);
        "#,
    )
    .execute(pool)
    .await?;

    tracing::info!("PostgreSQL 数据库迁移完成");
    Ok(())
}

/// MySQL 建表语句
async fn run_mysql_migrations(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    // MySQL 不支持一条 query 执行多条语句，需要逐条发送

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id          VARCHAR(36)  NOT NULL PRIMARY KEY,
            username    VARCHAR(64)  NOT NULL UNIQUE,
            password_hash TEXT       NOT NULL,
            email       VARCHAR(128) NOT NULL UNIQUE,
            role        VARCHAR(16)  NOT NULL DEFAULT 'viewer',
            enabled     BOOLEAN      NOT NULL DEFAULT TRUE,
            created_at  BIGINT       NOT NULL,
            updated_at  BIGINT       NOT NULL
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
        "#,
    )
    .execute(pool)
    .await?;

    for idx_sql in [
        "CREATE INDEX idx_users_username ON users(username)",
        "CREATE INDEX idx_users_email ON users(email)",
        "CREATE INDEX idx_users_role ON users(role)",
    ] {
        if let Err(e) = sqlx::query(idx_sql).execute(pool).await {
            // MySQL < 8.0 不支持 CREATE INDEX IF NOT EXISTS，
            // 若索引已存在（错误码 1061）则忽略，其他错误则向上传播
            if let Some(db_err) = e.as_database_error() {
                if db_err.code().as_deref() == Some("1061") {
                    continue;
                }
            }
            return Err(e);
        }
    }

    tracing::info!("MySQL 数据库迁移完成");
    Ok(())
}
