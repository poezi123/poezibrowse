//! Windowless Chromium has no native parent for a platform file picker.
//! On GitHub release pages host it in GTK and let Chromium send the files.
use super::*;

wrap_dialog_handler! {
    pub struct ReleaseDialog {
        inner: Rc<Inner>,
    }

    impl DialogHandler {
        fn on_file_dialog(&self, browser: Option<&mut Browser>, mode: FileDialogMode,
            _title: Option<&CefString>, _default_file_path: Option<&CefString>,
            _accept_filters: Option<&mut CefStringList>, _accept_extensions: Option<&mut CefStringList>,
            _accept_descriptions: Option<&mut CefStringList>, callback: Option<&mut FileDialogCallback>) -> i32 {
            let many = mode.get_raw() == FileDialogMode::OPEN_MULTIPLE.get_raw();
            if !many && mode.get_raw() != FileDialogMode::OPEN.get_raw() { return 0; }
            let Some(callback) = callback.cloned() else { return 0 };
            let Some(target) = credentials::Target::new(&self.inner) else { return 0 };
            let Some(repo) = target.uri().as_deref().and_then(crate::github::repo) else { return 0 };
            if !browser.and_then(|b| b.focused_frame()).is_some_and(|f| f.is_main() != 0) { return 0; }
            let Some(parent) = target.window() else { return 0 };
            let picker = gtk::FileChooserNative::new(
                Some(&format!("Dateien für github.com/{repo}")), Some(&parent),
                gtk::FileChooserAction::Open, Some("Auswählen"), Some("Abbrechen"));
            picker.set_modal(true);
            picker.set_local_only(true);
            picker.set_select_multiple(many);
            let once = Rc::new(RefCell::new(Some(callback)));
            let active = once.clone();
            picker.connect_response(move |picker, response| {
                let Some(callback) = active.take() else { return };
                let paths = picker.filenames();
                picker.destroy();
                if response != gtk::ResponseType::Accept || paths.is_empty() || (!many && paths.len() > 1)
                    || target.uri().is_none() {
                    callback.cancel();
                    return;
                }
                let mut files = CefStringList::new();
                for path in paths {
                    if !path.is_absolute() || !path.is_file() || !path.to_str().is_some_and(|s| files.append(s)) {
                        callback.cancel();
                        return;
                    }
                }
                callback.cont(Some(&mut files));
            });
            // Keep the native dialog alive until a response or parent teardown.
            let keep = Rc::new(RefCell::new(Some(picker.clone())));
            let close = keep.clone();
            let id = parent.connect_destroy(move |_| {
                if let Some(callback) = once.take() { callback.cancel(); }
                if let Some(p) = close.take() { p.destroy(); }
            });
            let id = RefCell::new(Some(id));
            let weak = parent.downgrade();
            picker.connect_response(move |_, _| {
                keep.take();
                if let (Some(w), Some(id)) = (weak.upgrade(), id.take()) { w.disconnect(id); }
            });
            picker.show();
            1
        }
    }
}
