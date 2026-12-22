use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub const APP_ID: &str = "io.github.poezi123.PoeziBrowse";
pub const APP_NAME: &str = "PoeziBrowse";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum EngineKind {
    #[default]
    Webkit,
    Chromium,
}

impl EngineKind {
    pub fn label(self) -> &'static str {
        match self {
            EngineKind::Webkit => "WebKit",
            EngineKind::Chromium => "Chromium",
        }
    }

    pub fn available(self) -> bool {
        match self {
            EngineKind::Webkit => true,
            EngineKind::Chromium => cfg!(feature = "cef"),
        }
    }
}

pub const SEARCH_ENGINES: &[(&str, &str, &str)] = &[
    ("duckduckgo", "DuckDuckGo", "https://duckduckgo.com/?q={}"),
    ("startpage", "Startpage", "https://www.startpage.com/do/search?q={}"),
    ("brave", "Brave Search", "https://search.brave.com/search?q={}"),
    ("ecosia", "Ecosia", "https://www.ecosia.org/search?q={}"),
    ("qwant", "Qwant", "https://www.qwant.com/?q={}"),
    ("google", "Google", "https://www.google.com/search?q={}"),
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub homepage: String,
    pub search_engine: String,
    pub engine: EngineKind,
    pub tab_sleep_minutes: u32,
    pub tabs_per_process: u32,
    pub memory_limit_mb: u32,
    pub ram_budget_mb: u32,
    pub saver_mode: bool,
    pub block_ads: bool,
    pub block_allowlist: Vec<String>,
    pub restore_session: bool,
    pub autoplay_sound: bool,
    pub default_zoom: f64,
    pub download_dir: String,
    pub hardware_acceleration: bool,
    pub theme: Theme,
    pub design: Design,
    pub palette: String,
    pub titlebar_pattern: bool,
    pub titlebar_animation: bool,
    pub titlebar_fps: u32,
    pub wallpaper: String,
    pub wallpaper_dim: u32,
    pub wallpaper_blur: u32,
    pub show_favorites: bool,
    pub show_sidebar: bool,
    pub tor_javascript: bool,
    pub tor_use_bridges: bool,
    pub tor_bridges: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tor_bridge_kind: Option<BridgeKind>,
    pub password_manager: String,
    pub pm_database: String,
    pub pm_keyfile: String,
    pub pm_remember: Remember,
    pub proxy_mode: ProxyMode,
    pub proxy_url: String,
    pub proxy_ignore: Vec<String>,
    pub fingerprint: Fingerprint,
    pub webkit_compatibility_hosts: Vec<String>,
    pub user_agent: UserAgent,
    pub user_agent_custom: String,
    pub tor_https_only: bool,
    pub cosmetic_fast: bool,
    pub prewarm: bool,
    pub malware_protection: bool,
    pub webkit_update_check: bool,
    pub cookie_policy: CookiePolicy,
    pub remember_logins: bool,
    pub clear_cookies_on_exit: bool,
    pub clear_cache_on_exit: bool,
    pub clear_history_on_exit: bool,
    pub remember_permissions: bool,
    pub permissions: Vec<SitePermission>,
    pub allowed_certificates: Vec<AllowedCertificate>,
    pub config_version: u32,
    pub ignore_media_warning: bool,
    pub address_suggestions: bool,
    pub download_ask: bool,
    pub download_rules_enabled: bool,
    pub download_rules: Vec<DownloadRule>,
    pub animations: bool,
    pub animation_speed: AnimationSpeed,
    pub start_show_favorites: bool,
    pub https_only: bool,
    pub https_exceptions: Vec<String>,
    pub javascript_jit: bool,
    pub webrtc: bool,
    pub local_network_protection: bool,
    pub video_mode: VideoMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VideoMode {
    Auto,
    Compatible,
    Software,
    Gpu,
}

impl VideoMode {
    pub fn id(self) -> &'static str {
        match self {
            VideoMode::Auto => "auto",
            VideoMode::Compatible => "compatible",
            VideoMode::Software => "software",
            VideoMode::Gpu => "gpu",
        }
    }

    pub fn from_id(id: &str) -> Option<VideoMode> {
        [VideoMode::Auto, VideoMode::Compatible, VideoMode::Software, VideoMode::Gpu].into_iter().find(|m| m.id() == id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BridgeKind {
    Obfs4,
    Snowflake,
    Meek,
    Custom,
}

impl BridgeKind {
    pub const ALL: [BridgeKind; 4] = [BridgeKind::Obfs4, BridgeKind::Snowflake, BridgeKind::Meek, BridgeKind::Custom];

    pub fn id(self) -> &'static str {
        match self {
            BridgeKind::Obfs4 => "obfs4",
            BridgeKind::Snowflake => "snowflake",
            BridgeKind::Meek => "meek",
            BridgeKind::Custom => "custom",
        }
    }

    pub fn from_id(id: &str) -> Option<BridgeKind> {
        BridgeKind::ALL.into_iter().find(|k| k.id() == id)
    }
}

pub const CONFIG_VERSION: u32 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CookiePolicy {
    All,
    NoThirdParty,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PermissionKind {
    Camera,
    Microphone,
    CameraMicrophone,
    Location,
    Notifications,
}

impl PermissionKind {
    pub fn label(self) -> &'static str {
        match self {
            PermissionKind::Camera => "Kamera",
            PermissionKind::Microphone => "Mikrofon",
            PermissionKind::CameraMicrophone => "Kamera und Mikrofon",
            PermissionKind::Location => "Standort",
            PermissionKind::Notifications => "Benachrichtigungen",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            PermissionKind::Camera => "camera",
            PermissionKind::Microphone => "microphone",
            PermissionKind::CameraMicrophone => "cameramicrophone",
            PermissionKind::Location => "location",
            PermissionKind::Notifications => "notifications",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AnimationSpeed {
    Fast,
    Normal,
    Slow,
}

impl AnimationSpeed {
    pub fn millis(self) -> u32 {
        match self {
            AnimationSpeed::Fast => 120,
            AnimationSpeed::Normal => 220,
            AnimationSpeed::Slow => 400,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            AnimationSpeed::Fast => "fast",
            AnimationSpeed::Normal => "normal",
            AnimationSpeed::Slow => "slow",
        }
    }

    pub fn from_id(id: &str) -> Option<AnimationSpeed> {
        [AnimationSpeed::Fast, AnimationSpeed::Normal, AnimationSpeed::Slow].into_iter().find(|s| s.id() == id)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DownloadRule {
    pub sites: String,
    pub types: String,
    pub folder: String,
}

impl DownloadRule {
    pub fn is_empty(&self) -> bool {
        self.sites.trim().is_empty() && self.types.trim().is_empty() && self.folder.trim().is_empty()
    }

    pub fn matches(&self, hosts: &[String], file_name: &str) -> bool {
        let sites: Vec<String> = split_list(&self.sites).into_iter().map(|s| s.trim_start_matches("*.").trim_start_matches("www.").to_string()).collect();
        let types: Vec<String> = split_list(&self.types).into_iter().map(|t| t.trim_start_matches("*.").trim_start_matches('.').to_string()).collect();
        if (sites.is_empty() && types.is_empty()) || self.folder.trim().is_empty() {
            return false;
        }
        let site_ok = sites.is_empty() || hosts.iter().any(|h| sites.iter().any(|s| h == s || h.ends_with(&format!(".{s}"))));
        let ext = file_name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
        let type_ok = types.is_empty() || types.iter().any(|t| *t == ext);
        site_ok && type_ok
    }

    pub fn folder_path(&self) -> PathBuf {
        expand_home(self.folder.trim())
    }
}

fn split_list(text: &str) -> Vec<String> {
    text.split([',', ' ', ';']).map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty()).collect()
}

pub fn expand_home(path: &str) -> PathBuf {
    match path.strip_prefix("~/").or(if path == "~" { Some("") } else { None }) {
        Some(rest) => dirs::home_dir().unwrap_or_default().join(rest),
        None => PathBuf::from(path),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AllowedCertificate {
    pub host: String,
    pub pem: String,
}

impl AllowedCertificate {
    pub fn fingerprint(&self) -> String {
        certificate_fingerprint(&self.pem)
    }
}

pub fn certificate_fingerprint(pem: &str) -> String {
    use sha2::Digest;
    let body: String = pem.lines().filter(|l| !l.starts_with("-----")).map(str::trim).collect();
    let der = gtk::glib::base64_decode(&body);
    sha2::Sha256::digest(&der).iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(":")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SitePermission {
    pub host: String,
    pub kind: PermissionKind,
    pub allow: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProxyMode {
    System,
    None,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Fingerprint {
    Off,
    Standard,
    Strict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UserAgent {
    Default,
    Safari,
    Chrome,
    Firefox,
    Custom,
}

pub const SAFARI_UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15";
pub const CHROME_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/154.0.0.0 Safari/537.36";
pub const FIREFOX_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:157.0) Gecko/20100101 Firefox/157.0";

pub fn valid_proxy_url(url: &str) -> bool {
    let Some((scheme, rest)) = url.split_once("://") else { return false };
    let authority = rest.trim_end_matches('/');
    ["http", "https", "socks", "socks4", "socks4a", "socks5"].contains(&scheme)
        && !authority.is_empty()
        && !authority.contains(['/', ' ', '\n', '\r'])
        && authority.rsplit_once(':').is_some_and(|(host, port)| !host.is_empty() && port.parse::<u16>().is_ok_and(|p| p > 0))
}

impl Config {
    pub fn user_agent_for(&self, mode: Mode) -> Option<(String, &'static str)> {
        if mode == Mode::Tor || self.fingerprint == Fingerprint::Strict {
            return Some((SAFARI_UA.into(), "MacIntel"));
        }
        match self.user_agent {
            UserAgent::Default => None,
            UserAgent::Safari => Some((SAFARI_UA.into(), "MacIntel")),
            UserAgent::Chrome => Some((CHROME_UA.into(), "Win32")),
            UserAgent::Firefox => Some((FIREFOX_UA.into(), "Win32")),
            UserAgent::Custom => {
                let ua = self.user_agent_custom.trim();
                if ua.is_empty() || ua.contains(['\n', '\r']) {
                    return None;
                }
                let platform = if ua.contains("Windows") { "Win32" } else if ua.contains("Macintosh") || ua.contains("Mac OS X") { "MacIntel" } else { "" };
                Some((ua.to_string(), platform))
            }
        }
    }

    pub fn fingerprint_for(&self, mode: Mode) -> Fingerprint {
        if mode == Mode::Tor { Fingerprint::Strict } else { self.fingerprint }
    }

    pub fn compatibility_patterns(&self, mode: Mode) -> Vec<String> {
        if mode != Mode::Normal || self.fingerprint == Fingerprint::Strict {
            return Vec::new();
        }
        // Only explicit hostnames. Never interpret a wildcard or URL as a
        // WebKit match pattern, even when the config file was edited by hand.
        self.webkit_compatibility_hosts.iter()
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|host| host.len() <= 253 && host.contains('.') && host.split('.').all(|label| {
                !label.is_empty() && label.len() <= 63 && !label.starts_with('-') && !label.ends_with('-')
                    && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            }))
            .map(|host| format!("https://{host}/*"))
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Remember {
    Week,
    Session,
    #[default]
    Never,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Private,
    Tor,
}

impl Mode {
    pub fn is_private(self) -> bool {
        self != Mode::Normal
    }
}

pub const WALLPAPER_PRESETS: &[(&str, &str, &str)] = &[
    ("aurora", "Aurora", "radial-gradient(circle at 20% 20%, #0e9c92 0%, transparent 45%), radial-gradient(circle at 80% 30%, #7c42de 0%, transparent 45%), radial-gradient(circle at 50% 90%, #1d3fbf 0%, transparent 55%), #070a14"),
    ("nacht", "Nachtblau", "linear-gradient(160deg, #02050e 0%, #0b1638 55%, #1a0730 100%)"),
    ("sonnenuntergang", "Sonnenuntergang", "linear-gradient(170deg, #1b1035 0%, #6a1f5c 45%, #d9485f 75%, #f2a65a 100%)"),
    ("wald", "Wald", "linear-gradient(160deg, #04140f 0%, #0c3b2e 50%, #1f6f50 100%)"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Design {
    Compact,
    #[default]
    Glass,
    Side,
    Mix,
    Classic,
}

impl Design {
    pub const ALL: [Self; 5] = [Self::Compact, Self::Glass, Self::Side, Self::Mix, Self::Classic];

    pub fn id(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Glass => "glass",
            Self::Side => "side",
            Self::Mix => "mix",
            Self::Classic => "classic",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Compact => "A · Kompakt",
            Self::Glass => "B · Glas",
            Self::Side => "C · Seitenleiste",
            Self::Mix => "D · Kombi",
            Self::Classic => "E · Klassisch",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|d| d.id() == id)
    }
}

impl Config {
    pub fn motion_ms(&self) -> u32 {
        if self.animations && !self.saver_mode { self.animation_speed.millis() } else { 0 }
    }

    pub fn palette(&self) -> Option<crate::colors::Palette> {
        crate::colors::Palette::parse(&self.palette)
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            homepage: "poezi://start".into(),
            search_engine: "duckduckgo".into(),
            engine: EngineKind::Webkit,
            tab_sleep_minutes: 10,
            tabs_per_process: 6,
            memory_limit_mb: 1024,
            ram_budget_mb: 1536,
            saver_mode: false,
            block_ads: true,
            block_allowlist: Vec::new(),
            restore_session: true,
            autoplay_sound: false,
            default_zoom: 1.0,
            download_dir: String::new(),
            hardware_acceleration: true,
            theme: Theme::System,
            design: Design::default(),
            palette: String::new(),
            titlebar_pattern: true,
            titlebar_animation: true,
            titlebar_fps: 16,
            wallpaper: String::new(),
            wallpaper_dim: 35,
            wallpaper_blur: 0,
            show_favorites: true,
            show_sidebar: true,
            tor_javascript: true,
            tor_use_bridges: false,
            tor_bridges: Vec::new(),
            tor_bridge_kind: None,
            password_manager: String::new(),
            pm_database: String::new(),
            pm_keyfile: String::new(),
            pm_remember: Remember::Never,
            proxy_mode: ProxyMode::System,
            proxy_url: String::new(),
            proxy_ignore: vec!["localhost".into(), "127.0.0.1".into(), "::1".into()],
            fingerprint: Fingerprint::Standard,
            webkit_compatibility_hosts: Vec::new(),
            user_agent: UserAgent::Default,
            user_agent_custom: String::new(),
            tor_https_only: true,
            cosmetic_fast: true,
            prewarm: true,
            malware_protection: true,
            webkit_update_check: true,
            cookie_policy: CookiePolicy::NoThirdParty,
            remember_logins: true,
            clear_cookies_on_exit: false,
            clear_cache_on_exit: false,
            clear_history_on_exit: false,
            remember_permissions: true,
            permissions: Vec::new(),
            allowed_certificates: Vec::new(),
            config_version: 0,
            ignore_media_warning: false,
            address_suggestions: false,
            download_ask: true,
            download_rules_enabled: false,
            download_rules: Vec::new(),
            animations: true,
            animation_speed: AnimationSpeed::Normal,
            start_show_favorites: true,
            https_only: false,
            https_exceptions: Vec::new(),
            javascript_jit: true,
            webrtc: true,
            local_network_protection: true,
            video_mode: VideoMode::Auto,
        }
    }
}

impl Config {
    pub fn bridge_kind(&self) -> Option<BridgeKind> {
        if !self.tor_use_bridges {
            return None;
        }
        Some(self.tor_bridge_kind.unwrap_or(if self.tor_bridges.is_empty() { BridgeKind::Obfs4 } else { BridgeKind::Custom }))
    }

    fn from_profile(text: &str) -> Result<Config, toml::de::Error> {
        let mut c = toml::from_str::<Config>(text)?;
        if c.config_version == 3 && c.design != Design::Classic {
            // Preserve the active favorite bar choice when the two sets of controls merge.
            #[derive(Deserialize)]
            struct Bars { modern_favorites: Option<bool> }
            if let Some(visible) = toml::from_str::<Bars>(text)?.modern_favorites { c.show_favorites = visible; }
        }
        Ok(c)
    }

    pub fn load() -> Config {
        let path = config_dir().join("config.toml");
        let mut config: Config = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| match Self::from_profile(&text) {
                Ok(c) => Some(c),
                Err(e) => {
                    eprintln!("poezibrowse: ignoring broken {}: {e}", path.display());
                    None
                }
            })
            .unwrap_or_default();
        if !config.engine.available() {
            config.engine = EngineKind::Webkit;
        }
        config.tabs_per_process = config.tabs_per_process.max(1);
        config.titlebar_fps = config.titlebar_fps.clamp(1, 60);
        if config.config_version < CONFIG_VERSION {
            if config.config_version < 3 {
                config.saver_mode = false;
            }
            config.config_version = CONFIG_VERSION;
            config.save();
        }
        config
    }

    pub fn permission(&self, host: &str, kind: PermissionKind) -> Option<bool> {
        let exact = self.permissions.iter().find(|p| p.host == host && p.kind == kind);
        exact.map(|p| p.allow).or_else(|| {
            // Older versions saved host-only rules. Keep denials, but ask
            // again before granting access for a specific scheme and port.
            let legacy = host_of(host)?;
            self.permissions.iter().any(|p| p.host == legacy && p.kind == kind && !p.allow).then_some(false)
        })
    }

    pub fn set_permission(&mut self, host: &str, kind: PermissionKind, allow: bool) {
        self.permissions.retain(|p| !(p.host == host && p.kind == kind));
        self.permissions.push(SitePermission { host: host.to_string(), kind, allow });
        self.permissions.sort_by(|a, b| a.host.cmp(&b.host).then(a.kind.id().cmp(b.kind.id())));
    }

    pub fn download_folder_for(&self, hosts: &[String], file_name: &str) -> Option<PathBuf> {
        if !self.download_rules_enabled {
            return None;
        }
        self.download_rules.iter().find(|r| r.matches(hosts, file_name)).map(|r| r.folder_path())
    }

    pub fn certificate_allowed(&self, host: &str, pem: &str) -> bool {
        self.allowed_certificates.iter().any(|c| c.host == host && c.pem == pem)
    }

    pub fn allow_certificate(&mut self, host: &str, pem: &str) {
        if !self.certificate_allowed(host, pem) {
            self.allowed_certificates.push(AllowedCertificate { host: host.to_string(), pem: pem.to_string() });
            self.allowed_certificates.sort_by(|a, b| a.host.cmp(&b.host));
        }
    }

    pub fn save(&self) {
        if let Err(e) = self.try_save() {
            eprintln!("poezibrowse: could not save settings: {e}");
        }
    }

    pub fn try_save(&self) -> std::io::Result<()> {
        let dir = config_dir();
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        let tmp = dir.join(format!("config.toml.{}.tmp", std::process::id()));
        write_private(&tmp, text.as_bytes())?;
        std::fs::rename(tmp, dir.join("config.toml"))
    }

    pub fn search_url(&self, query: &str) -> String {
        let template = SEARCH_ENGINES
            .iter()
            .find(|(id, _, _)| *id == self.search_engine)
            .unwrap_or(&SEARCH_ENGINES[0])
            .2;
        template.replace("{}", &url_encode(query))
    }

    pub fn download_dir(&self) -> PathBuf {
        if !self.download_dir.is_empty() {
            return expand_home(&self.download_dir);
        }
        dirs::download_dir().unwrap_or_else(|| dirs::home_dir().unwrap_or_default())
    }

    pub fn is_allowlisted(&self, host: &str) -> bool {
        self.block_allowlist
            .iter()
            .any(|h| host == h || host.ends_with(&format!(".{h}")))
    }
}

pub fn private_dir(dir: &std::path::Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(dir)?;
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
}

pub fn write_private(path: &std::path::Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    if let Some(dir) = path.parent() {
        private_dir(dir)?;
    }
    let mut file = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(path)?;
    file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    file.write_all(data)
}

pub fn config_dir() -> PathBuf {
    dirs::config_dir().unwrap_or_default().join("poezibrowse")
}

pub fn data_dir() -> PathBuf {
    dirs::data_dir().unwrap_or_default().join("poezibrowse")
}

pub fn cache_dir() -> PathBuf {
    dirs::cache_dir().unwrap_or_default().join("poezibrowse")
}

pub fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                match u8::from_str_radix(std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or(""), 16) {
                    Ok(v) => {
                        out.push(v);
                        i += 2;
                    }
                    Err(_) => out.push(b'%'),
                }
            }
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub const TOR_SEARCH: &str = "https://duckduckgogg42xjoc72x3sjasowoarfbgcmvfimaftt6twagswzczad.onion/?q={}";

pub fn resolve_input_for(input: &str, config: &Config, mode: Mode) -> String {
    // Only the address bar may translate a copied server listen address.
    // Page links, redirects, configured homepages and Tor keep their own policy.
    if mode != Mode::Tor {
        if let Some(local) = typed_listen_address(input.trim()) {
            return local;
        }
    }
    let resolved = resolve_input(input, config);
    if mode == Mode::Tor && resolved == config.search_url(input.trim()) && !input.trim().is_empty() {
        return TOR_SEARCH.replace("{}", &url_encode(input.trim()));
    }
    resolved
}

fn typed_listen_address(input: &str) -> Option<String> {
    if input.contains(char::is_whitespace) || input.contains('\\') {
        return None;
    }
    let (scheme, rest) = if input.get(..8).is_some_and(|s| s.eq_ignore_ascii_case("https://")) {
        ("https", &input[8..])
    } else if input.get(..7).is_some_and(|s| s.eq_ignore_ascii_case("http://")) {
        ("http", &input[7..])
    } else {
        ("http", input)
    };
    let (authority, tail) = rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));
    let (host, suffix) = if let Some(s) = authority.strip_prefix("0.0.0.0") {
        ("127.0.0.1", s)
    } else {
        ("[::1]", authority.strip_prefix("[::]")?)
    };
    if !suffix.is_empty() {
        let port = suffix.strip_prefix(':')?;
        if !port.bytes().all(|b| b.is_ascii_digit()) || port.parse::<u16>().ok()? == 0 {
            return None;
        }
    }
    Some(format!("{scheme}://{host}{suffix}{tail}"))
}

pub fn is_loopback(host: &str) -> bool {
    let name = host.trim_end_matches('.').trim_start_matches('[').trim_end_matches(']');
    name.eq_ignore_ascii_case("localhost") || name.to_ascii_lowercase().ends_with(".localhost")
        || name.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

pub fn resolve_input(input: &str, config: &Config) -> String {
    let input = input.trim();
    if input.is_empty() {
        return config.homepage.clone();
    }
    let lower = input.to_ascii_lowercase();
    let has_scheme = ["http://", "https://", "file://", "poezi://", "about:", "data:", "view-source:"]
        .iter()
        .any(|s| lower.starts_with(s));
    if has_scheme {
        return input.to_string();
    }
    if input.starts_with('/') {
        return format!("file://{input}");
    }
    let looks_like_host = !input.contains(char::is_whitespace)
        && (input.contains('.') || lower.starts_with("localhost") || input.contains(':'))
        && !input.starts_with('.')
        && !input.ends_with('.');
    if looks_like_host {
        let (authority, tail) = input.split_at(input.find(['/', '?', '#']).unwrap_or(input.len()));
        if authority == "::1" {
            return format!("http://[::1]{tail}");
        }
        let host = host_of(&format!("http://{authority}")).unwrap_or_default();
        let is_local = is_loopback(&host) || host.parse::<std::net::Ipv4Addr>().is_ok_and(|ip|
            ip.is_private() || ip.is_link_local() || ip.is_unspecified());
        let scheme = if is_local { "http" } else { "https" };
        return format!("{scheme}://{input}");
    }
    config.search_url(input)
}

pub fn host_of(url: &str) -> Option<String> {
    let rest = url.split_once("://")?.1;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit('@').next()?;
    let host = if host.starts_with('[') {
        host.split(']').next()?.trim_start_matches('[')
    } else {
        host.split(':').next()?
    };
    (!host.is_empty()).then(|| host.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    #[test]
    fn download_rules() {
        let rule = super::DownloadRule { sites: "mp3.cc".into(), types: "mp3, .flac".into(), folder: "~/Musik".into() };
        let hosts = |h: &[&str]| h.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(rule.matches(&hosts(&["cdn.x.net", "www.mp3.cc"]), "Song.MP3"));
        assert!(rule.matches(&hosts(&["mp3.cc"]), "a.flac"));
        assert!(!rule.matches(&hosts(&["mp3.cc"]), "a.zip"));
        assert!(!rule.matches(&hosts(&["evilmp3.cc"]), "a.mp3"));
        let any_site = super::DownloadRule { sites: "".into(), types: "pdf".into(), folder: "/tmp/docs".into() };
        assert!(any_site.matches(&hosts(&["example.org"]), "x.pdf"));
        assert!(!super::DownloadRule { sites: "".into(), types: "".into(), folder: "/x".into() }.matches(&hosts(&["a"]), "b"));
        assert!(rule.folder_path().ends_with("Musik") && rule.folder_path().is_absolute());
    }

    use super::*;

    #[test]
    fn legacy_permissions_never_auto_grant_a_new_origin() {
        let mut c = Config::default();
        c.set_permission("example.org", PermissionKind::Camera, true);
        c.set_permission("example.org", PermissionKind::Location, false);
        assert_eq!(c.permission("https://example.org", PermissionKind::Camera), None);
        assert_eq!(c.permission("https://example.org", PermissionKind::Location), Some(false));
        c.set_permission("https://example.org", PermissionKind::Camera, true);
        assert_eq!(c.permission("https://example.org", PermissionKind::Camera), Some(true));
        assert_eq!(c.permission("https://example.org:8443", PermissionKind::Camera), None);
    }

    #[test]
    fn typed_listen_addresses_use_the_matching_loopback() {
        let c = Config { https_only: true, ..Config::default() };
        for mode in [Mode::Normal, Mode::Private] {
            for (typed, expected) in [
                ("0.0.0.0:8030", "http://127.0.0.1:8030"),
                (" http://0.0.0.0:8030/a?q=b#c ", "http://127.0.0.1:8030/a?q=b#c"),
                ("HTTPS://0.0.0.0:8030/", "https://127.0.0.1:8030/"),
                ("[::]:8030/foo", "http://[::1]:8030/foo"),
                ("https://[::]/", "https://[::1]/"),
                ("localhost:8030", "http://localhost:8030"),
            ] {
                assert_eq!(resolve_input_for(typed, &c, mode), expected);
            }
        }
    }

    #[test]
    fn listen_address_shortcut_is_limited_to_explicit_hosts_and_non_tor_input() {
        let c = Config::default();
        for input in ["0.0.0.0.example", "0.0.0.0@host.invalid", "0.0.0.0:8030@host.invalid",
                      "0.0.0.0:65536", "0.0.0.0:0", "[::]:", "find 0.0.0.0:8030",
                      "file://0.0.0.0/page", "https://example.org/?url=http://0.0.0.0:8030"] {
            assert_eq!(typed_listen_address(input), None);
        }
        for input in ["0.0.0.0:8030", "http://0.0.0.0:8030", "[::]:8030"] {
            assert_eq!(resolve_input_for(input, &c, Mode::Tor), resolve_input(input, &c));
        }
        assert_eq!(resolve_input("http://0.0.0.0:8030", &c), "http://0.0.0.0:8030");
    }

    #[test]
    fn loopback_urls_keep_their_port_and_path() {
        let c = Config::default();
        for address in ["localhost:3000", "127.0.0.1:8080/a?b=1", "[::1]:5173", "LOCALHOST:9000/x", "dev.localhost:4000"] {
            assert_eq!(resolve_input(address, &c), format!("http://{address}"));
        }
        assert_eq!(resolve_input("::1", &c), "http://[::1]");
        assert_eq!(resolve_input("localhost.example.org", &c), "https://localhost.example.org");
        assert_eq!(resolve_input("https://localhost:3000", &c), "https://localhost:3000");
        assert_eq!(resolve_input("203.0.113.1", &c), "https://203.0.113.1");
    }

    #[test]
    fn resolves_input() {
        let c = Config::default();
        assert_eq!(resolve_input("example.com", &c), "https://example.com");
        assert_eq!(resolve_input("localhost:8080/x", &c), "http://localhost:8080/x");
        assert_eq!(resolve_input("192.168.0.1", &c), "http://192.168.0.1");
        assert_eq!(resolve_input("https://a.b/c", &c), "https://a.b/c");
        assert_eq!(resolve_input("rust lang", &c), "https://duckduckgo.com/?q=rust+lang");
        assert_eq!(resolve_input("rust", &c), "https://duckduckgo.com/?q=rust");
        assert_eq!(resolve_input("/etc/hosts", &c), "file:///etc/hosts");
        assert!(resolve_input_for("rust lang", &c, Mode::Tor).contains(".onion/?q=rust+lang"));
        assert_eq!(resolve_input_for("example.com", &c, Mode::Tor), "https://example.com");
    }

    #[test]
    fn hosts() {
        assert_eq!(host_of("https://www.Example.com:443/x?y").as_deref(), Some("www.example.com"));
        assert_eq!(host_of("poezi://start").as_deref(), Some("start"));
        assert_eq!(host_of("about:blank"), None);
    }

    #[test]
    fn url_coding_roundtrip() {
        let s = "a b&c=ä/ü%";
        assert_eq!(url_decode(&url_encode(s)), s);
        assert_eq!(url_decode("100%"), "100%");
    }

    #[test]
    fn proxy_urls() {
        assert!(valid_proxy_url("socks5://127.0.0.1:1080"));
        assert!(valid_proxy_url("http://user:pass@proxy.example.com:3128"));
        assert!(!valid_proxy_url("ftp://proxy:21"));
        assert!(!valid_proxy_url("http://proxy"));
        assert!(!valid_proxy_url("socks5://:1080"));
    }

    #[test]
    fn compatibility_is_opt_in_for_exact_https_hosts_only() {
        let mut c = Config::default();
        assert!(c.compatibility_patterns(Mode::Normal).is_empty());
        c.webkit_compatibility_hosts = ["Login.Example.org", "*.example.org", "example.org/path",
            "https://example.org", "foo..org", "example.org:443", "*", "example.org@other.org"]
            .map(str::to_string).to_vec();
        assert_eq!(c.compatibility_patterns(Mode::Normal), ["https://login.example.org/*"]);
        assert!(c.compatibility_patterns(Mode::Private).is_empty());
        assert!(c.compatibility_patterns(Mode::Tor).is_empty());
        c.fingerprint = Fingerprint::Strict;
        assert!(c.compatibility_patterns(Mode::Normal).is_empty());
    }

    #[test]
    fn all_designs_share_bars_even_after_upgrading_from_0100() {
        let old = "config_version=3\nmodern_favorites=false\nmodern_sidebar=false\nshow_favorites=true\nshow_sidebar=true";
        let mut c = Config::from_profile(old).unwrap();
        assert_eq!(c.design, Design::Glass);
        assert!(!c.show_favorites && c.show_sidebar);
        assert!(Config::from_profile(&old.replace("modern_favorites=false", "modern_favorites=true")).unwrap().show_favorites);
        assert!(Config::from_profile(&format!("{old}\ndesign='classic'")).unwrap().show_favorites);
        for (f, s) in [(true, true), (true, false), (false, true), (false, false)] {
            c.show_favorites = f;
            c.show_sidebar = s;
            for d in Design::ALL {
                c.design = d;
                assert_eq!(Design::from_id(d.id()), Some(d));
                let written = toml::to_string(&c).unwrap();
                assert!(!written.contains("modern_"));
                let recovered: Config = toml::from_str(&written).unwrap();
                assert_eq!(recovered.design, d);
                assert_eq!((recovered.show_favorites, recovered.show_sidebar), (f, s));
            }
        }
        assert_eq!(Design::from_id("no-such-design"), None);
    }

    #[test]
    fn motion_obeys_speed_and_saver() {
        let mut c = Config::default();
        for speed in [AnimationSpeed::Slow, AnimationSpeed::Fast, AnimationSpeed::Normal] {
            c.animation_speed = speed;
            assert_eq!(c.motion_ms(), speed.millis());
        }
        c.saver_mode = true;
        assert_eq!(c.motion_ms(), 0);
        c.saver_mode = false;
        c.animations = false;
        assert_eq!(c.motion_ms(), 0);
    }

    #[test]
    fn tor_always_strict() {
        let c = Config { fingerprint: Fingerprint::Off, user_agent: UserAgent::Chrome, ..Config::default() };
        assert_eq!(c.fingerprint_for(Mode::Tor), Fingerprint::Strict);
        assert_eq!(c.user_agent_for(Mode::Tor).map(|(_, p)| p), Some("MacIntel"));
        assert_eq!(c.user_agent_for(Mode::Normal).map(|(_, p)| p), Some("Win32"));
    }

    #[test]
    fn allowlist() {
        let c = Config { block_allowlist: vec!["example.com".into()], ..Config::default() };
        assert!(c.is_allowlisted("example.com"));
        assert!(c.is_allowlisted("www.example.com"));
        assert!(!c.is_allowlisted("badexample.com"));
    }
}
