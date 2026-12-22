use crate::app::App;
use crate::config::{self, BridgeKind, Config, Design, CookiePolicy, Fingerprint, ProxyMode, UserAgent, EngineKind, Theme, VideoMode, SEARCH_ENGINES, WALLPAPER_PRESETS};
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
body.anim { --motion:220ms; }
body.anim.fast { --motion:120ms; } body.anim.slow { --motion:400ms; }
body.anim main { animation: poezi-fade var(--motion) ease both; }
body.anim h1 { animation: poezi-rise var(--motion) cubic-bezier(.2,.75,.3,1) both; }
body.anim form.search { animation: poezi-rise var(--motion) cubic-bezier(.2,.75,.3,1) both; animation-delay: .06s; }
body.anim .tiles .tile { animation: poezi-pop var(--motion) cubic-bezier(.2,.75,.3,1) both; }
body.anim .tiles .tile:nth-child(1){animation-delay:.08s}body.anim .tiles .tile:nth-child(2){animation-delay:.13s}
body.anim .tiles .tile:nth-child(3){animation-delay:.18s}body.anim .tiles .tile:nth-child(4){animation-delay:.23s}
body.anim .tiles .tile:nth-child(5){animation-delay:.28s}body.anim .tiles .tile:nth-child(6){animation-delay:.33s}
body.anim .tiles .tile:nth-child(7){animation-delay:.38s}body.anim .tiles .tile:nth-child(8){animation-delay:.43s}
body.anim .tiles .tile:nth-child(9){animation-delay:.48s}body.anim .tiles .tile:nth-child(10){animation-delay:.53s}
body.anim .tiles .tile:nth-child(11){animation-delay:.58s}body.anim .tiles .tile:nth-child(12){animation-delay:.63s}
body.anim .settings { animation: poezi-fade var(--motion) ease both; }
body.anim .chapter { animation: poezi-rise var(--motion) cubic-bezier(.2,.75,.3,1) both; }
body.anim .chapter:nth-child(2){animation-delay:.04s}body.anim .chapter:nth-child(3){animation-delay:.08s}
body.anim .chapter:nth-child(4){animation-delay:.12s}body.anim .chapter:nth-child(5){animation-delay:.16s}
body.anim .notice { animation: poezi-rise var(--motion) ease both; }
body.still *,body.still *::before,body.still *::after {animation:none !important;transition:none !important}
body.still .tiles .tile:hover, body.still .preset:hover {transform:none !important}
@media (prefers-reduced-motion: reduce){
  body *,body *::before,body *::after {animation:none !important;transition:none !important}
  body .tile:hover,body .tile:hover .avatar,body .tone:hover,body .design-grid label:hover {transform:none !important}
}
@keyframes poezi-fade { from { opacity: 0; } to { opacity: 1; } }
@keyframes poezi-rise { from { opacity: 0; transform: translateY(16px); } to { opacity: 1; transform: translateY(0); } }
@keyframes poezi-pop { 0% { opacity: 0; transform: translateY(22px) scale(.92); } 60% { opacity: 1; } 100% { opacity: 1; transform: translateY(0) scale(1); } }
"#;

const DESIGN_STYLE: &str = include_str!("../assets/designs/settings.css");
const START_STYLE: &str = include_str!("../assets/designs/start.css");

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
  if (location.search) {
    try { history.replaceState(null, '', location.href.split('?')[0] + location.hash); } catch (_) {}
  }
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
         <meta name=\"color-scheme\" content=\"light dark\"><title>{}</title><style>{STYLE}{WALLPAPER_STYLE}{DESIGN_STYLE}</style></head>\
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
    static ANIMATE: std::cell::Cell<u32> = const { std::cell::Cell::new(220) };
}

fn body_anim_class() -> &'static str {
    match ANIMATE.with(|a| a.get()) {
        0 => "still",
        120 => "anim fast",
        400 => "anim slow",
        _ => "anim",
    }
}

pub fn handle(uri: &str, app: &App) -> (String, Vec<u8>) {
    ANIMATE.with(|a| a.set(app.config.borrow().motion_ms()));
    let rest = uri.trim_start_matches("poezi://");
    let page = rest.split(['?', '#', '/']).next().unwrap_or("");
    let params = query(uri);
    let authorized = param(&params, "token") == Some(app.token.as_str());
    let html = match page {
        "start" | "" => start_page(app),
        "logo" => return ("image/svg+xml".into(), include_bytes!("../packaging/linux/io.github.poezi123.PoeziBrowse.svg").to_vec()),
        "compact" => return ("image/svg+xml".into(), include_bytes!("../assets/designs/compact.svg").to_vec()),
        "alpine" => return ("image/svg+xml".into(), include_bytes!("../assets/designs/alpine.svg").to_vec()),
        "aurora" => return ("image/svg+xml".into(), include_bytes!("../assets/designs/aurora.svg").to_vec()),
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
    let custom_css = config.palette().map(|p| p.start_css(wall.is_some())).unwrap_or_default();
    if config.design != Design::Classic {
        let design = config.design.id();
        let body = if wall.is_some() { format!("pc {design} wall") } else { format!("pc {design}") };
        let bg = wall.unwrap_or_else(|| "<div class=\"landscape\"></div>".to_string());
        let search = search_form(&config).replace("</form>", "<kbd>Strg + L</kbd></form>");
        return layout_with("Neuer Tab", "start", &body, &format!(
            "<style>{START_STYLE}{custom_css}</style>{bg}\
             <h1><span class=\"logo\"><img src=\"poezi://logo\" alt=\"\">Poezi<span>Browse</span></span></h1>\
             {search}{tiles_html}<a class=\"corner\" href=\"poezi://settings#design\">Anpassen</a>"
        ));
    }
    layout_with(
        "Neuer Tab",
        "start",
        if wall.is_some() { "wall" } else { "" },
        &format!(
            "<style>{custom_css}</style>{}<h1><span class=\"logo\"><img src=\"poezi://logo\" width=\"40\" height=\"40\" style=\"object-fit:cover;vertical-align:middle;border-radius:10px\" alt=\"\"> Poezi<span>Browse</span></span></h1>{}{tiles_html}\
             <a class=\"corner\" href=\"poezi://settings#hintergrund\">Hintergrund ändern</a>",
            wall.unwrap_or_default(),
            search_form(&config)
        ),
    )
}

fn favorite_tiles(app: &App, shelf: Shelf) -> String {
    let tiles: Vec<Entry> = app.storage.bookmark_prefix(shelf, 24);
    let tiles_html = if tiles.is_empty() && shelf == Shelf::Normal && app.config.borrow().design != Design::Classic {
        // Local placeholders only. Rendering a new tab never contacts a shortcut destination.
        let shortcuts = [
            ("GitHub", "https://github.com/", "#2a3146", "GH"),
            ("Proton Mail", "https://mail.proton.me/", "#7956e9", "M"),
            ("Wikipedia", "https://de.wikipedia.org/", "#41475e", "W"),
            ("YouTube", "https://www.youtube.com/", "#d72847", "▶︎"),
            ("Rust", "https://www.rust-lang.org/", "#ad5325", "R"),
            ("ArchWiki", "https://wiki.archlinux.org/", "#166d9d", "A"),
        ].into_iter().map(|(name, url, color, icon)| format!(
            "<a class=\"tile\" href=\"{url}\"><span class=\"avatar\" style=\"background:{color}\">{icon}</span><span class=\"name\">{name}</span></a>"
        )).collect::<String>();
        format!("<div class=\"tiles\" aria-label=\"Schnellzugriff\">{shortcuts}</div>")
    } else if tiles.is_empty() {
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
            "<p class=\"badge-err\">{}</p><p>Prüfe die Tor-Einstellungen in einem normalen Tab \
             und öffne dann einen neuen Tor-Tab.</p>",
            escape(error)
        )
    } else if status.ready() {
        "<p class=\"badge-ok\">Verbunden mit dem Tor-Netzwerk.</p>\
         <p>Tor-Tabs nutzen einen eigenen temporären Webspeicher. Der Passwortmanager bleibt aus. Deine Tor-Favoriten und gespeicherten Downloads bleiben erhalten.</p>\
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

const COLOR_JS: &str = include_str!("../assets/designs/colors.js");

fn color_options(c: &Config) -> String {
    use crate::colors::{Palette, PRESETS};
    let defaults = Design::ALL.into_iter().map(|d| {
        format!(r#"data-{}="{}""#, d.id(), Palette::sample(d).values())
    }).collect::<Vec<_>>().join(" ");
    let p = c.palette().unwrap_or_else(|| Palette::sample(c.design));
    let mode = if c.palette().is_some() { "custom" } else { "auto" };
    let choices = PRESETS.into_iter().map(|(name, raw)| {
        let p = Palette::parse(raw).unwrap();
        format!(r#"<button type="button" class="tone" data-colors="{raw}" style="--a:{};--b:{};--s:{}"><i></i>{name}</button>"#, p.accent, p.bars, p.start)
    }).collect::<String>();
    let editors = [("accent", "Akzent", p.accent), ("bars", "Leisten", p.bars), ("start", "Startseite", p.start)]
        .into_iter().map(|(id, title, value)| format!(r##"<div class="color-editor">
            <label for="{id}-hex">{title}</label>
            <div><input type="color" aria-label="{title} auswählen" value="{value}">
            <input id="{id}-hex" name="{id}_color" type="text" value="{value}" maxlength="7"
                   pattern="#[a-fA-F0-9]{{6}}" title="Farbwert im Format #RRGGBB" required spellcheck="false"></div></div>"##)).collect::<String>();
    format!(r#"<div class="wide colors" {defaults}>
        <input type="hidden" name="color_mode" value="{mode}">
        <div class="swatches"><button type="button" class="tone" data-colors=""><i></i>Original</button>{choices}</div>
        <div class="color-controls">{editors}</div>
        <div class="color-preview" aria-hidden="true"><div><b></b><i></i></div><strong>Poezi<span>Browse</span></strong></div>
        </div><div class="wide muted">Wähle eine Vorlage oder passe die drei Farben einzeln an. „Original“ stellt die Farben des gewählten Designs wieder her. Ein eigenes Hintergrundbild bleibt erhalten.</div>"#)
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
        if let Some(choice) = text("color_mode") {
            if choice == "auto" {
                c.palette.clear();
            } else if let (Some(a), Some(b), Some(start)) = (text("accent_color"), text("bars_color"), text("start_color")) {
                if let Some(p) = crate::colors::Palette::parse(&format!("{a} {b} {start}")) {
                    c.palette = p.values();
                }
            }
        }
        if let Some(design) = text("design").as_deref().and_then(Design::from_id) {
            c.design = design;
        }
        c.tor_javascript = flag("tor_javascript");
        c.pm_remember = match text("pm_remember").as_deref() {
            Some("session") => config::Remember::Session,
            Some("week") => config::Remember::Week,
            _ => config::Remember::Never,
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
        let changed_design = {
            let prev = app.config.borrow();
            prev.design != c.design || prev.palette != c.palette || prev.motion_ms() != c.motion_ms()
                || prev.start_show_favorites != c.start_show_favorites || prev.search_engine != c.search_engine
                || prev.wallpaper_dim != c.wallpaper_dim || prev.wallpaper_blur != c.wallpaper_blur
        };
        let saved = c.try_save().is_ok();
        let proxy_changed = {
            let prev = app.config.borrow();
            prev.proxy_mode != c.proxy_mode || prev.proxy_url != c.proxy_url || prev.proxy_ignore != c.proxy_ignore
        };
        let bridges_changed = bridges_before != (c.bridge_kind(), c.tor_bridges.clone());
        let remember_changed = c.pm_remember != app.config.borrow().pm_remember;
        *app.config.borrow_mut() = c;
        if bridges_changed && app.tor.is_running() {
            app.tor.stop();
            app.tor.start(&app.config.borrow());
        }
        app.apply_appearance();
        app.layout_changed();
        if changed_design {
            if let Some(app) = app.rc() {
                gtk::glib::idle_add_local_once(move || app.reload_pages_starting_with("poezi://start"));
            }
        }
        if remember_changed { app.passwords.remember_changed(); }
        if proxy_changed {
            app.apply_proxy();
        }
        for engine in app.engines() {
            engine.refresh_filters();
        }
        notice = if saved {
            "<div class=\"notice\">Gespeichert. Mit * markierte Einstellungen wirken nach einem Neustart von PoeziBrowse.</div>".into()
        } else {
            "<div class=\"notice\">Nur für diese Sitzung übernommen. Die Konfigurationsdatei konnte nicht gespeichert werden.</div>".into()
        };
    }

    let c = app.config.borrow();
    ANIMATE.with(|a| a.set(c.motion_ms()));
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
            "Gilt ab der ersten Webseite im normalen Tab. Interne Seiten, private und Tor-Tabs bleiben in WebKit. Chromium verwendet separate Cookies. Wenn die Linux-Sandbox nicht verfügbar ist, wird WebKit verwendet. Für Anmeldungen empfehlen wir WebKit.",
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
    let mut presets = preset_link("", "Design", "var(--card)");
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
            "WebKit-Updates anzeigen",
            &if crate::system::family() == crate::system::Family::Arch {
                format!("Prüft die lokale Pacman-Paketliste beim Start. WebKitGTK {} ist geladen.", crate::system::webkit_version())
            } else {
                format!("Vergleicht WebKitGTK {} einmal täglich mit den Veröffentlichungen auf webkitgtk.org. Die Paketversion kann abweichen.", crate::system::webkit_version())
            },
            format!("<input type=\"checkbox\" name=\"webkit_update_check\"{}>", checked(c.webkit_update_check)),
        ),
        row(
            "Website-Berechtigungen merken",
            "Kamera, Mikrofon, Standort und Benachrichtigungen nur auf Wunsch pro Protokoll, Host und Port speichern",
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
                    "<select name=\"pm_remember\"><option value=\"week\"{}>Bis zu 7 Tage (TPM 2.0 erforderlich)</option>\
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
            "Ausfüllen nur nach Klick auf den Schlüssel, Speichern nur nach „Ja“. Bei der 7-Tage-Option ist TPM 2.0 erforderlich. Ohne TPM-Speicherung wird bei jedem Zugriff neu gefragt.",
            format!(
                "<a class=\"button\" href=\"poezi://settings?token={token}&amp;passwords=setup#passwoerter\">Einrichten / ändern</a> \
                 <a class=\"button\" href=\"poezi://settings?token={token}&amp;passwords=manager#passwoerter\">Öffnen</a> \
                 <a class=\"button danger\" href=\"poezi://settings?token={token}&amp;passwords=lock#passwoerter\">Sperren</a>"
            ),
        ),
    ];
    let cards = Design::ALL.into_iter().map(|d| {
        let id = d.id();
        let label = d.label();
        let checked = checked(c.design == d);
        format!("<label><span class=\"sample {id}\" aria-hidden=\"true\"></span><input type=\"radio\" name=\"design\" value=\"{id}\"{checked}>{label}</label>")
    }).collect::<String>();
    let design = format!(r#"<div class="design-grid">{cards}</div>
        <div class="wide bar-options">
          <label><input type="checkbox" name="show_favorites"{}> Favoritenleiste</label>
          <label><input type="checkbox" name="show_sidebar"{}> Seitenleiste links</label>
          <span class="muted">Gilt für alle Designs</span>
        </div>"#, checked(c.show_favorites), checked(c.show_sidebar));
    let colors = color_options(&c);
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
            "Muster in der Fensterleiste (E)",
            "Die Höhenlinien hinter Adressleiste und Fensterknöpfen. Ohne sie bleibt der Farbverlauf.",
            format!("<input type=\"checkbox\" name=\"titlebar_pattern\"{}>", checked(c.titlebar_pattern)),
        ),
        row(
            "Muster bewegen (E)",
            "Die Linien wandern langsam durch die Leiste. Kostet ein wenig Rechenzeit.",
            format!("<input type=\"checkbox\" name=\"titlebar_animation\"{}>", checked(c.titlebar_animation)),
        ),
        row(
            "Bilder je Sekunde (E)",
            "Wie oft die Leiste neu gezeichnet wird. Die Geschwindigkeit bleibt gleich – mehr heißt glatter und teurer.",
            format!("<input type=\"number\" min=\"1\" max=\"60\" name=\"titlebar_fps\" value=\"{}\">", c.titlebar_fps),
        ),
        row("Favoriten auf der Startseite", "Die Kacheln mit deinen Lesezeichen auf neuen Tabs", format!("<input type=\"checkbox\" name=\"start_show_favorites\"{}>", checked(c.start_show_favorites))),
        row("Animationen", "Übergänge bei Tabs, Leisten, Kacheln und Menüs. Im RAM-Sparmodus pausieren sie.", format!("<input type=\"checkbox\" name=\"animations\"{}>", checked(c.animations))),
        row("Tempo der Animationen", "", select("animation_speed", &[
            ("fast", "Schnell", c.animation_speed == config::AnimationSpeed::Fast),
            ("normal", "Normal", c.animation_speed == config::AnimationSpeed::Normal),
            ("slow", "Langsam", c.animation_speed == config::AnimationSpeed::Slow),
        ])),
    ];
    let chapters = [
        ("design", "Design", design),
        ("farben", "Farben", colors),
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
         <script nonce=\"{nonce}\">{SETTINGS_JS}{COLOR_JS}</script>",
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
            "<h1><span class=\"logo\"><img src=\"poezi://logo\" width=\"40\" height=\"40\" style=\"object-fit:cover;vertical-align:middle;border-radius:10px\" alt=\"\"> Poezi<span>Browse</span></span> {}</h1>\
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
