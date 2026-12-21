use crate::app::App;
use crate::config::{self, BridgeKind, Config, CookiePolicy, Fingerprint, ProxyMode, UserAgent, EngineKind, Theme, VideoMode, SEARCH_ENGINES, WALLPAPER_PRESETS};
use crate::memory;
use crate::storage::{Entry, Shelf};

pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

const STYLE: &str = r#"
:root { --bg:#f6f7f9; --fg:#1d2128; --muted:#69707d; --card:#fff; --line:#e2e5ea; --accent:#0E9C92; --accent2:#7C42DE; --danger:#c43c3c; }
@media (prefers-color-scheme: dark) {
  :root { --bg:#0b0e14; --fg:#e8ecf2; --muted:#8f98a8; --card:#121722; --line:#1f2633; --accent:#13b5b1; }
}
* { box-sizing: border-box; }
body { margin:0; font: 15px/1.5 system-ui, sans-serif; background:var(--bg); color:var(--fg); }
main { max-width: 820px; margin: 0 auto; padding: 48px 20px 60px; }
main.start { padding-top: 14vh; }
h1 { font-weight: 650; letter-spacing: -0.02em; margin: 0 0 24px; font-size: 28px; }
h1 .logo { font-size: 40px; }
h1 .logo { color: var(--fg); }
h1 .logo span { color: var(--accent); }
h2 { font-size: 13px; text-transform: uppercase; letter-spacing: .06em; color: var(--muted); margin: 36px 0 10px; font-weight: 600; }
a { color: var(--accent); text-decoration: none; }
a:hover { text-decoration: underline; }
input, select, textarea, button { font: inherit; color: var(--fg); }
input[type=text], input[type=search], input[type=number], select, textarea {
  padding: 8px 12px; border-radius: 10px; border: 1px solid var(--line); background: var(--card); outline: none; }
input:focus, select:focus, textarea:focus { border-color: var(--accent); box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 22%, transparent); }
button, .button { padding: 8px 16px; border-radius: 10px; border: 0; background: var(--accent); color: #fff; cursor: pointer; font-weight: 600; }
.button.danger { background: var(--danger); }
form.search { display:flex; gap:8px; }
form.search input { flex:1; font-size:17px; padding:13px 18px; border-radius:14px; }
.muted { color: var(--muted); font-size: 13px; }
.tiles { display:grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 12px; }
.tile { display:flex; flex-direction:column; align-items:center; gap:8px; padding:16px 10px; border-radius:14px;
  background: var(--card); border: 1px solid var(--line); color: var(--fg); text-align:center; min-width:0;
  transition: transform .16s ease, border-color .16s ease, box-shadow .16s ease, background .16s ease; }
.tile:hover { border-color: var(--accent); text-decoration:none; transform: translateY(-3px); box-shadow: 0 8px 22px rgba(0,0,0,.18); }
.tile:active { transform: translateY(-1px); }
.avatar { width:40px; height:40px; border-radius:12px; display:grid; place-items:center; color:#fff; font-weight:700; font-size:18px; flex:none; }
.avatar.small { width:28px; height:28px; border-radius:8px; font-size:13px; }
.tile .name { font-size: 13px; width:100%; overflow:hidden; white-space:nowrap; text-overflow:ellipsis; }
.list { background: var(--card); border:1px solid var(--line); border-radius:14px; overflow:hidden; }
.row { display:flex; align-items:center; gap:12px; padding:9px 14px; border-top:1px solid var(--line); min-width:0; }
.row:first-child { border-top:0; }
.row .time { color: var(--muted); font-size:12px; width:44px; flex:none; font-variant-numeric: tabular-nums; }
.row .text { flex:1; min-width:0; }
.row .text a, .row .text .url { display:block; overflow:hidden; white-space:nowrap; text-overflow:ellipsis; }
.row .url { color: var(--muted); font-size:12px; }
.row .x { color: var(--muted); padding: 2px 8px; border-radius: 8px; flex:none; }
.row .x:hover { background: var(--bg); color: var(--danger); text-decoration:none; }
.toolbar { display:flex; gap:8px; align-items:center; margin-bottom: 16px; flex-wrap: wrap; }
.toolbar input { flex:1; min-width: 200px; }
.empty { padding: 28px; text-align:center; color: var(--muted); }
.settings { display:grid; grid-template-columns: minmax(0,1fr) minmax(0,1.2fr); gap: 14px 20px; align-items:center;
  background: var(--card); border:1px solid var(--line); border-radius:14px; padding: 18px 20px; }
.settings label.title { font-weight: 600; }
.settings .hint { display:block; color: var(--muted); font-size: 12px; font-weight: 400; }
.settings input[type=text], .settings select, .settings textarea, .settings input[type=number] { width: 100%; }
.settings textarea { min-height: 80px; resize: vertical; }
.notice { background: color-mix(in srgb, var(--accent) 14%, var(--card)); border:1px solid var(--accent); border-radius: 12px; padding: 10px 14px; margin-bottom: 18px; }
table.stats { border-collapse: collapse; width: 100%; }
table.stats td { padding: 7px 0; border-top: 1px solid var(--line); }
table.stats td:last-child { text-align: right; font-variant-numeric: tabular-nums; }
.settings .wide { grid-column: 1 / -1; }
.proscons-box { margin: -4px 0 4px; }
.proscons-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 4px 24px; }
.proscons-box summary { cursor: pointer; color: var(--accent); font-size: 13px; }
.proscons { margin-top: 10px; font-size: 13px; }
.proscons ul { list-style: none; margin: 4px 0 0; padding: 0; }
.proscons li { display: flex; gap: 8px; padding: 2px 0; }
.proscons li span { width: 12px; flex: none; font-weight: 700; }
.proscons li.pro span { color: #3fb950; }
.proscons li.con span { color: var(--danger); }
@media (max-width: 600px) { .settings { grid-template-columns: 1fr; } }
.settings-nav { position: sticky; top: 0; z-index: 5; background: var(--bg); padding: 10px 0 12px; margin-bottom: 8px; }
.settings-nav input[type=search] { width: 100%; margin-bottom: 10px; }
.chips { display: flex; flex-wrap: wrap; gap: 6px; }
.chips .chip { font-size: 12px; padding: 5px 11px; border-radius: 999px; border: 1px solid var(--line); background: var(--card); color: var(--muted); }
.chips .chip:hover { border-color: var(--accent); color: var(--fg); text-decoration: none; }
.chips .chip.active { background: var(--accent); border-color: var(--accent); color: #fff; }
.chapter { scroll-margin-top: 110px; }
.rules { display: flex; flex-direction: column; gap: 8px; width: 100%; }
.rule { display: grid; grid-template-columns: 1fr 1fr 1.2fr; gap: 6px; }
.rule input { width: 100%; }
.save-bar { position: sticky; bottom: 0; background: linear-gradient(transparent, var(--bg) 40%); padding: 16px 0 4px; margin-top: 20px; }
@media (max-width: 600px) { .rule { grid-template-columns: 1fr; } }
button, .button { transition: background .15s ease, filter .15s ease, transform .1s ease, box-shadow .15s ease; }
button:hover, .button:hover { filter: brightness(1.08); box-shadow: 0 4px 14px color-mix(in srgb, var(--accent) 30%, transparent); }
button:active, .button:active { transform: translateY(1px); filter: brightness(.96); }
.button.danger:hover { box-shadow: 0 4px 14px color-mix(in srgb, var(--danger) 32%, transparent); }
.chips .chip { transition: background .15s ease, color .15s ease, border-color .15s ease, transform .1s ease; }
.chips .chip:active { transform: translateY(1px); }
.row, .preset, .proscons-box summary { transition: background .15s ease, border-color .15s ease, box-shadow .15s ease, color .15s ease; }
.preset:hover { transform: translateY(-2px); box-shadow: 0 6px 16px rgba(0,0,0,.2); }
body.anim main { animation: poezi-fade .45s ease both; }
body.anim h1 { animation: poezi-rise .5s cubic-bezier(.2,.75,.3,1) both; }
body.anim form.search { animation: poezi-rise .5s cubic-bezier(.2,.75,.3,1) both; animation-delay: .06s; }
body.anim .tiles .tile { animation: poezi-pop .5s cubic-bezier(.2,.75,.3,1) both; }
body.anim .tiles .tile:nth-child(1){animation-delay:.08s}body.anim .tiles .tile:nth-child(2){animation-delay:.13s}
body.anim .tiles .tile:nth-child(3){animation-delay:.18s}body.anim .tiles .tile:nth-child(4){animation-delay:.23s}
body.anim .tiles .tile:nth-child(5){animation-delay:.28s}body.anim .tiles .tile:nth-child(6){animation-delay:.33s}
body.anim .tiles .tile:nth-child(7){animation-delay:.38s}body.anim .tiles .tile:nth-child(8){animation-delay:.43s}
body.anim .tiles .tile:nth-child(9){animation-delay:.48s}body.anim .tiles .tile:nth-child(10){animation-delay:.53s}
body.anim .tiles .tile:nth-child(11){animation-delay:.58s}body.anim .tiles .tile:nth-child(12){animation-delay:.63s}
body.anim .settings { animation: poezi-fade .4s ease both; }
body.anim .chapter { animation: poezi-rise .45s cubic-bezier(.2,.75,.3,1) both; }
body.anim .chapter:nth-child(2){animation-delay:.04s}body.anim .chapter:nth-child(3){animation-delay:.08s}
body.anim .chapter:nth-child(4){animation-delay:.12s}body.anim .chapter:nth-child(5){animation-delay:.16s}
body.anim .notice { animation: poezi-rise .4s ease both; }
@keyframes poezi-fade { from { opacity: 0; } to { opacity: 1; } }
@keyframes poezi-rise { from { opacity: 0; transform: translateY(16px); } to { opacity: 1; transform: translateY(0); } }
@keyframes poezi-pop { 0% { opacity: 0; transform: translateY(22px) scale(.92); } 60% { opacity: 1; } 100% { opacity: 1; transform: translateY(0) scale(1); } }
"#;

pub const WALLPAPER_MAX_BYTES: u64 = 25 * 1024 * 1024;

pub fn wallpaper_path() -> std::path::PathBuf {
    config::data_dir().join("wallpaper")
}

const WALLPAPER_STYLE: &str = r#"
body.wall { color: #f4f6fa; background: #05070d; min-height: 100vh; }
.wall-bg { position: fixed; inset: -40px; z-index: -2; background-size: cover; background-position: center; }
.wall-dim { position: fixed; inset: 0; z-index: -1; }
body.wall h1 .logo { color: #ffffff; text-shadow: 0 2px 18px rgba(0,0,0,.45); }
body.wall h2, body.wall .muted { color: rgba(244,246,250,.82); text-shadow: 0 1px 8px rgba(0,0,0,.5); }
body.wall a { color: #7ff0e8; }
body.wall form.search input { background: rgba(10,14,22,.55); color: #fff; border-color: rgba(255,255,255,.22);
  -webkit-backdrop-filter: blur(14px); backdrop-filter: blur(14px); }
body.wall form.search input::placeholder { color: rgba(255,255,255,.65); }
body.wall .tile { background: rgba(10,14,22,.5); border-color: rgba(255,255,255,.14); color: #fff;
  -webkit-backdrop-filter: blur(14px); backdrop-filter: blur(14px); }
body.wall .tile:hover { border-color: #13b5b1; background: rgba(10,14,22,.65); }
.corner { position: fixed; right: 18px; bottom: 16px; font-size: 13px; padding: 7px 14px; border-radius: 999px;
  background: rgba(10,14,22,.5); color: #fff !important; border: 1px solid rgba(255,255,255,.18);
  -webkit-backdrop-filter: blur(10px); backdrop-filter: blur(10px); }
body:not(.wall) .corner { background: var(--card); color: var(--fg) !important; border-color: var(--line); }
.presets { display:flex; gap:28px 10px; flex-wrap: wrap; padding-bottom: 20px; }
.preset { width: 92px; height: 58px; border-radius: 12px; border: 2px solid var(--line); display:block; position: relative; }
.preset.selected { border-color: var(--accent); box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 30%, transparent); }
.preset span { position:absolute; left:0; right:0; bottom:-20px; font-size: 11px; text-align:center; color: var(--muted); }
.progress { height: 10px; border-radius: 999px; background: var(--line); overflow: hidden; margin: 18px 0 8px; }
.progress div { height: 100%; background: linear-gradient(90deg, #7d4698, #13b5b1); }
.badge-ok { color: #3fbf6f; font-weight: 600; }
.badge-err { color: var(--danger); font-weight: 600; }
"#;

pub fn layout(title: &str, class: &str, body: &str) -> String {
    layout_with(title, class, "", body)
}

const SETTINGS_JS: &str = r#"
(function(){
  var search=document.getElementById('settings-search');
  var empty=document.getElementById('settings-empty');
  var chapters=[].slice.call(document.querySelectorAll('.chapter'));
  var chips=[].slice.call(document.querySelectorAll('[data-nav]'));
  function rows(sec){
    var out=[],kids=sec.querySelector('.settings').children;
    for(var i=0;i<kids.length;i+=2){out.push([kids[i],kids[i+1]]);}
    return out;
  }
  function filter(){
    var q=search.value.trim().toLowerCase(),any=false;
    chapters.forEach(function(sec){
      var shown=0,pairs=rows(sec);
      pairs.forEach(function(p){
        var t=(p[0].textContent+' '+(p[1]?p[1].textContent:'')).toLowerCase();
        var m=!q||t.indexOf(q)>=0;
        p[0].style.display=m?'':'none';
        if(p[1])p[1].style.display=m?'':'none';
        if(m)shown++;
      });
      var titleMatch=q&&sec.querySelector('h2').textContent.toLowerCase().indexOf(q)>=0;
      if(titleMatch){pairs.forEach(function(p){p[0].style.display='';if(p[1])p[1].style.display='';});shown=pairs.length;}
      sec.hidden=q&&shown===0&&!titleMatch;
      if(!sec.hidden)any=true;
    });
    empty.hidden=any;
  }
  search.addEventListener('input',filter);
  var obs=new IntersectionObserver(function(es){
    es.forEach(function(e){
      if(e.isIntersecting){
        var id=e.target.getAttribute('data-chapter');
        chips.forEach(function(c){c.classList.toggle('active',c.getAttribute('data-nav')===id);});
      }
    });
  },{rootMargin:'-10% 0px -80% 0px'});
  chapters.forEach(function(s){obs.observe(s);});
  chips.forEach(function(c){c.addEventListener('click',function(){search.value='';filter();});});
})();
"#;

fn layout_scripted(title: &str, nonce: &str, body: &str) -> String {
    format!(
        "<!doctype html><html lang=\"de\"><head><meta charset=\"utf-8\">\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'; script-src 'nonce-{nonce}'; img-src data: poezi:; form-action poezi: https: http:; base-uri 'none'\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <meta name=\"color-scheme\" content=\"light dark\"><title>{}</title><style>{STYLE}{WALLPAPER_STYLE}</style></head>\
         <body class=\"{}\"><main>{body}</main></body></html>",
        escape(title),
        body_anim_class()
    )
}

fn layout_with(title: &str, class: &str, body_class: &str, body: &str) -> String {
    format!(
        "<!doctype html><html lang=\"de\"><head><meta charset=\"utf-8\">\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'; img-src data: poezi:; form-action poezi: https: http:; base-uri 'none'\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <meta name=\"color-scheme\" content=\"light dark\"><title>{}</title><style>{STYLE}{WALLPAPER_STYLE}</style></head>\
         <body class=\"{body_class} {}\"><main class=\"{class}\">{body}</main></body></html>",
        escape(title),
        body_anim_class()
    )
}

pub fn error_page(title: &str, message_html: &str) -> String {
    layout(title, "", &format!("<h1>{}</h1><p>{message_html}</p>", escape(title)))
}

fn query(uri: &str) -> Vec<(String, String)> {
    let Some((_, q)) = uri.split_once('?') else { return Vec::new() };
    let q = q.split('#').next().unwrap_or("");
    q.split('&')
        .filter(|kv| !kv.is_empty())
        .map(|kv| {
            let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
            (config::url_decode(k), config::url_decode(v))
        })
        .collect()
}

fn param<'a>(params: &'a [(String, String)], key: &str) -> Option<&'a str> {
    params.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

fn display_title(e: &Entry) -> String {
    if e.title.trim().is_empty() { e.url.clone() } else { e.title.clone() }
}

fn short_host(url: &str) -> String {
    config::host_of(url).map(|h| h.trim_start_matches("www.").to_string()).unwrap_or_else(|| url.to_string())
}

fn avatar(url: &str) -> String {
    const COLORS: [&str; 8] = ["#0E9C92", "#7C42DE", "#D9485F", "#E08A1E", "#2F7DE1", "#3A9D4A", "#B04BB3", "#5B6B7F"];
    let host = short_host(url);
    let labels: Vec<&str> = host.split('.').collect();
    let name = if labels.len() >= 2 { labels[labels.len() - 2] } else { host.as_str() };
    let hash = name.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    let letter = name.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "?".into());
    format!("<span class=\"avatar\" style=\"background:{}\">{}</span>", COLORS[hash as usize % COLORS.len()], escape(&letter))
}

fn local_time(unix: i64) -> (String, String) {
    let dt = gtk::glib::DateTime::from_unix_local(unix).ok();
    let day = dt.as_ref().and_then(|d| d.format("%A, %e. %B %Y").ok()).map(|s| s.to_string()).unwrap_or_default();
    let time = dt.as_ref().and_then(|d| d.format("%H:%M").ok()).map(|s| s.to_string()).unwrap_or_default();
    (day, time)
}

fn search_form_target(config: &Config) -> (String, String) {
    let url = config.search_url("");
    let (base, query) = url.split_once('?').unwrap_or((&url, "q="));
    let param = query
        .split('&')
        .find(|kv| kv.ends_with('='))
        .map(|kv| kv.trim_end_matches('='))
        .unwrap_or("q");
    (base.to_string(), param.to_string())
}

fn search_form(config: &Config) -> String {
    let (action, param) = search_form_target(config);
    format!(
        "<form class=\"search\" action=\"{}\" method=\"get\">\
           <input type=\"search\" name=\"{}\" placeholder=\"Mit {} suchen\" autofocus autocomplete=\"off\">\
         </form>",
        escape(&action),
        escape(&param),
        escape(SEARCH_ENGINES.iter().find(|(id, _, _)| *id == config.search_engine).map(|e| e.1).unwrap_or("DuckDuckGo"))
    )
}

thread_local! {
    static ANIMATE: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

fn body_anim_class() -> &'static str {
    if ANIMATE.with(|a| a.get()) { "anim" } else { "" }
}

pub fn handle(uri: &str, app: &App) -> (String, Vec<u8>) {
    ANIMATE.with(|a| a.set(app.config.borrow().animations));
    let rest = uri.trim_start_matches("poezi://");
    let page = rest.split(['?', '#', '/']).next().unwrap_or("");
    let params = query(uri);
    let authorized = param(&params, "token") == Some(app.token.as_str());
    let html = match page {
        "start" | "" => start_page(app),
        "wallpaper" => return wallpaper_image(),
        "tor" => tor_page(app),
        "history" => history_page(app, &params, authorized),
        "bookmarks" => bookmarks_page(app, &params, authorized),
        "settings" => settings_page(app, &params, authorized),
        "about" => about_page(app),
        _ => error_page("Nicht gefunden", &format!("Die interne Seite <code>{}</code> gibt es nicht.", escape(uri))),
    };
    ("text/html".into(), html.into_bytes())
}

fn wallpaper_image() -> (String, Vec<u8>) {
    let path = wallpaper_path();
    let too_big = std::fs::metadata(&path).map_or(true, |m| m.len() > WALLPAPER_MAX_BYTES);
    let bytes = if too_big { Vec::new() } else { std::fs::read(&path).unwrap_or_default() };
    let (mime, _) = gtk::gio::content_type_guess(None::<&str>, &bytes);
    let mime = gtk::gio::content_type_get_mime_type(&mime).map(|m| m.to_string()).unwrap_or_default();
    if !mime.starts_with("image/") || mime.contains("svg") {
        return ("image/png".into(), Vec::new());
    }
    (mime, bytes)
}

fn wallpaper_css(config: &Config) -> Option<String> {
    let background = match config.wallpaper.as_str() {
        "" => return None,
        "custom" => {
            if !wallpaper_path().is_file() {
                return None;
            }
            "url(poezi://wallpaper)".to_string()
        }
        id => WALLPAPER_PRESETS.iter().find(|(p, _, _)| *p == id)?.2.to_string(),
    };
    let dim = config.wallpaper_dim.min(90) as f64 / 100.0;
    let blur = config.wallpaper_blur.min(40);
    Some(format!(
        "<div class=\"wall-bg\" style=\"background: {background}; background-size: cover; background-position: center; filter: blur({blur}px)\"></div>\
         <div class=\"wall-dim\" style=\"background: rgba(0,0,0,{dim})\"></div>"
    ))
}

fn start_page(app: &App) -> String {
    let config = app.config.borrow();
    let tiles_html = if config.start_show_favorites { favorite_tiles(app, Shelf::Normal) } else { String::new() };
    let wall = wallpaper_css(&config);
    layout_with(
        "Neuer Tab",
        "start",
        if wall.is_some() { "wall" } else { "" },
        &format!(
            "{}<h1><span class=\"logo\">Poezi<span>Browse</span></span></h1>{}{tiles_html}\
             <a class=\"corner\" href=\"poezi://settings#hintergrund\">Hintergrund ändern</a>",
            wall.unwrap_or_default(),
            search_form(&config)
        ),
    )
}

fn favorite_tiles(app: &App, shelf: Shelf) -> String {
    let tiles: Vec<Entry> = app.storage.bookmarks(shelf).into_iter().rev().take(24).collect();
    let tiles_html = if tiles.is_empty() {
        "<h2>Favoriten</h2><p class=\"muted\">Noch keine Favoriten. Klicke auf den ☆ in der Adressleiste oder drücke Strg+D.</p>".to_string()
    } else {
        let items: String = tiles
            .iter()
            .map(|e| {
                format!(
                    "<a class=\"tile\" href=\"{}\" title=\"{}\">{}<span class=\"name\">{}</span></a>",
                    escape(&e.url),
                    escape(&e.url),
                    avatar(&e.url),
                    escape(&display_title(e))
                )
            })
            .collect();
        format!("<h2>Favoriten</h2><div class=\"tiles\">{items}</div>")
    };
    tiles_html
}

fn history_page(app: &App, params: &[(String, String)], authorized: bool) -> String {
    let mut notice = String::new();
    if authorized {
        if param(params, "clear").is_some() {
            app.storage.clear_history();
            notice = "<div class=\"notice\">Verlauf gelöscht.</div>".into();
        }
        if let Some(url) = param(params, "delete") {
            app.storage.delete_history_entry(url);
        }
    }
    let search = param(params, "q").unwrap_or("");
    let entries = app.storage.history(search, 500);
    let token = &app.token;

    let mut body = format!(
        "<h1>Verlauf</h1>{notice}\
         <form class=\"toolbar\" action=\"poezi://history\" method=\"get\">\
           <input type=\"search\" name=\"q\" value=\"{}\" placeholder=\"Verlauf durchsuchen\">\
           <button type=\"submit\">Suchen</button>\
           <a class=\"button danger\" href=\"poezi://history?token={token}&amp;clear=1\">Alles löschen</a>\
         </form>",
        escape(search)
    );
    if entries.is_empty() {
        body.push_str("<div class=\"list\"><div class=\"empty\">Nichts gefunden.</div></div>");
    }
    let mut current_day = String::new();
    for e in &entries {
        let (day, time) = local_time(e.time);
        if day != current_day {
            if !current_day.is_empty() {
                body.push_str("</div>");
            }
            body.push_str(&format!("<h2>{}</h2><div class=\"list\">", escape(&day)));
            current_day = day;
        }
        body.push_str(&format!(
            "<div class=\"row\"><span class=\"time\">{time}</span>\
             <div class=\"text\"><a href=\"{u}\">{t}</a><span class=\"url\">{u}</span></div>\
             <a class=\"x\" title=\"Aus dem Verlauf entfernen\" href=\"poezi://history?token={token}&amp;q={q}&amp;delete={ue}\">✕</a></div>",
            u = escape(&e.url),
            t = escape(&display_title(e)),
            q = escape(&config::url_encode(search)),
            ue = escape(&config::url_encode(&e.url)),
        ));
    }
    if !current_day.is_empty() {
        body.push_str("</div>");
    }
    layout("Verlauf", "", &body)
}

fn bookmarks_page(app: &App, params: &[(String, String)], authorized: bool) -> String {
    if authorized {
        if let Some(url) = param(params, "remove") {
            app.storage.remove_bookmark(Shelf::Normal, url);
        }
    }
    let entries = app.storage.bookmarks(Shelf::Normal);
    let token = &app.token;
    let mut body = String::from("<h1>Lesezeichen</h1><div class=\"list\">");
    if entries.is_empty() {
        body.push_str("<div class=\"empty\">Noch keine Lesezeichen. Klicke auf den Stern in der Adressleiste oder drücke Strg+D.</div>");
    }
    for e in &entries {
        body.push_str(&format!(
            "<div class=\"row\">{}<div class=\"text\"><a href=\"{u}\">{t}</a><span class=\"url\">{u}</span></div>\
             <a class=\"x\" title=\"Lesezeichen entfernen\" href=\"poezi://bookmarks?token={token}&amp;remove={ue}\">✕</a></div>",
            avatar(&e.url).replace("class=\"avatar\"", "class=\"avatar small\""),
            u = escape(&e.url),
            t = escape(&display_title(e)),
            ue = escape(&config::url_encode(&e.url)),
        ));
    }
    body.push_str("</div>");
    layout("Lesezeichen", "", &body)
}

fn tor_page(app: &App) -> String {
    let status = app.tor.status();
    let refresh = if status.running && !status.ready() { "<meta http-equiv=\"refresh\" content=\"1\">" } else { "" };
    let body = if let Some(error) = &status.error {
        format!(
            "<p class=\"badge-err\">{}</p><p>Prüfe die Tor-Einstellungen unter <a href=\"poezi://settings#tor\">Einstellungen</a> \
             und öffne dann einen neuen Tor-Tab.</p>",
            escape(error)
        )
    } else if status.ready() {
        "<p class=\"badge-ok\">Verbunden mit dem Tor-Netzwerk.</p>\
         <p>Alles in Tor-Tabs läuft über Tor. Nichts wird gespeichert, und beim Schließen des letzten Tor-Tabs wird alles vergessen.</p>\
         <form class=\"search\" action=\"https://duckduckgogg42xjoc72x3sjasowoarfbgcmvfimaftt6twagswzczad.onion/\" method=\"get\"><input type=\"search\" name=\"q\" placeholder=\"Über Tor mit DuckDuckGo (.onion) suchen\" autofocus></form>\
         <h2>Prüfen</h2><p><a href=\"https://check.torproject.org/\">check.torproject.org</a> · \
         <a href=\"https://duckduckgogg42xjoc72x3sjasowoarfbgcmvfimaftt6twagswzczad.onion/\">DuckDuckGo als .onion</a></p>\
         <h2>Gut zu wissen</h2><p class=\"muted\">Tor versteckt deine IP-Adresse. Gegen Browser-Fingerprinting schützt der Tor Browser \
         besser als PoeziBrowse. Wenn es um deine Sicherheit geht (Journalismus, Aktivismus), nimm den Tor Browser.</p>"
            .to_string()
            + &favorite_tiles(app, Shelf::Tor)
    } else if status.running {
        format!(
            "<p>Verbinde mit dem Tor-Netzwerk …</p><div class=\"progress\"><div style=\"width:{}%\"></div></div><p class=\"muted\">{} % · {}</p>",
            status.progress,
            status.progress,
            escape(&status.summary)
        )
    } else {
        "<p>Tor ist aus. Öffne einen neuen Tor-Tab, um dich zu verbinden.</p>".to_string()
    };
    layout("Tor", "", &format!("<h1><span class=\"logo\">Tor-<span>Modus</span></span></h1>{body}"))
        .replacen("<head>", &format!("<head>{refresh}"), 1)
}

fn settings_page(app: &App, params: &[(String, String)], authorized: bool) -> String {
    let mut notice = String::new();
    if authorized {
        if let Some(choice) = param(params, "wallpaper") {
            let valid = choice.is_empty() || choice == "custom" || WALLPAPER_PRESETS.iter().any(|(id, _, _)| *id == choice);
            if choice == "pick" {
                if let Some(app) = app.rc() {
                    gtk::glib::idle_add_local_once(move || app.pick_wallpaper());
                }
            } else if valid {
                let mut c = app.config.borrow_mut();
                c.wallpaper = choice.to_string();
                c.save();
            }
        }
    }
    if authorized {
        let action = param(params, "passwords").map(String::from);
        if let (Some(action), Some(app)) = (action, app.rc()) {
            gtk::glib::idle_add_local_once(move || {
                let Some(window) = app.last_window_pub() else { return };
                let parent: &gtk::Window = gtk::prelude::Cast::upcast_ref(&window.window);
                match action.as_str() {
                    "setup" => app.passwords.setup_dialog(parent),
                    "manager" => app.passwords.manager_window(parent),
                    "lock" => app.passwords.lock(),
                    _ => {}
                }
            });
        }
    }
    if authorized && param(params, "save").is_some() {
        let mut c = app.config.borrow().clone();
        let bridges_before = (c.bridge_kind(), c.tor_bridges.clone());
        let text = |k: &str| param(params, k).map(|v| v.trim().to_string());
        let flag = |k: &str| param(params, k).is_some();
        let number = |k: &str, min: u32, max: u32, old: u32| text(k).and_then(|v| v.parse::<u32>().ok()).map(|v| v.clamp(min, max)).unwrap_or(old);
        if let Some(v) = text("homepage") {
            c.homepage = if v.is_empty() { Config::default().homepage } else { config::resolve_input(&v, &c) };
        }
        if let Some(v) = text("search_engine").filter(|v| SEARCH_ENGINES.iter().any(|(id, _, _)| id == v)) {
            c.search_engine = v;
        }
        c.engine = match text("engine").as_deref() {
            Some("chromium") if EngineKind::Chromium.available() => EngineKind::Chromium,
            _ => EngineKind::Webkit,
        };
        c.tab_sleep_minutes = number("tab_sleep_minutes", 0, 24 * 60, c.tab_sleep_minutes);
        c.tabs_per_process = number("tabs_per_process", 1, 50, c.tabs_per_process);
        c.memory_limit_mb = number("memory_limit_mb", 0, 64 * 1024, c.memory_limit_mb);
        c.ram_budget_mb = number("ram_budget_mb", 0, 256 * 1024, c.ram_budget_mb);
        c.default_zoom = number("default_zoom", 30, 300, (c.default_zoom * 100.0) as u32) as f64 / 100.0;
        c.saver_mode = flag("saver_mode");
        c.block_ads = flag("block_ads");
        c.restore_session = flag("restore_session");
        c.autoplay_sound = flag("autoplay_sound");
        c.hardware_acceleration = flag("hardware_acceleration");
        c.download_dir = text("download_dir").unwrap_or_default();
        c.download_ask = flag("download_ask");
        c.download_rules_enabled = flag("download_rules_enabled");
        {
            let mut rules: Vec<config::DownloadRule> = Vec::new();
            for i in 0..=c.download_rules.len() {
                let sites = text(&format!("rule_sites_{i}")).unwrap_or_default();
                let types = text(&format!("rule_types_{i}")).unwrap_or_default();
                let folder = text(&format!("rule_folder_{i}")).unwrap_or_default();
                let rule = config::DownloadRule { sites, types, folder };
                if !rule.is_empty() {
                    rules.push(rule);
                }
            }
            c.download_rules = rules;
        }
        c.animations = flag("animations");
        c.animation_speed = text("animation_speed").as_deref().and_then(config::AnimationSpeed::from_id).unwrap_or(config::AnimationSpeed::Normal);
        c.start_show_favorites = flag("start_show_favorites");
        c.https_only = flag("https_only");
        c.https_exceptions = text("https_exceptions").unwrap_or_default().lines().map(|l| l.trim().trim_start_matches("www.").to_ascii_lowercase()).filter(|l| !l.is_empty()).collect();
        c.javascript_jit = flag("javascript_jit");
        c.webrtc = flag("webrtc");
        c.local_network_protection = flag("local_network_protection");
        c.video_mode = text("video_mode").as_deref().and_then(VideoMode::from_id).unwrap_or(VideoMode::Auto);
        c.theme = match text("theme").as_deref() {
            Some("light") => Theme::Light,
            Some("dark") => Theme::Dark,
            _ => Theme::System,
        };
        c.titlebar_pattern = flag("titlebar_pattern");
        c.titlebar_animation = flag("titlebar_animation");
        c.titlebar_fps = number("titlebar_fps", 1, 60, c.titlebar_fps);
        c.wallpaper_dim = number("wallpaper_dim", 0, 90, c.wallpaper_dim);
        c.wallpaper_blur = number("wallpaper_blur", 0, 40, c.wallpaper_blur);
        c.show_favorites = flag("show_favorites");
        c.show_sidebar = flag("show_sidebar");
        c.tor_javascript = flag("tor_javascript");
        c.pm_remember = match text("pm_remember").as_deref() {
            Some("session") => config::Remember::Session,
            Some("never") => config::Remember::Never,
            _ => config::Remember::Week,
        };
        c.ignore_media_warning = flag("ignore_media_warning");
        c.address_suggestions = flag("address_suggestions");
        c.tor_https_only = flag("tor_https_only");
        c.fingerprint = match text("fingerprint").as_deref() {
            Some("off") => Fingerprint::Off,
            Some("strict") => Fingerprint::Strict,
            _ => Fingerprint::Standard,
        };
        c.webkit_compatibility_hosts = text("webkit_compatibility_hosts").unwrap_or_default()
            .lines().map(|l| l.trim().to_ascii_lowercase()).filter(|l| !l.is_empty()).collect();
        c.user_agent = match text("user_agent").as_deref() {
            Some("safari") => UserAgent::Safari,
            Some("chrome") => UserAgent::Chrome,
            Some("firefox") => UserAgent::Firefox,
            Some("custom") => UserAgent::Custom,
            _ => UserAgent::Default,
        };
        c.user_agent_custom = text("user_agent_custom").unwrap_or_default().replace(['\n', '\r'], " ").trim().to_string();
        c.proxy_url = text("proxy_url").unwrap_or_default().trim().to_string();
        c.proxy_mode = match text("proxy_mode").as_deref() {
            Some("none") => ProxyMode::None,
            Some("custom") if config::valid_proxy_url(&c.proxy_url) => ProxyMode::Custom,
            Some("custom") => c.proxy_mode,
            _ => ProxyMode::System,
        };
        c.cosmetic_fast = flag("cosmetic_fast");
        c.prewarm = flag("prewarm");
        c.malware_protection = flag("malware_protection");
        c.webkit_update_check = flag("webkit_update_check");
        c.remember_logins = flag("remember_logins");
        c.clear_cookies_on_exit = flag("clear_cookies_on_exit");
        c.clear_cache_on_exit = flag("clear_cache_on_exit");
        c.clear_history_on_exit = flag("clear_history_on_exit");
        c.remember_permissions = flag("remember_permissions");
        c.cookie_policy = match text("cookie_policy").as_deref() {
            Some("all") => CookiePolicy::All,
            Some("none") => CookiePolicy::None,
            _ => CookiePolicy::NoThirdParty,
        };
        let old_permissions = std::mem::take(&mut c.permissions);
        for (i, p) in old_permissions.into_iter().enumerate() {
            match text(&format!("perm_{i}")).as_deref() {
                Some("allow") => c.permissions.push(config::SitePermission { allow: true, ..p }),
                Some("deny") => c.permissions.push(config::SitePermission { allow: false, ..p }),
                Some("remove") => {}
                _ => c.permissions.push(p),
            }
        }
        let old_certificates = std::mem::take(&mut c.allowed_certificates);
        for (i, cert) in old_certificates.into_iter().enumerate() {
            if text(&format!("cert_{i}")).as_deref() != Some("block") {
                c.allowed_certificates.push(cert);
            }
        }
        c.proxy_ignore = text("proxy_ignore").unwrap_or_default().lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
        let bridge_kind = text("tor_bridge_kind").as_deref().and_then(BridgeKind::from_id);
        c.tor_use_bridges = bridge_kind.is_some();
        if bridge_kind.is_some() {
            c.tor_bridge_kind = bridge_kind;
        }
        c.tor_bridges = crate::tor::clean_bridges(&text("tor_bridges").unwrap_or_default().lines().map(String::from).collect::<Vec<_>>());
        c.block_allowlist = text("block_allowlist")
            .unwrap_or_default()
            .lines()
            .map(|l| l.trim().trim_start_matches("www.").to_ascii_lowercase())
            .filter(|l| !l.is_empty())
            .collect();
        c.save();
        let bridges_changed = bridges_before != (c.bridge_kind(), c.tor_bridges.clone());
        *app.config.borrow_mut() = c;
        if bridges_changed && app.tor.is_running() {
            app.tor.stop();
            app.tor.start(&app.config.borrow());
        }
        app.apply_appearance();
        app.layout_changed();
        app.passwords.remember_changed();
        app.apply_proxy();
        for engine in app.engines() {
            engine.refresh_filters();
        }
        notice = "<div class=\"notice\">Gespeichert. Mit * markierte Einstellungen wirken nach einem Neustart von PoeziBrowse.</div>".into();
    }

    let c = app.config.borrow();
    let checked = |b: bool| if b { " checked" } else { "" };
    let engines: String = SEARCH_ENGINES
        .iter()
        .map(|(id, name, _)| format!("<option value=\"{id}\"{}>{name}</option>", if *id == c.search_engine { " selected" } else { "" }))
        .collect();
    let chromium_disabled = if EngineKind::Chromium.available() { "" } else { " disabled" };
    let row = |title: &str, hint: &str, input: String| {
        format!("<label class=\"title\">{title}<span class=\"hint\">{hint}</span></label><div>{input}</div>")
    };
    let rows = [
        row("Startseite", "Für neue Tabs und Fenster", format!("<input type=\"text\" name=\"homepage\" value=\"{}\">", escape(&c.homepage))),
        row("Suchmaschine", "", format!("<select name=\"search_engine\">{engines}</select>")),
        row(
            "Engine für neue Tabs",
            "Gilt ab der ersten Webseite im normalen Tab. Interne Seiten, private und Tor-Tabs bleiben in WebKit. Chromium hat separate Cookies und verwendet den WebKit-Blocker nicht.",
            format!(
                "<select name=\"engine\"><option value=\"webkit\"{}>WebKit</option><option value=\"chromium\"{}{chromium_disabled}>Chromium{}</option></select>",
                if c.engine == EngineKind::Webkit { " selected" } else { "" },
                if c.engine == EngineKind::Chromium { " selected" } else { "" },
                if chromium_disabled.is_empty() { "" } else { " (nicht eingebaut)" }
            ),
        ),
        row("Tabs schlafen legen nach", "Minuten ohne Benutzung, 0 = nie", format!("<input type=\"number\" min=\"0\" name=\"tab_sleep_minutes\" value=\"{}\">", c.tab_sleep_minutes)),
        row("RAM-Budget (MB)", "Bei Überschreitung schläft ein ungenutzter Hintergrund-Tab frühestens nach einer Minute ein. 0 = aus", format!("<input type=\"number\" min=\"0\" name=\"ram_budget_mb\" value=\"{}\">", c.ram_budget_mb)),
        row("Tabs pro Prozess *", "Nur Tabs derselben Website teilen sich einen Prozess – so reißt ein Absturz keine anderen Seiten mit", format!("<input type=\"number\" min=\"1\" max=\"50\" name=\"tabs_per_process\" value=\"{}\">", c.tabs_per_process)),
        row("Speicherlimit pro Prozess (MB) *", "Darüber gibt WebKit Caches frei, 0 = Standard", format!("<input type=\"number\" min=\"0\" name=\"memory_limit_mb\" value=\"{}\">", c.memory_limit_mb)),
        row("RAM-Sparmodus *", "Kleinere Caches für Bilder und Skripte", format!("<input type=\"checkbox\" name=\"saver_mode\"{}>", checked(c.saver_mode))),
        row("Werbung und Tracker blockieren *", "EasyList, EasyPrivacy, EasyList Germany", format!("<input type=\"checkbox\" name=\"block_ads\"{}>", checked(c.block_ads))),
        row("Blocker-Ausnahmen", "Eine Domain pro Zeile", format!("<textarea name=\"block_allowlist\">{}</textarea>", escape(&c.block_allowlist.join("\n")))),
        row("Tabs beim Start wiederherstellen", "", format!("<input type=\"checkbox\" name=\"restore_session\"{}>", checked(c.restore_session))),
        row("Videos mit Ton automatisch abspielen *", "", format!("<input type=\"checkbox\" name=\"autoplay_sound\"{}>", checked(c.autoplay_sound))),
        row("Hardwarebeschleunigung *", "In Chromium-Tabs: GPU-Rasterung für flüssiges Scrollen. Bei Grafikproblemen (schwarze Seiten) abschalten – dann rendert Chromium per Software", format!("<input type=\"checkbox\" name=\"hardware_acceleration\"{}>", checked(c.hardware_acceleration))),
        row("Video-Darstellung *", "Wenn Videos grün oder flackernd erscheinen (häufig bei NVIDIA): „Kompatibel“ oder „Software“ wählen", {
            let opt = |v: &str, l: &str, sel: bool| format!("<option value=\"{v}\"{}>{l}</option>", if sel { " selected" } else { "" });
            format!(
                "<select name=\"video_mode\">{}{}{}{}</select>",
                opt("auto", "Automatisch (empfohlen)", c.video_mode == VideoMode::Auto),
                opt("compatible", "Kompatibel – ohne GL-Video-Sink", c.video_mode == VideoMode::Compatible),
                opt("software", "Software-Video – größte Kompatibilität", c.video_mode == VideoMode::Software),
                opt("gpu", "GPU – volle Beschleunigung", c.video_mode == VideoMode::Gpu)
            )
        }),
        row("Schnelle Werbeblocker-Regeln", "Nur seitenspezifische Ausblende-Regeln – große Seiten bauen spürbar schneller auf, Werbung wird weiter geblockt", format!("<input type=\"checkbox\" name=\"cosmetic_fast\"{}>", checked(c.cosmetic_fast))),
        row("Neue Tabs vorladen *", "Hält einen Web-Prozess bereit, damit neue Tabs sofort starten (ca. 60 MB RAM)", format!("<input type=\"checkbox\" name=\"prewarm\"{}>", checked(c.prewarm))),
        row("Vorschläge in der Adressleiste", "Zeigt beim Tippen passende Favoriten und Seiten aus dem Verlauf", format!("<input type=\"checkbox\" name=\"address_suggestions\"{}>", checked(c.address_suggestions))),
        row("Hinweis auf fehlende Video-Plugins ausblenden", "", format!("<input type=\"checkbox\" name=\"ignore_media_warning\"{}>", checked(c.ignore_media_warning))),
        row("Standard-Zoom (%)", "", format!("<input type=\"number\" min=\"30\" max=\"300\" name=\"default_zoom\" value=\"{}\">", (c.default_zoom * 100.0).round())),
    ];
    let theme_option = |value: &str, label: &str, theme: Theme| {
        format!("<option value=\"{value}\"{}>{label}</option>", if c.theme == theme { " selected" } else { "" })
    };
    let token = &app.token;
    let preset_link = |id: &str, name: &str, background: &str| {
        format!(
            "<a class=\"preset{}\" href=\"poezi://settings?token={token}&amp;wallpaper={id}#hintergrund\" title=\"{name}\" style=\"background:{}\"><span>{name}</span></a>",
            if c.wallpaper == id { " selected" } else { "" },
            escape(background)
        )
    };
    let mut presets = preset_link("", "Keins", "var(--card)");
    for (id, name, css) in WALLPAPER_PRESETS {
        presets.push_str(&preset_link(id, name, css));
    }
    if wallpaper_path().is_file() {
        presets.push_str(&preset_link("custom", "Eigenes Bild", "url(poezi://wallpaper) center/cover"));
    }
    let wallpaper_rows = [
        row(
            "Hintergrund der Startseite",
            "Klicke auf eine Vorlage oder wähle ein eigenes Bild",
            format!(
                "<div class=\"presets\">{presets}</div><p style=\"margin-top:30px\"><a class=\"button\" href=\"poezi://settings?token={token}&amp;wallpaper=pick#hintergrund\">Eigenes Bild wählen …</a></p>"
            ),
        ),
        row("Abdunkeln (%)", "Damit Suchfeld und Kacheln gut lesbar bleiben", format!("<input type=\"number\" min=\"0\" max=\"90\" name=\"wallpaper_dim\" value=\"{}\">", c.wallpaper_dim)),
        row("Unschärfe (Pixel)", "0 = gestochen scharf", format!("<input type=\"number\" min=\"0\" max=\"40\" name=\"wallpaper_blur\" value=\"{}\">", c.wallpaper_blur)),
    ];
    let lyrebird = crate::tor::bundled_lyrebird().or_else(|| crate::tor::find_binary(&["lyrebird"]));
    let transports = match &lyrebird {
        Some(path) => format!("<span class=\"badge-ok\">✓ lyrebird</span> <span class=\"muted\">{}</span>", escape(&path.display().to_string())),
        None => "<span class=\"badge-err\">lyrebird fehlt – PoeziBrowse bitte neu installieren</span>".into(),
    };
    let kind = c.bridge_kind();
    let option = |id: &str, label: &str, selected: bool| format!("<option value=\"{id}\"{}>{label}</option>", if selected { " selected" } else { "" });
    let bridge_select = format!(
        "<select name=\"tor_bridge_kind\">{}{}{}{}{}</select>",
        option("none", "Keine Brücke – direkt verbinden", kind.is_none()),
        option("obfs4", "obfs4 (eingebaut) – empfohlen", kind == Some(BridgeKind::Obfs4)),
        option("snowflake", "Snowflake (eingebaut) – bei starker Zensur", kind == Some(BridgeKind::Snowflake)),
        option("meek", "meek (eingebaut) – Notlösung", kind == Some(BridgeKind::Meek)),
        option("custom", "Eigene Brücken (unten eintragen)", kind == Some(BridgeKind::Custom)),
    );
    let pros_cons = [
        ("Keine Brücke", &["Am schnellsten", "Keine Zusatzprogramme nötig"][..], &["Dein Internetanbieter sieht, dass du Tor benutzt", "Geht nicht, wo Tor gesperrt ist"][..]),
        ("obfs4 (eingebaut)", &["Tarnt Tor als zufälliges Rauschen – schwer zu erkennen", "Schnell und stabil", "Gute Wahl für die meisten Netze"][..], &["Die eingebauten Adressen sind öffentlich und in manchen Ländern gesperrt (z. B. China, Iran, Russland) – dann eigene Brücken nehmen"][..]),
        ("Snowflake (eingebaut)", &["Klappt oft auch bei starker Zensur", "Läuft über ständig wechselnde Freiwilligen-Proxys (WebRTC) – kaum komplett zu sperren"][..], &["Langsamer als obfs4", "Verbindung kann schwanken oder kurz abreißen"][..]),
        ("meek (eingebaut)", &["Versteckt sich hinter einem großen CDN – Sperren würde viele andere Seiten treffen"][..], &["Sehr langsam", "Nur als Notlösung, wenn nichts anderes geht"][..]),
        ("Eigene Brücken", &["Private Brücken sind kaum bekannt und selten gesperrt", "Auch webtunnel möglich – sieht aus wie normales HTTPS"][..], &["Musst du selbst besorgen (bridges.torproject.org, E-Mail oder Telegram) und eintragen"][..]),
    ];
    let pros_cons: String = pros_cons
        .iter()
        .map(|(name, pros, cons)| {
            let list = |items: &[&str], class: &str, sign: &str| items.iter().map(|i| format!("<li class=\"{class}\"><span>{sign}</span>{i}</li>")).collect::<String>();
            format!("<div class=\"proscons\"><b>{name}</b><ul>{}{}</ul></div>", list(pros, "pro", "+"), list(cons, "con", "−"))
        })
        .collect();
    let tor_installed = crate::tor::find_binary(&["tor"]).is_some();
    let tor_rows = [
        row(
            "Tor",
            "Tor-Tabs öffnest du über die Seitenleiste, das Menü oder Strg+Umschalt+U",
            if tor_installed {
                "<span class=\"badge-ok\">✓ installiert</span>".into()
            } else {
                format!("<span class=\"badge-err\">nicht installiert – {}</span>", crate::system::tor_install_command())
            },
        ),
        row("Nur HTTPS im Tor-Modus", "Unverschlüsselte Seiten werden auf HTTPS umgestellt oder blockiert, damit der Ausgangsknoten nichts mitlesen kann (.onion-Seiten sind ausgenommen)", format!("<input type=\"checkbox\" name=\"tor_https_only\"{}>", checked(c.tor_https_only))),
        row("JavaScript im Tor-Modus", "Aus ist sicherer, viele Seiten funktionieren dann aber nicht", format!("<input type=\"checkbox\" name=\"tor_javascript\"{}>", checked(c.tor_javascript))),
        row(
            "Brücke",
            "Brücken helfen, wenn Tor in deinem Netz blockiert ist oder niemand sehen soll, dass du Tor benutzt",
            bridge_select,
        ),
        format!("<div class=\"wide\"><details class=\"proscons-box\"><summary>Vor- und Nachteile der Brücken</summary><div class=\"proscons-grid\">{pros_cons}</div></details></div>"),
        row(
            "Eigene Brücken",
            "Nur für „Eigene Brücken“. Eine pro Zeile, von <a href=\"https://bridges.torproject.org/options\">bridges.torproject.org</a>",
            format!("<textarea name=\"tor_bridges\" placeholder=\"obfs4 1.2.3.4:443 FINGERPRINT cert=… iat-mode=0\">{}</textarea>", escape(&c.tor_bridges.join("\n"))),
        ),
        row("Brücken-Programm", "Für obfs4, Snowflake, meek und webtunnel", transports),
    ];
    let select = |name: &str, options: &[(&str, &str, bool)]| {
        let options: String = options
            .iter()
            .map(|(value, label, selected)| format!("<option value=\"{value}\"{}>{label}</option>", if *selected { " selected" } else { "" }))
            .collect();
        format!("<select name=\"{name}\">{options}</select>")
    };
    let proxy_warning = if !c.proxy_url.is_empty() && !config::valid_proxy_url(&c.proxy_url) {
        "<br><span class=\"badge-err\">Ungültige Proxy-Adresse – Beispiel: socks5://127.0.0.1:1080</span>"
    } else {
        ""
    };
    let privacy_rows = [
        row(
            "Schutz vor Fingerprinting *",
            "Standard: Canvas- und Audio-Fingerprints werden verrauscht, Grafikkarte und Prozessorkerne verborgen, Global Privacy Control gesendet. Streng: zusätzlich ohne WebGL, WebRTC, Gamepads und Sprachausgabe, Zeitzone UTC, Sprache Englisch. Tor-Tabs sind immer streng.",
            select("fingerprint", &[
                ("off", "Aus", c.fingerprint == Fingerprint::Off),
                ("standard", "Standard (empfohlen)", c.fingerprint == Fingerprint::Standard),
                ("strict", "Streng – manche Seiten funktionieren nicht", c.fingerprint == Fingerprint::Strict),
            ]),
        ),
        row(
            "WebKit-Kompatibilität *",
            "Bei Problemen mit Anmeldungen oder Captchas hier einen genauen Hostnamen pro Zeile eintragen. Auf diesen HTTPS-Seiten entfallen die Skripte für Fingerprinting-Schutz und Videoformate. Das erleichtert die Wiedererkennung. Gilt nur in normalen Tabs und außerhalb des strengen Modus.",
            format!("<textarea name=\"webkit_compatibility_hosts\" placeholder=\"login.example.org\">{}</textarea>", escape(&c.webkit_compatibility_hosts.join("\n"))),
        ),
        row(
            "User-Agent *",
            "Wie sich PoeziBrowse bei Webseiten ausgibt. Bei „Streng“ und in Tor-Tabs immer Safari, weil das zur Engine passt",
            select("user_agent", &[
                ("default", "Standard (WebKitGTK unter Linux)", c.user_agent == UserAgent::Default),
                ("safari", "Safari auf macOS – unauffälligste Wahl", c.user_agent == UserAgent::Safari),
                ("chrome", "Chrome auf Windows", c.user_agent == UserAgent::Chrome),
                ("firefox", "Firefox auf Windows", c.user_agent == UserAgent::Firefox),
                ("custom", "Eigener (unten eintragen)", c.user_agent == UserAgent::Custom),
            ]),
        ),
        row("Eigener User-Agent *", "Nur für „Eigener“", format!("<input type=\"text\" name=\"user_agent_custom\" value=\"{}\" placeholder=\"Mozilla/5.0 …\">", escape(&c.user_agent_custom))),
        row(
            "Proxy",
            "Gilt sofort für normale und private Tabs. Tor-Tabs gehen immer über Tor",
            select("proxy_mode", &[
                ("system", "Wie im System eingestellt", c.proxy_mode == ProxyMode::System),
                ("none", "Kein Proxy", c.proxy_mode == ProxyMode::None),
                ("custom", "Eigener Proxy (unten eintragen)", c.proxy_mode == ProxyMode::Custom),
            ]),
        ),
        row(
            "Proxy-Adresse",
            "http://, https://, socks4:// oder socks5:// mit Port, z. B. socks5://127.0.0.1:1080 oder http://benutzer:passwort@proxy:3128",
            format!("<input type=\"text\" name=\"proxy_url\" value=\"{}\" placeholder=\"socks5://127.0.0.1:1080\">{proxy_warning}", escape(&c.proxy_url)),
        ),
        row("Ohne Proxy", "Eine Adresse pro Zeile, z. B. localhost oder 192.168.0.0/16", format!("<textarea name=\"proxy_ignore\">{}</textarea>", escape(&c.proxy_ignore.join("\n")))),
    ];
    let permission_rows: String = if c.permissions.is_empty() {
        row("Gemerkte Berechtigungen", "Noch keine – sobald du einer Seite etwas erlaubst oder verbietest, steht es hier", String::new())
    } else {
        c.permissions
            .iter()
            .enumerate()
            .map(|(i, p)| {
                row(
                    &escape(&p.host),
                    p.kind.label(),
                    select(&format!("perm_{i}"), &[
                        ("allow", "Erlaubt", p.allow),
                        ("deny", "Blockiert", !p.allow),
                        ("remove", "Entfernen – beim nächsten Mal fragen", false),
                    ]),
                )
            })
            .collect()
    };
    let certificate_rows: String = if c.allowed_certificates.is_empty() {
        row("Zugelassene Zertifikate", "Keine – ungültige Zertifikate werden immer blockiert. Bei einer Warnung kannst du mit „Trotzdem zulassen“ eine Ausnahme machen", String::new())
    } else {
        c.allowed_certificates
            .iter()
            .enumerate()
            .map(|(i, cert)| {
                let fingerprint = cert.fingerprint();
                row(
                    &escape(&cert.host),
                    &format!("Ungültiges Zertifikat zugelassen · SHA-256 <code title=\"{fingerprint}\">{}…</code>", &fingerprint[..fingerprint.len().min(23)]),
                    select(&format!("cert_{i}"), &[("allow", "Zugelassen", true), ("block", "Wieder blockieren", false)]),
                )
            })
            .collect()
    };
    let security_rows = [
        row(
            "Nur HTTPS",
            "Unverschlüsselte Seiten werden auf HTTPS umgestellt; klappt das nicht, kommt eine Warnung statt der Seite. Schützt vor Mitlesen und Manipulation im Netz",
            format!("<input type=\"checkbox\" name=\"https_only\"{}>", checked(c.https_only)),
        ),
        row(
            "HTTPS-Ausnahmen",
            "Eine Domain pro Zeile, die auch über HTTP laden darf (z. B. Geräte im Heimnetz)",
            format!("<textarea name=\"https_exceptions\">{}</textarea>", escape(&c.https_exceptions.join("\n"))),
        ),
        row(
            "WebRTC *",
            "WebRTC kann für Videochats deine echte IP-Adresse preisgeben (auch hinter Proxy). Aus, wenn du es nicht brauchst. In Tor-Tabs und bei „Streng“ immer aus",
            format!("<input type=\"checkbox\" name=\"webrtc\"{}>", checked(c.webrtc)),
        ),
        row(
            "Schutz des lokalen Netzwerks *",
            "Verhindert, dass Webseiten im Hintergrund deinen Router oder Geräte im Heimnetz (127.0.0.1, 192.168.x, 10.x) abfragen – ein häufiger Angriffsweg (CSRF/SSRF)",
            format!("<input type=\"checkbox\" name=\"local_network_protection\"{}>", checked(c.local_network_protection)),
        ),
        row(
            "JavaScript-JIT *",
            "Der JIT macht JavaScript schneller, ist aber eine häufige Angriffsfläche. Aus = etwas langsamer, aber härter. In Tor-Tabs ratsam",
            format!("<input type=\"checkbox\" name=\"javascript_jit\"{}>", checked(c.javascript_jit)),
        ),
        row(
            "Logins merken",
            "Cookies werden verschlüsselt gespeichert (ChaCha20-Poly1305, Schlüssel im TPM-Chip bzw. Schlüsselbund) – nie im Klartext auf der Festplatte. So bleibst du z. B. bei GitHub angemeldet",
            format!("<input type=\"checkbox\" name=\"remember_logins\"{}>", checked(c.remember_logins)),
        ),
        row(
            "Cookies *",
            "Drittanbieter-Cookies sind der Hauptweg, auf dem Werbefirmen dich über Seiten hinweg verfolgen",
            select("cookie_policy", &[
                ("nothirdparty", "Drittanbieter-Cookies blockieren (empfohlen)", c.cookie_policy == CookiePolicy::NoThirdParty),
                ("all", "Alle erlauben", c.cookie_policy == CookiePolicy::All),
                ("none", "Alle blockieren – Logins funktionieren dann nicht", c.cookie_policy == CookiePolicy::None),
            ]),
        ),
        row(
            "Beim Beenden löschen",
            "Was PoeziBrowse beim Schließen wegwirft",
            format!(
                "<label><input type=\"checkbox\" name=\"clear_cookies_on_exit\"{}> Cookies und Logins</label><br>\
                 <label><input type=\"checkbox\" name=\"clear_cache_on_exit\"{}> Cache</label><br>\
                 <label><input type=\"checkbox\" name=\"clear_history_on_exit\"{}> Verlauf</label>",
                checked(c.clear_cookies_on_exit),
                checked(c.clear_cache_on_exit),
                checked(c.clear_history_on_exit)
            ),
        ),
        row(
            "Schutz vor Schadseiten",
            "Blockiert bekannte Malware- und Phishing-Seiten (URLhaus, Phishing Filter – offene Listen, ohne Google, ohne Telemetrie). Du kannst eine Seite trotzdem öffnen",
            format!("<input type=\"checkbox\" name=\"malware_protection\"{}>", checked(c.malware_protection)),
        ),
        row(
            "Warnen, wenn WebKit veraltet ist",
            &format!(
                "Prüft einmal am Tag auf webkitgtk.org, ob es für deine Engine (WebKitGTK {}) Sicherheitsupdates gibt",
                crate::system::webkit_version()
            ),
            format!("<input type=\"checkbox\" name=\"webkit_update_check\"{}>", checked(c.webkit_update_check)),
        ),
        row(
            "Website-Berechtigungen merken",
            "Kamera, Mikrofon, Standort und Benachrichtigungen pro Seite merken statt jedes Mal zu fragen",
            format!("<input type=\"checkbox\" name=\"remember_permissions\"{}>", checked(c.remember_permissions)),
        ),
    ];
    let rule_inputs: String = c
        .download_rules
        .iter()
        .map(Some)
        .chain(std::iter::once(None))
        .enumerate()
        .map(|(i, rule)| {
            let r = rule.cloned().unwrap_or_default();
            format!(
                "<div class=\"rule\"><input type=\"text\" name=\"rule_sites_{i}\" value=\"{}\" placeholder=\"Seiten, z. B. mp3.cc (leer = alle)\">\
                 <input type=\"text\" name=\"rule_types_{i}\" value=\"{}\" placeholder=\"Typen, z. B. mp3, flac\">\
                 <input type=\"text\" name=\"rule_folder_{i}\" value=\"{}\" placeholder=\"Ordner, z. B. ~/Musik\"></div>",
                escape(&r.sites),
                escape(&r.types),
                escape(&r.folder)
            )
        })
        .collect();
    let download_rows = [
        row("Download-Ordner", "Leer = Standard-Downloadordner", format!("<input type=\"text\" name=\"download_dir\" value=\"{}\" placeholder=\"{}\">", escape(&c.download_dir), escape(&c.download_dir().to_string_lossy()))),
        row("Beim Herunterladen nach Ort fragen", "Zeigt den Speichern-Dialog deines Systems. Aus = direkt in den Download-Ordner", format!("<input type=\"checkbox\" name=\"download_ask\"{}>", checked(c.download_ask))),
        row("Ordner-Regeln verwenden", "Bestimmte Seiten oder Dateitypen landen ohne Nachfrage im gewählten Ordner – spart das ständige Ordnersuchen", format!("<input type=\"checkbox\" name=\"download_rules_enabled\"{}>", checked(c.download_rules_enabled))),
        row("Regeln", "Pro Zeile: Seiten (kommagetrennt, leer = alle), Dateitypen (kommagetrennt, leer = alle), Zielordner. Eine Regel greift, wenn Seite und Typ passen", format!("<div class=\"rules\">{rule_inputs}</div>")),
    ];
    let password_rows = [
        row("Passwortmanager", "KeePassXC-Datenbank oder eigener Manager", escape(&app.passwords.status_text())),
        row(
            "Master-Passwort merken",
            "„Nie“ lässt den Passwortmanager dauerhaft gesperrt: das Master-Passwort wird bei jeder Nutzung abgefragt und nirgends gespeichert",
            {
                let selected = |m: config::Remember| if c.pm_remember == m { " selected" } else { "" };
                format!(
                    "<select name=\"pm_remember\"><option value=\"week\"{}>7 Tage (verschlüsselt mit dem TPM-Chip)</option>\
                     <option value=\"session\"{}>Bis PoeziBrowse geschlossen wird</option>\
                     <option value=\"never\"{}>Nie – jedes Mal fragen</option></select>",
                    selected(config::Remember::Week),
                    selected(config::Remember::Session),
                    selected(config::Remember::Never)
                )
            },
        ),
        row(
            "",
            "Ausfüllen nur nach Klick auf den Schlüssel, Speichern nur nach „Ja“. Das Master-Passwort wird mit dem TPM-Chip verschlüsselt und nach 7 Tagen neu abgefragt.",
            format!(
                "<a class=\"button\" href=\"poezi://settings?token={token}&amp;passwords=setup#passwoerter\">Einrichten / ändern</a> \
                 <a class=\"button\" href=\"poezi://settings?token={token}&amp;passwords=manager#passwoerter\">Öffnen</a> \
                 <a class=\"button danger\" href=\"poezi://settings?token={token}&amp;passwords=lock#passwoerter\">Sperren</a>"
            ),
        ),
    ];
    let appearance = [
        row(
            "Erscheinungsbild",
            "Für Menüs, Dialoge und Seiten, die hell und dunkel können",
            format!(
                "<select name=\"theme\">{}{}{}</select>",
                theme_option("system", "Wie das System", Theme::System),
                theme_option("light", "Hell", Theme::Light),
                theme_option("dark", "Dunkel", Theme::Dark)
            ),
        ),
        row(
            "Muster in der Fensterleiste",
            "Die Höhenlinien hinter Adressleiste und Fensterknöpfen. Ohne sie bleibt der Farbverlauf.",
            format!("<input type=\"checkbox\" name=\"titlebar_pattern\"{}>", checked(c.titlebar_pattern)),
        ),
        row(
            "Muster bewegen",
            "Die Linien wandern langsam durch die Leiste. Kostet ein wenig Rechenzeit.",
            format!("<input type=\"checkbox\" name=\"titlebar_animation\"{}>", checked(c.titlebar_animation)),
        ),
        row(
            "Bilder je Sekunde",
            "Wie oft die Leiste neu gezeichnet wird. Die Geschwindigkeit bleibt gleich – mehr heißt glatter und teurer.",
            format!("<input type=\"number\" min=\"1\" max=\"60\" name=\"titlebar_fps\" value=\"{}\">", c.titlebar_fps),
        ),
        row("Favoritenleiste", "Deine Lesezeichen unter der Adressleiste", format!("<input type=\"checkbox\" name=\"show_favorites\"{}>", checked(c.show_favorites))),
        row("Favoriten auf der Startseite", "Die Kacheln mit deinen Lesezeichen auf neuen Tabs", format!("<input type=\"checkbox\" name=\"start_show_favorites\"{}>", checked(c.start_show_favorites))),
        row("Seitenleiste links", "Lesezeichen, Verlauf, Downloads, Tor und mehr", format!("<input type=\"checkbox\" name=\"show_sidebar\"{}>", checked(c.show_sidebar))),
        row("Animationen", "Sanfte Übergänge für Seitenleiste, Panels, Menüs und Popups. Aus wirkt schneller und spart Rechenzeit", format!("<input type=\"checkbox\" name=\"animations\"{}>", checked(c.animations))),
        row("Tempo der Animationen", "", select("animation_speed", &[
            ("fast", "Schnell", c.animation_speed == config::AnimationSpeed::Fast),
            ("normal", "Normal", c.animation_speed == config::AnimationSpeed::Normal),
            ("slow", "Langsam", c.animation_speed == config::AnimationSpeed::Slow),
        ])),
    ];
    let chapters = [
        ("erscheinungsbild", "Erscheinungsbild", appearance.concat()),
        ("hintergrund", "Hintergrund", wallpaper_rows.concat()),
        ("privatsphaere", "Privatsphäre", privacy_rows.concat()),
        ("sicherheit", "Sicherheit", security_rows.concat()),
        ("downloads", "Downloads", download_rows.concat()),
        ("zertifikate", "Zertifikate", certificate_rows),
        ("berechtigungen", "Berechtigungen", permission_rows),
        ("tor", "Tor-Modus", tor_rows.concat()),
        ("passwoerter", "Passwörter", password_rows.concat()),
        ("browser", "Browser", rows.concat()),
    ];
    let nav: String = chapters
        .iter()
        .map(|(id, title, _)| format!("<a class=\"chip\" href=\"#{id}\" data-nav=\"{id}\">{title}</a>"))
        .collect();
    let sections: String = chapters
        .iter()
        .map(|(id, title, body)| format!("<section class=\"chapter\" id=\"{id}\" data-chapter=\"{id}\"><h2>{title}</h2><div class=\"settings\">{body}</div></section>"))
        .collect();
    let nonce = crate::app::random_token();
    let body = format!(
        "<h1>Einstellungen</h1>{notice}\
         <div class=\"settings-nav\"><input type=\"search\" id=\"settings-search\" placeholder=\"Einstellungen durchsuchen …\" autocomplete=\"off\">\
         <div class=\"chips\">{nav}</div></div>\
         <form action=\"poezi://settings\" method=\"get\">\
         <input type=\"hidden\" name=\"token\" value=\"{}\"><input type=\"hidden\" name=\"save\" value=\"1\">{sections}\
         <p id=\"settings-empty\" class=\"muted\" hidden>Keine passende Einstellung.</p>\
         <p class=\"save-bar\"><button type=\"submit\">Speichern</button></p></form>\
         <script nonce=\"{nonce}\">{SETTINGS_JS}</script>",
        app.token
    );
    layout_scripted("Einstellungen", &nonce, &body)
}

fn about_page(app: &App) -> String {
    let c = app.config.borrow();
    let processes: String = memory::breakdown()
        .into_iter()
        .map(|(name, bytes)| format!("<tr><td>{}</td><td>{}</td></tr>", escape(&name), memory::format_bytes(bytes)))
        .collect();
    let blocker = match app.blocker_rules() {
        Some(true) => "aktiv",
        Some(false) => "wird vorbereitet …",
        None => "aus",
    };
    layout(
        "Über PoeziBrowse",
        "",
        &format!(
            "<h1><span class=\"logo\">Poezi<span>Browse</span></span> {}</h1>\
             <p>Ein schlanker Browser für Linux, geschrieben in Rust. Ohne Telemetrie, ohne Konto, ohne Hintergrunddienste.</p>\
             <h2>Arbeitsspeicher</h2><table class=\"stats\">{processes}</table>\
             <h2>Status</h2><table class=\"stats\">\
               <tr><td>Engine für neue Tabs</td><td>{}</td></tr>\
               <tr><td>Chromium eingebaut</td><td>{}</td></tr>\
               <tr><td>Werbe- und Trackerblocker</td><td>{blocker}</td></tr>\
               <tr><td>Tabs schlafen nach</td><td>{}</td></tr>\
               <tr><td>Tabs pro Prozess</td><td>{}</td></tr>\
               <tr><td>RAM-Budget</td><td>{}</td></tr></table>\
             <h2>Letzte Ladezeiten</h2>{}\
             <p class=\"muted\" style=\"margin-top:28px\">Quellcode: <a href=\"https://github.com/poezi123/poezibrowse\">github.com/poezi123/poezibrowse</a></p>",
            config::VERSION,
            c.engine.label(),
            if EngineKind::Chromium.available() { "ja" } else { "nein" },
            if c.tab_sleep_minutes == 0 { "nie".to_string() } else { format!("{} min", c.tab_sleep_minutes) },
            c.tabs_per_process,
            if c.ram_budget_mb == 0 { "aus".to_string() } else { format!("{} MB", c.ram_budget_mb) },
            {
                let times = crate::engine::webkit::load_times();
                if times.is_empty() {
                    "<p class=\"muted\">Noch keine Seite geladen.</p>".to_string()
                } else {
                    format!(
                        "<table class=\"stats\">{}</table>",
                        times
                            .iter()
                            .map(|(uri, ms)| format!("<tr><td>{}</td><td>{:.1} s</td></tr>", escape(&config::host_of(uri).unwrap_or_else(|| uri.clone())), *ms as f64 / 1000.0))
                            .collect::<String>()
                    )
                }
            },
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_target() {
        let c = Config::default();
        assert_eq!(search_form_target(&c), ("https://duckduckgo.com/".into(), "q".into()));
    }

    #[test]
    fn escapes() {
        assert_eq!(escape("<a href=\"x\">&'"), "&lt;a href=&quot;x&quot;&gt;&amp;&#39;");
    }

    #[test]
    fn parses_query() {
        let q = query("poezi://history?token=abc&q=a+b%26c&clear");
        assert_eq!(param(&q, "token"), Some("abc"));
        assert_eq!(param(&q, "q"), Some("a b&c"));
        assert_eq!(param(&q, "clear"), Some(""));
        assert_eq!(param(&q, "nope"), None);
    }
}
