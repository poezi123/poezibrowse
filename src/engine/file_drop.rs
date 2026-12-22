//! Some WebKitGTK versions report external files only as text/uri-list.
//! Leave selection and streaming to WebKit. Only GTK can supply the paths.
use gtk::{gdk, glib, prelude::*};
use std::cell::RefCell;
use std::rc::Rc;
use webkit2gtk::{FileChooserRequest, FileChooserRequestExt, WebView, WebViewExt};

const WORLD: &str = "poezi-file-drop";
const MAX_FILES: usize = 64;

struct Offer {
    context: glib::WeakRef<gdk::DragContext>,
    paths: Vec<String>,
}

struct Ticket {
    marker: String,
    uri: String,
    origin: String,
    paths: Vec<String>,
}

#[derive(Default)]
struct State {
    offer: RefCell<Option<Offer>>,
    ticket: RefCell<Option<Ticket>>,
    dialog: glib::WeakRef<gtk::MessageDialog>,
}

impl State {
    fn cancel(&self) {
        self.offer.take();
        self.ticket.take();
        if let Some(dialog) = self.dialog.upgrade() {
            dialog.response(gtk::ResponseType::Cancel);
        }
    }
}

fn local_path(uri: &str) -> Option<String> {
    let url = url::Url::parse(uri).ok()?;
    if url.scheme() != "file" || url.host().is_some() || url.query().is_some() || url.fragment().is_some() {
        return None;
    }
    let path = url.to_file_path().ok()?;
    let value = path.to_str()?;
    if !path.is_absolute() || value.chars().any(|c| c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')) {
        return None;
    }
    Some(value.to_owned())
}

fn origin(uri: &str) -> Option<String> {
    let url = url::Url::parse(uri).ok()?;
    let host = url.host_str()?;
    if url.scheme() == "https" || (url.scheme() == "http" && crate::config::is_loopback(host)) {
        return Some(url.origin().ascii_serialization());
    }
    None
}

fn valid_target(view: &WebView, job: &Ticket) -> bool {
    view.is_mapped() && view.uri().as_deref() == Some(job.uri.as_str())
        && (!job.origin.starts_with("https://") || view.tls_info().is_some_and(|(_, flags)| flags.is_empty()))
}

fn confirm(state: &State, view: &WebView, request: &FileChooserRequest, job: Ticket) {
    let Some(parent) = view.toplevel().and_then(|w| w.downcast::<gtk::Window>().ok()) else {
        request.cancel();
        return;
    };
    if !valid_target(view, &job) || job.paths.is_empty() || !job.paths.iter().all(|p| std::path::Path::new(p).is_file()) {
        request.cancel();
        return;
    }
    let count = job.paths.len();
    let what = if count == 1 { "Datei".into() } else { format!("{count} Dateien") };
    let dialog = gtk::MessageDialog::new(
        Some(&parent), gtk::DialogFlags::DESTROY_WITH_PARENT | gtk::DialogFlags::MODAL,
        gtk::MessageType::Question, gtk::ButtonsType::None, &format!("{what} an {} übergeben?", job.origin),
    );
    dialog.set_title("Dateien übergeben");
    let list = gtk::Label::new(Some(&job.paths.join("\n")));
    list.set_xalign(0.);
    list.set_yalign(0.);
    list.set_line_wrap(true);
    list.set_line_wrap_mode(gtk::pango::WrapMode::Char);
    list.set_max_width_chars(58);
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .min_content_width(370)
        .max_content_height(225)
        .propagate_natural_height(true)
        .build();
    scroll.add(&list);
    let Ok(area) = dialog.message_area().downcast::<gtk::Box>() else {
        request.cancel();
        return;
    };
    area.pack_start(&scroll, true, true, 0);
    dialog.add_buttons(&[("Abbrechen", gtk::ResponseType::Cancel), ("Übergeben", gtk::ResponseType::Accept)]);
    dialog.set_default_response(gtk::ResponseType::Cancel);
    state.dialog.set(Some(&dialog));
    let weak = view.downgrade();
    let request = RefCell::new(Some(request.clone()));
    dialog.connect_response(move |d, response| {
        let Some(request) = request.take() else { return };
        if response == gtk::ResponseType::Accept && weak.upgrade().is_some_and(|v| valid_target(&v, &job)) {
            let paths = job.paths.iter().map(String::as_str).collect::<Vec<_>>();
            request.select_files(&paths);
        } else {
            request.cancel();
        }
        d.close();
    });
    dialog.show_all();
}

pub fn attach(view: &WebView) {
    let state = Rc::new(State::default());
    let data = state.clone();
    view.connect_drag_data_received(move |_, ctx, _, _, selection, _, _| {
        if selection.target() != gdk::Atom::intern("text/uri-list") || ctx.drag_get_source_widget().is_some() {
            return;
        }
        data.offer.take();
        let uris = selection.uris();
        if !uris.iter().any(|s| s.get(..5).is_some_and(|p| p.eq_ignore_ascii_case("file:"))) {
            return; // Normal web links and text retain the engine's behavior.
        }
        let paths = if uris.len() <= MAX_FILES {
            uris.iter().map(|s| local_path(s)).collect::<Option<Vec<_>>>().unwrap_or_default()
        } else {
            Vec::new()
        };
        data.offer.replace(Some(Offer { context: ctx.downgrade(), paths }));
    });
    let leaving = state.clone();
    view.connect_drag_leave(move |_, ctx, _| {
        // GTK emits drag-leave immediately before drag-drop as well.
        let leaving = leaving.clone();
        let ctx = ctx.downgrade();
        glib::idle_add_local_once(move || {
            if leaving.offer.borrow().as_ref().is_some_and(|offer| offer.context.upgrade() == ctx.upgrade()) {
                leaving.offer.take();
            }
        });
    });
    let dropped = state.clone();
    view.connect_drag_drop(move |view, ctx, x, y, time| {
        let Some(offer) = dropped.offer.take() else { return false };
        if offer.context.upgrade().as_ref() != Some(ctx) { return false; }
        // Never allow WebKit to fall back to loading a local URI as a URL.
        let uri = view.uri().map(|s| s.to_string()).unwrap_or_default();
        let target = origin(&uri).filter(|_| view.is_mapped() && !offer.paths.is_empty()
            && ctx.actions().contains(gdk::DragAction::COPY));
        let Some(origin) = target else {
            ctx.drag_finish(false, false, time);
            return true;
        };
        dropped.cancel();
        let marker = format!("application/x-pb-file-{}", crate::app::random_token());
        let script = include_str!("file_drop.js")
            .replace("__MARK__", &marker)
            .replace("__ORIGIN__", &serde_json::to_string(&origin).unwrap())
            .replace("__X__", &(x as f64 / view.zoom_level()).to_string())
            .replace("__Y__", &(y as f64 / view.zoom_level()).to_string());
        dropped.ticket.replace(Some(Ticket { marker: marker.clone(), uri, origin, paths: offer.paths }));
        let bounded = dropped.clone();
        glib::timeout_add_local_once(std::time::Duration::from_secs(3), move || {
            if bounded.ticket.borrow().as_ref().is_some_and(|p| p.marker == marker) { bounded.ticket.take(); }
        });
        ctx.drag_finish(true, false, time);
        view.evaluate_javascript(&script, Some(WORLD), None, None::<&gtk::gio::Cancellable>, |_| {});
        true
    });
    let chooser = state.clone();
    view.connect_run_file_chooser(move |view, request| {
        // A normal input, even while a drop is pending, must always get the
        // real chooser. The detached input lives in our isolated script world.
        let matches = chooser.ticket.borrow().as_ref().is_some_and(|job| {
            let mime = request.mime_types();
            mime.len() == 1 && mime[0].as_str() == job.marker && request.selects_multiple()
        });
        if !matches { return false; }
        let Some(job) = chooser.ticket.take() else { return false };
        confirm(&chooser, view, request, job);
        true
    });
    let hidden = state.clone();
    view.connect_unmap(move |_| hidden.cancel());
    view.connect_load_changed(move |_, ev| {
        if ev == webkit2gtk::LoadEvent::Started { state.cancel(); }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_local_file_uris() {
        assert_eq!(local_path("file:///tmp/Gr%C3%BC%C3%9Fe%20%231.png").as_deref(), Some("/tmp/Grüße #1.png"));
        for uri in ["file://other.local/shared", "file:///tmp/a%00b", "file:///tmp/a%0Ab", "file:///tmp/a?x",
                    "file:///tmp/%E2%80%AEfile", "https://example.org/a", "/tmp/file"] {
            assert_eq!(local_path(uri), None);
        }
    }
    #[test]
    fn restrict_drop_destinations() {
        assert_eq!(origin("https://github.com/x/release").as_deref(), Some("https://github.com"));
        assert_eq!(origin("http://[::1]:8030/a").as_deref(), Some("http://[::1]:8030"));
        for url in ["file:///tmp/file", "poezi://settings", "http://example.org", "about:blank", "data:text/plain,test"] {
            assert_eq!(origin(url), None);
        }
    }
}
