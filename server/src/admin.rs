//! The admin side: a small web page for the LAN, behind Basic auth.
//!
//!   GET  /             newest entries, with buttons
//!   POST /act          form: csrf, id, action, name (for rename)
//!   GET  /blocklist    the word list, editable
//!   POST /blocklist    form: csrf, text
//!   GET  /cli/list     for `xlinus-scores admin list` (header X-Admin-CLI)
//!   POST /cli/act      body "action<TAB>id<TAB>name" (header X-Admin-CLI)
//!
//! Browsers send saved Basic credentials with forms from any site, so every
//! form carries a token only this page knows, and the CLI routes need a
//! header that other sites cannot add.

use crate::filter::Blocklist;
use crate::guard::{basic_ok, same};
use crate::store::{Action, Status};
use crate::App;
use axum::extract::{Form, Query, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use axum::Router;
use serde::Deserialize;
use std::fmt::Write;
use std::sync::Arc;

const CSS: &str = r#"
body{font:14px/1.4 ui-monospace,monospace;background:#1a1c24;color:#dde;margin:24px}
a{color:#ffad19}h1{color:#ffad19;font-size:20px;margin:0 0 4px}
table{border-collapse:collapse;margin-top:12px}td,th{padding:3px 8px;border-bottom:1px solid #333;text-align:left;vertical-align:middle}
th{color:#999;font-weight:normal}.n{text-align:right}.hashed,.pending{color:#f88}.hidden{color:#777}.shown{color:#8d8}
form{display:inline;margin:0}button{font:inherit;background:#2a2d38;color:#dde;border:1px solid #555;padding:1px 6px;cursor:pointer}
button:hover{border-color:#ffad19}input[type=text]{font:inherit;width:8em;background:#111;color:#dde;border:1px solid #555}
textarea{font:inherit;width:40em;height:30em;background:#111;color:#dde;border:1px solid #555}.note{color:#999}
"#;

fn esc(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '&' => "&amp;".to_string(),
            '"' => "&quot;".to_string(),
            '\'' => "&#39;".to_string(),
            c => c.to_string(),
        })
        .collect()
}

fn page(title: &str, body: &str) -> Response {
    let html = format!(
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>{t}</title>\
         <link rel=\"stylesheet\" href=\"/admin.css\"></head><body>{body}</body></html>",
        t = esc(title)
    );
    ([(header::CONTENT_TYPE, "text/html; charset=utf-8")], html).into_response()
}

async fn auth(State(app): State<Arc<App>>, req: Request, next: Next) -> Response {
    let h = req.headers().get(header::AUTHORIZATION).and_then(|v| v.to_str().ok());
    let mut res = if basic_ok(h, &app.cfg.admin_user, &app.cfg.admin_password) {
        next.run(req).await
    } else {
        (StatusCode::UNAUTHORIZED, [(header::WWW_AUTHENTICATE, "Basic realm=\"xlinus-scores\", charset=\"UTF-8\"")], "login needed\n").into_response()
    };
    let hs = res.headers_mut();
    let set = |hs: &mut HeaderMap, k: &'static str, v: &'static str| {
        hs.insert(k, HeaderValue::from_static(v));
    };
    set(hs, "content-security-policy", "default-src 'none'; style-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'");
    set(hs, "x-frame-options", "DENY");
    set(hs, "x-content-type-options", "nosniff");
    set(hs, "referrer-policy", "no-referrer");
    set(hs, "cache-control", "no-store");
    res
}

fn when(unix: u64) -> String {
    // UTC, from days since 1970 (Howard Hinnant's civil-from-days).
    let (days, secs) = ((unix / 86_400) as i64, unix % 86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y}-{m:02}-{d:02} {:02}:{:02}", secs / 3600, secs % 3600 / 60)
}

#[derive(Deserialize)]
struct ListQuery {
    #[serde(default)]
    all: Option<String>,
    #[serde(default)]
    done: Option<String>,
}

async fn index(State(app): State<Arc<App>>, Query(q): Query<ListQuery>) -> Response {
    let s = app.store.lock().unwrap();
    let mut rows: Vec<_> = s.data.entries.iter().collect();
    rows.sort_by(|a, b| b.id.cmp(&a.id));
    let total = rows.len();
    if q.all.is_none() {
        rows.truncate(200);
    }
    let top: Vec<u64> = s.top().iter().map(|e| e.id).collect();
    let mut b = String::new();
    let _ = write!(
        b,
        "<h1>xLinus world top ten</h1><p class=\"note\">{total} entries, newest first{more}. Moderation: {mode}. \
         <a href=\"/blocklist\">Blocked words</a></p>",
        more = if q.all.is_none() && total > 200 { ", showing 200 (<a href=\"/?all=1\">all</a>)" } else { "" },
        mode = if app.cfg.pre_moderation { "new names wait for approval" } else { "filter first, fix later" },
    );
    if let Some(d) = &q.done {
        let _ = write!(b, "<p class=\"note\">Done: {}</p>", esc(d));
    }
    b += "<table><tr><th>id</th><th>when (UTC)</th><th>board</th><th>shows as</th><th>typed</th>\
          <th class=\"n\">score</th><th class=\"n\">level</th><th>status</th><th>sender</th><th></th></tr>";
    for e in rows {
        let place = top.iter().position(|&id| id == e.id).map_or(String::new(), |p| format!("#{}", p + 1));
        let typed = if e.shown() == e.name { String::new() } else { esc(&e.name) };
        let _ = write!(
            b,
            "<tr><td>{id}</td><td>{at}</td><td>{place}</td><td>{shown}</td><td>{typed}</td><td class=\"n\">{score}</td>\
             <td class=\"n\">{level}</td><td class=\"{st}\">{st}</td><td>{tag}</td><td>",
            id = e.id,
            at = when(e.at),
            shown = esc(&e.shown()),
            score = e.score,
            level = e.level,
            st = e.status.word(),
            tag = esc(&e.tag),
        );
        let button = |b: &mut String, action: &str, label: &str| {
            let _ = write!(
                b,
                "<form method=\"post\" action=\"/act\"><input type=\"hidden\" name=\"csrf\" value=\"{c}\">\
                 <input type=\"hidden\" name=\"id\" value=\"{id}\"><input type=\"hidden\" name=\"action\" value=\"{action}\">\
                 <button>{label}</button></form> ",
                c = app.csrf,
                id = e.id,
            );
        };
        match e.status {
            Status::Shown => button(&mut b, "hash", "Hash out"),
            Status::Pending => button(&mut b, "show", "Approve"),
            _ => button(&mut b, "show", "Show"),
        }
        if e.status != Status::Hidden {
            button(&mut b, "hide", "Hide");
        }
        button(&mut b, "delete", "Delete");
        let _ = write!(
            b,
            "<form method=\"post\" action=\"/act\"><input type=\"hidden\" name=\"csrf\" value=\"{c}\">\
             <input type=\"hidden\" name=\"id\" value=\"{id}\"><input type=\"hidden\" name=\"action\" value=\"rename\">\
             <input type=\"text\" name=\"name\" maxlength=\"12\" placeholder=\"new name\"><button>Rename</button></form></td></tr>",
            c = app.csrf,
            id = e.id,
        );
    }
    b += "</table>";
    page("xLinus scores", &b)
}

#[derive(Deserialize)]
struct ActForm {
    csrf: String,
    id: u64,
    action: String,
    #[serde(default)]
    name: String,
}

/// Runs one admin action; the text says what happened.
fn apply(app: &App, id: u64, action: &str, name: &str) -> Result<String, String> {
    let a = Action::parse(action, name).ok_or_else(|| format!("unknown action {action:?} (or an empty name)"))?;
    let mut s = app.store.lock().unwrap();
    if !s.act(id, &a) {
        return Err(format!("no entry {id}"));
    }
    if !app.save(&s) {
        return Err("saving failed".into());
    }
    Ok(match s.get(id) {
        Some(e) => format!("{id} is now {} as {}", e.status.word(), e.shown()),
        None => format!("{id} deleted"),
    })
}

async fn act(State(app): State<Arc<App>>, Form(f): Form<ActForm>) -> Response {
    if !same(f.csrf.as_bytes(), app.csrf.as_bytes()) {
        return (StatusCode::FORBIDDEN, "stale form: reload the page\n").into_response();
    }
    match apply(&app, f.id, &f.action, &f.name) {
        Ok(msg) => Redirect::to(&format!("/?done={}", urlencode(&msg))).into_response(),
        Err(msg) => (StatusCode::BAD_REQUEST, format!("{msg}\n")).into_response(),
    }
}

fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[derive(Deserialize)]
struct SavedQuery {
    #[serde(default)]
    saved: Option<String>,
}

async fn blocklist(State(app): State<Arc<App>>, Query(q): Query<SavedQuery>) -> Response {
    let text = std::fs::read_to_string(app.cfg.data.join("blocklist.txt")).unwrap_or_default();
    let mut b = String::new();
    let _ = write!(
        b,
        "<h1>Blocked words</h1><p class=\"note\"><a href=\"/\">Back to the entries</a></p>\
         <p class=\"note\">One word per line. A word matches a whole part of a handle (split at spaces, dots, dashes,\
         underscores, or all of it joined up): <b>ass</b> catches \"a.s.s\" and \"big ass\" but not \"assassin\".<br>\
         Start a line with <b>*</b> to match inside other words too (\"*kurwa\" catches \"xkurwax\"); keep that for\
         words that never hide in innocent ones. Lines starting with # are notes.<br>\
         Digits count as letters (0 o, 1 i or l, 3 e, 4 a, 5 s, 7 t) and repeats are squeezed. Saving hashes out\
         shown names that now match.</p>{saved}\
         <form method=\"post\" action=\"/blocklist\"><input type=\"hidden\" name=\"csrf\" value=\"{c}\">\
         <textarea name=\"text\" spellcheck=\"false\">{t}</textarea><br><button>Save</button></form>",
        saved = q.saved.map_or(String::new(), |n| format!("<p class=\"note\">Saved. Names newly hashed out: {}</p>", esc(&n))),
        c = app.csrf,
        t = esc(&text),
    );
    page("xLinus blocked words", &b)
}

#[derive(Deserialize)]
struct ListForm {
    csrf: String,
    text: String,
}

fn save_blocklist(app: &App, text: &str) -> Result<usize, String> {
    let text = text.replace("\r\n", "\n");
    let path = app.cfg.data.join("blocklist.txt");
    let tmp = path.with_extension("txt.tmp");
    std::fs::write(&tmp, &text).and_then(|()| std::fs::rename(&tmp, &path)).map_err(|e| format!("saving failed: {e}"))?;
    let list = Blocklist::parse(&text);
    let mut s = app.store.lock().unwrap();
    let n = s.recheck(&list);
    *app.list.lock().unwrap() = list;
    if n > 0 && !app.save(&s) {
        return Err("saving the entries failed".into());
    }
    Ok(n)
}

async fn blocklist_save(State(app): State<Arc<App>>, Form(f): Form<ListForm>) -> Response {
    if !same(f.csrf.as_bytes(), app.csrf.as_bytes()) {
        return (StatusCode::FORBIDDEN, "stale form: reload the page\n").into_response();
    }
    match save_blocklist(&app, &f.text) {
        Ok(n) => Redirect::to(&format!("/blocklist?saved={n}")).into_response(),
        Err(msg) => (StatusCode::INTERNAL_SERVER_ERROR, format!("{msg}\n")).into_response(),
    }
}

fn cli_ok(h: &HeaderMap) -> bool {
    h.get("x-admin-cli").is_some_and(|v| v == "1")
}

async fn cli_list(State(app): State<Arc<App>>, h: HeaderMap) -> Response {
    if !cli_ok(&h) {
        return (StatusCode::FORBIDDEN, "X-Admin-CLI header needed\n").into_response();
    }
    let s = app.store.lock().unwrap();
    let mut rows: Vec<_> = s.data.entries.iter().collect();
    rows.sort_by(|a, b| b.id.cmp(&a.id));
    let mut out = String::from("id\twhen (UTC)\tstatus\tshows as\ttyped\tscore\tlevel\tsender\n");
    for e in rows.iter().take(100) {
        let _ = writeln!(out, "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", e.id, when(e.at), e.status.word(), e.shown(), e.name, e.score, e.level, e.tag);
    }
    out.into_response()
}

async fn cli_act(State(app): State<Arc<App>>, h: HeaderMap, body: String) -> Response {
    if !cli_ok(&h) {
        return (StatusCode::FORBIDDEN, "X-Admin-CLI header needed\n").into_response();
    }
    let f: Vec<&str> = body.trim_end().splitn(3, '\t').collect();
    let (action, id, name) = (f.first().copied().unwrap_or(""), f.get(1).and_then(|v| v.parse().ok()), f.get(2).copied().unwrap_or(""));
    let Some(id) = id else { return (StatusCode::BAD_REQUEST, "an entry id is needed\n").into_response() };
    match apply(&app, id, action, name) {
        Ok(msg) => format!("{msg}\n").into_response(),
        Err(msg) => (StatusCode::BAD_REQUEST, format!("{msg}\n")).into_response(),
    }
}

pub fn router(app: Arc<App>) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/admin.css", get(|| async { ([(header::CONTENT_TYPE, "text/css")], CSS) }))
        .route("/act", axum::routing::post(act))
        .route("/blocklist", get(blocklist).post(blocklist_save))
        .route("/cli/list", get(cli_list))
        .route("/cli/act", axum::routing::post(cli_act))
        .layer(axum::extract::DefaultBodyLimit::max(256 * 1024))
        .layer(middleware::from_fn_with_state(app.clone(), auth))
        .with_state(app)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::test_app;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    // "admin:pw"
    const AUTH: &str = "Basic YWRtaW46cHc=";

    async fn call(app: &Arc<App>, req: Request<Body>) -> (StatusCode, String) {
        let res = router(app.clone()).oneshot(req).await.unwrap();
        let st = res.status();
        let b = axum::body::to_bytes(res.into_body(), 1 << 20).await.unwrap();
        (st, String::from_utf8(b.to_vec()).unwrap())
    }

    fn get(uri: &str, auth: bool) -> Request<Body> {
        let mut r = Request::builder().uri(uri);
        if auth {
            r = r.header("authorization", AUTH);
        }
        r.body(Body::empty()).unwrap()
    }

    fn post_form(uri: &str, body: String) -> Request<Body> {
        Request::builder()
            .method("POST")
            .uri(uri)
            .header("authorization", AUTH)
            .header("content-type", "application/x-www-form-urlencoded")
            .body(Body::from(body))
            .unwrap()
    }

    #[tokio::test]
    async fn needs_a_login_and_the_form_token() {
        let (app, dir) = test_app(false);
        let id = app.store.lock().unwrap().add("ken", 10, 1, 0, "t", &Blocklist::default(), false);
        assert_eq!(call(&app, get("/", false)).await.0, StatusCode::UNAUTHORIZED);
        let (st, html) = call(&app, get("/", true)).await;
        assert_eq!(st, StatusCode::OK);
        assert!(html.contains("ken") && html.contains(&app.csrf));
        // A form without the right token (another site posting) is refused.
        let (st, _) = call(&app, post_form("/act", format!("csrf=nope&id={id}&action=hash"))).await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        let (st, _) = call(&app, post_form("/act", format!("csrf={}&id={id}&action=hash", app.csrf))).await;
        assert_eq!(st, StatusCode::SEE_OTHER);
        assert_eq!(app.store.lock().unwrap().top()[0].shown(), "###");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn the_blocklist_can_be_edited_and_rechecks_names() {
        let (app, dir) = test_app(false);
        app.store.lock().unwrap().add("bozo", 10, 1, 0, "t", &Blocklist::default(), false);
        let (st, html) = call(&app, get("/blocklist", true)).await;
        assert!(st == StatusCode::OK && html.contains("slut"), "the seed list is in place");
        let (st, _) = call(&app, post_form("/blocklist", format!("csrf={}&text=slut%0D%0Abozo", app.csrf))).await;
        assert_eq!(st, StatusCode::SEE_OTHER);
        assert_eq!(app.store.lock().unwrap().top()[0].shown(), "####");
        assert_eq!(std::fs::read_to_string(dir.join("blocklist.txt")).unwrap(), "slut\nbozo");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn the_cli_routes_need_their_header() {
        let (app, dir) = test_app(false);
        let id = app.store.lock().unwrap().add("ken", 10, 1, 0, "t", &Blocklist::default(), false);
        assert_eq!(call(&app, get("/cli/list", true)).await.0, StatusCode::FORBIDDEN);
        let r = Request::builder().uri("/cli/list").header("authorization", AUTH).header("x-admin-cli", "1").body(Body::empty()).unwrap();
        let (st, out) = call(&app, r).await;
        assert!(st == StatusCode::OK && out.contains("\tken\t"), "{out}");
        let r = Request::builder()
            .method("POST")
            .uri("/cli/act")
            .header("authorization", AUTH)
            .header("x-admin-cli", "1")
            .body(Body::from(format!("rename\t{id}\tdennis")))
            .unwrap();
        let (st, out) = call(&app, r).await;
        assert_eq!((st, out.as_str()), (StatusCode::OK, format!("{id} is now shown as dennis\n").as_str()));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn dates_and_escaping() {
        assert_eq!(when(0), "1970-01-01 00:00");
        assert_eq!(when(1_798_588_800), "2026-12-30 00:00");
        assert_eq!(esc("<a href='x'>&"), "&lt;a href=&#39;x&#39;&gt;&amp;");
    }
}
