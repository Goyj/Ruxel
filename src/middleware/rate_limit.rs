use dashmap::DashMap;
use salvo::http::StatusCode;
use salvo::prelude::*;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// 全局速率限制记录（每个 IP 的请求计数）
static RATE_LIMIT_RECORDS: OnceLock<DashMap<String, RateLimitRecord>> = OnceLock::new();
/// 时间窗口内的最大请求数
static RATE_LIMIT_MAX: OnceLock<u32> = OnceLock::new();
/// 时间窗口
static RATE_LIMIT_WINDOW: OnceLock<Duration> = OnceLock::new();

struct RateLimitRecord {
    count: u32,
    window_start: Instant,
}

/// 初始化速率限制器
pub fn init_rate_limiter(max_requests: u32) {
    RATE_LIMIT_RECORDS
        .set(DashMap::new())
        .unwrap_or_else(|_| panic!("RATE_LIMIT_RECORDS already initialized"));
    RATE_LIMIT_MAX
        .set(max_requests)
        .unwrap_or_else(|_| panic!("RATE_LIMIT_MAX already initialized"));
    RATE_LIMIT_WINDOW
        .set(Duration::from_secs(60))
        .unwrap_or_else(|_| panic!("RATE_LIMIT_WINDOW already initialized"));
}

/// 速率限制中间件
///
/// 等保要求：限制请求频率，防止暴力破解和 DoS 攻击
#[handler]
pub async fn rate_limit_middleware(req: &mut Request, _depot: &mut Depot, res: &mut Response) {
    let records = RATE_LIMIT_RECORDS.get().expect("rate limiter not initialized");
    let max_requests = *RATE_LIMIT_MAX.get().expect("rate limiter not initialized");
    let window = *RATE_LIMIT_WINDOW.get().expect("rate limiter not initialized");

    let remote_ip = get_client_ip(req);
    let now = Instant::now();

    let exceeded = {
        let mut entry = records.entry(remote_ip.clone()).or_insert_with(|| RateLimitRecord {
            count: 0,
            window_start: now,
        });

        // 超过时间窗口则重置
        if now.duration_since(entry.window_start) > window {
            entry.count = 0;
            entry.window_start = now;
        }

        entry.count += 1;
        entry.count > max_requests
    };

    if exceeded {
        tracing::warn!(
            target: "security.rate_limit",
            client_ip = %remote_ip,
            "速率限制触发"
        );

        res.status_code(StatusCode::TOO_MANY_REQUESTS);
        res.render(Text::Json(
            serde_json::json!({
                "code": 429,
                "message": "请求过于频繁，请稍后重试",
                "data": null
            }).to_string(),
        ));
        return;
    }

    // 设置速率限制响应头
    if let Some(entry) = records.get(&remote_ip) {
        let remaining = max_requests.saturating_sub(entry.count);
        if let Ok(val) = salvo::http::header::HeaderValue::from_str(&remaining.to_string()) {
            res.headers_mut().insert(
                salvo::http::header::HeaderName::from_static("x-rate-limit-remaining"),
                val,
            );
        }
        if let Ok(val) = salvo::http::header::HeaderValue::from_str(&max_requests.to_string()) {
            res.headers_mut().insert(
                salvo::http::header::HeaderName::from_static("x-rate-limit-limit"),
                val,
            );
        }
    }
}

/// 获取客户端真实 IP，支持反向代理
fn get_client_ip(req: &Request) -> String {
    if let Some(fwd) = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
    {
        return fwd.split(',').next().unwrap_or("unknown").trim().to_string();
    }
    if let Some(real_ip) = req
        .headers()
        .get("x-real-ip")
        .and_then(|v| v.to_str().ok())
    {
        return real_ip.trim().to_string();
    }
    req.remote_addr().to_string()
}
