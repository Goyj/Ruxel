use ruxel::config::AppConfig;
use ruxel::db::{init_pool, run_migrations};
use ruxel::db::user_repo::UserRepository;
use ruxel::handlers::{auth, health, user};
use ruxel::middleware::auth::{admin_only_middleware, auth_middleware};
use ruxel::middleware::rate_limit::init_rate_limiter;
use ruxel::middleware::rate_limit::rate_limit_middleware;
use ruxel::middleware::security_headers;
use ruxel::models::{User, UserRole};
use ruxel::utils::jwt::JwtUtil;
use ruxel::utils::password::PasswordUtil;
use ruxel::utils::init_app_state;
use salvo::catcher::Catcher;
use salvo::cors::Cors;
use salvo::http::Method;
use salvo::prelude::*;
use std::sync::Arc;
use time::OffsetDateTime;
use uuid::Uuid;

// ==================== 自定义错误处理（等保要求：不泄露内部信息） ====================

/// 自定义 404 处理
#[handler]
async fn handle_404(res: &mut Response, ctrl: &mut FlowCtrl) {
    if let Some(StatusCode::NOT_FOUND) = res.status_code {
        res.render(Text::Json(
            serde_json::json!({
                "code": 404,
                "message": "请求的资源不存在",
                "data": null
            })
            .to_string(),
        ));
        ctrl.skip_rest();
    }
}

/// 自定义服务器错误处理 — 隐藏堆栈信息
#[handler]
async fn handle_500(res: &mut Response, ctrl: &mut FlowCtrl) {
    if let Some(code) = res.status_code {
        if code.is_server_error() {
            tracing::error!(target: "error.server", status = %code, "服务器内部错误");
            res.render(Text::Json(
                serde_json::json!({
                    "code": 500,
                    "message": "内部服务器错误，请稍后重试",
                    "data": null
                })
                .to_string(),
            ));
            ctrl.skip_rest();
        }
    }
}

// ==================== 种子数据：创建默认管理员 ====================

async fn seed_admin(repo: &UserRepository) {
    match repo.find_by_username("admin").await {
        Ok(Some(_)) => {
            tracing::info!("默认管理员账户已存在，跳过创建");
        }
        Ok(None) => {
            let now = OffsetDateTime::now_utc().unix_timestamp();
            let password_hash = PasswordUtil::hash("Admin@123456")
                .expect("默认管理员密码哈希失败");
            let admin = User {
                id: Uuid::new_v4().to_string(),
                username: "admin".to_string(),
                password_hash,
                email: "admin@ruxel.local".to_string(),
                role: UserRole::Admin,
                enabled: true,
                created_at: now,
                updated_at: now,
            };

            match repo.create(&admin).await {
                Ok(_) => {
                    tracing::warn!(
                        target: "audit.startup",
                        "已创建默认管理员账户 (admin / Admin@123456)，请立即修改密码！"
                    );
                }
                Err(e) => {
                    tracing::error!(target: "audit.startup", error = %e, "创建默认管理员失败");
                }
            }
        }
        Err(e) => {
            tracing::error!(target: "audit.startup", error = %e, "查询管理员账户失败");
        }
    }
}

// ==================== 应用启动 ====================

#[tokio::main]
async fn main() {
    // 初始化结构化日志（等保：JSON 格式便于 SIEM 采集审计）
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .json()
        .with_target(true)
        .with_line_number(true)
        .init();

    // 加载配置
    let config = Arc::new(AppConfig::from_env());
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        addr = %config.server_addr,
        db_type = ?config.database_type,
        "Ruxel API 启动中"
    );

    // ==================== 初始化数据库 ====================
    let db_pool = init_pool(
        &config.database_url,
        config.database_type,
        config.database_max_connections,
    )
    .await
    .expect("无法连接到数据库，请检查 DATABASE_URL 配置");

    // 运行数据库迁移
    run_migrations(&db_pool)
        .await
        .expect("数据库迁移失败");

    let user_repo = UserRepository::new(db_pool);

    // 创建默认管理员（如不存在）
    seed_admin(&user_repo).await;

    // ==================== 初始化全局状态 ====================
    let jwt_util = Arc::new(JwtUtil::new(&config));
    init_app_state(user_repo, jwt_util);

    // 初始化速率限制
    init_rate_limiter(config.rate_limit_per_minute);

    // ==================== CORS 中间件（等保：精确控制跨域来源） ====================
    let allowed_origins: Vec<&str> = config.allowed_origins.iter().map(|s| s.as_str()).collect();
    let cors_middleware = Cors::new()
        .allow_origin(allowed_origins)
        .allow_methods(vec![Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers(vec!["authorization", "content-type", "x-request-id"])
        .expose_headers(vec!["x-request-id", "x-rate-limit-remaining"])
        .allow_credentials(true)
        .max_age(3600)
        .into_handler();

    // ==================== 构建路由树 ====================

    // ── 公开路由（无需认证）──
    let public_router = Router::with_path("api/v1")
        .push(
            Router::with_path("auth")
                .push(Router::with_path("register").post(auth::register))
                .push(Router::with_path("login").post(auth::login)),
        )
        .push(Router::with_path("health").get(health::health_check));

    // ── 需要 JWT 认证的路由 ──
    let auth_router = Router::with_path("api/v1")
        .hoop(auth_middleware)
        .push(
            Router::with_path("auth")
                .push(Router::with_path("me").get(auth::me))
                .push(Router::with_path("change-password").post(auth::change_password)),
        );

    // ── 管理员专用路由 ──
    let admin_router = Router::with_path("api/v1")
        .hoop(auth_middleware)
        .hoop(admin_only_middleware)
        .push(
            Router::with_path("users")
                .get(user::list_users)
                .push(
                    Router::with_path("{id}")
                        .get(user::get_user)
                        .put(user::update_user)
                        .delete(user::delete_user),
                ),
        );

    // ── 根路由 ──
    let root_router = Router::new().get(health::index);

    // ── 合并业务路由 ──
    let app_router = Router::new()
        .push(root_router)
        .push(public_router)
        .push(auth_router)
        .push(admin_router);

    // ==================== 错误捕获器 ====================
    let catcher = Catcher::default().hoop(handle_404).hoop(handle_500);

    // ==================== 组装 Service（中间件栈：洋葱模型） ====================
    let service = Service::new(app_router)
        // 1. 安全响应头（最外层，确保所有响应都带安全头）
        .hoop(security_headers::security_headers)
        // 2. 速率限制（等保：防暴力破解 / DoS 攻击）
        .hoop(rate_limit_middleware)
        // 3. 请求体大小限制（等保：防大请求攻击，默认 10MB）
        .hoop(salvo::size_limiter::max_size(config.max_body_size))
        // 4. CORS 跨域控制
        .hoop(cors_middleware)
        // 5. 错误捕获（最内层，兜底）
        .catcher(catcher);

    // ==================== 启动服务器 ====================
    tracing::info!(
        target: "audit.startup",
        version = env!("CARGO_PKG_VERSION"),
        addr = %config.server_addr,
        "Ruxel API 服务启动成功"
    );

    let server_addr = config.server_addr.clone();
    let acceptor = TcpListener::new(server_addr).bind().await;
    Server::new(acceptor).serve(service).await;
}
