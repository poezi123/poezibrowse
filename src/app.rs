use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::time::Duration;

use gtk::gio;
use gtk::glib;
use gtk::prelude::*;
use webkit2gtk::{Download, DownloadExt, URIResponseExt, WebContextExt};

use crate::blocker::Blocker;
use crate::config::{Config, EngineKind, Mode, Theme};
use crate::tor::Tor;
use crate::engine::webkit::{Blocking, PageHandle, WebKitEngine};
use crate::engine::Page;
use crate::session::{self, Session, TabState, WindowState};
use crate::tab::Snapshot;
use crate::window::BrowserWindow;
use crate::storage::Storage;
use crate::passwords::PasswordManager;
use crate::{memory, pages};

pub fn is_web_uri(uri: &str) -> bool {
    let u = uri.trim_start();
    u.starts_with("http://")
        || u.starts_with("https://")
        || u.starts_with("data:")
        || u.starts_with("file://")
        || u.starts_with("view-source:")
}

pub struct App {
    pub gtk_app: gtk::Application,
    pub config: RefCell<Config>,
    webkit: RefCell<Option<Rc<WebKitEngine>>>,
    webkit_private: RefCell<Option<Rc<WebKitEngine>>>,
    webkit_tor: RefCell<Option<Rc<WebKitEngine>>>,
    pub tor: Rc<Tor>,
    pub passwords: Rc<PasswordManager>,
    inactive_since: Cell<Option<std::time::Instant>>,
    memory_released: Cell<bool>,
    blocker: RefCell<Option<Rc<Blocker>>>,
    pub storage: Storage,
    pub token: String,
    pub block_exceptions: RefCell<Vec<String>>,
    pub session_certificates: RefCell<Vec<(String, String)>>,
    windows: RefCell<Vec<Rc<BrowserWindow>>>,
    next_tab_id: Cell<u64>,
    session_dirty: Cell<bool>,
    last_ram_bytes: Cell<Option<u64>>,
    quitting: Cell<bool>,
    system_dark: std::cell::OnceCell<bool>,
    appearance: std::cell::OnceCell<gtk::CssProvider>,
    start_action: Cell<Option<&'static str>>,
    normal_started: Cell<bool>,
    environment_checked: Cell<bool>,
    me: Weak<App>,
}

impl App {
    pub fn new(gtk_app: &gtk::Application, config: Config) -> Rc<App> {
        Rc::new_cyclic(|me| App {
            gtk_app: gtk_app.clone(),
            config: RefCell::new(config),
            webkit: RefCell::new(None),
            webkit_private: RefCell::new(None),
            webkit_tor: RefCell::new(None),
            tor: Tor::new(),
            passwords: PasswordManager::new(me.clone()),
            inactive_since: Cell::new(None),
            memory_released: Cell::new(false),
            blocker: RefCell::new(None),
            storage: Storage::open(),
            token: random_token(),
            block_exceptions: RefCell::new(Vec::new()),
            session_certificates: RefCell::new(Vec::new()),
            windows: RefCell::new(Vec::new()),
            next_tab_id: Cell::new(1),
            session_dirty: Cell::new(false),
            last_ram_bytes: Cell::new(None),
            quitting: Cell::new(false),
            system_dark: std::cell::OnceCell::new(),
            appearance: std::cell::OnceCell::new(),
            start_action: Cell::new(None),
            normal_started: Cell::new(false),
            environment_checked: Cell::new(false),
            me: me.clone(),
        })
    }

    pub fn apply_appearance(&self) {
        let config = self.config.borrow();
        if let Some(settings) = gtk::Settings::default() {
            let system = *self.system_dark.get_or_init(|| settings.is_gtk_application_prefer_dark_theme());
            settings.set_gtk_application_prefer_dark_theme(match config.theme {
                Theme::System => system,
                Theme::Light => false,
                Theme::Dark => true,
            });
            settings.set_gtk_enable_animations(config.motion_ms() != 0);
        }
        let provider = self.appearance.get_or_init(|| {
            let css = gtk::CssProvider::new();
            if let Some(screen) = gtk::gdk::Screen::default() {
                gtk::StyleContext::add_provider_for_screen(&screen, &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 2);
            }
            css
        });
        if let Err(e) = provider.load_from_data(crate::colors::gtk_css(&config).as_bytes()) {
            eprintln!("poezibrowse: GTK colors: {e}");
        }
        for window in self.windows.borrow().iter() {
            window.titlebar.apply(&config);
            window.apply_animation_speed(&config);
        }
    }

    pub fn last_window_pub(&self) -> Option<Rc<BrowserWindow>> {
        self.last_window()
    }

    pub fn rc(&self) -> Option<Rc<App>> {
        self.me.upgrade()
    }

    pub fn password_state_changed(&self) {
        for window in self.windows.borrow().iter() {
            window.update_password_button();
        }
    }

    pub fn window_for_view(&self, view: &webkit2gtk::WebView) -> Option<Rc<BrowserWindow>> {
        self.windows.borrow().iter().find(|w| w.has_view(view)).cloned()
    }

    pub fn first_run_checks(self: &Rc<Self>) {
        if self.last_window().is_some_and(|w| w.current_mode() == Mode::Tor) { return; }
        if !self.environment_checked.replace(true) {
            self.environment_checks();
        }
        if !self.passwords.needs_setup() {
            return;
        }
        let me = self.me.clone();
        glib::timeout_add_local_once(Duration::from_millis(600), move || {
            if let Some(app) = me.upgrade() {
                if let Some(window) = app.last_window() {
                    if window.current_mode() == Mode::Normal {
                        app.passwords.setup_dialog(window.window.upcast_ref());
                    }
                }
            }
        });
    }

    fn environment_checks(self: &Rc<Self>) {
        let me = self.me.clone();
        glib::timeout_add_local_once(Duration::from_millis(300), move || {
            let Some(app) = me.upgrade() else { return };
            let Some(window) = app.last_window() else { return };
            if !crate::system::tls_available() {
                let command = crate::system::tls_install_command();
                window.show_prompt(
                    &format!("HTTPS funktioniert nicht, weil „glib-networking“ fehlt. Fast keine Seite wird laden. Installieren mit: {command}"),
                    "Befehl kopieren",
                    "Schließen",
                    move |copy| copy_text(copy, command),
                );
                return;
            }
            if !crate::system::fonts_usable() {
                let command = crate::system::fonts_install_command();
                window.show_prompt(
                    &format!("Die Schrift-Konfiguration deines Systems ist kaputt (fontconfig findet keine Standardschrift). Viele Seiten stürzen dadurch ab. Reparieren mit: {command}"),
                    "Befehl kopieren",
                    "Schließen",
                    move |copy| copy_text(copy, command),
                );
                return;
            }
            if window.current_mode() == Mode::Normal && app.config.borrow().webkit_update_check {
                let window = Rc::downgrade(&window);
                glib::MainContext::default().spawn_local(async move {
                    let Ok(Some((message, command))) = gio::spawn_blocking(crate::system::webkit_update_check).await else { return };
                    let Some(window) = window.upgrade().filter(|w| w.current_mode() == Mode::Normal) else { return };
                    window.show_prompt(
                        &message,
                        "Befehl kopieren",
                        "Später",
                        move |copy| copy_text(copy, command),
                    );
                });
            }
            let media = crate::system::media_report();
            if !media.missing.is_empty() && !app.config.borrow().ignore_media_warning {
                let command = crate::system::media_install_command();
                let what: Vec<&str> = media.missing.iter().map(|(_, purpose)| *purpose).collect();
                let text = if media.critical {
                    format!("Es fehlen GStreamer-Plugins. Ohne sie stürzen Seiten mit Video oder Ton ab. Fehlt: {}. Installieren mit: {command}", what.join(", "))
                } else {
                    format!("Für manche Videos fehlen GStreamer-Plugins: {}. Installieren mit: {command}", what.join(", "))
                };
                window.show_prompt(&text, "Befehl kopieren", "Schließen", move |copy| copy_text(copy, command));
            }
        });
    }

    pub fn layout_changed(&self) {
        for window in self.windows.borrow().iter() {
            window.layout_changed();
        }
    }

    pub fn set_layout_option(&self, f: impl FnOnce(&mut Config)) {
        {
            let mut config = self.config.borrow_mut();
            f(&mut config);
            config.save();
        }
        self.layout_changed();
    }

    pub fn favicon_database(&self) -> Option<webkit2gtk::FaviconDatabase> {
        self.webkit_engine(Mode::Normal).favicon_database()
    }

    pub fn next_tab_id(&self) -> u64 {
        let id = self.next_tab_id.get();
        self.next_tab_id.set(id + 1);
        id
    }

    pub fn start(self: &Rc<Self>) {
        for dir in [crate::config::config_dir(), crate::config::data_dir(), crate::config::cache_dir()] {
            let _ = crate::config::private_dir(&dir);
        }
        load_css();
        crate::system::install_fallback_icons();
        self.apply_appearance();
        let wants_blocker = {
            let c = self.config.borrow();
            c.block_ads || c.malware_protection
        };
        if wants_blocker {
            let blocker = Blocker::new();
            *self.blocker.borrow_mut() = Some(blocker);
        }
        self.start_timers();
        let me = self.me.clone();
        self.tor.connect_changed(move |status| {
            if let Some(app) = me.upgrade() {
                for window in app.windows.borrow().iter() {
                    window.tor_status_changed();
                }
                if status.ready() || status.error.is_some() {
                    app.reload_pages_starting_with("poezi://tor");
                }
            }
        });
        let app = self.me.clone();
        self.gtk_app.connect_shutdown(move |_| {
            if let Some(app) = app.upgrade() {
                app.quitting.set(true);
                app.save_session();
                app.tor.stop();
                app.on_exit_cleanup();
            }
        });
    }

    fn engine_slot(&self, mode: Mode) -> &RefCell<Option<Rc<WebKitEngine>>> {
        match mode {
            Mode::Normal => &self.webkit,
            Mode::Private => &self.webkit_private,
            Mode::Tor => &self.webkit_tor,
        }
    }

    pub fn engines(&self) -> Vec<Rc<WebKitEngine>> {
        [&self.webkit, &self.webkit_private, &self.webkit_tor].iter().filter_map(|s| s.borrow().clone()).collect()
    }

    fn on_exit_cleanup(&self) {
        if !self.normal_started.get() { return; }
        let (cookies, cache, history, remember) = {
            let c = self.config.borrow();
            (c.clear_cookies_on_exit, c.clear_cache_on_exit, c.clear_history_on_exit, c.remember_logins)
        };
        if cookies || !remember {
            crate::cookies::forget();
        } else if let Some(engine) = self.webkit.borrow().as_ref() {
            engine.save_cookies();
        }
        if cache {
            let _ = std::fs::remove_dir_all(crate::config::cache_dir().join("webkit"));
        }
        if history {
            self.storage.clear_history();
        }
    }

    pub fn apply_proxy(&self) {
        let config = self.config.borrow();
        for mode in [Mode::Normal, Mode::Private] {
            if let Some(engine) = self.engine_slot(mode).borrow().as_ref() {
                engine.apply_proxy(&config);
            }
        }
    }

    pub fn new_tor_circuits(&self) {
        if let Some(engine) = self.engine_slot(Mode::Tor).borrow().as_ref() {
            engine.new_tor_circuits();
        }
    }

    fn webkit_engine(&self, mode: Mode) -> Rc<WebKitEngine> {
        let slot = self.engine_slot(mode);
        if let Some(engine) = slot.borrow().as_ref() {
            return engine.clone();
        }
        let me = self.me.clone();
        if mode == Mode::Normal {
            if self.config.borrow().remember_logins && crate::cookies::supported() { crate::cookies::preload(); }
            if self.passwords.enabled() { self.passwords.remember_changed(); }
        }
        let handler: crate::engine::webkit::SchemeHandler = Rc::new(move |uri: &str| match me.upgrade() {
            Some(app) if mode == Mode::Tor => pages::handle("poezi://tor", &app),
            Some(app) => pages::handle(uri, &app),
            None => ("text/plain".into(), Vec::new()),
        });
        let engine = WebKitEngine::new(&self.config.borrow(), mode, &self.tor, handler);
        let pm = self.passwords.clone();
        engine.set_content_manager_hook(Rc::new(move |ucm, view| pm.setup_page(ucm, view, mode)));
        let me = self.me.clone();
        engine.context().connect_download_started(move |_, download| {
            if let Some(app) = me.upgrade() {
                app.download_started(download);
            }
        });
        if let Some(blocker) = self.blocker.borrow().clone() {
            if mode == Mode::Normal || self.engines().is_empty() {
                blocker.start(mode == Mode::Normal);
            }
            let me = self.me.clone();
            let me2 = self.me.clone();
            engine.set_blocking(Blocking {
                blocker,
                enabled_for: Rc::new(move |host| me.upgrade().is_some_and(|app| app.ads_blocked_for(host))),
                filters_for: Rc::new(move |host| me2.upgrade().map(|app| app.filters_for(host)).unwrap_or_default()),
            });
        }
        let cert_app = self.me.clone();
        *engine.certificate_allowed.borrow_mut() = Some(Rc::new(move |host, pem| {
            cert_app.upgrade().is_some_and(|app| {
                app.config.borrow().certificate_allowed(host, pem)
                    || (mode == Mode::Private && app.session_certificates.borrow().iter().any(|(h, p)| h == host && p == pem))
            })
        }));
        let accept_app = self.me.clone();
        *engine.on_certificate_accepted.borrow_mut() = Some(Rc::new(move |host, pem| {
            if let Some(app) = accept_app.upgrade() {
                app.allow_certificate(mode, host, pem);
            }
        }));
        for cert in self.config.borrow().allowed_certificates.iter() {
            engine.allow_certificate(&cert.host, &cert.pem);
        }
        let (get_app, set_app) = (self.me.clone(), self.me.clone());
        let permissions_app = self.me.clone();
        *engine.permission_store.borrow_mut() = Some(crate::engine::webkit::PermissionStore {
            enabled: Rc::new(move || permissions_app.upgrade().is_some_and(|a| a.config.borrow().remember_permissions)),
            get: Rc::new(move |host, kind| {
                let app = get_app.upgrade()?;
                let c = app.config.borrow();
                if c.remember_permissions { c.permission(host, kind) } else { None }
            }),
            set: Rc::new(move |host, kind, allow| {
                if let Some(app) = set_app.upgrade() {
                    let mut c = app.config.borrow_mut();
                    if c.remember_permissions {
                        c.set_permission(host, kind, allow);
                        c.save();
                    }
                }
            }),
        });
        engine.prewarm_soon();
        *slot.borrow_mut() = Some(engine.clone());
        engine
    }

    pub fn create_page(&self, engine: EngineKind, mode: Mode, uri: &str) -> Box<dyn Page> {
        if mode == Mode::Normal { self.normal_started.set(true); }
        #[cfg(feature = "cef")]
        if engine == EngineKind::Chromium && mode == Mode::Normal && is_web_uri(uri) {
            let zoom = self.config.borrow().default_zoom;
            if let Some(page) = crate::engine::chromium::ChromiumPage::new(zoom) {
                return page;
            }
        }
        let _ = engine;
        Box::new(PageHandle(self.webkit_engine(mode).create_page(None, uri)))
    }

    pub fn homepage(&self, mode: Mode) -> String {
        match mode {
            Mode::Tor => "poezi://tor".into(),
            _ => self.config.borrow().homepage.clone(),
        }
    }

    pub fn new_window(self: &Rc<Self>, with_home: bool) -> Rc<BrowserWindow> {
        let window = BrowserWindow::new(self);
        if let Some(bytes) = self.last_ram_bytes.get() {
            window.ram_label.set_text(&format!("RAM {}", memory::format_bytes(bytes)));
        }
        self.windows.borrow_mut().push(window.clone());
        if with_home {
            window.open_tab(&self.homepage(Mode::Normal), false);
        }
        window.window.present();
        window
    }

    pub fn open_mode_tab(self: &Rc<Self>, mode: Mode) {
        let window = match self.last_window() {
            Some(w) => w,
            None => self.new_window(false),
        };
        window.open_mode_tab(mode);
        window.window.present();
    }

    pub fn window_closing(&self, window: &Rc<BrowserWindow>) {
        let remaining = self.windows.borrow().iter().filter(|w| !Rc::ptr_eq(w, window)).count();
        if remaining > 0 {
            self.windows.borrow_mut().retain(|w| !Rc::ptr_eq(w, window));
            self.save_session();
        } else {
            self.save_session();
            self.windows.borrow_mut().retain(|w| !Rc::ptr_eq(w, window));
        }
        // Session snapshots must be complete before the live documents go away.
        window.close_pages();
        self.forget_unused_modes();
    }

    pub fn forget_unused_modes(&self) {
        for mode in [Mode::Private, Mode::Tor] {
            if self.windows.borrow().iter().any(|w| w.has_tab_mode(mode)) {
                continue;
            }
            self.engine_slot(mode).borrow_mut().take();
            if mode == Mode::Tor && self.tor.is_running() {
                self.tor.stop();
            }
        }
    }

    pub fn reload_pages_starting_with(&self, prefix: &str) {
        for window in self.windows.borrow().iter() {
            window.reload_tabs_starting_with(prefix);
        }
    }

    pub fn bookmarks_changed(&self) {
        for window in self.windows.borrow().iter() {
            window.bookmarks_changed();
        }
    }

    pub fn history_changed(&self) {
        for window in self.windows.borrow().iter() {
            window.history_changed();
        }
    }

    pub fn pick_wallpaper(self: &Rc<Self>) {
        let parent = self.last_window().map(|w| w.window.clone());
        let chooser = gtk::FileChooserNative::new(
            Some("Hintergrundbild wählen"),
            parent.as_ref(),
            gtk::FileChooserAction::Open,
            Some("Auswählen"),
            Some("Abbrechen"),
        );
        let filter = gtk::FileFilter::new();
        filter.set_name(Some("Bilder"));
        filter.add_pixbuf_formats();
        chooser.add_filter(filter);
        let me = self.me.clone();
        chooser.connect_response(move |chooser, response| {
            if response == gtk::ResponseType::Accept {
                if let (Some(app), Some(path)) = (me.upgrade(), chooser.filename()) {
                    app.set_wallpaper_file(&path);
                }
            }
            chooser.destroy();
        });
        chooser.show();
    }

    fn set_wallpaper_file(&self, path: &std::path::Path) {
        let valid = std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() <= crate::pages::WALLPAPER_MAX_BYTES)
            && gtk::gdk_pixbuf::Pixbuf::file_info(path).is_some();
        if !valid {
            if let Some(window) = self.last_window() {
                let dialog = gtk::MessageDialog::new(
                    Some(&window.window),
                    gtk::DialogFlags::MODAL,
                    gtk::MessageType::Warning,
                    gtk::ButtonsType::Ok,
                    "Dieses Bild kann nicht verwendet werden.",
                );
                dialog.set_secondary_text(Some("Erlaubt sind Bilddateien bis 25 MB (PNG, JPEG, WebP, …)."));
                dialog.connect_response(|d, _| d.close());
                dialog.show_all();
            }
            return;
        }
        let Ok(bytes) = std::fs::read(path) else { return };
        if crate::config::write_private(&crate::pages::wallpaper_path(), &bytes).is_err() {
            return;
        }
        {
            let mut config = self.config.borrow_mut();
            config.wallpaper = "custom".into();
            config.save();
        }
        self.reload_pages_starting_with("poezi://");
    }

    fn last_window(&self) -> Option<Rc<BrowserWindow>> {
        let active = self.gtk_app.active_window();
        let windows = self.windows.borrow();
        active
            .and_then(|a| windows.iter().find(|w| w.window.upcast_ref::<gtk::Window>() == &a).cloned())
            .or_else(|| windows.last().cloned())
    }

    pub fn set_start_action(&self, action: &'static str) {
        self.start_action.set(Some(action));
    }

    pub fn activate(self: &Rc<Self>) {
        self.activate_windows();
        self.first_run_checks();
    }

    fn activate_windows(self: &Rc<Self>) {
        let start = self.start_action.take();
        if self.windows.borrow().is_empty() {
            match start {
                Some("new-private-tab") => {
                    self.open_mode_tab(Mode::Private);
                    return;
                }
                Some("new-tor-tab") => {
                    self.open_mode_tab(Mode::Tor);
                    return;
                }
                _ => {}
            }
        }
        if let Some(window) = self.last_window() {
            window.window.present();
            return;
        }
        if !self.restore_session() {
            self.new_window(true);
        }
    }

    pub fn open_uris(self: &Rc<Self>, uris: &[String]) {
        let mode = match self.start_action.take() {
            Some("new-tor-tab") => Mode::Tor,
            Some("new-private-tab") => Mode::Private,
            _ => Mode::Normal,
        };
        if mode.is_private() {
            let window = self.last_window().unwrap_or_else(|| self.new_window(false));
            if mode == Mode::Tor { self.tor.start(&self.config.borrow()); }
            for uri in uris { window.open_tab_in(uri, false, mode); }
            window.window.present();
            return;
        }
        let window = match self.last_window() {
            Some(w) => w,
            None => {
                let restored = self.restore_session();
                match self.last_window() {
                    Some(w) if restored => w,
                    _ => self.new_window(false),
                }
            }
        };
        for uri in uris {
            window.open_tab(uri, false);
        }
        window.window.present();
        self.first_run_checks();
    }

    pub fn session_changed(&self) {
        self.session_dirty.set(true);
    }

    fn save_session(&self) {
        if !self.normal_started.get() || !self.config.borrow().restore_session {
            return;
        }
        let windows = self.windows.borrow();
        let mut session = Session::default();
        for window in windows.iter() {
            let current = window.current_tab().map(|t| t.id);
            let mut state = WindowState::default();
            for tab in window.tabs().iter().filter(|t| t.mode == Mode::Normal) {
                let saved = match tab.page.borrow().as_ref() {
                    Some(page) => {
                        let Some(uri) = page.uri().filter(|u| !u.is_empty()) else { continue };
                        TabState::from_snapshot(&Snapshot {
                            uri,
                            title: page.title().unwrap_or_default(),
                            engine: page.engine(),
                            state: page.save_state(),
                        })
                    }
                    None => {
                        // Avoid copying the entire history buffer of each sleeping tab.
                        let snapshot = tab.snapshot.borrow();
                        let Some(s) = snapshot.as_ref().filter(|s| !s.uri.is_empty()) else { continue };
                        TabState::from_snapshot(s)
                    }
                };
                if Some(tab.id) == current {
                    state.active = state.tabs.len();
                }
                state.tabs.push(saved);
            }
            if !state.tabs.is_empty() {
                session.windows.push(state);
            }
        }
        if session.windows.is_empty() && self.quitting.get() {
            return;
        }
        session::save(&session);
        self.session_dirty.set(false);
    }

    fn restore_session(self: &Rc<Self>) -> bool {
        if !self.config.borrow().restore_session {
            return false;
        }
        let session = session::load();
        if session.windows.is_empty() {
            return false;
        }
        for state in session.windows {
            let window = self.new_window(false);
            let active = state.active;
            let mut tabs = Vec::new();
            for tab in state.tabs {
                tabs.push(window.add_sleeping_tab(tab.into_snapshot()));
            }
            if let Some(tab) = tabs.get(active).or(tabs.first()) {
                window.wake(tab);
                window.update_toolbar();
                if let Some(n) = window_page_num(&window, tab) {
                    window.select_page(n);
                }
            }
        }
        true
    }

    pub fn page_visited(&self, uri: &str, title: &str) {
        self.storage.record_visit(uri, title);
        self.history_changed();
    }

    fn release_memory_when_idle(&self) {
        let active = self.windows.borrow().iter().any(|w| w.window.is_active());
        if active {
            self.inactive_since.set(None);
            self.memory_released.set(false);
            return;
        }
        let since = *self.inactive_since.get().get_or_insert_with(std::time::Instant::now);
        self.inactive_since.set(Some(since));
        if !self.memory_released.get() && since.elapsed() >= Duration::from_secs(180) {
            for engine in self.engines() {
                engine.release_memory();
            }
            self.memory_released.set(true);
        }
    }

    fn exempt(&self, host: &str) -> bool {
        !host.is_empty() && self.block_exceptions.borrow().iter().any(|h| h == host)
    }

    pub fn ads_blocked_for(&self, host: &str) -> bool {
        let c = self.config.borrow();
        c.block_ads && !c.is_allowlisted(host) && !self.exempt(host)
    }

    pub fn filters_for(&self, host: &str) -> Vec<&'static str> {
        let mut ids = Vec::new();
        if self.ads_blocked_for(host) {
            ids.push(crate::blocker::NETWORK);
            ids.push(if self.config.borrow().cosmetic_fast { crate::blocker::COSMETIC_FAST } else { crate::blocker::COSMETIC });
        }
        if self.config.borrow().malware_protection && !self.exempt(host) {
            ids.push(crate::blocker::MALWARE);
        }
        ids
    }

    pub fn allow_certificate(&self, mode: Mode, host: &str, pem: &str) {
        match mode {
            Mode::Tor => return,
            Mode::Normal => {
                let mut c = self.config.borrow_mut();
                c.allow_certificate(host, pem);
                c.save();
            }
            Mode::Private => self.session_certificates.borrow_mut().push((host.to_string(), pem.to_string())),
        }
        let modes: &[Mode] = if mode == Mode::Normal { &[Mode::Normal, Mode::Private] } else { &[Mode::Private] };
        for m in modes {
            if let Some(engine) = self.engine_slot(*m).borrow().as_ref() {
                engine.allow_certificate(host, pem);
            }
        }
    }

    pub fn allow_blocked_host(&self, host: &str) {
        if !self.exempt(host) {
            self.block_exceptions.borrow_mut().push(host.to_string());
        }
    }

    pub fn blocker_rules(&self) -> Option<bool> {
        self.blocker.borrow().as_ref().map(|b| !b.filters.borrow().is_empty())
    }

    fn enforce_ram_budget(&self, used: u64) {
        let budget = self.config.borrow().ram_budget_mb as u64 * 1024 * 1024;
        if budget == 0 || used <= budget {
            return;
        }
        let candidate = self
            .windows
            .borrow()
            .iter()
            .flat_map(|w| w.sleep_candidates().into_iter().map(move |t| (w.clone(), t)))
            .filter(|(_, t)| t.last_active.get().elapsed() >= Duration::from_secs(60))
            .min_by_key(|(_, t)| t.last_active.get());
        if let Some((window, tab)) = candidate {
            for engine in self.engines() {
                engine.release_memory();
            }
            window.put_to_sleep(&tab);
        }
    }

    fn start_timers(self: &Rc<Self>) {
        let me = self.me.clone();
        glib::timeout_add_local(Duration::from_secs(30), move || {
            let Some(app) = me.upgrade() else { return glib::ControlFlow::Break };
            let minutes = app.config.borrow().tab_sleep_minutes;
            if minutes > 0 {
                for window in app.windows.borrow().clone() {
                    window.sleep_idle_tabs(minutes);
                }
            }
            if app.session_dirty.get() {
                app.save_session();
            }
            app.release_memory_when_idle();
            glib::ControlFlow::Continue
        });

        let me = self.me.clone();
        let ticks = std::rc::Rc::new(Cell::new(0u32));
        let pids: std::rc::Rc<RefCell<Vec<u32>>> = std::rc::Rc::default();
        let tick = move || {
            let Some(app) = me.upgrade() else { return glib::ControlFlow::Break };
            let me = app.me.clone();
            let n = ticks.get();
            ticks.set(n.wrapping_add(1));
            let active = app.windows.borrow().iter().any(|w| w.window_is_active());
            let rescan = n <= 1 || n % (if active { 3 } else { 12 }) == 0 || pids.borrow().is_empty();
            if !active && !rescan {
                return glib::ControlFlow::Continue;
            }
            let cached = pids.borrow().clone();
            let pids = pids.clone();
            glib::MainContext::default().spawn_local(async move {
                let Ok((bytes, fresh)) = gio::spawn_blocking(move || {
                    if rescan {
                        let list = memory::descendant_pids();
                        (memory::usage_of(&list), Some(list))
                    } else {
                        (memory::usage_of(&cached), None)
                    }
                })
                .await
                else {
                    return;
                };
                if let Some(list) = fresh {
                    *pids.borrow_mut() = list;
                }
                if let Some(app) = me.upgrade() {
                    app.last_ram_bytes.set(Some(bytes));
                    app.enforce_ram_budget(bytes);
                    let text = format!("RAM {}", memory::format_bytes(bytes));
                    for window in app.windows.borrow().iter() {
                        window.ram_label.set_text(&text);
                    }
                }
            });
            glib::ControlFlow::Continue
        };
        tick();
        glib::timeout_add_local(Duration::from_secs(5), tick);
    }

    fn download_started(self: &Rc<Self>, download: &Download) {
        let Some(window) = self.last_window() else { return };
        let dir = self.config.borrow().download_dir();

        let row = gtk::Box::new(gtk::Orientation::Vertical, 4);
        row.set_margin_start(10);
        row.set_margin_end(10);
        row.set_margin_top(8);
        row.set_margin_bottom(8);
        let name = gtk::Label::new(Some("Download wird vorbereitet …"));
        name.set_xalign(0.0);
        name.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
        let progress = gtk::ProgressBar::new();
        let info = gtk::Label::new(None);
        info.set_xalign(0.0);
        info.style_context().add_class("dim-label");
        let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let cancel = gtk::Button::with_label("Abbrechen");
        let open = gtk::Button::with_label("Öffnen");
        let folder = gtk::Button::with_label("Ordner öffnen");
        open.set_no_show_all(true);
        folder.set_no_show_all(true);
        buttons.pack_end(&cancel, false, false, 0);
        buttons.pack_end(&folder, false, false, 0);
        buttons.pack_end(&open, false, false, 0);
        row.add(&name);
        row.add(&progress);
        row.add(&info);
        row.add(&buttons);
        row.show_all();
        window.downloads.prepend(&row);
        window.show_downloads();

        let target: Rc<RefCell<Option<std::path::PathBuf>>> = Rc::new(RefCell::new(None));
        let t = target.clone();
        let n = name.clone();
        let me = self.me.clone();
        let parent = window.window.clone();
        let r = row.clone();
        download.connect_decide_destination(move |download, suggested| {
            let Some(app) = me.upgrade() else { return false };
            let mut hosts = Vec::new();
            let page_uri = download.web_view().and_then(|v| webkit2gtk::WebViewExt::uri(&v)).map(|u| u.to_string());
            let file_uri = download.request().and_then(|r| webkit2gtk::URIRequestExt::uri(&r)).map(|u| u.to_string());
            for uri in [page_uri, file_uri].into_iter().flatten() {
                if let Some(host) = crate::config::host_of(&uri) {
                    hosts.push(host.trim_start_matches("www.").to_string());
                }
            }
            let file_name = std::path::Path::new(suggested).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
            let (ask, rule_dir) = {
                let c = app.config.borrow();
                (c.download_ask, c.download_folder_for(&hosts, &file_name))
            };
            let folder = rule_dir.clone().unwrap_or_else(|| dir.clone());
            let accept = {
                let (t, n) = (t.clone(), n.clone());
                move |download: &Download, path: std::path::PathBuf| {
                    n.set_text(&path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default());
                    download.set_allow_overwrite(true);
                    download.set_destination(&glib::filename_to_uri(&path, None).map(|u| u.to_string()).unwrap_or_default());
                    *t.borrow_mut() = Some(path);
                }
            };
            if !ask {
                accept(download, unique_path(&folder, suggested));
                return true;
            }
            let _ = std::fs::create_dir_all(&folder);
            let chooser = gtk::FileChooserNative::new(Some("Download speichern"), Some(&parent), gtk::FileChooserAction::Save, Some("Speichern"), Some("Abbrechen"));
            chooser.set_do_overwrite_confirmation(true);
            chooser.set_modal(true);
            let _ = chooser.set_current_folder(&folder);
            chooser.set_current_name(&unique_path(&folder, suggested).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or(file_name));
            let d = download.clone();
            let r = r.clone();
            chooser.connect_response(move |chooser, response| {
                match (response, chooser.filename()) {
                    (gtk::ResponseType::Accept, Some(path)) => accept(&d, path),
                    _ => {
                        d.cancel();
                        if let Some(parent) = r.parent().and_then(|p| p.downcast::<gtk::Container>().ok()) {
                            parent.remove(&r);
                        }
                    }
                }
                chooser.destroy();
            });
            chooser.show();
            true
        });
        let p = progress.clone();
        let i = info.clone();
        download.connect_estimated_progress_notify(move |download| {
            p.set_fraction(download.estimated_progress());
            let received = download.received_data_length();
            let total = download.response().map(|r| r.content_length()).unwrap_or(0);
            i.set_text(&if total > 0 {
                format!("{} von {}", memory::format_bytes(received), memory::format_bytes(total))
            } else {
                memory::format_bytes(received)
            });
        });
        let d = download.clone();
        cancel.connect_clicked(move |_| d.cancel());
        let (c, o, f, i, p) = (cancel.clone(), open.clone(), folder.clone(), info.clone(), progress.clone());
        download.connect_finished(move |_| {
            c.hide();
            o.show();
            f.show();
            p.set_fraction(1.0);
            if !i.text().starts_with("Fehler") {
                i.set_text("Fertig");
            }
        });
        let (i, c) = (info.clone(), cancel.clone());
        download.connect_failed(move |_, error| {
            i.set_text(&format!("Fehler: {error}"));
            c.hide();
        });
        let t = target.clone();
        open.connect_clicked(move |_| {
            if let Some(path) = t.borrow().as_ref() {
                let _ = gio::AppInfo::launch_default_for_uri(&glib::filename_to_uri(path, None).unwrap_or_default(), None::<&gio::AppLaunchContext>);
            }
        });
        let t = target;
        folder.connect_clicked(move |_| {
            if let Some(dir) = t.borrow().as_ref().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
                let _ = gio::AppInfo::launch_default_for_uri(&glib::filename_to_uri(&dir, None).unwrap_or_default(), None::<&gio::AppLaunchContext>);
            }
        });
    }
}

fn copy_text(copy: bool, text: &str) {
    if copy {
        gtk::Clipboard::get(&gtk::gdk::SELECTION_CLIPBOARD).set_text(text);
    }
}

pub fn random_token() -> String {
    use std::io::Read;
    let mut bytes = [0u8; 32];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut bytes))
        .expect("/dev/urandom is not readable");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn window_page_num(window: &Rc<BrowserWindow>, tab: &Rc<crate::tab::Tab>) -> Option<u32> {
    window.tabs().iter().position(|t| t.id == tab.id).map(|n| n as u32)
}

fn unique_path(dir: &std::path::Path, suggested: &str) -> std::path::PathBuf {
    let name = std::path::Path::new(suggested).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_else(|| "download".into());
    let name = if name.is_empty() || name == "." || name == ".." { "download".to_string() } else { name };
    let _ = std::fs::create_dir_all(dir);
    let candidate = dir.join(&name);
    if !candidate.exists() {
        return candidate;
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s.to_string(), format!(".{e}")),
        _ => (name.clone(), String::new()),
    };
    (1..)
        .map(|i| dir.join(format!("{stem} ({i}){ext}")))
        .find(|p| !p.exists())
        .unwrap()
}

fn load_css() {
    let css = gtk::CssProvider::new();
    let _ = css.load_from_data(
        br#"
        window.poezi { background-color: #0b0e14; }
        headerbar.poezi { background: none; background-color: transparent; border: none; box-shadow: none;
                          min-height: 46px; padding: 0 8px; }
        headerbar.poezi button { color: #e8ecf2; background: none; border: none; box-shadow: none; text-shadow: none;
                                 -gtk-icon-shadow: none; border-radius: 10px; min-height: 30px; min-width: 30px;
                                 transition: background-color 150ms ease; }
        headerbar.poezi button:hover { background-color: alpha(#ffffff, 0.10); }
        headerbar.poezi button:active, headerbar.poezi button:checked { background-color: alpha(#ffffff, 0.18); }
        headerbar.poezi button:disabled { color: alpha(#e8ecf2, 0.32); background: none; }
        headerbar.poezi button.titlebutton { border-radius: 999px; min-height: 26px; min-width: 26px; padding: 0; }
        headerbar.poezi button.titlebutton.close:hover { background-color: #d9485f; color: #ffffff; }
        headerbar.poezi .linked > button { border-radius: 10px; }
        headerbar.poezi entry { background-color: alpha(#03060c, 0.62); background-image: none; color: #f1f4f8;
                                border: 1px solid alpha(#ffffff, 0.14); border-radius: 999px; min-height: 32px;
                                padding: 0 14px; box-shadow: none; caret-color: #22c7c0;
                                transition: border-color 150ms ease, background-color 150ms ease; }
        headerbar.poezi entry:focus { border-color: #13b5b1; background-color: alpha(#03060c, 0.85);
                                      box-shadow: 0 0 0 2px alpha(#13b5b1, 0.30); }
        headerbar.poezi entry image { color: alpha(#e8ecf2, 0.72); }
        headerbar.poezi entry image:hover { color: #ffffff; }
        headerbar.poezi entry selection { background-color: alpha(#13b5b1, 0.55); color: #ffffff; }
        headerbar.poezi entry progress { border: none; border-bottom: 2px solid #13b5b1; border-radius: 0;
                                         background: none; box-shadow: none; }
        headerbar.poezi entry placeholder { color: alpha(#e8ecf2, 0.45); }
        .private-badge { color: #ffffff; background-color: alpha(#b04bb3, 0.55); border-radius: 999px;
                         padding: 3px 10px; font-weight: 600; font-size: 0.9em; margin: 0 4px; }

        notebook.poezi, notebook.poezi > stack { background-color: #0b0e14; }
        notebook.poezi > stack label.dim-label { color: #8f98a8; }
        notebook.poezi > stack button { border-radius: 999px; padding: 6px 18px; }

        .favorites-bar { background-color: #0d1118; border-bottom: 1px solid #161c27; padding: 3px 8px; min-height: 30px; }
        .favorites-bar button.favorite { color: #cfd5df; background: none; border: none; box-shadow: none; border-radius: 8px;
                                        padding: 3px 9px; min-height: 0; transition: background-color 120ms ease; }
        .favorites-bar button.favorite:hover { background-color: alpha(#ffffff, 0.08); color: #ffffff; }
        .favorites-bar button.favorite image { color: #f2c94c; }
        .favorites-hint { color: #6f7889; font-size: 0.9em; }
        popover.favorites-popover { background-color: #121722; border: 1px solid #1f2633; }
        .favorites-overflow { padding: 4px; }
        .favorites-overflow button.favorite { color: #cfd5df; background: none; border: none; box-shadow: none; border-radius: 8px; padding: 5px 10px; }
        .favorites-overflow button.favorite:hover { background-color: alpha(#ffffff, 0.08); color: #ffffff; }
        .favorites-overflow button.favorite image { color: #f2c94c; }

        .tab-strip { background-color: #0b0e14; box-shadow: inset 0 -1px #1b2130; padding: 5px 8px 0 8px; }
        .tab-chip { background: none; color: #8f98a8; border-radius: 10px 10px 0 0; padding: 5px 8px 5px 10px; margin: 0 1px;
                    transition: background-color 180ms ease, color 180ms ease, box-shadow 180ms ease; }
        .tab-chip:hover { background-color: alpha(#ffffff, 0.05); color: #dfe4ec; }
        .tab-chip.active { background-color: #161b26; color: #ffffff; box-shadow: inset 0 2px #13b5b1; }
        .tab-chip.split { box-shadow: inset 0 2px #7c42de; }
        .tab-chip.split.active { box-shadow: inset 0 2px #7c42de; background-color: #1a1430; }
        paned.poezi-split > separator { background-color: #1b2130; min-width: 3px; }
        .tab-chip button { color: inherit; background: none; border: none; box-shadow: none; padding: 0;
                           min-height: 18px; min-width: 18px; border-radius: 999px; transition: background-color 150ms ease; }
        .tab-chip button:hover { background-color: alpha(#ffffff, 0.14); }
        .tab-strip button.new-tab { color: #c7cdd8; background: none; border: none; box-shadow: none; border-radius: 9px;
                                    min-height: 26px; min-width: 26px; padding: 2px; margin: 0 0 4px 4px;
                                    transition: background-color 150ms ease, color 150ms ease; }
        .tab-strip button.new-tab:hover { background-color: alpha(#13b5b1, 0.22); color: #ffffff; }
        .ram-label { color: #9aa3b2; font-size: 0.9em; margin: 0 4px 4px 6px; }
        button.split-exit { color: #c9b6f2; background-color: alpha(#7c42de, 0.18); border: none; box-shadow: none;
                            border-radius: 9px; padding: 2px 10px; margin: 0 2px 4px 2px; font-size: 0.9em;
                            transition: background-color 150ms ease, color 150ms ease; }
        button.split-exit:hover { background-color: alpha(#7c42de, 0.34); color: #ffffff; }

        .sidebar { background-color: #0b0e14; border-right: 1px solid #161c27; padding: 8px 5px; }
        .sidebar separator { background-color: #1b2130; margin: 4px 6px; min-height: 1px; }
        button.side-button { color: #aeb6c4; background: none; border: none; box-shadow: none; border-radius: 10px;
                             min-height: 34px; min-width: 34px; padding: 0;
                             transition: background-color 160ms ease, color 160ms ease, box-shadow 200ms ease; }
        button.side-button:hover { background-color: alpha(#ffffff, 0.08); color: #ffffff; }
        button.side-button:checked { background-color: alpha(#13b5b1, 0.22); color: #ffffff; box-shadow: inset 2px 0 #13b5b1; }
        .side-panel { background-color: #0f131b; border-right: 1px solid #161c27; padding: 12px 10px; color: #dfe4ec; }
        .side-panel .panel-title { font-weight: 700; font-size: 1.1em; margin: 0 4px 2px 4px; }
        .side-panel entry { border-radius: 999px; background-color: #151a24; color: #e8ecf2; border: 1px solid #222a38; box-shadow: none; }
        .side-panel list, .side-panel scrolledwindow, .side-panel viewport { background-color: transparent; }
        .side-panel row { background: none; border-radius: 10px; padding: 0; }
        .side-panel row label { color: #e3e7ee; }
        .side-panel row label.dim-label { color: #8f98a8; }
        .side-panel label.dim-label { color: #8f98a8; }
        .side-panel row { transition: background-color 150ms ease; }
        .side-panel row:hover { background-color: alpha(#ffffff, 0.05); }
        .panel-row { padding: 6px 6px 6px 10px; }
        .panel-row .small { font-size: 0.85em; }
        .panel-row button { color: #8f98a8; background: none; border: none; box-shadow: none; border-radius: 999px; }
        .panel-row button:hover { color: #d9485f; background-color: alpha(#ffffff, 0.08); }
        .side-panel button.destructive-action { border-radius: 999px; }
        .side-panel progressbar trough { min-height: 4px; border-radius: 999px; }
        .side-panel progressbar progress { min-height: 4px; border-radius: 999px; background-color: #13b5b1; }
        .tor-badge { background-color: alpha(#7d4698, 0.75); }
        headerbar.poezi button.has-login { background-color: alpha(#13b5b1, 0.35); color: #ffffff; box-shadow: inset 0 0 0 1px alpha(#13b5b1, 0.8); }
        infobar.poezi-prompt > revealer > box { background-color: #123a3a; color: #e8ecf2; border-bottom: 1px solid #13b5b1; padding: 6px 12px; }
        infobar.poezi-prompt button { border-radius: 999px; }
        infobar.poezi-prompt label { color: #f1f4f8; font-weight: 600; }
        infobar.poezi-prompt button.text-button { color: #f1f4f8; background-image: none; background-color: alpha(#ffffff, 0.12); border: none; }
        infobar.poezi-prompt button.prompt-yes { background-color: #13b5b1; color: #04110f; }
        popover.passwords { background-color: #121722; color: #e3e7ee; }
        popover.passwords button.login-entry { background-image: none; background-color: #1a2030; color: #e3e7ee; border: 1px solid #262d3d; border-radius: 10px; padding: 6px 10px; }
        popover.passwords button.login-entry:hover { border-color: #13b5b1; }
        popover.passwords label.dim-label { color: #8f98a8; }
        window.password-manager, window.password-manager list, window.password-manager scrolledwindow, window.password-manager viewport { background-color: #0f131b; color: #e3e7ee; }
        window.password-manager row { border-bottom: 1px solid #1b2130; }
        window.password-manager row:hover { background-color: alpha(#ffffff, 0.04); }
        window.password-manager label.dim-label { color: #8f98a8; }
        window.password-manager entry { background-color: #151a24; color: #e8ecf2; border: 1px solid #262d3d; border-radius: 999px; }
        window.password-manager button { background-image: none; background-color: #1a2030; color: #e3e7ee; border: 1px solid #262d3d; border-radius: 999px; }
        window.password-manager button:hover { border-color: #13b5b1; }
        .circuit-flag { font-size: 1.5em; }
        popover.circuit .panel-title { font-weight: 700; }
        popover.circuit { background-color: #121722; color: #e3e7ee; border: 1px solid #262d3d; }
        popover.circuit label.dim-label { color: #8f98a8; }
        popover.circuit button.suggested-action { background-image: none; background-color: #7d4698; color: #fff; border: none; border-radius: 999px; }
        .tab-chip.private.active { box-shadow: inset 0 2px #c04fd0; background-color: #1d1526; }
        .tab-chip.tor.active { box-shadow: inset 0 2px #8f5bb0; background-color: #191a24; }
        .tab-chip.private, .tab-chip.tor { color: #c9b8d6; }

        .sleeping { opacity: 0.5; }
        .sleeping label { font-style: italic; }
        .link-status { background-color: #161b26; color: #dfe4ec; border: 1px solid #262d3d;
                       border-radius: 0 8px 0 0; padding: 3px 10px; font-size: 0.9em; }
        .findbar { background-color: #0f131b; }
        revealer > .findbar { border-top: 1px solid #1b2130; }
        .findbar entry { border-radius: 999px 0 0 999px; }
        .findbar button { color: #c7cdd8; }
        .dock { background-color: #0d1118; border-left: 1px solid #1b2130; min-width: 320px; padding: 8px; }
        .dock .tool-title { font-weight: 700; color: #e8ecf2; padding: 2px 2px 4px; }
        .dock .tool-caption { color: #8f98a8; font-size: 0.85em; padding: 0 2px; }
        .dock .tool-field { border: 1px solid #1f2633; border-radius: 8px; background-color: #0b0e14; }
        .dock textview { background-color: #0b0e14; color: #dfe4ec; }
        .dock textview text { background-color: #0b0e14; color: #dfe4ec; }
        .dock .intercept-log row:selected { background-color: #16324a; }
        "#,
    );
    if let Some(screen) = gtk::gdk::Screen::default() {
        gtk::StyleContext::add_provider_for_screen(&screen, &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        let designs = gtk::CssProvider::new();
        if let Err(e) = designs.load_from_data(include_bytes!("../assets/designs/gtk.css")) {
            eprintln!("poezibrowse: GTK design error: {e}");
        }
        gtk::StyleContext::add_provider_for_screen(&screen, &designs, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1);
    }
}
