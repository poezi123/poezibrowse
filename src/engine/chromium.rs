mod upload;
pub(crate) mod credentials;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

use futures_channel::mpsc;
use futures_util::StreamExt;

use cef::rc::Rc as _;
use cef::*;
use gtk::cairo;
use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;

use crate::config::EngineKind;
use crate::engine::{Page, PageEvent, SinkSlot};

const EVENTFLAG_SHIFT_DOWN: u32 = 1 << 1;
const EVENTFLAG_CONTROL_DOWN: u32 = 1 << 2;
const EVENTFLAG_ALT_DOWN: u32 = 1 << 3;
const EVENTFLAG_LEFT_MOUSE_BUTTON: u32 = 1 << 4;
const EVENTFLAG_MIDDLE_MOUSE_BUTTON: u32 = 1 << 5;
const EVENTFLAG_RIGHT_MOUSE_BUTTON: u32 = 1 << 6;

thread_local! {
    static INITIALIZED: Cell<bool> = const { Cell::new(false) };
    static PUMPING: Cell<bool> = const { Cell::new(false) };
    static PUMP_AGAIN: Cell<bool> = const { Cell::new(false) };
}

static PUMP_PENDING: AtomicBool = AtomicBool::new(false);

fn pump() {
    PUMP_PENDING.store(false, Ordering::Release);
    if !INITIALIZED.with(Cell::get) {
        return;
    }
    if PUMPING.with(Cell::get) {
        PUMP_AGAIN.with(|c| c.set(true));
        return;
    }
    PUMPING.with(|c| c.set(true));
    cef::do_message_loop_work();
    PUMPING.with(|c| c.set(false));
    if PUMP_AGAIN.with(|c| c.replace(false)) {
        schedule_pump(0);
    }
}

fn schedule_pump(delay_ms: i64) {
    if delay_ms <= 0 {
        if !PUMP_PENDING.swap(true, Ordering::AcqRel) {
            glib::timeout_add_once(std::time::Duration::ZERO, pump);
        }
    } else {
        glib::timeout_add_once(std::time::Duration::from_millis(delay_ms.min(50) as u64), pump);
    }
}

fn target_frame_rate() -> i32 {
    let Some(display) = gdk::Display::default() else { return 60 };
    let mut best = 60;
    for i in 0..display.n_monitors() {
        if let Some(monitor) = display.monitor(i) {
            best = best.max(monitor.refresh_rate() / 1000);
        }
    }
    best.clamp(60, 120)
}

wrap_browser_process_handler! {
    pub struct PoeziBrowserProcess {}

    impl BrowserProcessHandler {
        fn on_schedule_message_pump_work(&self, delay_ms: i64) {
            schedule_pump(delay_ms);
        }
    }
}

fn cef_resource_dir() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let exe_dir = exe.parent()?;
    let candidates = [
        exe_dir.to_path_buf(),
        exe_dir.join("../lib/poezibrowse"),
        std::path::PathBuf::from("/usr/lib/cef"),
    ];
    for dir in candidates {
        if dir.join("icudtl.dat").is_file() {
            return dir.canonicalize().ok();
        }
    }
    None
}

fn cache_dir() -> Option<String> {
    let dir = dirs::cache_dir()?.join("poezibrowse").join("chromium");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.to_string_lossy().into_owned())
}

fn register_api_version() {
    cef::api_hash(cef::sys::CEF_API_VERSION_LAST, 0);
}

wrap_app! {
    pub struct PoeziApp {}

    impl App {
        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            Some(PoeziBrowserProcess::new())
        }

        fn on_before_command_line_processing(
            &self,
            _process_type: Option<&CefString>,
            command_line: Option<&mut CommandLine>,
        ) {
            let Some(command_line) = command_line else { return };
            let ozone = if std::env::var_os("WAYLAND_DISPLAY").is_some() { "wayland" } else { "x11" };
            command_line.append_switch_with_value(
                Some(&CefString::from("ozone-platform")),
                Some(&CefString::from(ozone)),
            );
            command_line.append_switch(Some(&CefString::from("enable-smooth-scrolling")));
            if std::env::var_os("POEZI_CEF_GPU").as_deref() == Some(std::ffi::OsStr::new("1")) {
                command_line.append_switch(Some(&CefString::from("ignore-gpu-blocklist")));
                command_line.append_switch(Some(&CefString::from("enable-gpu-rasterization")));
            } else {
                command_line.append_switch(Some(&CefString::from("disable-gpu")));
                command_line.append_switch(Some(&CefString::from("disable-gpu-compositing")));
            }
        }
    }
}

pub fn execute_subprocess() -> Option<i32> {
    register_api_version();
    let args = cef::args::Args::new();
    let mut app = PoeziApp::new();
    let code = cef::execute_process(
        Some(args.as_main_args()),
        Some(&mut app),
        std::ptr::null_mut(),
    );
    if code >= 0 { Some(code) } else { None }
}

pub fn ensure_initialized() -> bool {
    if INITIALIZED.with(Cell::get) {
        return true;
    }
    // CEF aborts the entire host process if its Linux profile singleton
    // cannot even create a Unix socket. Let the caller use WebKit instead.
    use gtk::gio::{Socket, SocketFamily, SocketProtocol, SocketType};
    if let Err(error) = Socket::new(SocketFamily::Unix, SocketType::Stream, SocketProtocol::Default) {
        eprintln!("poezibrowse: Chromium unavailable (Unix socket: {error}), using WebKit");
        return false;
    }
    // No setuid helper is shipped. CEF may abort during startup on hosts
    // without unprivileged user namespaces. Prefer a normal WebKit tab there.
    static NAMESPACES: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*NAMESPACES.get_or_init(|| {
        use std::process::{Command, Stdio};
        let root = std::fs::read_to_string("/proc/self/status").ok().and_then(|s| {
            s.lines().find(|line| line.starts_with("Uid:"))?.split_whitespace().nth(2)?.parse::<u32>().ok()
        }).is_none_or(|uid| uid == 0);
        !root && Command::new("/usr/bin/unshare")
            .args(["--user", "--pid", "--net", "--fork", "/usr/bin/true"])
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
            .status().is_ok_and(|status| status.success())
    }) {
        eprintln!("poezibrowse: Chromium sandbox prerequisites unavailable, using WebKit");
        return false;
    }
    register_api_version();
    let args = cef::args::Args::new();
    let mut app = PoeziApp::new();
    let mut settings = cef::Settings::default();
    settings.no_sandbox = 0;
    settings.external_message_pump = 1;
    settings.multi_threaded_message_loop = 0;
    settings.windowless_rendering_enabled = 1;
    if std::env::var_os("POEZI_CEF_LOG").is_some() {
        settings.log_severity = LogSeverity::INFO;
        settings.log_file = CefString::from("/tmp/poezi-cef.log");
    }
    if let Some(dir) = cache_dir() {
        settings.root_cache_path = CefString::from(dir.as_str());
        settings.cache_path = CefString::from(dir.as_str());
    }
    if let Some(dir) = cef_resource_dir() {
        let dir = dir.to_string_lossy().into_owned();
        settings.resources_dir_path = CefString::from(dir.as_str());
        settings.locales_dir_path = CefString::from(format!("{dir}/locales").as_str());
    }
    let rc = cef::initialize(
        Some(args.as_main_args()),
        Some(&settings),
        Some(&mut app),
        std::ptr::null_mut(),
    );
    if rc != 1 {
        return false;
    }
    INITIALIZED.with(|i| i.set(true));
    schedule_pump(0);
    glib::timeout_add_local(std::time::Duration::from_millis(50), || {
        if !INITIALIZED.with(Cell::get) {
            return glib::ControlFlow::Break;
        }
        pump();
        glib::ControlFlow::Continue
    });
    true
}

pub fn shutdown() {
    if INITIALIZED.with(Cell::get) {
        cef::shutdown();
        INITIALIZED.with(|i| i.set(false));
    }
}

enum BridgeMsg {
    RendererTerminated(i32),
    Log { method: String, url: String },
    Hold {
        method: String,
        url: String,
        callback: Callback,
        browser: Option<Browser>,
    },
}

// Shared by the copies of one request handler. The last copy releases its
// wake lock even if a request is cancelled before a completion callback.
struct PendingUpload(Arc<Bridge>);

impl PendingUpload {
    fn new(bridge: &Arc<Bridge>) -> Arc<Self> {
        bridge.uploads.fetch_add(1, Ordering::Relaxed);
        Arc::new(Self(bridge.clone()))
    }
}

impl Drop for PendingUpload {
    fn drop(&mut self) {
        self.0.uploads.fetch_sub(1, Ordering::Relaxed);
    }
}

struct Bridge {
    release_page: AtomicBool,
    uploads: AtomicUsize,
    log_requests: AtomicBool,
    intercepting: AtomicBool,
    events: mpsc::UnboundedSender<BridgeMsg>,
}

impl Bridge {
    fn new(events: mpsc::UnboundedSender<BridgeMsg>) -> Self {
        Bridge {
            release_page: AtomicBool::new(false),
            uploads: AtomicUsize::new(0),
            log_requests: AtomicBool::new(false),
            intercepting: AtomicBool::new(false),
            events,
        }
    }
}

struct Inner {
    sink: SinkSlot,
    browser: RefCell<Option<Browser>>,
    closing: Cell<bool>,
    document: Cell<u64>,
    pending_popups: RefCell<HashMap<i32, ChromiumPage>>,
    title: RefCell<Option<String>>,
    uri: RefCell<Option<String>>,
    loading: Cell<bool>,
    bridge: Arc<Bridge>,
    on_intercept: RefCell<Option<crate::engine::InterceptRoute>>,
    can_back: Cell<bool>,
    can_fwd: Cell<bool>,
    zoom: Cell<f64>,
    pending_uri: RefCell<Option<String>>,
    mapped: Cell<bool>,
    size: Cell<(i32, i32)>,
    surface: RefCell<Option<cairo::ImageSurface>>,
    area: RefCell<Option<glib::WeakRef<gtk::DrawingArea>>>,
}

impl Inner {
    fn new(zoom: f64, events: mpsc::UnboundedSender<BridgeMsg>) -> Self {
        Inner {
            sink: SinkSlot::default(),
            browser: RefCell::new(None),
            closing: Cell::new(false),
            document: Cell::new(0),
            pending_popups: RefCell::new(HashMap::new()),
            title: RefCell::new(None),
            uri: RefCell::new(None),
            loading: Cell::new(false),
            bridge: Arc::new(Bridge::new(events)),
            on_intercept: RefCell::new(None),
            can_back: Cell::new(false),
            can_fwd: Cell::new(false),
            zoom: Cell::new(zoom),
            pending_uri: RefCell::new(None),
            mapped: Cell::new(false),
            size: Cell::new((800, 600)),
            surface: RefCell::new(None),
            area: RefCell::new(None),
        }
    }

    fn queue_draw(&self) {
        if let Some(weak) = self.area.borrow().as_ref() {
            if let Some(area) = weak.upgrade() {
                area.queue_draw();
            }
        }
    }

    fn queue_draw_area(&self, x: i32, y: i32, width: i32, height: i32) {
        if let Some(weak) = self.area.borrow().as_ref() {
            if let Some(area) = weak.upgrade() {
                area.queue_draw_area(x, y, width, height);
            }
        }
    }
}

fn cef_str(value: Option<&CefString>) -> Option<String> {
    value.and_then(|s| CefStringUtf8::from(s).as_str().map(str::to_owned))
}

fn userfree_str(value: CefStringUserfree) -> Option<String> {
    let utf16 = CefStringUtf16::from(&value);
    CefStringUtf8::from(&utf16).as_str().map(str::to_owned)
}

fn host_of(inner: &Rc<Inner>) -> Option<BrowserHost> {
    let browser = inner.browser.borrow().clone();
    browser.and_then(|b| b.host())
}

fn handle_bridge(inner: &Rc<Inner>, msg: BridgeMsg) {
    match msg {
        BridgeMsg::RendererTerminated(code) => {
            if !inner.closing.get() {
                inner.sink.emit(PageEvent::Crashed(format!("Chromium, Fehler {code}")));
            }
        }
        BridgeMsg::Log { method, url } => {
            inner.sink.emit(PageEvent::Request(crate::intercept::RequestRecord {
                method,
                url,
                headers: Vec::new(),
            }));
        }
        BridgeMsg::Hold {
            method,
            url,
            callback,
            browser,
        } => {
            let route = inner.on_intercept.borrow().clone();
            let held = crate::engine::Held::new(method, url, move |d| match d {
                crate::engine::HeldDecision::Forward => callback.cont(),
                crate::engine::HeldDecision::Drop => callback.cancel(),
                crate::engine::HeldDecision::ForwardTo(new_url) => {
                    callback.cancel();
                    if let Some(browser) = browser {
                        if let Some(frame) = browser.main_frame() {
                            frame.load_url(Some(&CefString::from(new_url.as_str())));
                        }
                    }
                }
            });
            match route {
                Some(route) => route(held),
                None => held.forward(),
            }
        }
    }
}

fn try_load(inner: &Rc<Inner>) {
    if inner.closing.get() || !inner.mapped.get() {
        return;
    }
    let Some(browser) = inner.browser.borrow().clone() else { return };
    let Some(frame) = browser.main_frame() else { return };
    let uri = inner.pending_uri.borrow_mut().take();
    if let Some(uri) = uri {
        frame.load_url(Some(&CefString::from(uri.as_str())));
    }
}

type PopupSource = (std::rc::Weak<Inner>, i32);

wrap_life_span_handler! {
    pub struct PoeziLifeSpan {
        inner: Rc<Inner>,
        source: Option<PopupSource>,
    }

    impl LifeSpanHandler {
        fn on_before_popup(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            popup_id: i32,
            _target_url: Option<&CefString>,
            _target_frame_name: Option<&CefString>,
            _target_disposition: WindowOpenDisposition,
            user_gesture: i32,
            _popup_features: Option<&PopupFeatures>,
            window_info: Option<&mut WindowInfo>,
            client: Option<&mut Option<Client>>,
            _settings: Option<&mut BrowserSettings>,
            _extra_info: Option<&mut Option<DictionaryValue>>,
            _no_javascript_access: Option<&mut i32>,
        ) -> i32 {
            let (Some(info), Some(client)) = (window_info, client) else { return 1 };
            if self.inner.closing.get() || user_gesture == 0 {
                return 1;
            }
            // CEF defaults to the opener's client. Sharing it overwrites the
            // opener's browser, address and drawing surface on the next callback.
            // Let CEF perform the original navigation (including POST/window.opener).
            let page = ChromiumPage::unattached(self.inner.zoom.get());
            *info = windowless_info();
            *client = Some(make_client(&page.inner, Some((Rc::downgrade(&self.inner), popup_id))));
            self.inner.pending_popups.borrow_mut().insert(popup_id, page);
            0
        }

        fn on_before_popup_aborted(&self, _browser: Option<&mut Browser>, popup_id: i32) {
            self.inner.pending_popups.borrow_mut().remove(&popup_id);
        }

        fn on_after_created(&self, browser: Option<&mut Browser>) {
            let Some(browser) = browser else { return };
            if let Some((source, id)) = &self.source {
                let popup = source.upgrade().filter(|s| !s.closing.get()).and_then(|opener| {
                    let page = opener.pending_popups.borrow_mut().remove(id)?;
                    Some((opener, page))
                });
                if let Some((opener, page)) = popup {
                    opener.sink.emit(PageEvent::Popup(Box::new(page)));
                } else {
                    self.inner.closing.set(true);
                }
            }
            if self.inner.closing.get() {
                if let Some(host) = browser.host() {
                    host.set_audio_muted(1);
                    host.close_browser(1);
                }
                return;
            }
            self.inner.browser.replace(Some(browser.clone()));
            let level = self.inner.zoom.get();
            if (level - 1.0).abs() > f64::EPSILON {
                if let Some(host) = browser.host() {
                    host.set_zoom_level(level.ln() / 1.2f64.ln());
                }
            }
            if let Some(host) = browser.host() {
                host.set_windowless_frame_rate(target_frame_rate());
                host.was_hidden(if self.inner.mapped.get() { 0 } else { 1 });
                if self.inner.area.borrow().as_ref().and_then(|w| w.upgrade()).is_some_and(|a| a.has_focus()) {
                    host.set_focus(1);
                }
                host.was_resized();
            }
            try_load(&self.inner);
        }

        fn do_close(&self, _browser: Option<&mut Browser>) -> ::std::os::raw::c_int {
            0
        }

        fn on_before_close(&self, _browser: Option<&mut Browser>) {
            self.inner.browser.replace(None);
            self.inner.pending_popups.borrow_mut().clear();
            // A programmatic close (e.g. sleeping a tab) is already handled by GTK.
            if !self.inner.closing.replace(true) {
                self.inner.sink.emit(PageEvent::CloseRequested);
            }
        }
    }
}

wrap_load_handler! {
    pub struct PoeziLoad {
        inner: Rc<Inner>,
    }

    impl LoadHandler {
        fn on_loading_state_change(
            &self,
            _browser: Option<&mut Browser>,
            is_loading: ::std::os::raw::c_int,
            can_go_back: ::std::os::raw::c_int,
            can_go_forward: ::std::os::raw::c_int,
        ) {
            let loading = is_loading != 0;
            self.inner.loading.set(loading);
            if loading { self.inner.document.set(self.inner.document.get().wrapping_add(1)); }
            self.inner.can_back.set(can_go_back != 0);
            self.inner.can_fwd.set(can_go_forward != 0);
            self.inner.sink.emit(PageEvent::LoadingChanged);
            self.inner.sink.emit(PageEvent::NavigationStateChanged);
            if !loading {
                self.inner.sink.emit(PageEvent::Progress(1.0));
                self.inner.sink.emit(PageEvent::LoadFinished);
            }
        }

        fn on_load_start(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            _transition_type: TransitionType,
        ) {
            if frame.is_some_and(|f| f.is_main() != 0) {
                self.inner.sink.emit(PageEvent::Progress(0.1));
            }
        }
        // Only on_loading_state_change owns the tab's loading state. An
        // aborted redirect or a failed subframe does not finish the page.
    }
}

wrap_display_handler! {
    pub struct PoeziDisplay {
        inner: Rc<Inner>,
    }

    impl DisplayHandler {
        fn on_title_change(&self, _browser: Option<&mut Browser>, title: Option<&CefString>) {
            self.inner.title.replace(cef_str(title));
            self.inner.sink.emit(PageEvent::TitleChanged);
        }

        fn on_address_change(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            url: Option<&CefString>,
        ) {
            if !frame.is_some_and(|f| f.is_main() != 0) {
                return;
            }
            self.inner.document.set(self.inner.document.get().wrapping_add(1));
            let uri = cef_str(url);
            self.inner.bridge.release_page.store(uri.as_deref().and_then(crate::github::repo).is_some(), Ordering::Relaxed);
            self.inner.uri.replace(uri);
            self.inner.sink.emit(PageEvent::UriChanged);
        }

        fn on_loading_progress_change(&self, _browser: Option<&mut Browser>, progress: f64) {
            self.inner.sink.emit(PageEvent::Progress(progress));
        }

        fn on_cursor_change(
            &self,
            _browser: Option<&mut Browser>,
            _cursor: ::std::os::raw::c_ulong,
            type_: CursorType,
            _custom_cursor_info: Option<&CursorInfo>,
        ) -> ::std::os::raw::c_int {
            let name = if type_ == CursorType::HAND {
                "pointer"
            } else if type_ == CursorType::IBEAM {
                "text"
            } else if type_ == CursorType::CROSS {
                "crosshair"
            } else if type_ == CursorType::WAIT {
                "wait"
            } else if type_ == CursorType::HELP {
                "help"
            } else if type_ == CursorType::MOVE {
                "move"
            } else {
                "default"
            };
            if let Some(area) = self.inner.area.borrow().as_ref().and_then(glib::WeakRef::upgrade) {
                if let Some(window) = area.window() {
                    let display = area.display();
                    let cursor = gdk::Cursor::from_name(&display, name);
                    window.set_cursor(cursor.as_ref());
                }
            }
            1
        }
    }
}

wrap_render_handler! {
    pub struct PoeziRender {
        inner: Rc<Inner>,
    }

    impl RenderHandler {
        fn view_rect(&self, _browser: Option<&mut Browser>, rect: Option<&mut Rect>) {
            let Some(rect) = rect else { return };
            let (w, h) = self.inner.size.get();
            rect.x = 0;
            rect.y = 0;
            rect.width = w.max(1);
            rect.height = h.max(1);
        }

        fn on_paint(
            &self,
            _browser: Option<&mut Browser>,
            type_: PaintElementType,
            dirty_rects: Option<&[Rect]>,
            buffer: *const u8,
            width: ::std::os::raw::c_int,
            height: ::std::os::raw::c_int,
        ) {
            if type_ != PaintElementType::VIEW {
                return;
            }
            if buffer.is_null() || width <= 0 || height <= 0 {
                return;
            }
            let Some(stride) = width.checked_mul(4) else { return };
            let Some(len) = stride.checked_mul(height) else { return };
            let len = len as usize;
            let src = unsafe { std::slice::from_raw_parts(buffer, len) };
            let mut cell = self.inner.surface.borrow_mut();
            let reuse = cell
                .as_ref()
                .is_some_and(|s| s.width() == width && s.height() == height);
            let rects: Vec<(i32, i32, i32, i32)> = dirty_rects
                .unwrap_or(&[])
                .iter()
                .filter_map(|r| {
                    let x = r.x.clamp(0, width);
                    let y = r.y.clamp(0, height);
                    let w = r.x.saturating_add(r.width).clamp(0, width) - x;
                    let h = r.y.saturating_add(r.height).clamp(0, height) - y;
                    (w > 0 && h > 0).then_some((x, y, w, h))
                })
                .collect();
            let partial = reuse && !rects.is_empty();
            if reuse {
                if let Some(surface) = cell.as_mut() {
                    surface.flush();
                    if let Ok(mut sdata) = surface.data() {
                        if partial {
                            for &(x, y, w, h) in &rects {
                                if w == width {
                                    let rows = (y * stride) as usize..((y + h) * stride) as usize;
                                    sdata[rows.clone()].copy_from_slice(&src[rows]);
                                    continue;
                                }
                                for row in y..y + h {
                                    let start = (row * stride + x * 4) as usize;
                                    let end = start + (w * 4) as usize;
                                    sdata[start..end].copy_from_slice(&src[start..end]);
                                }
                            }
                        } else {
                            sdata.copy_from_slice(src);
                        }
                    }
                    surface.mark_dirty();
                }
            } else {
                let data = src.to_vec();
                if let Ok(surface) =
                    cairo::ImageSurface::create_for_data(data, cairo::Format::ARgb32, width, height, stride)
                {
                    *cell = Some(surface);
                }
            }
            drop(cell);
            if partial {
                for (x, y, w, h) in rects {
                    self.inner.queue_draw_area(x, y, w, h);
                }
            } else {
                self.inner.queue_draw();
            }
        }
    }
}

wrap_resource_request_handler! {
    pub struct PoeziResourceRequest {
        bridge: Arc<Bridge>,
        _upload: Option<Arc<PendingUpload>>,
    }

    impl ResourceRequestHandler {
        fn on_before_resource_load(
            &self,
            browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            callback: Option<&mut Callback>,
        ) -> ReturnValue {
            if !self.bridge.log_requests.load(Ordering::Relaxed) && !self.bridge.intercepting.load(Ordering::Relaxed) {
                return ReturnValue::CONTINUE;
            }
            let Some(request) = request else {
                return ReturnValue::CONTINUE;
            };
            let url = userfree_str(request.url()).unwrap_or_default();
            if url.is_empty() || url.starts_with("data:") || url.starts_with("blob:") {
                return ReturnValue::CONTINUE;
            }
            let method = userfree_str(request.method()).unwrap_or_else(|| "GET".into());
            if self.bridge.log_requests.load(Ordering::Relaxed) {
                let _ = self.bridge.events.unbounded_send(BridgeMsg::Log {
                    method: method.clone(),
                    url: url.clone(),
                });
            }
            let is_web = url.starts_with("http://") || url.starts_with("https://");
            if is_web && self.bridge.intercepting.load(Ordering::Relaxed) {
                if let Some(callback) = callback {
                    let callback = callback.clone();
                    let browser = browser.map(|b| b.clone());
                    let msg = BridgeMsg::Hold { method, url, callback, browser };
                    return if self.bridge.events.unbounded_send(msg).is_ok() {
                        ReturnValue::CONTINUE_ASYNC
                    } else {
                        ReturnValue::CANCEL
                    };
                }
            }
            ReturnValue::CONTINUE
        }
    }
}

wrap_request_handler! {
    pub struct PoeziRequest {
        bridge: Arc<Bridge>,
    }

    impl RequestHandler {
        fn on_render_process_terminated(
            &self,
            _browser: Option<&mut Browser>,
            _status: TerminationStatus,
            error_code: i32,
            _error_string: Option<&CefString>,
        ) {
            let _ = self.bridge.events.unbounded_send(BridgeMsg::RendererTerminated(error_code));
        }

        fn resource_request_handler(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            _is_navigation: ::std::os::raw::c_int,
            _is_download: ::std::os::raw::c_int,
            _request_initiator: Option<&CefString>,
            _disable_default_handling: Option<&mut ::std::os::raw::c_int>,
        ) -> Option<ResourceRequestHandler> {
            let upload = self.bridge.release_page.load(Ordering::Relaxed)
                && matches!(request.and_then(|r| userfree_str(r.method())).as_deref(), Some("POST" | "PUT" | "PATCH"));
            if !upload && !self.bridge.log_requests.load(Ordering::Relaxed) && !self.bridge.intercepting.load(Ordering::Relaxed) {
                return None;
            }
            Some(PoeziResourceRequest::new(self.bridge.clone(), upload.then(|| PendingUpload::new(&self.bridge))))
        }
    }
}

wrap_client! {
    pub struct PoeziClient {
        life: LifeSpanHandler,
        load: LoadHandler,
        display: DisplayHandler,
        render: RenderHandler,
        request: RequestHandler,
        dialog: DialogHandler,
    }

    impl Client {
        fn dialog_handler(&self) -> Option<DialogHandler> {
            Some(self.dialog.clone())
        }

        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(self.life.clone())
        }

        fn load_handler(&self) -> Option<LoadHandler> {
            Some(self.load.clone())
        }

        fn display_handler(&self) -> Option<DisplayHandler> {
            Some(self.display.clone())
        }

        fn render_handler(&self) -> Option<RenderHandler> {
            Some(self.render.clone())
        }

        fn request_handler(&self) -> Option<RequestHandler> {
            Some(self.request.clone())
        }
    }
}

fn make_client(inner: &Rc<Inner>, source: Option<PopupSource>) -> Client {
    let life = PoeziLifeSpan::new(inner.clone(), source);
    let load = PoeziLoad::new(inner.clone());
    let display = PoeziDisplay::new(inner.clone());
    let render = PoeziRender::new(inner.clone());
    let request = PoeziRequest::new(inner.bridge.clone());
    PoeziClient::new(life, load, display, render, request, upload::ReleaseDialog::new(inner.clone()))
}

fn windowless_info() -> WindowInfo {
    let mut window_info = WindowInfo::default().set_as_windowless(0);
    window_info.runtime_style = RuntimeStyle::ALLOY;
    window_info
}

fn spawn_browser(inner: &Rc<Inner>) -> bool {
    let mut client = make_client(inner, None);
    let window_info = windowless_info();
    let browser_settings = BrowserSettings::default();

    cef::browser_host_create_browser(
        Some(&window_info),
        Some(&mut client),
        None,
        Some(&browser_settings),
        None,
        None,
    ) != 0
}

fn mods_from_state(state: gdk::ModifierType) -> u32 {
    let mut m = 0;
    if state.contains(gdk::ModifierType::SHIFT_MASK) {
        m |= EVENTFLAG_SHIFT_DOWN;
    }
    if state.contains(gdk::ModifierType::CONTROL_MASK) {
        m |= EVENTFLAG_CONTROL_DOWN;
    }
    if state.contains(gdk::ModifierType::MOD1_MASK) {
        m |= EVENTFLAG_ALT_DOWN;
    }
    if state.contains(gdk::ModifierType::BUTTON1_MASK) {
        m |= EVENTFLAG_LEFT_MOUSE_BUTTON;
    }
    if state.contains(gdk::ModifierType::BUTTON2_MASK) {
        m |= EVENTFLAG_MIDDLE_MOUSE_BUTTON;
    }
    if state.contains(gdk::ModifierType::BUTTON3_MASK) {
        m |= EVENTFLAG_RIGHT_MOUSE_BUTTON;
    }
    m
}

fn vk_from_keyval(key: &gdk::keys::Key) -> i32 {
    use gdk::keys::constants as k;
    match *key {
        k::Return | k::KP_Enter | k::ISO_Enter => 0x0D,
        k::BackSpace => 0x08,
        k::Tab | k::ISO_Left_Tab => 0x09,
        k::Escape => 0x1B,
        k::Delete | k::KP_Delete => 0x2E,
        k::Insert | k::KP_Insert => 0x2D,
        k::Left | k::KP_Left => 0x25,
        k::Up | k::KP_Up => 0x26,
        k::Right | k::KP_Right => 0x27,
        k::Down | k::KP_Down => 0x28,
        k::Home | k::KP_Home => 0x24,
        k::End | k::KP_End => 0x23,
        k::Page_Up | k::KP_Page_Up => 0x21,
        k::Page_Down | k::KP_Page_Down => 0x22,
        k::space => 0x20,
        k::Control_L | k::Control_R => 0x11,
        k::Shift_L | k::Shift_R => 0x10,
        k::Alt_L | k::Alt_R => 0x12,
        _ => key
            .to_unicode()
            .filter(|c| c.is_ascii_alphanumeric())
            .map(|c| c.to_ascii_uppercase() as i32)
            .unwrap_or(0),
    }
}

pub struct ChromiumPage {
    area: gtk::DrawingArea,
    inner: Rc<Inner>,
    find_last: RefCell<String>,
    muted: std::cell::Cell<bool>,
}

impl ChromiumPage {
    pub fn new(zoom: f64) -> Option<Box<dyn Page>> {
        if !ensure_initialized() {
            return None;
        }
        let page = Self::unattached(zoom);
        spawn_browser(&page.inner).then_some(Box::new(page))
    }

    fn unattached(zoom: f64) -> Self {
        let (sender, mut events) = mpsc::unbounded();
        let inner = Rc::new(Inner::new(zoom, sender));
        // No per-tab timer. The receiver sleeps until CEF has something for GTK.
        let weak = Rc::downgrade(&inner);
        glib::MainContext::default().spawn_local(async move {
            let mut batch = 0;
            while let Some(msg) = events.next().await {
                let Some(inner) = weak.upgrade() else { break };
                handle_bridge(&inner, msg);
                batch += 1;
                if batch == 64 {
                    batch = 0;
                    glib::timeout_future(std::time::Duration::from_millis(1)).await;
                }
            }
        });

        let area = gtk::DrawingArea::new();
        area.set_hexpand(true);
        area.set_vexpand(true);
        area.set_can_focus(true);
        area.add_events(
            gdk::EventMask::POINTER_MOTION_MASK
                | gdk::EventMask::BUTTON_PRESS_MASK
                | gdk::EventMask::BUTTON_RELEASE_MASK
                | gdk::EventMask::SCROLL_MASK
                | gdk::EventMask::KEY_PRESS_MASK
                | gdk::EventMask::KEY_RELEASE_MASK
                | gdk::EventMask::ENTER_NOTIFY_MASK
                | gdk::EventMask::LEAVE_NOTIFY_MASK
                | gdk::EventMask::FOCUS_CHANGE_MASK,
        );
        inner.area.replace(Some(area.downgrade()));

        let draw_inner = inner.clone();
        area.connect_draw(move |_area, cr| {
            if let Some(surface) = draw_inner.surface.borrow().as_ref() {
                let _ = cr.set_source_surface(surface, 0.0, 0.0);
                let _ = cr.paint();
            } else {
                cr.set_source_rgb(1.0, 1.0, 1.0);
                let _ = cr.paint();
            }
            glib::Propagation::Stop
        });

        let map_inner = inner.clone();
        area.connect_map(move |_area| {
            map_inner.mapped.set(true);
            if let Some(host) = host_of(&map_inner) {
                host.was_hidden(0);
                host.was_resized();
            }
            try_load(&map_inner);
        });

        let unmap_inner = inner.clone();
        area.connect_unmap(move |_area| {
            unmap_inner.mapped.set(false);
            unmap_inner.document.set(unmap_inner.document.get().wrapping_add(1));
            if let Some(host) = host_of(&unmap_inner) {
                host.was_hidden(1);
            }
        });

        let resize_inner = inner.clone();
        area.connect_size_allocate(move |_area, alloc| {
            let new = (alloc.width().max(1), alloc.height().max(1));
            if resize_inner.size.get() != new {
                resize_inner.size.set(new);
                if let Some(browser) = resize_inner.browser.borrow().as_ref() {
                    if let Some(host) = browser.host() {
                        host.was_resized();
                    }
                }
            }
        });

        let motion_inner = inner.clone();
        area.connect_motion_notify_event(move |_area, ev| {
            if let Some(host) = host_of(&motion_inner) {
                let (x, y) = ev.position();
                let event = MouseEvent {
                    x: x as i32,
                    y: y as i32,
                    modifiers: mods_from_state(ev.state()),
                };
                host.send_mouse_move_event(Some(&event), 0);
            }
            glib::Propagation::Proceed
        });

        let press_inner = inner.clone();
        area.connect_button_press_event(move |area, ev| {
            area.grab_focus();
            if let Some(host) = host_of(&press_inner) {
                let (x, y) = ev.position();
                let event = MouseEvent {
                    x: x as i32,
                    y: y as i32,
                    modifiers: mods_from_state(ev.state()),
                };
                let button = match ev.button() {
                    2 => MouseButtonType::MIDDLE,
                    3 => MouseButtonType::RIGHT,
                    _ => MouseButtonType::LEFT,
                };
                host.set_focus(1);
                host.send_mouse_click_event(Some(&event), button, 0, 1);
            }
            glib::Propagation::Proceed
        });

        let release_inner = inner.clone();
        area.connect_button_release_event(move |_area, ev| {
            if let Some(host) = host_of(&release_inner) {
                let (x, y) = ev.position();
                let event = MouseEvent {
                    x: x as i32,
                    y: y as i32,
                    modifiers: mods_from_state(ev.state()),
                };
                let button = match ev.button() {
                    2 => MouseButtonType::MIDDLE,
                    3 => MouseButtonType::RIGHT,
                    _ => MouseButtonType::LEFT,
                };
                host.send_mouse_click_event(Some(&event), button, 1, 1);
            }
            glib::Propagation::Proceed
        });

        let scroll_inner = inner.clone();
        let scroll_accum = std::rc::Rc::new(std::cell::Cell::new((0.0f64, 0.0f64)));
        area.connect_scroll_event(move |_area, ev| {
            if let Some(host) = host_of(&scroll_inner) {
                let (x, y) = ev.position();
                let event = MouseEvent {
                    x: x as i32,
                    y: y as i32,
                    modifiers: mods_from_state(ev.state()),
                };
                let (mut dx, mut dy) = ev.delta();
                let mut step = 40.0;
                if dx == 0.0 && dy == 0.0 {
                    step = 100.0;
                    match ev.direction() {
                        gdk::ScrollDirection::Up => dy = -1.0,
                        gdk::ScrollDirection::Down => dy = 1.0,
                        gdk::ScrollDirection::Left => dx = -1.0,
                        gdk::ScrollDirection::Right => dx = 1.0,
                        _ => {}
                    }
                }
                let (ax, ay) = scroll_accum.get();
                let tx = ax - dx * step;
                let ty = ay - dy * step;
                let ix = tx.trunc();
                let iy = ty.trunc();
                scroll_accum.set((tx - ix, ty - iy));
                if ix != 0.0 || iy != 0.0 {
                    host.send_mouse_wheel_event(Some(&event), ix as i32, iy as i32);
                }
            }
            glib::Propagation::Stop
        });

        let leave_inner = inner.clone();
        area.connect_leave_notify_event(move |_area, ev| {
            if let Some(host) = host_of(&leave_inner) {
                let (x, y) = ev.position();
                let event = MouseEvent {
                    x: x as i32,
                    y: y as i32,
                    modifiers: mods_from_state(ev.state()),
                };
                host.send_mouse_move_event(Some(&event), 1);
            }
            glib::Propagation::Proceed
        });

        let focus_inner = inner.clone();
        area.connect_focus_in_event(move |_, _| {
            if let Some(host) = host_of(&focus_inner) {
                host.set_focus(1);
            }
            glib::Propagation::Proceed
        });
        let focus_inner = inner.clone();
        area.connect_focus_out_event(move |_, _| {
            if let Some(host) = host_of(&focus_inner) {
                host.set_focus(0);
            }
            glib::Propagation::Proceed
        });

        let key_press_inner = inner.clone();
        area.connect_key_press_event(move |_area, ev| {
            send_key(&key_press_inner, ev, false);
            glib::Propagation::Stop
        });

        let key_release_inner = inner.clone();
        area.connect_key_release_event(move |_area, ev| {
            send_key(&key_release_inner, ev, true);
            glib::Propagation::Stop
        });

        ChromiumPage { area, inner, find_last: RefCell::new(String::new()), muted: Cell::new(false) }
    }

    fn with_browser<R>(&self, f: impl FnOnce(&Browser) -> R) -> Option<R> {
        let browser = self.inner.browser.borrow().clone();
        browser.as_ref().map(f)
    }
}

fn send_key(inner: &Rc<Inner>, ev: &gdk::EventKey, release: bool) {
    let Some(host) = host_of(&inner) else {
        return;
    };
    let keyval = ev.keyval();
    let modifiers = mods_from_state(ev.state());
    let vk = vk_from_keyval(&keyval);
    let native = ev.hardware_keycode() as i32;

    let mut event = KeyEvent {
        modifiers,
        windows_key_code: vk,
        native_key_code: native,
        ..Default::default()
    };

    if release {
        event.type_ = KeyEventType::KEYUP;
        host.send_key_event(Some(&event));
        return;
    }

    event.type_ = KeyEventType::RAWKEYDOWN;
    host.send_key_event(Some(&event));

    // Blink expects a carriage-return CHAR in addition to RAWKEYDOWN to
    // activate the default submit button in a text field.
    if let Some(ch) = key_character(&keyval) {
        let mut units = [0u16; 2];
        for unit in ch.encode_utf16(&mut units).iter() {
            let mut char_event = KeyEvent {
                modifiers,
                windows_key_code: *unit as i32,
                native_key_code: native,
                character: *unit,
                unmodified_character: *unit,
                ..Default::default()
            };
            char_event.type_ = KeyEventType::CHAR;
            host.send_key_event(Some(&char_event));
        }
    }
}

fn key_character(key: &gdk::keys::Key) -> Option<char> {
    use gdk::keys::constants as k;
    match *key {
        k::Return | k::KP_Enter | k::ISO_Enter => Some('\r'),
        _ => key.to_unicode().filter(|c| !c.is_control()),
    }
}

impl Page for ChromiumPage {
    fn password_target(&self) -> Option<crate::passwords::Target> {
        credentials::Target::new(&self.inner).map(crate::passwords::Target::Chromium)
    }

    fn engine(&self) -> EngineKind {
        EngineKind::Chromium
    }

    fn widget(&self) -> gtk::Widget {
        self.area.clone().upcast()
    }

    fn set_event_sink(&self, sink: crate::engine::EventSink) {
        self.inner.sink.set(sink);
    }

    fn load_uri(&self, uri: &str) {
        self.inner.pending_uri.replace(Some(uri.to_string()));
        try_load(&self.inner);
    }

    fn reload(&self, bypass_cache: bool) {
        self.with_browser(|browser| {
            if bypass_cache {
                browser.reload_ignore_cache();
            } else {
                browser.reload();
            }
        });
    }

    fn stop(&self) {
        self.inner.pending_uri.borrow_mut().take();
        self.with_browser(Browser::stop_load);
    }

    fn go_back(&self) {
        self.with_browser(Browser::go_back);
    }

    fn go_forward(&self) {
        self.with_browser(Browser::go_forward);
    }

    fn uri(&self) -> Option<String> {
        self.inner.pending_uri.borrow().clone().or_else(|| self.inner.uri.borrow().clone())
    }

    fn title(&self) -> Option<String> {
        self.inner.title.borrow().clone()
    }

    fn can_go_back(&self) -> bool {
        self.inner.can_back.get()
    }

    fn can_go_forward(&self) -> bool {
        self.inner.can_fwd.get()
    }

    fn sending_data(&self) -> bool {
        self.inner.bridge.uploads.load(Ordering::Relaxed) > 0
    }

    fn is_loading(&self) -> bool {
        self.inner.loading.get() || self.inner.pending_uri.borrow().is_some()
    }

    fn zoom(&self) -> f64 {
        self.inner.zoom.get()
    }

    fn set_zoom(&self, level: f64) {
        self.inner.zoom.set(level);
        self.with_browser(|browser| {
            if let Some(host) = browser.host() {
                host.set_zoom_level(level.ln() / 1.2f64.ln());
            }
        });
    }

    fn print(&self, _parent: &gtk::Window) {
        self.with_browser(|browser| {
            if let Some(host) = browser.host() {
                host.print();
            }
        });
    }

    fn show_inspector(&self) {
        self.with_browser(|browser| {
            if let Some(host) = browser.host() {
                host.show_dev_tools(None, None, None, None);
            }
        });
    }

    fn find(&self, text: &str, backwards: bool) {
        self.with_browser(|browser| {
            if let Some(host) = browser.host() {
                if text.is_empty() {
                    host.stop_finding(1);
                    self.find_last.replace(String::new());
                } else {
                    let find_next = *self.find_last.borrow() == text;
                    host.find(
                        Some(&CefString::from(text)),
                        i32::from(!backwards),
                        0,
                        i32::from(find_next),
                    );
                    self.find_last.replace(text.to_string());
                }
            }
        });
    }

    fn is_muted(&self) -> bool {
        self.muted.get()
    }

    fn set_muted(&self, muted: bool) {
        self.muted.set(muted);
        self.with_browser(|browser| {
            if let Some(host) = browser.host() {
                host.set_audio_muted(i32::from(muted));
            }
        });
    }

    fn set_request_logging(&self, on: bool) {
        self.inner.bridge.log_requests.store(on, Ordering::Relaxed);
    }

    fn set_intercepting(&self, on: bool) {
        self.inner.bridge.intercepting.store(on, Ordering::Relaxed);
    }

    fn set_intercept_route(&self, route: crate::engine::InterceptRoute) {
        self.inner.on_intercept.replace(Some(route));
    }

    fn close(&self) {
        if self.inner.closing.replace(true) {
            return;
        }
        self.inner.sink.clear();
        self.inner.pending_uri.borrow_mut().take();
        self.with_browser(|browser| {
            if let Some(host) = browser.host() {
                host.set_audio_muted(1);
                browser.stop_load();
                host.close_browser(1);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gdk::keys::constants as key;

    #[test]
    fn overlapping_release_transfers_hold_one_guard_per_request() {
        let bridge = Arc::new(Bridge::new(mpsc::unbounded().0));
        let first = PendingUpload::new(&bridge);
        let copy = first.clone();
        let second = PendingUpload::new(&bridge);
        drop(first);
        assert_eq!(bridge.uploads.load(Ordering::Relaxed), 2);
        drop(second);
        assert_eq!(bridge.uploads.load(Ordering::Relaxed), 1);
        drop(copy);
        assert_eq!(bridge.uploads.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn form_keys_send_enter_but_not_other_control_characters() {
        for enter in [key::Return, key::KP_Enter, key::ISO_Enter] {
            assert_eq!(key_character(&enter), Some('\r'));
        }
        assert_eq!(key_character(&key::a), Some('a'));
        assert_eq!(key_character(&key::Tab), None);
        assert_eq!(key_character(&key::Escape), None);
        assert_eq!(key_character(&key::BackSpace), None);
    }

    #[test]
    fn renderer_failure_reaches_only_live_tabs() {
        let (tx, mut rx) = mpsc::unbounded();
        let inner = Rc::new(Inner::new(1.0, tx));
        let crashes = Rc::new(Cell::new(0));
        let count = crashes.clone();
        inner.sink.set(Rc::new(move |event| {
            if matches!(event, PageEvent::Crashed(_)) {
                count.set(count.get() + 1);
            }
        }));
        for closing in [false, true] {
            inner.closing.set(closing);
            assert!(inner.bridge.events.unbounded_send(BridgeMsg::RendererTerminated(1)).is_ok());
            handle_bridge(&inner, rx.try_recv().unwrap());
            assert_eq!(crashes.get(), 1);
        }
    }
}
