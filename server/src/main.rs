//! xlinus-scores: the world top ten for xlinus.slonik.vip.
//!
//! Public side (behind the game's nginx, at /api/):
//!   GET  /api/top    the board, in the game's own text format
//!   POST /api/run    a run token for a game that starts
//!   POST /api/score  "token<TAB>name<TAB>score<TAB>level"
//!   GET  /health     "ok"
//! Admin side (LAN only, Basic auth): see admin.rs.
//!
//! Commands: `xlinus-scores` (serve), `xlinus-scores health`,
//! `xlinus-scores admin <list | show | hash | hide | delete | rename> [id] [name]`.
//!
//! Settings come from the environment, see `Config::from_env`.

#[path = "../../src/handle.rs"]
#[allow(dead_code)] // display_name is for the game
mod handle;
#[path = "../../src/limits.rs"]
mod limits;

mod admin;
mod cli;
mod filter;
mod guard;
mod store;

use axum::extract::{DefaultBodyLimit, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;
use filter::Blocklist;
use guard::{Keys, Limiter};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use store::Store;

pub struct Config {
    pub data: PathBuf,
    pub public_addr: String,
    pub admin_addr: String,
    pub admin_user: String,
    pub admin_password: String,
    /// Hold every new name as `#####` until approved.
    pub pre_moderation: bool,
    /// Copied to `data/blocklist.txt` on first start, if there is none.
    pub seed_blocklist: PathBuf,
}

impl Config {
    pub fn from_env() -> Config {
        let var = |k: &str, d: &str| std::env::var(k).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| d.to_string());
        Config {
            data: var("XS_DATA", "/data").into(),
            public_addr: var("XS_PUBLIC_ADDR", "0.0.0.0:8000"),
            admin_addr: var("XS_ADMIN_ADDR", "0.0.0.0:8001"),
            admin_user: var("XS_ADMIN_USER", "admin"),
            admin_password: var("XS_ADMIN_PASSWORD", ""),
            pre_moderation: var("XS_MODERATION", "post") == "pre",
            seed_blocklist: var("XS_SEED_BLOCKLIST", "/app/blocklist-seed.txt").into(),
        }
    }
}

pub struct App {
    pub cfg: Config,
    pub keys: Keys,
    pub store: Mutex<Store>,
    pub list: Mutex<Blocklist>,
    pub limiter: Mutex<Limiter>,
    /// Put in every admin form, so another site cannot post one.
    pub csrf: String,
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Scores one sender may send an hour, and all senders together.
const SCORES_PER_HOUR: usize = 12;
const SCORES_PER_HOUR_ALL: usize = 600;
const RUNS_PER_HOUR: usize = 120;

fn text(status: StatusCode, body: impl Into<String>) -> Response {
    (
        status,
        [(header::CONTENT_TYPE, HeaderValue::from_static("text/plain; charset=utf-8")), (header::CACHE_CONTROL, HeaderValue::from_static("no-store"))],
        body.into(),
    )
        .into_response()
}

/// The sender's address, as nginx passes it on. The service is reachable
/// only through nginx, which sets this header itself.
fn client_ip(h: &HeaderMap) -> String {
    h.get("x-client-ip").and_then(|v| v.to_str().ok()).map(str::trim).filter(|v| !v.is_empty()).unwrap_or("unknown").to_string()
}

impl App {
    fn tag(&self, h: &HeaderMap, now: u64) -> String {
        self.keys.tag(&client_ip(h), now / 86_400_000)
    }

    pub fn save(&self, s: &Store) -> bool {
        match s.save() {
            Ok(()) => true,
            Err(e) => {
                eprintln!("xlinus-scores: saving failed: {e}");
                false
            }
        }
    }
}

async fn top(State(app): State<Arc<App>>) -> Response {
    text(StatusCode::OK, app.store.lock().unwrap().top_text())
}

async fn run(State(app): State<Arc<App>>, h: HeaderMap) -> Response {
    let now = now_ms();
    let tag = app.tag(&h, now);
    if !app.limiter.lock().unwrap().allow(&format!("run:{tag}"), RUNS_PER_HOUR, now) {
        return text(StatusCode::TOO_MANY_REQUESTS, "refused\trate\n");
    }
    text(StatusCode::OK, app.keys.token(now))
}

/// Why a score was refused, as the game is told.
fn refuse(status: StatusCode, why: &str) -> Response {
    text(status, format!("refused\t{why}\n"))
}

async fn score(State(app): State<Arc<App>>, h: HeaderMap, body: String) -> Response {
    let now = now_ms();
    let f: Vec<&str> = body.trim_end_matches(['\n', '\r']).split('\t').collect();
    let [token, name, score, level] = f.as_slice() else { return refuse(StatusCode::BAD_REQUEST, "format") };
    let (Ok(score), Ok(level)) = (score.parse::<u64>(), level.parse::<u32>()) else { return refuse(StatusCode::BAD_REQUEST, "format") };
    let Some((start, id)) = app.keys.check(token) else { return refuse(StatusCode::BAD_REQUEST, "token") };
    if start > now + 60_000 || now > start + guard::TOKEN_LIFE_MS {
        return refuse(StatusCode::BAD_REQUEST, "token");
    }
    let seconds = now.saturating_sub(start) as f32 / 1000.0;
    if !limits::plausible(score, level, seconds) {
        return refuse(StatusCode::UNPROCESSABLE_ENTITY, "score");
    }
    let tag = app.tag(&h, now);
    {
        let mut l = app.limiter.lock().unwrap();
        if !l.allow("score:all", SCORES_PER_HOUR_ALL, now) || !l.allow(&format!("score:{tag}"), SCORES_PER_HOUR, now) {
            return refuse(StatusCode::TOO_MANY_REQUESTS, "rate");
        }
    }
    let list = app.list.lock().unwrap().clone();
    let mut s = app.store.lock().unwrap();
    if !s.use_token(&id, start + guard::TOKEN_LIFE_MS, now) {
        return refuse(StatusCode::CONFLICT, "token");
    }
    let new = s.add(name, score, level, now / 1000, &tag, &list, app.cfg.pre_moderation);
    if !app.save(&s) {
        return refuse(StatusCode::INTERNAL_SERVER_ERROR, "storage");
    }
    let e = s.get(new).unwrap();
    let place = s.place(new).map_or("-".to_string(), |p| p.to_string());
    let reply = format!("placed\t{place}\t{}\t{}\n{}", e.shown(), e.status.word(), s.top_text());
    text(StatusCode::OK, reply)
}

fn public_router(app: Arc<App>) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/api/top", get(top))
        .route("/api/run", post(run))
        .route("/api/score", post(score))
        .layer(DefaultBodyLimit::max(1024))
        .with_state(app)
}

fn load_blocklist(cfg: &Config) -> std::io::Result<Blocklist> {
    let path = cfg.data.join("blocklist.txt");
    if !path.exists() {
        let seed = std::fs::read_to_string(&cfg.seed_blocklist).unwrap_or_default();
        std::fs::write(&path, seed)?;
    }
    Ok(Blocklist::parse(&std::fs::read_to_string(&path)?))
}

fn open_app(cfg: Config) -> std::io::Result<App> {
    std::fs::create_dir_all(&cfg.data)?;
    Ok(App {
        keys: Keys::load(&cfg.data)?,
        store: Mutex::new(Store::open(&cfg.data)?),
        list: Mutex::new(load_blocklist(&cfg)?),
        limiter: Mutex::new(Limiter::default()),
        csrf: guard::hex(&guard::random_bytes::<16>()),
        cfg,
    })
}

async fn shutdown() {
    let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("signal");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = term.recv() => {}
    }
}

async fn serve(cfg: Config) -> std::io::Result<()> {
    let app = Arc::new(open_app(cfg)?);
    {
        let s = app.store.lock().unwrap();
        eprintln!(
            "xlinus-scores {}: {} entries, {} blocked words, moderation {}",
            env!("CARGO_PKG_VERSION"),
            s.data.entries.len(),
            app.list.lock().unwrap().len(),
            if app.cfg.pre_moderation { "pre" } else { "post" }
        );
    }
    let public = tokio::net::TcpListener::bind(&app.cfg.public_addr).await?;
    eprintln!("xlinus-scores: public side on {}", app.cfg.public_addr);
    let public = axum::serve(public, public_router(app.clone())).with_graceful_shutdown(shutdown());
    if app.cfg.admin_password.is_empty() {
        eprintln!("xlinus-scores: XS_ADMIN_PASSWORD is not set, so the admin side is off");
        public.await
    } else {
        let admin = tokio::net::TcpListener::bind(&app.cfg.admin_addr).await?;
        eprintln!("xlinus-scores: admin side on {}", app.cfg.admin_addr);
        let admin = axum::serve(admin, admin::router(app.clone())).with_graceful_shutdown(shutdown());
        let (a, b) = tokio::join!(public, admin);
        a.and(b)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cfg = Config::from_env();
    let code = match args.first().map(String::as_str) {
        None | Some("serve") => {
            let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().expect("runtime");
            match rt.block_on(serve(cfg)) {
                Ok(()) => 0,
                Err(e) => {
                    eprintln!("xlinus-scores: {e}");
                    1
                }
            }
        }
        Some("health") => cli::health(&cfg),
        Some("admin") => cli::admin(&cfg, &args[1..]),
        Some(other) => {
            eprintln!("xlinus-scores: unknown command {other:?}; try serve, health or admin");
            2
        }
    };
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    pub fn test_app(pre: bool) -> (Arc<App>, PathBuf) {
        let dir = std::env::temp_dir().join(format!("xs-app-{}-{}", std::process::id(), guard::hex(&guard::random_bytes::<4>())));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("seed.txt"), "slut\n").unwrap();
        let cfg = Config {
            data: dir.clone(),
            public_addr: String::new(),
            admin_addr: String::new(),
            admin_user: "admin".into(),
            admin_password: "pw".into(), // test only  # pragma: allowlist-secret
            pre_moderation: pre,
            seed_blocklist: dir.join("seed.txt"),
        };
        (Arc::new(open_app(cfg).unwrap()), dir)
    }

    async fn call(app: &Arc<App>, method: &str, uri: &str, body: &str) -> (StatusCode, String) {
        let req = Request::builder().method(method).uri(uri).header("x-client-ip", "203.0.113.7").body(Body::from(body.to_string())).unwrap();
        let res = public_router(app.clone()).oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = axum::body::to_bytes(res.into_body(), 1 << 20).await.unwrap();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn a_game_gets_a_token_and_places_a_score() {
        let (app, dir) = test_app(false);
        assert_eq!(call(&app, "GET", "/api/top", "").await, (StatusCode::OK, "xlinus-scores 1\n".into()));
        // A token from ten minutes ago, as if the game had run that long.
        let token = app.keys.token(now_ms() - 600_000);
        let (st, body) = call(&app, "POST", "/api/score", &format!("{token}\tken\t4200\t3")).await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert!(body.starts_with("placed\t0\tken\tshown\nxlinus-scores 1\nken\t4200\t3\n"), "{body}");
        // The same token again is refused.
        let (st, body) = call(&app, "POST", "/api/score", &format!("{token}\tken\t4200\t3")).await;
        assert_eq!((st, body.as_str()), (StatusCode::CONFLICT, "refused\ttoken\n"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn fake_and_rude_scores() {
        let (app, dir) = test_app(false);
        let (st, token) = call(&app, "POST", "/api/run", "").await;
        assert_eq!(st, StatusCode::OK);
        // Too fast for level 9, and too many points for level 1.
        assert_eq!(call(&app, "POST", "/api/score", &format!("{token}\tx\t100\t9")).await.0, StatusCode::UNPROCESSABLE_ENTITY);
        let old = app.keys.token(now_ms() - 600_000);
        assert_eq!(call(&app, "POST", "/api/score", &format!("{old}\tx\t99999999\t1")).await.0, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(call(&app, "POST", "/api/score", "garbage").await.0, StatusCode::BAD_REQUEST);
        assert_eq!(call(&app, "POST", "/api/score", "a.b.c\tx\t1\t1").await.0, StatusCode::BAD_REQUEST);
        // A rude name lands hashed out.
        let (st, body) = call(&app, "POST", "/api/score", &format!("{old}\tS.1.u.t\t300\t1")).await;
        assert_eq!(st, StatusCode::OK);
        assert!(body.starts_with("placed\t0\t#######\thashed\n"), "{body}");
        // Bodies over 1 KB are not read.
        let big = "x".repeat(2000);
        assert_eq!(call(&app, "POST", "/api/score", &big).await.0, StatusCode::PAYLOAD_TOO_LARGE);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn one_sender_is_rate_limited() {
        let (app, dir) = test_app(false);
        let mut last = StatusCode::OK;
        for _ in 0..(SCORES_PER_HOUR + 1) {
            let t = app.keys.token(now_ms() - 600_000);
            last = call(&app, "POST", "/api/score", &format!("{t}\tken\t10\t1")).await.0;
        }
        assert_eq!(last, StatusCode::TOO_MANY_REQUESTS);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
