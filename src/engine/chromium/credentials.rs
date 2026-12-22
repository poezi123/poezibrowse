//! One explicit browser-UI action, bound to one committed main document.
//! No listening port, page bridge, keyboard simulation or clipboard.
use super::*;
use futures_util::future::{select, Either};
use serde_json::Value as Json;
use std::rc::Weak;
use zeroize::Zeroizing;

const FILL: &str = include_str!("fill.js");

#[derive(Clone)]
pub(crate) struct Target {
    inner: Weak<Inner>,
    epoch: u64,
    url: String,
}

fn trusted(cert: u32, mixed: u32) -> bool {
    let informational = CertStatus::IS_EV.get_raw() | CertStatus::REV_CHECKING_ENABLED.get_raw();
    cert & !informational == 0 && mixed == SslContentStatus::NORMAL_CONTENT.get_raw()
}

impl Target {
    pub(super) fn new(inner: &Rc<Inner>) -> Option<Self> {
        let target = Self {
            inner: Rc::downgrade(inner),
            epoch: inner.document.get(),
            url: inner.uri.borrow().clone()?,
        };
        target.host()?;
        Some(target)
    }

    fn host(&self) -> Option<BrowserHost> {
        let inner = self.inner.upgrade()?;
        if inner.document.get() != self.epoch || inner.closing.get() || inner.loading.get()
            || !inner.mapped.get() || inner.uri.borrow().as_ref() != Some(&self.url)
            || inner.pending_uri.borrow().is_some() { return None; }
        let browser = inner.browser.borrow().clone()?;
        if browser.is_valid() == 0 || browser.is_loading() != 0 { return None; }
        let frame = browser.main_frame()?;
        let host = browser.host()?;
        let entry = host.visible_navigation_entry()?;
        if frame.is_valid() == 0 || frame.is_main() == 0 || entry.is_valid() == 0 ||
            host.has_dev_tools() != 0 || userfree_str(frame.url())? != self.url ||
            userfree_str(entry.url())? != self.url { return None; }
        let ssl = entry.sslstatus()?;
        if ssl.is_secure_connection() == 0 || ssl.x509_certificate().is_none()
            || !trusted(ssl.cert_status().get_raw(), ssl.content_status().get_raw()) { return None; }
        Some(host)
    }

    pub(crate) fn window(&self) -> Option<gtk::Window> {
        let inner = self.inner.upgrade()?;
        let area = inner.area.borrow().as_ref()?.upgrade()?;
        area.toplevel()?.downcast().ok()
    }

    pub(crate) fn uri(&self) -> Option<String> {
        self.host().map(|_| self.url.clone())
    }

    pub(crate) async fn fill(&self, authority: &str, user: &str, pass: &str, creating: bool,
                             permitted: impl Fn() -> bool) -> Option<bool> {
        let origin = format!("https://{authority}");
        if !permitted() || url::Url::parse(&self.url).ok()?.origin().ascii_serialization() != origin {
            return None;
        }
        let host = self.host()?;
        let (sender, receiver) = mpsc::unbounded();
        let mut observer = FillObserver::new(sender);
        let _registration = host.add_dev_tools_message_observer(Some(&mut observer))?;
        let mut channel = Channel { host, receiver };
        let tree = channel.request("Page.getFrameTree", None).await?;
        let root = tree.pointer("/frameTree/frame")?;
        if root.get("securityOrigin")?.as_str()? != origin { return None; }
        let frame = root.get("id")?.as_str()?;
        self.host()?;
        let world = dictionary_value_create()?;
        set_text(&world, "frameId", frame)?;
        set_text(&world, "worldName", "poezibrowse.passwords")?;
        let result = channel.request("Page.createIsolatedWorld", Some(world)).await?;
        let context = i32::try_from(result.get("executionContextId")?.as_i64()?).ok()?;
        if context <= 0 { return None; }
        self.host()?;
        // Obtain the isolated document handle first. Numeric context IDs may be
        // reused across processes. A stale object handle cannot follow navigation.
        let query = dictionary_value_create()?;
        if query.set_int(Some(&"contextId".into()), context) == 0 { return None; }
        set_text(&query, "expression", "window === top && isSecureContext && !document.hidden ? document : null")?;
        let doc = channel.request("Runtime.evaluate", Some(query)).await?;
        if doc.pointer("/result/subtype")?.as_str()? != "node" { return None; }
        let object = doc.pointer("/result/objectId")?.as_str()?;
        let answer = async {
            self.host()?;
            if !permitted() { return None; }
            let args = [&origin[..], &self.url, user, pass];
            let mut list = list_value_create()?;
            if list.set_size(args.len()+1) == 0 { return None; }
            for (i, s) in args.into_iter().enumerate() {
                let mut value = dictionary_value_create()?;
                set_text(&value, "value", s)?;
                if list.set_dictionary(i, Some(&mut value)) == 0 { return None; }
            }
            let mut flag = dictionary_value_create()?;
            if flag.set_bool(Some(&"value".into()), creating.into()) == 0 ||
                list.set_dictionary(args.len(), Some(&mut flag)) == 0 { return None; }
            let call = dictionary_value_create()?;
            set_text(&call, "objectId", object)?;
            set_text(&call, "functionDeclaration", FILL)?;
            if call.set_list(Some(&"arguments".into()), Some(&mut list)) == 0 { return None; }
            let response = channel.request("Runtime.callFunctionOn", Some(call)).await?;
            response.pointer("/result/value")?.as_bool()
        }.await;
        if let Some(mut params) = dictionary_value_create() {
            if set_text(&params, "objectId", object).is_some() {
                channel.host.execute_dev_tools_method(0, Some(&"Runtime.releaseObject".into()), Some(&mut params));
            }
        }
        answer
    }
}

fn set_text(dict: &DictionaryValue, name: &str, text: &str) -> Option<()> {
    (dict.set_string(Some(&name.into()), Some(&text.into())) != 0).then_some(())
}

type Reply = (i32, Option<Zeroizing<Vec<u8>>>);
wrap_dev_tools_message_observer! {
    pub struct FillObserver {
        sender: mpsc::UnboundedSender<Reply>,
    }
    impl DevToolsMessageObserver {
        fn on_dev_tools_method_result(&self, _browser: Option<&mut Browser>, message_id: i32,
                                       success: i32, result: Option<&[u8]>) {
            let bytes = result.filter(|b| success != 0 && b.len() <= 2_097_152)
                .map(|b| Zeroizing::new(b.to_vec()));
            let _ = self.sender.unbounded_send((message_id, bytes));
        }
    }
}

struct Channel {
    host: BrowserHost,
    receiver: mpsc::UnboundedReceiver<Reply>,
}

impl Channel {
    async fn request(&mut self, method: &str, mut params: Option<DictionaryValue>) -> Option<Json> {
        let id = self.host.execute_dev_tools_method(0, Some(&method.into()), params.as_mut());
        if id <= 0 { return None; }
        let response = async {
            while let Some((key, result)) = self.receiver.next().await {
                if key == id { return result; }
            }
            None
        };
        let timeout = glib::timeout_future(std::time::Duration::from_secs(3));
        match select(Box::pin(response), timeout).await {
            Either::Left((Some(bytes), _)) => serde_json::from_slice(&bytes).ok(),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_certificate_warnings_and_mixed_content() {
        assert!(trusted(0, 0));
        assert!(trusted(CertStatus::IS_EV.get_raw(), 0));
        for status in [CertStatus::AUTHORITY_INVALID, CertStatus::COMMON_NAME_INVALID,
                       CertStatus::DATE_INVALID, CertStatus::REVOKED, CertStatus::INVALID] {
            assert!(!trusted(status.get_raw(), 0));
        }
        assert!(!trusted(0, SslContentStatus::RAN_INSECURE_CONTENT.get_raw()));
        assert!(!trusted(0, SslContentStatus::DISPLAYED_INSECURE_CONTENT.get_raw()));
    }
}

// Exercise the exact isolated-world function independently of CEF transport.
// No page is fetched, no login is submitted and no vault is opened.
#[cfg(test)]
#[test]
#[ignore = "requires an isolated GTK display"]
fn isolated_form_fixture() {
    use webkit2gtk::{WebView, WebViewExt};
    use javascriptcore::ValueExt;
    gtk::init().unwrap();
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    let web = WebView::new();
    window.add(&web);
    window.show_all();
    let context = glib::MainContext::default();
    let uri = "https://form.invalid/login";
    let ready = Rc::new(Cell::new(false));
    let state = ready.clone();
    web.connect_load_changed(move |_,e| {
        if e == webkit2gtk::LoadEvent::Finished { state.set(true); }
    });
    web.load_html("<!doctype html><title>Local form test</title><body></body>", Some(uri));
    context.block_on(async {
        for _ in 0..100 {
            if ready.get() {break;}
            glib::timeout_future(std::time::Duration::from_millis(50)).await;
        }
        assert!(ready.get());
        let tests = r#"(() => {
            const invoke = (origin=location.origin, uri=location.href, create=false) =>
                (__FILL__).call(document, origin, uri, "test@example.invalid", "synthetic-only", create);
            const setup = (args="") => {
                document.body.innerHTML='<form><input type=email><input type=password '+args+'></form>';
                return document.querySelector('input[type=password]');
            };
            let pw = setup();
            if (!invoke() || pw.value !== "synthetic-only" || document.querySelector('input').value !== "test@example.invalid") return "login";
            for (const attr of ["hidden", "disabled", "readonly", "style='opacity:0'", "autocomplete='new-password'"]) {
                pw = setup(attr);
                if (invoke() || pw.value) return attr;
            }
            pw = setup();
            if (invoke("https://else.invalid") || invoke(location.origin,"https://form.invalid/other") || pw.value) return "origin";
            for (const url of ["https://else.invalid/", "http://form.invalid/", "https://form.invalid:8123/"]) {
                pw = setup();
                pw.form.action = url;
                if (invoke() || pw.value) return "form action";
            }
            pw = setup();
            document.querySelector('input').addEventListener('input', () => { pw.type='text'; });
            if (invoke() || pw.value) return "changed field";
            pw = setup("autocomplete=new-password");
            if (!invoke(location.origin,location.href,true) || pw.value !== "synthetic-only") return "new password";
            document.body.innerHTML="<iframe></iframe>";
            if (invoke()) return "frame";
            return "OK";
        })()"#.replace("__FILL__", FILL);
        let result = web.evaluate_javascript_future(&tests,Some("poezibrowse.passwords"),None).await.unwrap();
        assert_eq!(result.to_str().as_str(), "OK");
    });
    window.close();
}
