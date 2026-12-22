use std::cell::{Cell, RefCell};
use std::rc::Weak;
use std::time::Instant;

use gtk::prelude::*;
use gtk::{pango, Align, Orientation};

use crate::config::{EngineKind, Mode};
use crate::engine::Page;

#[derive(Clone)]
pub struct Snapshot {
    pub uri: String,
    pub title: String,
    pub engine: EngineKind,
    pub state: Option<Vec<u8>>,
}

thread_local! {
    static APP_ICON: Option<gtk::gdk_pixbuf::Pixbuf> = {
        let data = std::io::Cursor::new(include_bytes!("../assets/poezibrowse.png").as_slice());
        gtk::gdk_pixbuf::Pixbuf::from_read(data).ok().and_then(|image| {
            let size = image.width().min(image.height());
            image.new_subpixbuf((image.width()-size)/2, (image.height()-size)/2, size, size)
                .scale_simple(16, 16, gtk::gdk_pixbuf::InterpType::Bilinear)
        })
    };
}

pub struct Tab {
    pub id: u64,
    pub mode: Mode,
    pub container: gtk::Box,
    pub label: gtk::EventBox,
    chip: gtk::Box,
    icon: gtk::Image,
    spinner: gtk::Spinner,
    title: gtk::Label,
    audio: gtk::Button,
    audio_muted: Cell<bool>,
    active: Cell<bool>,
    pub close_button: gtk::Button,
    pub page: RefCell<Option<Box<dyn Page>>>,
    pub opener: RefCell<Weak<Tab>>,
    pub generation: Cell<u64>,
    pub snapshot: RefCell<Option<Snapshot>>,
    pub last_active: Cell<Instant>,
    pub crashed_at: Cell<Option<Instant>>,
    pub last_uri: RefCell<String>,
    pub last_title: RefCell<String>,
}

impl Tab {
    pub fn new(id: u64, mode: Mode) -> Tab {
        let container = gtk::Box::new(Orientation::Vertical, 0);
        container.show();

        let row = gtk::Box::new(Orientation::Horizontal, 6);
        row.style_context().add_class("tab-chip");
        match mode {
            Mode::Private => row.style_context().add_class("private"),
            Mode::Tor => row.style_context().add_class("tor"),
            Mode::Normal => {}
        }
        let icon = gtk::Image::from_icon_name(Some("poezi-page-symbolic"), gtk::IconSize::Menu);
        let spinner = gtk::Spinner::new();
        let title = gtk::Label::new(Some("Neuer Tab"));
        title.set_ellipsize(pango::EllipsizeMode::End);
        title.set_width_chars(14);
        title.set_max_width_chars(22);
        title.set_xalign(0.0);
        title.set_hexpand(false);
        let audio = gtk::Button::from_icon_name(Some("audio-volume-high-symbolic"), gtk::IconSize::Menu);
        audio.set_relief(gtk::ReliefStyle::None);
        audio.set_tooltip_text(Some("Stummschalten"));
        audio.set_no_show_all(true);
        let close_button = gtk::Button::from_icon_name(Some("window-close-symbolic"), gtk::IconSize::Menu);
        close_button.set_relief(gtk::ReliefStyle::None);
        close_button.set_tooltip_text(Some("Tab schließen (Strg+W)"));
        close_button.set_valign(Align::Center);
        row.pack_start(&icon, false, false, 0);
        row.pack_start(&spinner, false, false, 0);
        row.pack_start(&title, true, true, 0);
        row.pack_start(&audio, false, false, 0);
        row.pack_start(&close_button, false, false, 0);

        let label = gtk::EventBox::new();
        label.set_visible_window(false);
        label.add(&row);
        label.show_all();
        spinner.hide();

        let tab = Tab {
            id,
            mode,
            container,
            label,
            chip: row,
            icon,
            spinner,
            title,
            audio,
            audio_muted: Cell::new(false),
            active: Cell::new(false),
            close_button,
            page: RefCell::new(None),
            opener: RefCell::default(),
            generation: Cell::new(0),
            snapshot: RefCell::new(None),
            last_active: Cell::new(Instant::now()),
            crashed_at: Cell::new(None),
            last_uri: RefCell::new(String::new()),
            last_title: RefCell::new(String::new()),
        };
        tab
    }

    pub fn set_active(&self, active: bool) {
        if self.active.replace(active) == active {
            return;
        }
        let style = self.chip.style_context();
        if active {
            style.add_class("active");
        } else {
            self.last_active.set(Instant::now());
            style.remove_class("active");
        }
    }

    pub fn set_split(&self, split: bool) {
        let style = self.chip.style_context();
        if split {
            style.add_class("split");
            self.icon.set_tooltip_text(Some("Geteilte Ansicht"));
        } else {
            style.remove_class("split");
            self.icon.set_tooltip_text(None);
        }
    }

    pub fn is_sleeping(&self) -> bool {
        self.page.borrow().is_none()
    }

    pub fn uri(&self) -> String {
        if let Some(page) = self.page.borrow().as_ref() {
            return page.uri().unwrap_or_default();
        }
        self.snapshot.borrow().as_ref().map(|s| s.uri.clone()).unwrap_or_default()
    }

    pub fn title(&self) -> String {
        if let Some(page) = self.page.borrow().as_ref() {
            return page.title().or_else(|| page.uri()).unwrap_or_else(|| "Neuer Tab".into());
        }
        self.snapshot
            .borrow()
            .as_ref()
            .map(|s| if s.title.is_empty() { s.uri.clone() } else { s.title.clone() })
            .unwrap_or_else(|| "Neuer Tab".into())
    }

    pub fn engine(&self) -> Option<EngineKind> {
        if let Some(page) = self.page.borrow().as_ref() {
            return Some(page.engine());
        }
        self.snapshot.borrow().as_ref().map(|s| s.engine)
    }

    pub fn attach(&self, page: Box<dyn Page>) {
        let widget = page.widget();
        widget.set_vexpand(true);
        widget.set_hexpand(true);
        self.container.pack_start(&widget, true, true, 0);
        widget.show();
        *self.page.borrow_mut() = Some(page);
        self.label.style_context().remove_class("sleeping");
        self.refresh_label();
    }

    pub fn detach(&self) -> Option<Box<dyn Page>> {
        let page = self.page.borrow_mut().take()?;
        // GTK and CEF can emit navigation and close signals during teardown.
        self.generation.set(self.generation.get().wrapping_add(1));
        self.container.remove(&page.widget());
        Some(page)
    }

    pub fn sleep(&self) -> bool {
        let Some(page) = self.detach() else { return false };
        *self.snapshot.borrow_mut() = Some(Snapshot {
            uri: page.uri().unwrap_or_default(),
            title: page.title().unwrap_or_default(),
            engine: page.engine(),
            state: page.save_state(),
        });
        page.close();
        drop(page);
        self.label.style_context().add_class("sleeping");
        self.refresh_label();
        true
    }

    pub fn refresh_label(&self) {
        let title = self.title();
        if self.title.text().as_str() != title {
            self.title.set_text(&title);
        }
        let tip = if self.is_sleeping() { format!("{title}\n(schläft – RAM freigegeben)") } else { title };
        if self.label.tooltip_text().as_deref() != Some(tip.as_str()) {
            self.label.set_tooltip_text(Some(&tip));
        }

        let page = self.page.borrow();
        let loading = page.as_ref().is_some_and(|p| p.is_loading());
        if loading {
            self.icon.hide();
            self.spinner.show();
            self.spinner.start();
        } else {
            self.spinner.stop();
            self.spinner.hide();
            self.icon.show();
            let mode_icon = match self.mode {
                Mode::Private => Some(crate::sidebar::PRIVATE_ICON),
                Mode::Tor => Some(crate::sidebar::TOR_ICON),
                Mode::Normal => None,
            };
            if let Some(icon) = mode_icon {
                crate::sidebar::set_image(&self.icon, &icon, self.icon.scale_factor().max(1));
            } else {
                match page.as_ref().and_then(|p| p.favicon()) {
                Some(pixbuf) => self.icon.set_from_pixbuf(Some(&pixbuf)),
                None if !self.is_sleeping() && self.uri().starts_with("poezi://") => {
                    APP_ICON.with(|icon| self.icon.set_from_pixbuf(icon.as_ref()));
                }
                None => self.icon.set_from_icon_name(
                    Some(if self.is_sleeping() { "weather-clear-night-symbolic" } else { "poezi-page-symbolic" }),
                    gtk::IconSize::Menu,
                ),
                }
            }
        }
        let playing = page.as_ref().is_some_and(|p| p.is_playing_audio());
        let muted = page.as_ref().is_some_and(|p| p.is_muted());
        self.audio.set_visible(playing || muted);
        if self.audio_muted.replace(muted) != muted {
            self.audio.set_image(Some(&gtk::Image::from_icon_name(
                Some(if muted { "audio-volume-muted-symbolic" } else { "audio-volume-high-symbolic" }),
                gtk::IconSize::Menu,
            )));
            self.audio.set_tooltip_text(Some(if muted { "Ton einschalten" } else { "Stummschalten" }));
        }
    }

    pub fn audio_button(&self) -> &gtk::Button {
        &self.audio
    }
}
