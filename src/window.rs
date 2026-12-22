use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::time::Instant;

use gtk::gio;
use gtk::glib;
use gtk::prelude::*;
use gtk::{Align, Orientation};

use crate::app::App;
use crate::config::{self, Design, EngineKind, Mode};
use crate::engine::{Page, PageEvent};
use crate::sidebar::{self, Icon};
use crate::storage::Shelf;
use crate::tab::{Snapshot, Tab};
use crate::titlebar::TitleBar;

const TAB_TARGET: &str = "application/x-poezibrowse-tab";
const FAVORITE_TARGET: &str = "application/x-poezibrowse-favorite";

fn from_internal_to_chromium(mode: Mode, preferred: EngineKind, current: &str, target: &str) -> bool {
    mode == Mode::Normal && preferred == EngineKind::Chromium
        && current.starts_with("poezi://") && crate::app::is_web_uri(target)
}

pub struct BrowserWindow {
    me: Weak<BrowserWindow>,
    app: Rc<App>,
    pub window: gtk::ApplicationWindow,
    pub titlebar: TitleBar,
    back: gtk::Button,
    forward: gtk::Button,
    reload: gtk::Button,
    entry: gtk::Entry,
    notebook: gtk::Notebook,
    status: gtk::Label,
    find_revealer: gtk::Revealer,
    find_entry: gtk::SearchEntry,
    pub ram_label: gtk::Label,
    pub downloads: gtk::ListBox,
    password_button: gtk::Button,
    release_button: gtk::Button,
    circuit_button: gtk::Button,
    prompt_holder: gtk::Box,
    suggestions: gtk::ListStore,
    favorites_bar: gtk::Box,
    favorites: gtk::Box,
    favorites_scroll: gtk::ScrolledWindow,
    favorites_more: gtk::MenuButton,
    favorites_overflow: gtk::Box,
    favorite_buttons: RefCell<Vec<(gtk::Button, i32)>>,
    favorite_entries: RefCell<Vec<crate::storage::Entry>>,
    visible_favorites: Cell<usize>,
    overflow_loaded: Cell<usize>,
    overflow_pending: Cell<bool>,
    favorites_fit_pending: Cell<bool>,
    strip: gtk::Box,
    tab_header: gtk::HeaderBar,
    nav_header: gtk::HeaderBar,
    top_slot: gtk::Box,
    classic_slot: gtk::Box,
    rail: gtk::Box,
    rail_tools: gtk::Box,
    rail_toggle: gtk::Button,
    rail_hidden: Cell<bool>,
    design: Cell<Option<Design>>,
    reload_stop: Cell<bool>,
    suggestion_timer: RefCell<Option<glib::SourceId>>,
    suggestion_revision: Cell<u64>,
    dock: gtk::Box,
    dock_stack: gtk::Stack,
    dock_toggles: Vec<(String, gtk::ToggleButton)>,
    intercept: RefCell<Option<Rc<crate::intercept::Intercept>>>,
    intercept_route: RefCell<Option<crate::engine::InterceptRoute>>,
    terminal_loaded: Cell<bool>,
    tabs_box: gtk::Box,
    strip_scroll: gtk::ScrolledWindow,
    sidebar: gtk::Box,
    panel_holder: gtk::Box,
    panel_stack: gtk::Stack,
    panel_toggles: Vec<(String, gtk::ToggleButton)>,
    bookmarks_panel: sidebar::Panel,
    history_panel: sidebar::Panel,
    mode_badge: gtk::Label,
    tabs: RefCell<Vec<Rc<Tab>>>,
    closed: RefCell<Vec<Snapshot>>,
    fullscreen: Cell<bool>,
    dragged_tab: Cell<Option<u64>>,
    view_stack: gtk::Stack,
    split_paned: gtk::Paned,
    split: RefCell<Option<(u64, u64)>>,
    split_exit: gtk::Button,
    reparenting: Cell<bool>,
    syncing_toggles: Cell<bool>,
    favorites_shelf: Cell<Shelf>,
}

impl BrowserWindow {
    pub fn new(app: &Rc<App>) -> Rc<BrowserWindow> {
        let window = gtk::ApplicationWindow::new(&app.gtk_app);
        window.set_default_size(1280, 820);
        window.set_icon_name(Some(config::APP_ID));
        let scale = window.scale_factor().max(1);

        let header = gtk::HeaderBar::new();
        header.set_show_close_button(true);
        header.set_decoration_layout(Some("close,minimize,maximize:"));

        let nav = gtk::Box::new(Orientation::Horizontal, 0);
        nav.style_context().add_class("linked");
        let back = icon_button("go-previous-symbolic", "Zurück (Alt+←)");
        let forward = icon_button("go-next-symbolic", "Vor (Alt+→)");
        nav.add(&back);
        nav.add(&forward);
        let reload = icon_button("view-refresh-symbolic", "Neu laden (Strg+R)");
        let rail_toggle = icon_button("view-list-symbolic", "Tableiste ein- oder ausblenden");
        rail_toggle.set_no_show_all(true);
        header.pack_start(&rail_toggle);
        header.pack_start(&nav);
        header.pack_start(&reload);
        let mode_badge = gtk::Label::new(None);
        mode_badge.style_context().add_class("private-badge");
        mode_badge.set_valign(Align::Center);
        mode_badge.set_no_show_all(true);
        header.pack_start(&mode_badge);

        let entry = gtk::Entry::new();
        entry.set_hexpand(true);
        entry.set_width_chars(40);
        entry.set_max_width_chars(110);
        entry.set_placeholder_text(Some("Suchen oder Adresse eingeben"));
        entry.set_input_purpose(gtk::InputPurpose::Url);
        header.set_custom_title(Some(&entry));

        let suggestions = gtk::ListStore::new(&[glib::Type::STRING, glib::Type::STRING]);
        let completion = gtk::EntryCompletion::new();
        completion.set_model(Some(&suggestions));
        completion.set_match_func(|_, _, _| true);
        completion.set_minimum_key_length(1);
        completion.set_popup_set_width(true);
        let cell = gtk::CellRendererText::new();
        cell.set_ellipsize(gtk::pango::EllipsizeMode::End);
        completion.pack_start(&cell, true);
        completion.add_attribute(&cell, "markup", 0);
        entry.set_completion(Some(&completion));

        let menu_button = gtk::MenuButton::new();
        menu_button.set_image(Some(&gtk::Image::from_icon_name(Some("open-menu-symbolic"), gtk::IconSize::Button)));
        menu_button.set_menu_model(Some(&main_menu()));
        menu_button.set_tooltip_text(Some("Menü"));
        header.pack_end(&menu_button);
        let downloads_button = icon_button("folder-download-symbolic", "Downloads (Strg+Umschalt+Y)");
        downloads_button.set_action_name(Some("win.downloads"));
        header.pack_end(&downloads_button);
        let password_button = icon_button("dialog-password-symbolic", "Passwörter");
        header.pack_end(&password_button);
        let release_button = gtk::Button::with_label("Release-Upload");
        release_button.set_no_show_all(true);
        release_button.set_tooltip_text(Some("Dateien mit der GitHub-CLI an einen Release-Entwurf anhängen"));
        header.pack_end(&release_button);
        let circuit_button = gtk::Button::new();
        circuit_button.set_image(Some(&sidebar::image(&sidebar::TOR_ICON, scale)));
        circuit_button.set_tooltip_text(Some("Tor-Verbindung dieser Seite anzeigen"));
        circuit_button.set_valign(Align::Center);
        circuit_button.set_no_show_all(true);
        header.pack_end(&circuit_button);

        // The titlebar itself stays attached. Move only the tab strip between
        // slots so live pages (including submitted forms) keep their widgets.
        let chrome = gtk::Box::new(Orientation::Vertical, 0);
        let tab_header = gtk::HeaderBar::new();
        tab_header.set_decoration_layout(Some(":minimize,maximize,close"));
        tab_header.set_show_close_button(true);
        tab_header.style_context().add_class("tab-top");
        let top_slot = gtk::Box::new(Orientation::Horizontal, 0);
        top_slot.set_hexpand(true);
        tab_header.set_custom_title(Some(&top_slot));
        chrome.pack_start(&tab_header, false, false, 0);
        chrome.pack_start(&header, false, false, 0);
        window.set_titlebar(Some(&chrome));
        let titlebar = TitleBar::install(&header, &app.config.borrow(), Mode::Normal);
        window.style_context().add_class("poezi");

        let favorites = gtk::Box::new(Orientation::Horizontal, 2);
        let favorites_scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::External)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .hexpand(true)
            .build();
        favorites_scroll.add(&favorites);
        let favorites_bar = gtk::Box::new(Orientation::Horizontal, 0);
        favorites_bar.style_context().add_class("favorites-bar");
        favorites_bar.pack_start(&favorites_scroll, true, true, 0);
        let favorites_overflow = gtk::Box::new(Orientation::Vertical, 0);
        favorites_overflow.style_context().add_class("favorites-overflow");
        let overflow_scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vscrollbar_policy(gtk::PolicyType::Automatic)
            .propagate_natural_height(true)
            .max_content_height(520)
            .build();
        overflow_scroll.add(&favorites_overflow);
        overflow_scroll.show_all();
        let overflow_popover = gtk::Popover::new(None::<&gtk::Widget>);
        overflow_popover.style_context().add_class("favorites-popover");
        overflow_popover.add(&overflow_scroll);
        let favorites_more = gtk::MenuButton::new();
        favorites_more.set_relief(gtk::ReliefStyle::None);
        favorites_more.style_context().add_class("favorite");
        favorites_more.style_context().add_class("favorites-more");
        favorites_more.set_tooltip_text(Some("Weitere Favoriten"));
        favorites_more.add(&gtk::Image::from_icon_name(Some("pan-down-symbolic"), gtk::IconSize::Menu));
        favorites_more.set_popover(Some(&overflow_popover));
        favorites_more.set_no_show_all(true);
        favorites_bar.pack_end(&favorites_more, false, false, 0);

        let tabs_box = gtk::Box::new(Orientation::Horizontal, 2);
        let new_tab = icon_button("list-add-symbolic", "Neuer Tab (Strg+T)");
        new_tab.set_relief(gtk::ReliefStyle::None);
        new_tab.set_action_name(Some("win.new-tab"));
        new_tab.style_context().add_class("new-tab");
        let strip_scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::External)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_width(true)
            .build();
        strip_scroll.add(&tabs_box);
        let ram_label = gtk::Label::new(Some("RAM …"));
        ram_label.style_context().add_class("ram-label");
        ram_label.set_tooltip_text(Some("Geschätzter Arbeitsspeicher von PoeziBrowse einschließlich Unterprozessen"));
        let split_exit = gtk::Button::with_label("⊟ Teilen beenden");
        split_exit.set_relief(gtk::ReliefStyle::None);
        split_exit.set_tooltip_text(Some("Geteilte Ansicht beenden"));
        split_exit.style_context().add_class("split-exit");
        split_exit.set_no_show_all(true);
        let strip = gtk::Box::new(Orientation::Horizontal, 6);
        strip.style_context().add_class("tab-strip");
        // Keep the new-tab action in reach even when the tab list overflows.
        strip.pack_start(&strip_scroll, false, true, 0);
        strip.pack_start(&new_tab, false, false, 0);
        strip.pack_end(&ram_label, false, false, 0);
        strip.pack_end(&split_exit, false, false, 0);

        let notebook = gtk::Notebook::new();
        notebook.set_show_tabs(false);
        notebook.set_show_border(false);
        notebook.style_context().add_class("poezi");

        let status = gtk::Label::new(None);
        status.set_halign(Align::Start);
        status.set_valign(Align::End);
        status.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
        status.set_max_width_chars(90);
        status.style_context().add_class("link-status");
        status.set_no_show_all(true);
        let overlay = gtk::Overlay::new();
        overlay.add(&notebook);
        overlay.add_overlay(&status);
        overlay.set_overlay_pass_through(&status, true);

        let split_paned = gtk::Paned::new(Orientation::Horizontal);
        split_paned.set_wide_handle(true);
        split_paned.style_context().add_class("poezi-split");
        let view_stack = gtk::Stack::new();
        view_stack.set_transition_type(gtk::StackTransitionType::Crossfade);
        view_stack.set_transition_duration(160);
        view_stack.add_named(&overlay, "normal");
        view_stack.add_named(&split_paned, "split");
        view_stack.set_visible_child_name("normal");

        let bookmarks_panel = sidebar::panel("Lesezeichen", true, "Noch keine Lesezeichen.\nKlicke auf den Stern in der Adressleiste.");
        let history_panel = sidebar::panel("Verlauf", true, "Der Verlauf ist leer.");
        let clear_history = gtk::Button::with_label("Verlauf löschen");
        clear_history.style_context().add_class("destructive-action");
        history_panel.footer.pack_end(&clear_history, false, false, 0);
        let downloads_panel = sidebar::panel("Downloads", false, "Noch keine Downloads.");
        let downloads = downloads_panel.list.clone();
        let open_folder = gtk::Button::with_label("Download-Ordner öffnen");
        downloads_panel.footer.pack_end(&open_folder, false, false, 0);
        let panel_stack = gtk::Stack::new();
        panel_stack.add_named(&bookmarks_panel.root, "bookmarks");
        panel_stack.add_named(&history_panel.root, "history");
        panel_stack.add_named(&downloads_panel.root, "downloads");
        panel_stack.set_hhomogeneous(false);
        panel_stack.set_transition_type(gtk::StackTransitionType::Crossfade);
        panel_stack.set_transition_duration(150);
        let panel_holder = gtk::Box::new(Orientation::Vertical, 0);
        panel_holder.set_size_request(300, -1);
        panel_holder.set_hexpand(false);
        panel_holder.pack_start(&panel_stack, true, true, 0);
        panel_holder.set_no_show_all(true);
        panel_stack.show_all();

        let sidebar = gtk::Box::new(Orientation::Vertical, 4);
        sidebar.style_context().add_class("sidebar");
        let mut panel_toggles = Vec::new();
        for (name, icon, tip) in [
            ("bookmarks", Icon::Theme("user-bookmarks-symbolic"), "Lesezeichen (Strg+Umschalt+O)"),
            ("history", Icon::Theme("document-open-recent-symbolic"), "Verlauf (Strg+H)"),
            ("downloads", Icon::Theme("folder-download-symbolic"), "Downloads (Strg+Umschalt+Y)"),
        ] {
            let toggle = sidebar::toggle(&icon, tip, scale);
            sidebar.pack_start(&toggle, false, false, 0);
            panel_toggles.push((name.to_string(), toggle));
        }
        sidebar.pack_start(&gtk::Separator::new(Orientation::Horizontal), false, false, 4);
        let mut dock_toggles = Vec::new();
        for (name, icon, tip) in [
            ("intercept", Icon::Theme("network-transmit-receive-symbolic"), "PoeziIntercept – Requests, Repeater, Intruder"),
            ("terminal", Icon::Theme("utilities-terminal-symbolic"), "Terminal"),
        ] {
            let toggle = sidebar::toggle(&icon, tip, scale);
            sidebar.pack_start(&toggle, false, false, 0);
            dock_toggles.push((name.to_string(), toggle));
        }
        sidebar.pack_start(&gtk::Separator::new(Orientation::Horizontal), false, false, 4);
        for (action, icon, tip) in [
            ("win.new-private-tab", sidebar::PRIVATE_ICON, "Neuer privater Tab (Strg+Umschalt+P)"),
            ("win.new-tor-tab", sidebar::TOR_ICON, "Neuer Tor-Tab (Strg+Umschalt+U)"),
            ("win.sleep-tab", Icon::Theme("weather-clear-night-symbolic"), "Hintergrund-Tabs schlafen legen (RAM freigeben)"),
            ("win.passwords", Icon::Theme("dialog-password-symbolic"), "Passwortmanager öffnen"),
        ] {
            let b = sidebar::button(&icon, tip, scale);
            b.set_action_name(Some(action));
            sidebar.pack_start(&b, false, false, 0);
        }
        for (action, icon, tip) in [
            ("win.about", Icon::Theme("help-about-symbolic"), "Über PoeziBrowse und RAM-Verbrauch"),
            ("win.settings", Icon::Theme("emblem-system-symbolic"), "Einstellungen"),
        ] {
            let b = sidebar::button(&icon, tip, scale);
            b.set_action_name(Some(action));
            sidebar.pack_end(&b, false, false, 0);
        }

        let find_entry = gtk::SearchEntry::new();
        find_entry.set_width_chars(30);
        let find_prev = icon_button("go-up-symbolic", "Vorheriger Treffer (Umschalt+Enter)");
        let find_next = icon_button("go-down-symbolic", "Nächster Treffer (Enter)");
        let find_close = icon_button("window-close-symbolic", "Schließen (Esc)");
        find_close.set_relief(gtk::ReliefStyle::None);
        let find_box = gtk::Box::new(Orientation::Horizontal, 6);
        find_box.set_margin_start(8);
        find_box.set_margin_end(8);
        find_box.set_margin_top(6);
        find_box.set_margin_bottom(6);
        let linked = gtk::Box::new(Orientation::Horizontal, 0);
        linked.style_context().add_class("linked");
        linked.add(&find_entry);
        linked.add(&find_prev);
        linked.add(&find_next);
        find_box.pack_start(&linked, false, false, 0);
        find_box.pack_end(&find_close, false, false, 0);
        find_box.style_context().add_class("findbar");
        let find_revealer = gtk::Revealer::new();
        find_revealer.set_transition_type(gtk::RevealerTransitionType::SlideUp);
        find_revealer.add(&find_box);

        let dock_stack = gtk::Stack::new();
        dock_stack.set_hhomogeneous(false);
        dock_stack.set_transition_type(gtk::StackTransitionType::Crossfade);
        dock_stack.set_transition_duration(150);
        let dock = gtk::Box::new(Orientation::Vertical, 0);
        dock.style_context().add_class("dock");
        dock.pack_start(&dock_stack, true, true, 0);
        dock.set_no_show_all(true);
        let split = gtk::Paned::new(Orientation::Horizontal);
        split.pack1(&view_stack, true, true);
        split.pack2(&dock, false, false);

        let prompt_holder = gtk::Box::new(Orientation::Vertical, 0);
        let content = gtk::Box::new(Orientation::Vertical, 0);
        content.pack_start(&prompt_holder, false, false, 0);
        content.pack_start(&split, true, true, 0);
        content.pack_start(&find_revealer, false, false, 0);
        let body = gtk::Box::new(Orientation::Horizontal, 0);
        let rail = gtk::Box::new(Orientation::Vertical, 6);
        rail.style_context().add_class("pc-rail");
        let rail_name = gtk::Label::new(Some(config::APP_NAME));
        rail_name.style_context().add_class("rail-name");
        rail.pack_start(&rail_name, false, false, 0);
        let tools = gtk::Box::new(Orientation::Horizontal, 0);
        for (action, icon, tip) in [
            ("win.new-tab", "list-add-symbolic", "Neuer Tab"),
            ("win.bookmarks", "starred-symbolic", "Lesezeichen"),
            ("win.history", "document-open-recent-symbolic", "Verlauf"),
            ("win.downloads", "folder-download-symbolic", "Downloads"),
            ("win.settings", "emblem-system-symbolic", "Einstellungen"),
        ] {
            let b = icon_button(icon, tip);
            b.set_action_name(Some(action));
            tools.pack_start(&b, true, true, 0);
        }
        rail.pack_start(&tools, false, false, 0);
        body.pack_start(&sidebar, false, false, 0);
        body.pack_start(&rail, false, false, 0);
        body.pack_start(&panel_holder, false, false, 0);
        body.pack_start(&content, true, true, 0);
        let root = gtk::Box::new(Orientation::Vertical, 0);
        root.pack_start(&favorites_bar, false, false, 0);
        let classic_slot = gtk::Box::new(Orientation::Horizontal, 0);
        root.pack_start(&classic_slot, false, false, 0);
        root.pack_start(&body, true, true, 0);
        window.add(&root);

        let this = Rc::new_cyclic(|me| BrowserWindow {
            me: me.clone(),
            app: app.clone(),
            window,
            titlebar,
            back,
            forward,
            reload,
            entry,
            notebook,
            status,
            find_revealer,
            find_entry,
            ram_label,
            downloads,
            password_button,
            release_button,
            circuit_button,
            prompt_holder,
            suggestions,
            favorites_bar,
            favorites,
            favorites_scroll: favorites_scroll.clone(),
            favorites_more,
            favorites_overflow,
            favorite_buttons: RefCell::new(Vec::new()),
            favorite_entries: RefCell::new(Vec::new()),
            visible_favorites: Cell::new(0),
            overflow_loaded: Cell::new(0),
            overflow_pending: Cell::new(false),
            favorites_fit_pending: Cell::new(false),
            strip,
            tab_header,
            nav_header: header,
            top_slot,
            classic_slot,
            rail,
            rail_tools: tools,
            rail_toggle,
            rail_hidden: Cell::new(false),
            design: Cell::new(None),
            reload_stop: Cell::new(false),
            suggestion_timer: RefCell::new(None),
            suggestion_revision: Cell::new(0),
            dock: dock.clone(),
            dock_stack: dock_stack.clone(),
            dock_toggles,
            intercept: RefCell::new(None),
            intercept_route: RefCell::new(None),
            terminal_loaded: Cell::new(false),
            tabs_box,
            strip_scroll,
            sidebar,
            panel_holder,
            panel_stack,
            panel_toggles,
            bookmarks_panel,
            history_panel,
            mode_badge,
            tabs: RefCell::new(Vec::new()),
            closed: RefCell::new(Vec::new()),
            fullscreen: Cell::new(false),
            dragged_tab: Cell::new(None),
            view_stack,
            split_paned,
            split: RefCell::new(None),
            split_exit,
            reparenting: Cell::new(false),
            syncing_toggles: Cell::new(false),
            favorites_shelf: Cell::new(Shelf::Normal),
        });
        this.connect_ui(&find_prev, &find_next, &find_close);
        this.connect_panels(&clear_history, &open_folder);
        this.add_actions();
        let w = this.weak();
        this.rail_toggle.connect_clicked(move |_| with(&w, |w| {
            w.rail_hidden.set(!w.rail_hidden.get());
            w.layout_changed();
        }));
        this.window.show_all();
        chrome.show_all();
        this.strip.show_all();
        let w = this.weak();
        overflow_popover.connect_show(move |_| with(&w, |w| w.fill_favorites_overflow()));
        this.rebuild_favorites();
        this.apply_animation_speed(&app.config.borrow());
        let w = this.weak();
        this.window.connect_is_active_notify(move |win| with(&w, |w| w.titlebar.set_active(win.is_active())));
        let w = this.weak();
        this.split_exit.connect_clicked(move |_| with(&w, |w| w.exit_split()));
        let w = this.weak();
        this.favorites_scroll.connect_size_allocate(move |_, _| with(&w, |w| w.schedule_favorites_fit()));
        let w = this.weak();
        let targets = [gtk::TargetEntry::new(FAVORITE_TARGET, gtk::TargetFlags::SAME_APP, 0)];
        this.favorites_more.drag_dest_set(gtk::DestDefaults::ALL, &targets, gtk::gdk::DragAction::MOVE);
        this.favorites_more.connect_drag_data_received(move |_, _, _, _, data, _, _| {
            let source = String::from_utf8_lossy(&data.data()).to_string();
            with(&w, |w| {
                w.app.storage.move_bookmark(w.favorites_shelf.get(), &source, None);
                w.app.bookmarks_changed();
            });
        });
        this.layout_changed();
        this
    }

    fn weak(self: &Rc<Self>) -> Weak<Self> {
        Rc::downgrade(self)
    }

    fn connect_ui(self: &Rc<Self>, find_prev: &gtk::Button, find_next: &gtk::Button, find_close: &gtk::Button) {
        let w = self.weak();
        self.back.connect_clicked(move |_| with(&w, |w| w.with_page(|p| p.go_back())));
        let w = self.weak();
        self.forward.connect_clicked(move |_| with(&w, |w| w.with_page(|p| p.go_forward())));
        let w = self.weak();
        self.reload.connect_clicked(move |_| {
            with(&w, |w| w.with_page(|p| if p.is_loading() { p.stop() } else { p.reload(false) }))
        });

        let w = self.weak();
        self.entry.connect_activate(move |entry| {
            with(&w, |w| {
                w.cancel_suggestions();
                let uri = config::resolve_input_for(&entry.text(), &w.app.config.borrow(), w.current_mode());
                w.load_in_current(&uri);
            })
        });
        let w = self.weak();
        self.entry.connect_key_press_event(move |_, event| {
            if event.keyval() == gtk::gdk::keys::constants::Escape {
                with(&w, |w| {
                    w.update_toolbar();
                    w.with_page(|p| p.widget().grab_focus());
                });
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        let w = self.weak();
        self.entry.connect_changed(move |entry| {
            with(&w, |w| {
                w.schedule_suggestions(entry);
            })
        });
        let w = self.weak();
        if let Some(completion) = self.entry.completion() {
            completion.connect_match_selected(move |_, model, iter| {
                let url: String = model.value(iter, 1).get().unwrap_or_default();
                with(&w, |w| {
                    w.entry.set_text(&url);
                    w.load_in_current(&url);
                });
                glib::Propagation::Stop
            });
        }
        let w = self.weak();
        self.entry.connect_icon_press(move |_, position, _| {
            with(&w, |w| match position {
                gtk::EntryIconPosition::Primary => w.toggle_blocker_for_site(),
                _ => w.toggle_bookmark(),
            })
        });
        let w = self.weak();
        self.release_button.connect_clicked(move |button| with(&w, |w| crate::github::choose(w, button)));
        let w = self.weak();
        self.password_button.connect_clicked(move |button| {
            with(&w, |w| {
                w.password_clicked(button);
            })
        });

        let w = self.weak();
        self.circuit_button.connect_clicked(move |button| with(&w, |w| w.show_circuit(button)));

        let w = self.weak();
        self.notebook.connect_switch_page(move |_, child, _| {
            with(&w, |w| {
                if w.reparenting.get() {
                    return;
                }
                if let Some(tab) = w.tab_by_widget(child) {
                    w.cancel_suggestions();
                    if w.split.borrow().is_some() && !w.split_contains(tab.id) {
                        w.exit_split();
                    }
                    tab.last_active.set(Instant::now());
                    if tab.is_sleeping() {
                        w.wake(&tab);
                    }
                    for t in w.tabs.borrow().iter() {
                        t.set_active(t.id == tab.id);
                    }
                    let w2 = Rc::downgrade(w);
                    let t2 = Rc::downgrade(&tab);
                    glib::idle_add_local_once(move || {
                        with(&w2, |w| {
                            w.update_toolbar();
                            if let Some(t) = t2.upgrade() {
                                w.scroll_to_tab(&t);
                            }
                        })
                    });
                }
            })
        });

        // The notebook can switch pages before GTK has measured a newly
        // inserted tab. Recheck once the scroll range changes, not on user scroll.
        for adjustment in [self.strip_scroll.hadjustment(), self.strip_scroll.vadjustment()] {
            let w = self.weak();
            adjustment.connect_changed(move |_| {
                let w = w.clone();
                glib::idle_add_local_once(move || with(&w, |w| {
                    if let Some(tab) = w.current_tab() {
                        w.scroll_to_tab(&tab);
                    }
                }));
            });
        }
        let w = self.weak();
        self.strip_scroll.connect_scroll_event(move |scroll, event| {
            let delta = match event.direction() {
                gtk::gdk::ScrollDirection::Up | gtk::gdk::ScrollDirection::Left => -1.0,
                gtk::gdk::ScrollDirection::Down | gtk::gdk::ScrollDirection::Right => 1.0,
                gtk::gdk::ScrollDirection::Smooth => {
                    let (dx, dy) = event.delta();
                    if dx.abs() > dy.abs() { dx } else { dy }
                }
                _ => 0.0,
            };
            if w.upgrade().is_some_and(|w| w.design.get() == Some(Design::Side)) {
                return glib::Propagation::Proceed;
            }
            let adj = scroll.hadjustment();
            if adj.upper() - adj.page_size() > 1.0 {
                adj.set_value(adj.value() + delta * 60.0);
            } else if delta.abs() >= 1.0 {
                with(&w, |w| w.cycle_tab(if delta > 0.0 { 1 } else { -1 }));
            }
            glib::Propagation::Stop
        });

        let w = self.weak();
        self.find_entry.connect_search_changed(move |e| with(&w, |w| w.with_page(|p| p.find(&e.text(), false))));
        let w = self.weak();
        self.find_entry.connect_activate(move |e| with(&w, |w| w.with_page(|p| p.find(&e.text(), false))));
        let w = self.weak();
        self.find_entry.connect_stop_search(move |_| with(&w, |w| w.hide_find()));
        let w = self.weak();
        self.find_entry.connect_key_press_event(move |e, event| {
            let shift = event.state().contains(gtk::gdk::ModifierType::SHIFT_MASK);
            let enter = event.keyval() == gtk::gdk::keys::constants::Return;
            if shift && enter {
                with(&w, |w| w.with_page(|p| p.find(&e.text(), true)));
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        let w = self.weak();
        find_prev.connect_clicked(move |_| with(&w, |w| w.with_page(|p| p.find(&w.find_entry.text(), true))));
        let w = self.weak();
        find_next.connect_clicked(move |_| with(&w, |w| w.with_page(|p| p.find(&w.find_entry.text(), false))));
        let w = self.weak();
        find_close.connect_clicked(move |_| with(&w, |w| w.hide_find()));

        let w = self.weak();
        self.window.connect_window_state_event(move |_, event| {
            let full = event.new_window_state().contains(gtk::gdk::WindowState::FULLSCREEN);
            with(&w, |w| {
                w.fullscreen.set(full);
                w.layout_changed();
            });
            glib::Propagation::Proceed
        });

        let w = self.weak();
        self.window.connect_delete_event(move |_, _| {
            with(&w, |w| w.app.window_closing(w));
            glib::Propagation::Proceed
        });
    }

    fn connect_dock(self: &Rc<Self>) {
        for (name, toggle) in &self.dock_toggles {
            let w = self.weak();
            let name = name.clone();
            toggle.connect_toggled(move |toggle| {
                with(&w, |w| {
                    if w.syncing_toggles.get() {
                        return;
                    }
                    if toggle.is_active() {
                        w.show_tool(&name);
                    } else {
                        w.hide_dock();
                    }
                })
            });
        }
    }

    fn show_tool(self: &Rc<Self>, name: &str) {
        self.syncing_toggles.set(true);
        for (n, toggle) in &self.dock_toggles {
            toggle.set_active(n == name);
        }
        self.syncing_toggles.set(false);
        if name == "intercept" && self.intercept.borrow().is_none() {
            let app = self.app.clone();
            let toggle_weak = self.weak();
            let on_toggle: Rc<dyn Fn(bool)> = Rc::new(move |on| {
                for engine in app.engines() {
                    engine.set_intercepting(on);
                }
                if let Some(w) = toggle_weak.upgrade() {
                    for tab in w.tabs.borrow().iter() {
                        if let Some(page) = tab.page.borrow().as_ref() {
                            page.set_intercepting(on);
                        }
                    }
                }
            });
            let intercept = crate::intercept::Intercept::new(on_toggle);
            self.dock_stack.add_named(&intercept.root, "intercept");
            *self.intercept.borrow_mut() = Some(intercept);
            let weak = self.weak();
            let route: crate::engine::InterceptRoute = Rc::new(move |held| {
                if let Some(w) = weak.upgrade() {
                    if let Some(panel) = w.intercept.borrow().as_ref() {
                        if panel.is_intercepting() {
                            panel.push_held(held);
                            return;
                        }
                    }
                }
                held.forward();
            });
            *self.intercept_route.borrow_mut() = Some(route.clone());
            for engine in self.app.engines() {
                *engine.on_intercept.borrow_mut() = Some(route.clone());
            }
            for tab in self.tabs.borrow().iter() {
                if let Some(page) = tab.page.borrow().as_ref() {
                    page.set_intercept_route(route.clone());
                }
            }
        }
        if name == "terminal" && !self.terminal_loaded.get() {
            let term = crate::terminal::pane();
            self.dock_stack.add_named(&term, "terminal");
            term.show_all();
            self.terminal_loaded.set(true);
        }
        if name == "intercept" {
            for engine in self.app.engines() {
                engine.log_requests.set(true);
            }
            for tab in self.tabs.borrow().iter() {
                if let Some(page) = tab.page.borrow().as_ref() {
                    page.set_request_logging(true);
                }
            }
        } else {
            self.deactivate_intercept();
        }
        self.dock_stack.set_visible_child_name(name);
        if self.dock.allocated_width() < 2 {
            let total = self.window.allocated_width().max(900);
            if let Some(split) = self.dock.parent().and_then(|p| p.downcast::<gtk::Paned>().ok()) {
                split.set_position(total * 3 / 5);
            }
        }
        let opening = !self.dock.is_visible();
        self.dock.set_visible(true);
        self.dock.show();
        self.dock_stack.show();
        if let Some(child) = self.dock_stack.visible_child() {
            child.show();
        }
        if opening {
            self.fade_in(&self.dock);
        }
    }

    fn hide_dock(self: &Rc<Self>) {
        self.dock.hide();
        self.syncing_toggles.set(true);
        for (_, toggle) in &self.dock_toggles {
            toggle.set_active(false);
        }
        self.syncing_toggles.set(false);
        self.deactivate_intercept();
    }

    fn deactivate_intercept(&self) {
        if let Some(panel) = self.intercept.borrow().as_ref() {
            panel.shutdown();
        }
        for engine in self.app.engines() {
            engine.log_requests.set(false);
            engine.set_intercepting(false);
        }
        for tab in self.tabs.borrow().iter() {
            if let Some(page) = tab.page.borrow().as_ref() {
                page.set_request_logging(false);
                page.set_intercepting(false);
            }
        }
    }

    pub fn log_request(&self, rec: crate::intercept::RequestRecord) {
        if let Some(intercept) = self.intercept.borrow().as_ref() {
            intercept.log_request(rec);
        }
    }

    fn connect_panels(self: &Rc<Self>, clear_history: &gtk::Button, open_folder: &gtk::Button) {
        self.connect_dock();
        for (name, toggle) in &self.panel_toggles {
            let w = self.weak();
            let name = name.clone();
            toggle.connect_toggled(move |toggle| {
                with(&w, |w| {
                    if w.syncing_toggles.get() {
                        return;
                    }
                    if toggle.is_active() {
                        w.show_panel(&name);
                    } else {
                        w.hide_panel();
                    }
                })
            });
        }
        if let Some(search) = &self.bookmarks_panel.search {
            let w = self.weak();
            search.connect_search_changed(move |_| with(&w, |w| w.refresh_bookmarks_panel()));
        }
        if let Some(search) = &self.history_panel.search {
            let w = self.weak();
            search.connect_search_changed(move |_| with(&w, |w| w.refresh_history_panel()));
        }
        let w = self.weak();
        clear_history.connect_clicked(move |_| {
            with(&w, |w| {
                w.app.storage.clear_history();
                w.app.history_changed();
            })
        });
        let w = self.weak();
        open_folder.connect_clicked(move |_| {
            with(&w, |w| {
                let dir = w.app.config.borrow().download_dir();
                let uri = glib::filename_to_uri(&dir, None).map(|u| u.to_string()).unwrap_or_default();
                let _ = gio::AppInfo::launch_default_for_uri(&uri, None::<&gio::AppLaunchContext>);
            })
        });
    }

    fn add_actions(self: &Rc<Self>) {
        let actions: &[(&str, fn(&Rc<BrowserWindow>))] = &[
            ("new-tab", |w| {
                let mode = w.current_mode();
                w.open_tab_in(&w.app.homepage(mode), false, mode);
                w.focus_location();
            }),
            ("new-private-tab", |w| {
                w.open_mode_tab(Mode::Private);
            }),
            ("new-tor-tab", |w| {
                w.open_mode_tab(Mode::Tor);
            }),
            ("close-tab", |w| {
                if let Some(tab) = w.current_tab() {
                    w.close_tab(&tab);
                }
            }),
            ("reopen-tab", |w| w.reopen_closed_tab()),
            ("new-window", |w| {
                w.app.new_window(true);
            }),
            ("focus-location", |w| w.focus_location()),
            ("reload", |w| w.with_page(|p| p.reload(false))),
            ("reload-hard", |w| w.with_page(|p| p.reload(true))),
            ("back", |w| w.with_page(|p| p.go_back())),
            ("forward", |w| w.with_page(|p| p.go_forward())),
            ("next-tab", |w| w.cycle_tab(1)),
            ("prev-tab", |w| w.cycle_tab(-1)),
            ("move-tab-left", |w| w.move_current_tab(-1)),
            ("move-tab-right", |w| w.move_current_tab(1)),
            ("find", |w| w.show_find()),
            ("zoom-in", |w| w.zoom_by(0.1)),
            ("zoom-out", |w| w.zoom_by(-0.1)),
            ("zoom-reset", |w| {
                let z = w.app.config.borrow().default_zoom;
                w.with_page(|p| p.set_zoom(z));
            }),
            ("print", |w| w.with_page(|p| p.print(w.window.upcast_ref()))),
            ("inspector", |w| w.with_page(|p| p.show_inspector())),
            ("fullscreen", |w| {
                if w.fullscreen.get() {
                    w.window.unfullscreen();
                } else {
                    w.window.fullscreen();
                }
            }),
            ("sleep-tab", |w| {
                for tab in w.sleep_candidates() {
                    w.put_to_sleep(&tab);
                }
                for engine in w.app.engines() {
                    engine.release_memory();
                }
            }),
            ("switch-engine", |w| w.switch_engine()),
            ("downloads", |w| w.toggle_panel("downloads")),
            ("bookmark", |w| w.toggle_bookmark()),
            ("history", |w| w.toggle_panel("history")),
            ("bookmarks", |w| w.toggle_panel("bookmarks")),
            ("toggle-sidebar", |w| {
                w.app.set_layout_option(|c| c.show_sidebar = !c.show_sidebar);
            }),
            ("toggle-favorites", |w| {
                w.app.set_layout_option(|c| c.show_favorites = !c.show_favorites);
            }),
            ("settings", |w| {
                w.open_tab("poezi://settings", false);
            }),
            ("passwords", |w| {
                if w.current_mode() != Mode::Tor {
                    w.app.passwords.manager_window(w.window.upcast_ref());
                }
            }),
            ("about", |w| {
                w.open_tab("poezi://about", false);
            }),
        ];
        for (name, f) in actions {
            let action = gio::SimpleAction::new(name, None);
            let w = self.weak();
            let f = *f;
            action.connect_activate(move |_, _| with(&w, f));
            self.window.add_action(&action);
        }

        let select = gio::SimpleAction::new("select-tab", Some(glib::VariantTy::INT32));
        let w = self.weak();
        select.connect_activate(move |_, param| {
            let n = param.and_then(|p| p.get::<i32>()).unwrap_or(1);
            with(&w, |w| {
                let pages = w.notebook.n_pages() as i32;
                if pages == 0 {
                    return;
                }
                let index = if n >= 9 { pages - 1 } else { (n - 1).min(pages - 1) };
                w.notebook.set_current_page(Some(index as u32));
            })
        });
        self.window.add_action(&select);
    }

    fn new_tab_shell(self: &Rc<Self>, background: bool, mode: Mode) -> Rc<Tab> {
        let tab = Rc::new(Tab::new(self.app.next_tab_id(), mode));
        let position = self.notebook.current_page().map(|p| p + 1);
        let index = self.notebook.insert_page(&tab.container, None::<&gtk::Widget>, position);
        self.tabs_box.pack_start(&tab.label, false, false, 0);
        self.tabs_box.reorder_child(&tab.label, index as i32);

        let w = self.weak();
        let t = Rc::downgrade(&tab);
        tab.close_button.connect_clicked(move |_| {
            if let (Some(w), Some(t)) = (w.upgrade(), t.upgrade()) {
                w.close_tab(&t);
            }
        });
        let w = self.weak();
        let t = Rc::downgrade(&tab);
        tab.label.connect_button_press_event(move |_, event| {
            let (Some(w), Some(t)) = (w.upgrade(), t.upgrade()) else { return glib::Propagation::Proceed };
            match event.button() {
                1 => {
                    if w.split.borrow().is_some() && !w.split_contains(t.id) {
                        w.exit_split();
                    }
                    if let Some(n) = w.notebook.page_num(&t.container) {
                        w.notebook.set_current_page(Some(n));
                    }
                    glib::Propagation::Proceed
                }
                2 => {
                    w.close_tab(&t);
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
        let t = Rc::downgrade(&tab);
        tab.audio_button().connect_clicked(move |_| {
            if let Some(t) = t.upgrade() {
                if let Some(p) = t.page.borrow().as_ref() {
                    p.set_muted(!p.is_muted());
                }
                t.refresh_label();
            }
        });
        self.enable_tab_drag(&tab);
        if !background && !self.tabs.borrow().is_empty() {
            self.fade_in(&tab.label);
        }

        self.tabs.borrow_mut().push(tab.clone());
        if !background {
            self.notebook.set_current_page(Some(index));
        }
        tab
    }

    fn enable_tab_drag(self: &Rc<Self>, tab: &Rc<Tab>) {
        let targets = [gtk::TargetEntry::new(TAB_TARGET, gtk::TargetFlags::SAME_APP, 0)];
        tab.label.drag_source_set(gtk::gdk::ModifierType::BUTTON1_MASK, &targets, gtk::gdk::DragAction::MOVE);
        tab.label.drag_dest_set(gtk::DestDefaults::ALL, &targets, gtk::gdk::DragAction::MOVE);
        let w = self.weak();
        let id = tab.id;
        tab.label.connect_drag_begin(move |_, _| {
            with(&w, |w| {
                if w.split_contains(id) {
                    w.exit_split();
                }
                w.dragged_tab.set(Some(id));
            })
        });
        tab.label.connect_drag_data_get(move |_, _, data, _, _| {
            data.set(&data.target(), 8, id.to_string().as_bytes());
        });
        let w = self.weak();
        tab.label.connect_drag_end(move |_, _| with(&w, |w| w.dragged_tab.set(None)));
        let w = self.weak();
        let t = Rc::downgrade(tab);
        tab.label.connect_drag_data_received(move |label, _, x, y, _, _, _| {
            let (Some(w), Some(target)) = (w.upgrade(), t.upgrade()) else { return };
            let Some(source_id) = w.dragged_tab.get() else { return };
            if source_id == target.id {
                return;
            }
            let Some(source) = w.tabs.borrow().iter().find(|t| t.id == source_id).cloned() else { return };
            if target.mode != source.mode {
                return;
            }
            let (x, width) = if w.design.get() == Some(Design::Side) {
                (y, label.allocated_height().max(1))
            } else {
                (x, label.allocated_width().max(1))
            };
            if x > width / 4 && x < width * 3 / 4 {
                w.enter_split(&source, &target);
                return;
            }
            let Some(mut index) = w.notebook.page_num(&target.container) else { return };
            if x > width / 2 {
                index += 1;
            }
            let from = w.notebook.page_num(&source.container).unwrap_or(0);
            if from < index {
                index -= 1;
            }
            w.move_tab(&source, index);
        });
    }

    fn move_tab(&self, tab: &Rc<Tab>, index: u32) {
        self.notebook.reorder_child(&tab.container, Some(index));
        self.tabs_box.reorder_child(&tab.label, index as i32);
        self.app.session_changed();
    }

    fn tab_by_id(&self, id: u64) -> Option<Rc<Tab>> {
        self.tabs.borrow().iter().find(|t| t.id == id).cloned()
    }

    fn enter_split(self: &Rc<Self>, left: &Rc<Tab>, right: &Rc<Tab>) {
        if left.id == right.id {
            return;
        }
        self.exit_split();
        for tab in [left, right] {
            if tab.is_sleeping() {
                self.wake(tab);
            }
        }
        self.reparenting.set(true);
        for tab in [left, right] {
            if let Some(n) = self.notebook.page_num(&tab.container) {
                self.notebook.remove_page(Some(n));
            }
        }
        self.split_paned.pack1(&left.container, true, true);
        self.split_paned.pack2(&right.container, true, true);
        left.container.show();
        right.container.show();
        left.set_split(true);
        right.set_split(true);
        left.set_active(true);
        right.set_active(true);
        *self.split.borrow_mut() = Some((left.id, right.id));
        self.split_exit.show();
        self.view_stack.set_visible_child_name("split");
        let w = self.weak();
        glib::idle_add_local_once(move || {
            with(&w, |w| {
                let width = w.split_paned.allocated_width();
                if width > 2 {
                    w.split_paned.set_position(width / 2);
                }
            })
        });
        self.reparenting.set(false);
        self.update_toolbar();
    }

    pub fn exit_split(self: &Rc<Self>) {
        let Some((left_id, right_id)) = self.split.borrow_mut().take() else { return };
        self.reparenting.set(true);
        for id in [left_id, right_id] {
            if let Some(tab) = self.tab_by_id(id) {
                if tab.container.parent().as_ref() == Some(self.split_paned.upcast_ref::<gtk::Widget>()) {
                    self.split_paned.remove(&tab.container);
                }
                if self.notebook.page_num(&tab.container).is_none() {
                    self.notebook.append_page(&tab.container, None::<&gtk::Widget>);
                }
                tab.set_split(false);
            }
        }
        self.sync_notebook_order();
        self.split_exit.hide();
        self.view_stack.set_visible_child_name("normal");
        self.reparenting.set(false);
        if let Some(tab) = self.tab_by_id(left_id) {
            if let Some(n) = self.notebook.page_num(&tab.container) {
                self.notebook.set_current_page(Some(n));
            }
        }
    }

    fn sync_notebook_order(&self) {
        let mut index = 0u32;
        for tab in self.tabs.borrow().iter() {
            if self.notebook.page_num(&tab.container).is_some() {
                self.notebook.reorder_child(&tab.container, Some(index));
                index += 1;
            }
        }
    }

    fn split_contains(&self, id: u64) -> bool {
        matches!(*self.split.borrow(), Some((a, b)) if a == id || b == id)
    }

    fn move_current_tab(&self, delta: i32) {
        let Some(tab) = self.current_tab() else { return };
        let Some(current) = self.notebook.page_num(&tab.container) else { return };
        let pages = self.notebook.n_pages() as i32;
        let target = (current as i32 + delta).clamp(0, pages - 1) as u32;
        self.move_tab(&tab, target);
    }

    fn scroll_to_tab(&self, tab: &Rc<Tab>) {
        let alloc = tab.label.allocation();
        if self.design.get() == Some(Design::Side) {
            self.strip_scroll.vadjustment().clamp_page(alloc.y() as f64, (alloc.y() + alloc.height()) as f64);
        } else {
            self.strip_scroll.hadjustment().clamp_page(alloc.x() as f64, (alloc.x() + alloc.width()) as f64);
        }
    }

    fn connect_page(self: &Rc<Self>, tab: &Rc<Tab>, page: &dyn Page) {
        if self.dock.get_visible() && self.dock_stack.visible_child_name().as_deref() == Some("intercept") {
            page.set_request_logging(true);
            if let Some(route) = self.intercept_route.borrow().as_ref() {
                page.set_intercept_route(route.clone());
            }
            if let Some(panel) = self.intercept.borrow().as_ref() {
                page.set_intercepting(panel.is_intercepting());
            }
        }
        let w = self.weak();
        let t = Rc::downgrade(tab);
        let generation = tab.generation.get();
        page.set_event_sink(Rc::new(move |event| {
            if let (Some(w), Some(t)) = (w.upgrade(), t.upgrade()) {
                if t.generation.get() == generation {
                    w.on_page_event(&t, event);
                }
            }
        }));
        let z = self.app.config.borrow().default_zoom;
        page.set_zoom(z);
    }

    pub fn open_tab(self: &Rc<Self>, uri: &str, background: bool) -> Rc<Tab> {
        self.open_tab_in(uri, background, Mode::Normal)
    }

    pub fn open_tab_in(self: &Rc<Self>, uri: &str, background: bool, mode: Mode) -> Rc<Tab> {
        let engine = self.app.config.borrow().engine;
        self.open_tab_with(uri, background, engine, mode)
    }

    pub fn open_mode_tab(self: &Rc<Self>, mode: Mode) -> Rc<Tab> {
        if mode == Mode::Tor {
            self.app.tor.start(&self.app.config.borrow());
        }
        let tab = self.open_tab_in(&self.app.homepage(mode), false, mode);
        self.focus_location();
        tab
    }

    pub fn has_tab_mode(&self, mode: Mode) -> bool {
        self.tabs.borrow().iter().any(|t| t.mode == mode)
    }

    pub fn current_mode(&self) -> Mode {
        self.current_tab().map(|t| t.mode).unwrap_or(Mode::Normal)
    }

    pub fn open_tab_with(self: &Rc<Self>, uri: &str, background: bool, engine: EngineKind, mode: Mode) -> Rc<Tab> {
        let tab = self.new_tab_shell(background, mode);
        let page = self.app.create_page(engine, mode, uri);
        self.connect_page(&tab, page.as_ref());
        page.load_uri(uri);
        tab.attach(page);
        let active = self.current_tab().is_some_and(|t| t.id == tab.id);
        tab.set_active(active);
        // The notebook selected an empty container before we attached the view.
        // Give a foreground web page keyboard input, including HTML autofocus.
        if active && !background && crate::app::is_web_uri(uri) {
            self.with_page(|p| p.widget().grab_focus());
        }
        self.update_toolbar();
        tab
    }

    pub fn add_sleeping_tab(self: &Rc<Self>, snapshot: Snapshot) -> Rc<Tab> {
        let tab = self.new_tab_shell(true, Mode::Normal);
        *tab.snapshot.borrow_mut() = Some(snapshot);
        tab.label.style_context().add_class("sleeping");
        tab.refresh_label();
        self.show_placeholder(&tab);
        tab
    }

    pub fn tabs(&self) -> Vec<Rc<Tab>> {
        let tabs = self.tabs.borrow();
        let mut ordered: Vec<Rc<Tab>> = tabs.clone();
        ordered.sort_by_cached_key(|t| self.notebook.page_num(&t.container).unwrap_or(u32::MAX));
        ordered
    }

    pub fn current_tab(&self) -> Option<Rc<Tab>> {
        if let Some((left, _)) = *self.split.borrow() {
            return self.tab_by_id(left);
        }
        let n = self.notebook.current_page()?;
        let widget = self.notebook.nth_page(Some(n))?;
        self.tab_by_widget(&widget)
    }

    fn tab_by_widget(&self, widget: &gtk::Widget) -> Option<Rc<Tab>> {
        self.tabs.borrow().iter().find(|t| t.container.upcast_ref::<gtk::Widget>() == widget).cloned()
    }

    pub fn close_pages(&self) {
        for tab in self.tabs() {
            if let Some(page) = tab.detach() {
                page.close();
            }
        }
    }

    pub fn close_tab(self: &Rc<Self>, tab: &Rc<Tab>) {
        if self.split_contains(tab.id) {
            self.exit_split();
        }
        let uri = tab.uri();
        if tab.mode == Mode::Normal && !uri.is_empty() {
            let snapshot = match tab.page.borrow().as_ref() {
                Some(p) => Snapshot { uri, title: tab.title(), engine: p.engine(), state: p.save_state() },
                None => tab.snapshot.borrow().clone().unwrap_or(Snapshot { uri, title: String::new(), engine: EngineKind::Webkit, state: None }),
            };
            let mut closed = self.closed.borrow_mut();
            closed.push(snapshot);
            if closed.len() > 25 {
                closed.remove(0);
            }
        }
        if self.tabs.borrow().len() == 1 {
            self.open_tab(&self.app.homepage(Mode::Normal), false);
        }
        if let Some(page) = tab.detach() {
            page.close();
        }
        self.tabs.borrow_mut().retain(|t| t.id != tab.id);
        self.tabs_box.remove(&tab.label);
        if let Some(n) = self.notebook.page_num(&tab.container) {
            self.notebook.remove_page(Some(n));
        }
        self.app.session_changed();
        if tab.mode != Mode::Normal {
            self.app.forget_unused_modes();
        }
    }

    fn reopen_closed_tab(self: &Rc<Self>) {
        let Some(snapshot) = self.closed.borrow_mut().pop() else { return };
        let tab = self.add_sleeping_tab(snapshot);
        if let Some(n) = self.notebook.page_num(&tab.container) {
            self.notebook.set_current_page(Some(n));
        }
    }

    pub fn wake(self: &Rc<Self>, tab: &Rc<Tab>) {
        let Some(snapshot) = tab.snapshot.borrow_mut().take() else { return };
        for child in tab.container.children() {
            tab.container.remove(&child);
        }
        let engine = if snapshot.engine.available() { snapshot.engine } else { EngineKind::Webkit };
        let page = self.app.create_page(engine, tab.mode, &snapshot.uri);
        self.connect_page(tab, page.as_ref());
        let restored = snapshot.state.as_deref().is_some_and(|state| page.restore_state(state));
        if !restored {
            page.load_uri(&snapshot.uri);
        }
        tab.attach(page);
        tab.last_active.set(Instant::now());
    }

    fn show_placeholder(self: &Rc<Self>, tab: &Rc<Tab>) {
        self.show_placeholder_text(tab, "Dieser Tab schläft, um Arbeitsspeicher zu sparen.", "Aufwecken");
    }

    fn show_placeholder_text(self: &Rc<Self>, tab: &Rc<Tab>, text: &str, button_label: &str) {
        for child in tab.container.children() {
            tab.container.remove(&child);
        }
        let label = gtk::Label::new(Some(text));
        label.set_justify(gtk::Justification::Center);
        label.set_line_wrap(true);
        label.set_max_width_chars(60);
        label.style_context().add_class("dim-label");
        let button = gtk::Button::with_label(button_label);
        button.set_halign(Align::Center);
        let w = self.weak();
        let t = Rc::downgrade(tab);
        button.connect_clicked(move |_| {
            if let (Some(w), Some(t)) = (w.upgrade(), t.upgrade()) {
                w.wake(&t);
                w.update_toolbar();
            }
        });
        let bx = gtk::Box::new(Orientation::Vertical, 12);
        bx.set_valign(Align::Center);
        bx.set_vexpand(true);
        bx.pack_start(&label, false, false, 0);
        bx.pack_start(&button, false, false, 0);
        bx.show_all();
        self.fade_in(&bx);
        tab.container.pack_start(&bx, true, true, 0);
    }

    pub fn sleep_candidates(&self) -> Vec<Rc<Tab>> {
        let current = self.current_tab().map(|t| t.id);
        let tabs = self.tabs.borrow();
        let mut linked = std::collections::HashSet::new();
        for tab in tabs.iter() {
            if let Some(opener) = tab.opener.borrow().upgrade() {
                linked.insert(tab.id);
                linked.insert(opener.id);
            }
        }
        tabs.iter()
            .filter(|t| Some(t.id) != current && !self.split_contains(t.id) && !linked.contains(&t.id))
            .filter(|t| t.page.borrow().as_ref().is_some_and(|p| !p.is_playing_audio() && !p.is_loading() && !p.sending_data()))
            .cloned()
            .collect()
    }

    pub fn put_to_sleep(self: &Rc<Self>, tab: &Rc<Tab>) {
        if tab.sleep() {
            self.show_placeholder(tab);
        }
    }

    pub fn sleep_idle_tabs(self: &Rc<Self>, minutes: u32) {
        let limit = std::time::Duration::from_secs(minutes as u64 * 60);
        for tab in self.sleep_candidates() {
            if tab.last_active.get().elapsed() >= limit {
                self.put_to_sleep(&tab);
            }
        }
    }

    pub fn reload_tabs_starting_with(&self, prefix: &str) {
        for tab in self.tabs.borrow().iter() {
            if let Some(page) = tab.page.borrow().as_ref() {
                if page.uri().is_some_and(|u| u.starts_with(prefix)) {
                    page.reload(false);
                }
            }
        }
    }

    fn cycle_tab(&self, delta: i32) {
        let pages = self.notebook.n_pages() as i32;
        if pages == 0 {
            return;
        }
        let current = self.notebook.current_page().unwrap_or(0) as i32;
        self.notebook.set_current_page(Some(((current + delta).rem_euclid(pages)) as u32));
    }

    fn password_clicked(self: &Rc<Self>, button: &gtk::Button) {
        let Some(tab) = self.current_tab() else { return };
        if tab.mode == Mode::Tor { return; }
        let uri = tab.uri();
        let target = tab.page.borrow().as_ref().and_then(|page| page.password_target());
        if let Ok(mut url) = url::Url::parse(&uri) {
            if url.scheme() == "http" && url.host().is_some()
                && url.username().is_empty() && url.password().is_none() {
                if url.set_scheme("https").is_err() { return; }
                let origin = url.origin().ascii_serialization();
                let prompt = format!("Die Seite verwendet HTTP. {origin} in einem neuen Tab öffnen? Dort den Schlüssel erneut anklicken.");
                let weak = self.weak();
                self.show_prompt(&prompt, "HTTPS öffnen", "Abbrechen", move |yes| {
                    let Some(w) = weak.upgrade() else { return };
                    if yes && w.current_tab().is_some_and(|t| t.id == tab.id && t.uri() == uri) {
                        w.open_tab_with(url.as_str(), false, tab.engine().unwrap_or_default(), tab.mode);
                    }
                });
                return;
            }
        }
        self.app.passwords.button_clicked(self.window.upcast_ref(), button, target, tab.mode);
    }

    fn switch_engine(self: &Rc<Self>) {
        let Some(tab) = self.current_tab() else { return };
        let Some(current) = tab.engine() else { return };
        let other = match current {
            EngineKind::Webkit => EngineKind::Chromium,
            EngineKind::Chromium => EngineKind::Webkit,
        };
        let uri = tab.uri();
        if !other.available() || tab.mode.is_private() || !crate::app::is_web_uri(&uri) {
            let dialog = gtk::MessageDialog::new(
                Some(&self.window),
                gtk::DialogFlags::MODAL,
                gtk::MessageType::Info,
                gtk::ButtonsType::Ok,
                if tab.mode.is_private() {
                    "Private und Tor-Tabs verwenden immer WebKit."
                } else if !other.available() {
                    "Diese Version von PoeziBrowse enthält kein Chromium."
                } else {
                    "Öffne zuerst eine Webseite. Interne Seiten verwenden WebKit."
                },
            );
            dialog.connect_response(|d, _| d.close());
            dialog.show_all();
            return;
        }
        // The engines have separate storage. Keep the original form and history.
        self.open_tab_with(&uri, false, other, tab.mode);
    }

    fn on_page_event(self: &Rc<Self>, tab: &Rc<Tab>, event: PageEvent) {
        let is_current = self.current_tab().is_some_and(|t| t.id == tab.id);
        if matches!(event, PageEvent::UriChanged | PageEvent::TitleChanged | PageEvent::LoadFinished) {
            if let Some(page) = tab.page.borrow().as_ref() {
                if let Some(uri) = page.uri().filter(|u| !u.is_empty()) {
                    *tab.last_uri.borrow_mut() = uri;
                }
                if let Some(title) = page.title() {
                    *tab.last_title.borrow_mut() = title;
                }
            }
        }
        match event {
            PageEvent::TitleChanged | PageEvent::FaviconChanged | PageEvent::AudioChanged => {
                tab.refresh_label();
                if is_current {
                    self.update_title();
                }
            }
            PageEvent::LoadingChanged => {
                tab.refresh_label();
                if is_current {
                    self.update_toolbar();
                }
            }
            PageEvent::UriChanged | PageEvent::NavigationStateChanged => {
                if is_current {
                    self.update_toolbar();
                }
            }
            PageEvent::Progress(p) => {
                if is_current {
                    self.entry.set_progress_fraction(if p >= 1.0 { 0.0 } else { p });
                }
            }
            PageEvent::LoadFinished => {
                if is_current {
                    self.entry.set_progress_fraction(0.0);
                }
                if tab.mode == Mode::Normal {
                    if let Some(page) = tab.page.borrow().as_ref() {
                        self.app.page_visited(&page.uri().unwrap_or_default(), &page.title().unwrap_or_default());
                    }
                }
                self.app.session_changed();
            }
            PageEvent::HoverLink(link) => match link {
                Some(link) if is_current => {
                    self.status.set_text(&link);
                    self.status.show();
                }
                _ => self.status.hide(),
            },
            PageEvent::OpenInNewTab(uri, background) => {
                let engine = if tab.uri().starts_with("poezi://") {
                    self.app.config.borrow().engine
                } else {
                    tab.engine().unwrap_or_default()
                };
                self.open_tab_with(&uri, background, engine, tab.mode);
            }
            PageEvent::InternalNavigation(uri, decision) => {
                use webkit2gtk::PolicyDecisionExt;
                if !self.use_chromium_from_internal(tab, &uri) {
                    decision.use_();
                    return;
                }
                decision.ignore();
                // Finish the WebKit policy callback before removing its widget.
                let (w, t) = (self.weak(), Rc::downgrade(tab));
                let generation = tab.generation.get();
                glib::idle_add_local_once(move || {
                    if let (Some(w), Some(t)) = (w.upgrade(), t.upgrade()) {
                        if t.generation.get() == generation && t.uri().starts_with("poezi://") {
                            w.load_in_tab(&t, &uri);
                        }
                    }
                });
            }
            PageEvent::Popup(page) => {
                let new_tab = self.new_tab_shell(false, tab.mode);
                new_tab.opener.replace(Rc::downgrade(tab));
                self.connect_page(&new_tab, page.as_ref());
                new_tab.attach(page);
                new_tab.set_active(true);
                if self.current_tab().is_some_and(|t| t.id == new_tab.id) {
                    self.with_page(|p| p.widget().grab_focus());
                }
                self.update_toolbar();
            }
            PageEvent::Fullscreen(full) => {
                if full {
                    self.window.fullscreen();
                } else {
                    self.window.unfullscreen();
                }
            }
            PageEvent::Request(rec) => {
                self.log_request(rec);
            }
            PageEvent::Blocked(uri) => {
                if is_current {
                    let host = config::host_of(&uri).unwrap_or_default();
                    let w = Rc::downgrade(self);
                    let t = Rc::downgrade(tab);
                    self.show_prompt(
                        &format!("{host} wurde blockiert. Nur öffnen, wenn du der Seite wirklich vertraust – die Ausnahme gilt bis zum Beenden."),
                        "Trotzdem öffnen",
                        "Nicht öffnen",
                        move |yes| {
                            if !yes {
                                return;
                            }
                            if let (Some(w), Some(t)) = (w.upgrade(), t.upgrade()) {
                                w.app.allow_blocked_host(&host);
                                if let Some(page) = t.page.borrow().as_ref() {
                                    page.load_uri(&uri);
                                }
                            }
                        },
                    );
                }
            }
            PageEvent::Crashed(reason) => {
                let w = Rc::downgrade(self);
                let t = Rc::downgrade(tab);
                let generation = tab.generation.get();
                glib::idle_add_local_once(move || {
                    if let (Some(w), Some(t)) = (w.upgrade(), t.upgrade()) {
                        if t.generation.get() == generation {
                            w.handle_crash(&t, reason);
                        }
                    }
                });
            }
            PageEvent::CloseRequested => {
                // Script-created popups can close themselves. Keep user tabs open.
                let user_tab = tab.opener.borrow().upgrade().is_none();
                if user_tab && tab.engine() == Some(EngineKind::Webkit) { return; }
                let w = Rc::downgrade(self);
                let t = Rc::downgrade(tab);
                let generation = tab.generation.get();
                glib::idle_add_local_once(move || {
                    if let (Some(w), Some(t)) = (w.upgrade(), t.upgrade()) {
                        if t.generation.get() == generation && w.tabs.borrow().iter().any(|x| x.id == t.id) {
                            if user_tab {
                                // CEF has already closed the web view. Keep the address and a manual reload.
                                if let Some(page) = t.detach() {
                                    *t.snapshot.borrow_mut() = Some(Snapshot {
                                        uri: page.uri().filter(|s| !s.is_empty()).unwrap_or_else(|| t.last_uri.borrow().clone()),
                                        title: t.last_title.borrow().clone(), engine: page.engine(), state: None,
                                    });
                                    w.show_placeholder_text(&t, "Die Seite wurde geschlossen.", "Neu laden");
                                    t.refresh_label();
                                    w.update_toolbar();
                                }
                            } else {
                                w.close_tab(&t);
                            }
                        }
                    }
                });
            }
        }
    }

    fn handle_crash(self: &Rc<Self>, tab: &Rc<Tab>, reason: String) {
        let is_current = self.current_tab().is_some_and(|t| t.id == tab.id);
        let Some(page) = tab.detach() else { return };
        let uri = page.uri().filter(|u| !u.is_empty()).unwrap_or_else(|| tab.last_uri.borrow().clone());
        if tab.mode == Mode::Normal {
            crate::system::log_crash(&uri, &reason, page.engine());
        }
        *tab.snapshot.borrow_mut() = Some(Snapshot {
            uri,
            title: page.title().unwrap_or_else(|| tab.last_title.borrow().clone()),
            engine: page.engine(),
            state: page.save_state(),
        });
        page.close();
        drop(page);
        let again = tab.crashed_at.get().is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(60));
        tab.crashed_at.set(Some(Instant::now()));
        tab.label.style_context().add_class("sleeping");
        if is_current && !again {
            let w = Rc::downgrade(self);
            let t = Rc::downgrade(tab);
            glib::idle_add_local_once(move || {
                if let (Some(w), Some(t)) = (w.upgrade(), t.upgrade()) {
                    w.wake(&t);
                    w.update_toolbar();
                }
            });
        } else if again {
            self.show_placeholder_text(
                tab,
                &format!(
                    "Diese Seite ist wiederholt abgestürzt ({reason}).\n\n„poezibrowse --diagnose“ im Terminal zeigt mögliche Ursachen, zum Beispiel fehlende Video-Plugins."
                ),
                "Erneut versuchen",
            );
        } else {
            self.show_placeholder_text(tab, &format!("Diese Seite ist abgestürzt ({reason})."), "Neu laden");
        }
        tab.refresh_label();
    }

    fn with_page(&self, f: impl FnOnce(&dyn Page)) {
        if let Some(tab) = self.current_tab() {
            if let Some(page) = tab.page.borrow().as_ref() {
                f(page.as_ref());
            }
        }
    }

    pub fn load_in_current(self: &Rc<Self>, uri: &str) {
        match self.current_tab() {
            Some(tab) => self.load_in_tab(&tab, uri),
            None => {
                self.open_tab(uri, false);
            }
        }
    }

    fn use_chromium_from_internal(&self, tab: &Tab, uri: &str) -> bool {
        EngineKind::Chromium.available()
            && from_internal_to_chromium(tab.mode, self.app.config.borrow().engine, &tab.uri(), uri)
    }

    fn load_in_tab(self: &Rc<Self>, tab: &Rc<Tab>, uri: &str) {
        let engine = if self.use_chromium_from_internal(tab, uri) {
            Some(EngineKind::Chromium)
        } else if uri.starts_with("poezi://") && tab.engine() == Some(EngineKind::Chromium) {
            Some(EngineKind::Webkit)
        } else {
            None
        };
        if let Some(engine) = engine {
            let page = self.app.create_page(engine, tab.mode, uri);
            if let Some(old) = tab.detach() {
                old.close();
            }
            tab.snapshot.borrow_mut().take();
            for child in tab.container.children() {
                tab.container.remove(&child);
            }
            self.connect_page(tab, page.as_ref());
            tab.attach(page);
        } else if tab.is_sleeping() {
            self.wake(tab);
        }
        if let Some(page) = tab.page.borrow().as_ref() {
            page.load_uri(uri);
            if self.current_tab().is_some_and(|current| current.id == tab.id) {
                page.widget().grab_focus();
            }
        }
    }

    pub fn window_is_active(&self) -> bool {
        self.window.is_active()
    }

    pub fn apply_animation_speed(&self, config: &crate::config::Config) {
        let ms = config.motion_ms();
        self.find_revealer.set_transition_duration(ms);
        self.view_stack.set_transition_duration(ms);
        self.panel_stack.set_transition_duration(ms);
        self.dock_stack.set_transition_duration(ms);
    }

    pub fn update_toolbar(&self) {
        let tab = self.current_tab();
        let page_ref = tab.as_ref().map(|t| t.page.borrow());
        let page = page_ref.as_ref().and_then(|p| p.as_ref());
        self.back.set_sensitive(page.is_some_and(|p| p.can_go_back()));
        self.forward.set_sensitive(page.is_some_and(|p| p.can_go_forward()));
        let loading = page.is_some_and(|p| p.is_loading());
        if self.reload_stop.replace(loading) != loading {
            self.reload.set_image(Some(&gtk::Image::from_icon_name(
            Some(if loading { "process-stop-symbolic" } else { "view-refresh-symbolic" }),
            gtk::IconSize::Button,
        )));
            self.reload.set_tooltip_text(Some(if loading { "Laden abbrechen" } else { "Neu laden (Strg+R)" }));
        }
        if !loading {
            self.entry.set_progress_fraction(0.0);
        }
        let uri = tab.as_ref().map(|t| t.uri()).unwrap_or_default();
        self.update_entry_icons(&uri);
        self.update_mode_look(tab.as_ref().map(|t| t.mode).unwrap_or(Mode::Normal));
        self.update_password_button();
        if !self.entry.has_focus() {
            let shown = if uri.starts_with("poezi://start") || uri.starts_with("poezi://tor") { "" } else { uri.as_str() };
            if self.entry.text().as_str() != shown {
                self.entry.set_text(shown);
            }
        }
        drop(page_ref);
        self.update_title();
    }

    fn update_entry_icons(&self, uri: &str) {
        self.release_button.set_visible(self.current_mode() == Mode::Normal && crate::github::repo(uri).is_some());
        let web = uri.starts_with("http://") || uri.starts_with("https://");
        let (star, star_tip) = if !web {
            (None, None)
        } else if self.app.storage.is_bookmarked(self.current_mode().into(), uri) {
            (Some("starred-symbolic"), Some("Aus den Favoriten entfernen (Strg+D)"))
        } else {
            (Some("non-starred-symbolic"), Some("Zu den Favoriten hinzufügen (Strg+D)"))
        };
        self.entry.set_icon_from_icon_name(gtk::EntryIconPosition::Secondary, star);
        self.entry.set_icon_tooltip_text(gtk::EntryIconPosition::Secondary, star_tip);

        let host = config::host_of(uri).unwrap_or_default();
        let blocker_on = self.app.blocker_rules().is_some()
            && self.current_tab().and_then(|t| t.engine()) == Some(EngineKind::Webkit);
        let (shield, shield_tip) = if !web || !blocker_on {
            (None, None)
        } else if self.app.config.borrow().is_allowlisted(&host) {
            (Some("security-low-symbolic"), Some(format!("Blocker ist auf {host} aus – klicken zum Einschalten")))
        } else {
            (Some("security-high-symbolic"), Some(format!("Werbung und Tracker werden blockiert – klicken, um den Blocker auf {host} auszuschalten")))
        };
        self.entry.set_icon_from_icon_name(gtk::EntryIconPosition::Primary, shield);
        self.entry.set_icon_tooltip_text(gtk::EntryIconPosition::Primary, shield_tip.as_deref());
    }

    fn toggle_bookmark(&self) {
        let Some(tab) = self.current_tab() else { return };
        let uri = tab.uri();
        if !(uri.starts_with("http://") || uri.starts_with("https://")) {
            return;
        }
        let shelf = Shelf::from(tab.mode);
        if self.app.storage.is_bookmarked(shelf, &uri) {
            self.app.storage.remove_bookmark(shelf, &uri);
        } else {
            self.app.storage.add_bookmark(shelf, &uri, &tab.title());
        }
        self.app.bookmarks_changed();
    }

    fn toggle_blocker_for_site(&self) {
        let Some(tab) = self.current_tab() else { return };
        let uri = tab.uri();
        let Some(host) = config::host_of(&uri) else { return };
        let host = host.trim_start_matches("www.").to_string();
        {
            let mut config = self.app.config.borrow_mut();
            if config.is_allowlisted(&host) {
                config.block_allowlist.retain(|h| !(host == *h || host.ends_with(&format!(".{h}"))));
            } else {
                config.block_allowlist.push(host);
            }
            config.save();
        }
        for engine in self.app.engines() {
            engine.refresh_filters();
        }
        self.update_entry_icons(&uri);
        self.with_page(|p| p.reload(false));
    }

    fn cancel_suggestions(&self) {
        if let Some(id) = self.suggestion_timer.borrow_mut().take() {
            id.remove();
        }
        self.suggestion_revision.set(self.suggestion_revision.get().wrapping_add(1));
        self.suggestions.clear();
    }

    fn schedule_suggestions(self: &Rc<Self>, entry: &gtk::Entry) {
        self.cancel_suggestions();
        if !entry.has_focus() || !self.app.config.borrow().address_suggestions {
            return;
        }
        let query = entry.text().trim().to_owned();
        if query.is_empty() { return; }
        let revision = self.suggestion_revision.get();
        let mode = self.current_mode();
        let w = self.weak();
        let timer = glib::timeout_add_local_once(std::time::Duration::from_millis(65), move || {
            let Some(win) = w.upgrade() else { return };
            win.suggestion_timer.borrow_mut().take();
            if !win.entry.has_focus() || win.current_mode() != mode { return; }
            let Some(path) = win.app.storage.reader_path() else {
                win.show_suggestions(win.app.storage.suggest(&query, 8, mode.into()));
                return;
            };
            // Search a read-only connection off the GTK loop. A tab change,
            // another keystroke or an accepted URL invalidates outstanding work.
            glib::MainContext::default().spawn_local(async move {
                let hits = gio::spawn_blocking(move || {
                    crate::storage::Storage::read_suggestions(&path, &query, mode.into())
                }).await;
                let (Some(win), Ok(hits)) = (w.upgrade(), hits) else { return };
                if win.suggestion_revision.get() == revision && win.entry.has_focus()
                    && win.current_mode() == mode && win.app.config.borrow().address_suggestions {
                    win.show_suggestions(hits);
                }
            });
        });
        self.suggestion_timer.replace(Some(timer));
    }

    fn show_suggestions(&self, hits: Vec<crate::storage::Entry>) {
        for e in hits {
            let title = if e.title.is_empty() { e.url.clone() } else { e.title.clone() };
            let markup = format!(
                "{}  <span alpha=\"60%\" size=\"small\">{}</span>",
                glib::markup_escape_text(&title),
                glib::markup_escape_text(&e.url)
            );
            self.suggestions.insert_with_values(None, &[(0, &markup), (1, &e.url)]);
        }
        if let Some(completion) = self.entry.completion() {
            completion.complete();
        }
    }

    fn update_title(&self) {
        let title = self.current_tab().map(|t| t.title()).unwrap_or_default();
        let suffix = match self.current_mode() {
            Mode::Normal => "PoeziBrowse",
            Mode::Private => "PoeziBrowse (privat)",
            Mode::Tor => "PoeziBrowse (Tor)",
        };
        self.window.set_title(&if title.is_empty() { suffix.to_string() } else { format!("{title} – {suffix}") });
    }

    fn focus_location(&self) {
        self.entry.grab_focus();
    }

    fn zoom_by(&self, delta: f64) {
        self.with_page(|p| p.set_zoom((p.zoom() + delta).clamp(0.3, 5.0)));
    }

    fn show_find(&self) {
        self.find_revealer.set_reveal_child(true);
        self.find_entry.grab_focus();
    }

    fn hide_find(&self) {
        self.find_revealer.set_reveal_child(false);
        self.with_page(|p| {
            p.find("", false);
            p.widget().grab_focus();
        });
    }

    pub fn select_page(&self, n: u32) {
        self.notebook.set_current_page(Some(n));
    }

    pub fn show_downloads(self: &Rc<Self>) {
        self.show_panel("downloads");
    }

    fn toggle_panel(self: &Rc<Self>, name: &str) {
        let open = self.panel_holder.is_visible() && self.panel_stack.visible_child_name().as_deref() == Some(name);
        if open {
            self.hide_panel();
        } else {
            self.show_panel(name);
        }
    }

    fn show_panel(self: &Rc<Self>, name: &str) {
        if self.current_mode() == Mode::Tor && name == "history" {
            self.hide_panel();
            return;
        }
        match name {
            "bookmarks" => self.refresh_bookmarks_panel(),
            "history" => self.refresh_history_panel(),
            _ => {}
        }
        self.panel_stack.set_visible_child_name(name);
        self.panel_holder.show();
        self.fade_in(&self.panel_holder);
        self.sync_toggles(Some(name));
    }

    fn hide_panel(&self) {
        self.panel_holder.hide();
        self.sync_toggles(None);
    }

    fn sync_toggles(&self, active: Option<&str>) {
        self.syncing_toggles.set(true);
        for (name, toggle) in &self.panel_toggles {
            toggle.set_active(Some(name.as_str()) == active);
        }
        self.syncing_toggles.set(false);
    }

    fn open_from_panel(self: &Rc<Self>, url: &str, event: &gtk::gdk::EventButton) {
        let new_tab = event.button() == 2 || event.state().contains(gtk::gdk::ModifierType::CONTROL_MASK);
        if new_tab {
            self.open_tab_in(url, true, self.current_mode());
        } else {
            self.load_in_current(url);
        }
    }

    pub fn refresh_bookmarks_panel(self: &Rc<Self>) {
        let search = self.bookmarks_panel.search.as_ref().map(|s| s.text().to_lowercase()).unwrap_or_default();
        let shelf = Shelf::from(self.current_mode());
        let entries = self.app.storage.bookmarks(shelf).into_iter().rev().filter(move |e| {
            search.is_empty() || e.title.to_lowercase().contains(&search) || e.url.to_lowercase().contains(&search)
        });
        let window = self.weak();
        self.bookmarks_panel.replace_rows(entries.map(move |e| {
            let row = sidebar::entry_row(&e.title, &e.url, None);
            let w = window.clone();
            let url = e.url.clone();
            row.open.connect_button_press_event(move |_, event| {
                with(&w, |w| w.open_from_panel(&url, event));
                glib::Propagation::Stop
            });
            let w = window.clone();
            let url = e.url.clone();
            row.open.connect_button_release_event(move |_, event| {
                if event.button() == 3 {
                    with(&w, |w| w.rename_favorite(shelf, &url));
                }
                glib::Propagation::Proceed
            });
            row.open.set_tooltip_text(Some(&format!("{}\nRechtsklick: umbenennen", e.url)));
            let w = window.clone();
            row.remove.connect_clicked(move |_| {
                with(&w, |w| {
                    w.app.storage.remove_bookmark(shelf, &e.url);
                    w.app.bookmarks_changed();
                })
            });
            row.row
        }));
    }

    pub fn refresh_history_panel(self: &Rc<Self>) {
        let search = self.history_panel.search.as_ref().map(|s| s.text().to_string()).unwrap_or_default();
        let entries = self.app.storage.history(&search, 300);
        let window = self.weak();
        self.history_panel.replace_rows(entries.into_iter().map(move |e| {
            let when = glib::DateTime::from_unix_local(e.time)
                .ok()
                .and_then(|d| d.format("%d.%m. %H:%M").ok())
                .map(|s| s.to_string());
            let row = sidebar::entry_row(&e.title, &e.url, when.as_deref());
            let w = window.clone();
            let url = e.url.clone();
            row.open.connect_button_press_event(move |_, event| {
                with(&w, |w| w.open_from_panel(&url, event));
                glib::Propagation::Stop
            });
            let w = window.clone();
            row.remove.connect_clicked(move |_| {
                with(&w, |w| {
                    w.app.storage.delete_history_entry(&e.url);
                    w.app.history_changed();
                })
            });
            row.row
        }));
    }

    pub fn history_changed(self: &Rc<Self>) {
        if self.panel_holder.is_visible() && self.panel_stack.visible_child_name().as_deref() == Some("history") {
            self.refresh_history_panel();
        }
    }

    pub fn bookmarks_changed(self: &Rc<Self>) {
        self.rebuild_favorites();
        if self.panel_holder.is_visible() && self.panel_stack.visible_child_name().as_deref() == Some("bookmarks") {
            self.refresh_bookmarks_panel();
        }
        let uri = self.current_tab().map(|t| t.uri()).unwrap_or_default();
        self.update_entry_icons(&uri);
    }

    fn rebuild_favorites(self: &Rc<Self>) {
        for child in self.favorites.children() {
            self.favorites.remove(&child);
        }
        self.favorite_buttons.borrow_mut().clear();
        let shelf = Shelf::from(self.current_mode());
        self.favorites_shelf.set(shelf);
        self.visible_favorites.set(0);
        self.clear_overflow();
        self.favorites_more.hide();
        self.favorite_entries.borrow_mut().clear();
        if !self.app.config.borrow().show_favorites {
            return;
        }
        let bookmarks = self.app.storage.bookmarks(shelf);
        if bookmarks.is_empty() {
            let hint = gtk::Label::new(Some(if shelf == Shelf::Tor {
                "Tor-Favoriten hinzufügen: im Tor-Tab auf den ☆ klicken oder Strg+D drücken"
            } else {
                "Favoriten hinzufügen: auf den ☆ in der Adressleiste klicken oder Strg+D drücken"
            }));
            hint.style_context().add_class("favorites-hint");
            self.favorites.pack_start(&hint, false, false, 6);
        }
        self.favorite_entries.replace(bookmarks.into_iter().rev().collect());
        self.favorites.show_all();
        self.schedule_favorites_fit();
    }

    fn favorite_button(self: &Rc<Self>, e: &crate::storage::Entry, favicons: Option<&webkit2gtk::FaviconDatabase>, in_menu: bool) -> gtk::Button {
        let button = gtk::Button::new();
        button.set_relief(gtk::ReliefStyle::None);
        button.style_context().add_class("favorite");
        button.set_tooltip_text(Some(&format!("{}\n{}\nZum Ordnen ziehen", e.title, e.url)));
        let bx = gtk::Box::new(Orientation::Horizontal, 6);
        let icon = gtk::Image::from_icon_name(Some("starred-symbolic"), gtk::IconSize::Menu);
        let label = gtk::Label::new(Some(if e.title.trim().is_empty() { &e.url } else { &e.title }));
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        label.set_max_width_chars(if in_menu { 40 } else { 18 });
        if in_menu {
            label.set_width_chars(24);
        }
        label.set_xalign(0.0);
        bx.pack_start(&icon, false, false, 0);
        bx.pack_start(&label, in_menu, in_menu, 0);
        button.add(&bx);
        if let Some(db) = favicons {
            let icon = icon.downgrade();
            let scale = self.window.scale_factor();
            webkit2gtk::FaviconDatabaseExt::favicon(db, &e.url, None::<&gio::Cancellable>, move |result| {
                let Some(icon) = icon.upgrade() else { return };
                if let Ok(surface) = result {
                    if let Ok(image) = gtk::cairo::ImageSurface::try_from(surface) {
                        if let Some(pixbuf) = gtk::gdk::pixbuf_get_from_surface(&image, 0, 0, image.width(), image.height()) {
                            let size = 16 * scale;
                            if let Some(scaled) = pixbuf.scale_simple(size, size, gtk::gdk_pixbuf::InterpType::Bilinear) {
                                icon.set_from_pixbuf(Some(&scaled));
                            }
                        }
                    }
                }
            });
        }
        let w = self.weak();
        let url = e.url.clone();
        button.connect_button_release_event(move |_, event| {
            with(&w, |w| {
                if in_menu && event.button() != 3 {
                    if let Some(p) = w.favorites_more.popover() {
                        p.popdown();
                    }
                }
                match event.button() {
                    1 if event.state().contains(gtk::gdk::ModifierType::CONTROL_MASK) => {
                        w.open_tab_in(&url, true, w.current_mode());
                    }
                    1 => w.load_in_current(&url),
                    2 => {
                        w.open_tab_in(&url, true, w.current_mode());
                    }
                    3 => w.favorite_menu(&url, event),
                    _ => {}
                }
            });
            glib::Propagation::Stop
        });
        let targets = [gtk::TargetEntry::new(FAVORITE_TARGET, gtk::TargetFlags::SAME_APP, 0)];
        button.drag_source_set(gtk::gdk::ModifierType::BUTTON1_MASK, &targets, gtk::gdk::DragAction::MOVE);
        button.drag_source_set_icon_name("starred-symbolic");
        button.drag_dest_set(gtk::DestDefaults::ALL, &targets, gtk::gdk::DragAction::MOVE);
        let url = e.url.clone();
        button.connect_drag_data_get(move |_, _, data, _, _| {
            data.set(&data.target(), 8, url.as_bytes());
        });
        let w = self.weak();
        let url = e.url.clone();
        button.connect_drag_data_received(move |button, _, x, y, data, _, _| {
            let source = String::from_utf8_lossy(&data.data()).to_string();
            if source == url {
                return;
            }
            with(&w, |w| {
                let after = if in_menu { y > button.allocated_height() / 2 } else { x > button.allocated_width() / 2 };
                w.move_favorite(&source, &url, after);
            });
        });
        button
    }

    fn move_favorite(self: &Rc<Self>, source: &str, target: &str, after: bool) {
        let shelf = self.favorites_shelf.get();
        let order: Vec<String> = self.app.storage.bookmarks(shelf).into_iter().rev().map(|e| e.url).filter(|u| u != source).collect();
        let Some(index) = order.iter().position(|u| u == target) else { return };
        let before = order.get(index + after as usize).map(String::as_str);
        self.app.storage.move_bookmark(shelf, source, before);
        self.app.bookmarks_changed();
    }

    fn schedule_favorites_fit(self: &Rc<Self>) {
        if self.favorites_fit_pending.replace(true) {
            return;
        }
        let w = self.weak();
        glib::idle_add_local_once(move || {
            with(&w, |w| {
                w.favorites_fit_pending.set(false);
                w.fit_favorites();
            })
        });
    }

    fn fit_favorites(self: &Rc<Self>) {
        let available = self.favorites_scroll.allocated_width();
        if available <= 1 || !self.favorites_bar.is_visible() {
            return;
        }
        let entries = self.favorite_entries.borrow();
        let mut buttons = self.favorite_buttons.borrow_mut();
        let spacing = self.favorites.spacing();
        let mut used = 0;
        let mut visible = 0;
        // Only materialize the buttons that fit, plus one to measure overflow.
        // On resize, existing buttons and their favicons can be reused.
        for (i, entry) in entries.iter().enumerate() {
            if i == buttons.len() {
                let db = if self.favorites_shelf.get() == Shelf::Tor { None } else { self.app.favicon_database() };
                let button = self.favorite_button(entry, db.as_ref(), false);
                self.favorites.pack_start(&button, false, false, 0);
                button.show_all();
                let width = button.preferred_width().1;
                buttons.push((button, width));
            }
            used += buttons[i].1 + if i > 0 { spacing } else { 0 };
            if used > available {
                break;
            }
            visible += 1;
        }
        for (i, (button, _)) in buttons.iter().enumerate() {
            button.set_visible(i < visible);
        }
        self.favorites_more.set_visible(visible < entries.len());
        if self.visible_favorites.replace(visible) != visible {
            self.clear_overflow();
        }
        drop(buttons);
        drop(entries);
        self.fill_favorites_overflow();
    }

    fn clear_overflow(&self) {
        self.overflow_loaded.set(0);
        for child in self.favorites_overflow.children() {
            self.favorites_overflow.remove(&child);
        }
    }

    fn fill_favorites_overflow(self: &Rc<Self>) {
        if !self.favorites_more.popover().is_some_and(|p| p.is_visible()) {
            return;
        }
        let start = self.visible_favorites.get() + self.overflow_loaded.get();
        let entries = self.favorite_entries.borrow();
        if start >= entries.len() {
            return;
        }
        let end = (start + 32).min(entries.len());
        let db = if self.favorites_shelf.get() == Shelf::Tor { None } else { self.app.favicon_database() };
        for e in &entries[start..end] {
            let button = self.favorite_button(e, db.as_ref(), true);
            self.favorites_overflow.pack_start(&button, false, false, 0);
            button.show_all();
        }
        self.overflow_loaded.set(end - self.visible_favorites.get());
        if end < entries.len() && !self.overflow_pending.replace(true) {
            let w = self.weak();
            glib::idle_add_local_once(move || with(&w, |w| {
                w.overflow_pending.set(false);
                w.fill_favorites_overflow();
            }));
        }
    }

    fn favorite_menu(self: &Rc<Self>, url: &str, event: &gtk::gdk::EventButton) {
        let menu = gtk::Menu::new();
        let entries: [(&str, Box<dyn Fn(&Rc<BrowserWindow>, &str)>); 6] = [
            ("Umbenennen …", Box::new(|w, url| w.rename_favorite(w.favorites_shelf.get(), url))),
            ("Ganz nach vorne", Box::new(|w, url| {
                let first = w.app.storage.bookmarks(w.favorites_shelf.get()).into_iter().next_back().map(|e| e.url);
                if let Some(first) = first.filter(|f| f != url) {
                    w.app.storage.move_bookmark(w.favorites_shelf.get(), url, Some(&first));
                    w.app.bookmarks_changed();
                }
            })),
            ("Ganz nach hinten", Box::new(|w, url| {
                w.app.storage.move_bookmark(w.favorites_shelf.get(), url, None);
                w.app.bookmarks_changed();
            })),
            ("In neuem Tab öffnen", Box::new(|w, url| {
                w.open_tab_in(url, false, w.current_mode());
            })),
            ("In privatem Tab öffnen", Box::new(|w, url| {
                w.open_tab_in(url, false, Mode::Private);
            })),
            ("Aus Favoriten entfernen", Box::new(|w, url| {
                w.app.storage.remove_bookmark(w.favorites_shelf.get(), url);
                w.app.bookmarks_changed();
            })),
        ];
        let mode = self.current_mode();
        for (label, f) in entries {
            if mode == Mode::Tor && label == "In privatem Tab öffnen" { continue; }
            let item = gtk::MenuItem::with_label(label);
            let w = self.weak();
            let url = url.to_string();
            item.connect_activate(move |_| with(&w, |w| { if w.current_mode() == mode { f(w, &url); } }));
            menu.append(&item);
        }
        menu.show_all();
        menu.popup_at_pointer(Some(event));
    }

    fn rename_favorite(self: &Rc<Self>, shelf: Shelf, url: &str) {
        let current = self.app.storage.bookmarks(shelf).into_iter().find(|e| e.url == url).map(|e| e.title).unwrap_or_default();
        let dialog = gtk::Dialog::with_buttons(
            Some("Favorit umbenennen"),
            Some(&self.window),
            gtk::DialogFlags::MODAL | gtk::DialogFlags::DESTROY_WITH_PARENT,
            &[("Abbrechen", gtk::ResponseType::Cancel), ("Speichern", gtk::ResponseType::Accept)],
        );
        dialog.set_default_response(gtk::ResponseType::Accept);
        let entry = gtk::Entry::new();
        entry.set_text(&current);
        entry.set_activates_default(true);
        entry.set_width_chars(36);
        let hint = gtk::Label::new(Some(url));
        hint.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
        hint.style_context().add_class("dim-label");
        let area = dialog.content_area();
        area.set_spacing(8);
        area.set_margin_top(12);
        area.set_margin_bottom(6);
        area.set_margin_start(12);
        area.set_margin_end(12);
        area.pack_start(&entry, false, false, 0);
        area.pack_start(&hint, false, false, 0);
        let w = self.weak();
        let url = url.to_string();
        dialog.connect_response(move |dialog, response| {
            if response == gtk::ResponseType::Accept {
                let title = entry.text().trim().to_string();
                if !title.is_empty() {
                    with(&w, |w| {
                        w.app.storage.rename_bookmark(shelf, &url, &title);
                        w.app.bookmarks_changed();
                    });
                }
            }
            dialog.close();
        });
        dialog.show_all();
    }

    fn arrange_tabs(self: &Rc<Self>, design: Design) {
        if self.design.replace(Some(design)) == Some(design) {
            return;
        }
        let side = design == Design::Side;
        let classic = design == Design::Classic;
        let top = !side && !classic;
        let style = self.window.style_context();
        for d in Design::ALL {
            style.remove_class(d.id());
        }
        style.add_class(design.id());
        if let Some(parent) = self.strip.parent().and_then(|p| p.downcast::<gtk::Box>().ok()) {
            parent.remove(&self.strip);
        }
        let axis = if side { Orientation::Vertical } else { Orientation::Horizontal };
        for area in [&self.tabs_box, &self.strip] {
            area.set_orientation(axis);
        }
        self.strip_scroll.set_policy(
            if side { gtk::PolicyType::Never } else { gtk::PolicyType::External },
            if side { gtk::PolicyType::Automatic } else { gtk::PolicyType::Never });
        self.strip_scroll.set_hexpand(side);
        self.strip_scroll.set_vexpand(side);
        self.strip.set_hexpand(!side);
        self.strip.set_vexpand(side);
        self.rail_hidden.set(false);
        self.nav_header.set_show_close_button(!top);
        self.nav_header.set_decoration_layout(Some(if classic { "close,minimize,maximize:" } else { ":minimize,maximize,close" }));
        self.tab_header.set_visible(top);
        self.rail_toggle.set_visible(side);
        self.classic_slot.set_visible(classic);
        let parent = if side { &self.rail } else if classic { &self.classic_slot } else { &self.top_slot };
        parent.pack_start(&self.strip, true, true, 0);
        self.ram_label.show();
        if let Some(tab) = self.current_tab() {
            let t = Rc::downgrade(&tab);
            let w = self.weak();
            glib::idle_add_local_once(move || {
                if let (Some(t), Some(w)) = (t.upgrade(), w.upgrade()) {
                    w.scroll_to_tab(&t);
                }
            });
        }
    }

    fn fade_in(&self, widget: &impl IsA<gtk::Widget>) {
        let ms = self.app.config.borrow().motion_ms();
        let widget = widget.upcast_ref::<gtk::Widget>();
        if ms == 0 || gtk::Settings::default().is_some_and(|s| !s.property::<bool>("gtk-enable-animations")) {
            widget.set_opacity(1.0);
            return;
        }
        let begin = glib::monotonic_time();
        widget.set_opacity(0.35);
        widget.add_tick_callback(move |widget, clock| {
            let t = ((clock.frame_time() - begin) as f64 / (ms as f64 * 1000.)).clamp(0., 1.);
            widget.set_opacity(1.0 - 0.65 * (1.0 - t).powi(3));
            if t >= 1.0 { glib::ControlFlow::Break } else { glib::ControlFlow::Continue }
        });
    }

    pub fn layout_changed(self: &Rc<Self>) {
        let config = self.app.config.borrow();
        let change = self.design.get().is_some_and(|d| d != config.design);
        let sidebar_visible = self.sidebar.is_visible();
        let rail_visible = self.rail.is_visible();
        self.arrange_tabs(config.design);
        let full = self.fullscreen.get();
        let was_visible = self.favorites_bar.is_visible();
        self.favorites_bar.set_visible(config.show_favorites && !full);
        if !was_visible && self.favorites_bar.is_visible() {
            self.rebuild_favorites();
            self.fade_in(&self.favorites_bar);
        }
        self.sidebar.set_visible(config.show_sidebar && !full);
        self.rail_tools.set_visible(!config.show_sidebar);
        self.rail.set_visible(config.design == Design::Side && !self.rail_hidden.get() && !full);
        self.strip.set_visible(!full);
        if change && !full { self.fade_in(&self.strip); }
        if !sidebar_visible && self.sidebar.is_visible() { self.fade_in(&self.sidebar); }
        if !rail_visible && self.rail.is_visible() { self.fade_in(&self.rail); }
        if full || !config.show_sidebar {
            self.panel_holder.hide();
            self.sync_toggles(None);
        }
    }

    fn show_circuit(self: &Rc<Self>, button: &gtk::Button) {
        let popover = gtk::Popover::new(Some(button));
        popover.style_context().add_class("circuit");
        let bx = gtk::Box::new(Orientation::Vertical, 10);
        bx.set_margin_top(14);
        bx.set_margin_bottom(14);
        bx.set_margin_start(16);
        bx.set_margin_end(16);
        let host = self.current_tab().map(|t| t.uri()).and_then(|u| config::host_of(&u)).unwrap_or_default();
        let title = gtk::Label::new(Some(&format!("Tor-Verbindung für {}", if host.is_empty() { "diese Seite" } else { &host })));
        title.style_context().add_class("panel-title");
        title.set_xalign(0.0);
        bx.pack_start(&title, false, false, 0);
        let body = gtk::Box::new(Orientation::Vertical, 8);
        let spinner = gtk::Spinner::new();
        spinner.start();
        body.pack_start(&spinner, false, false, 6);
        bx.pack_start(&body, false, false, 0);
        let renew = gtk::Button::with_label("Neue Verbindung");
        renew.style_context().add_class("suggested-action");
        bx.pack_start(&renew, false, false, 4);
        popover.add(&bx);
        popover.show_all();
        popover.popup();
        self.fade_in(&bx);

        let fill = {
            let body = body.clone();
            move |result: Result<Vec<crate::tor::Relay>, String>| {
                for child in body.children() {
                    body.remove(&child);
                }
                match result {
                    Ok(relays) => {
                        let grid = gtk::Grid::new();
                        grid.set_column_spacing(14);
                        grid.set_row_spacing(10);
                        for (row, relay) in relays.iter().enumerate() {
                            let bridge = row == 0 && relay.ip.is_none();
                            let role = gtk::Label::new(Some(if bridge { "Eingang (Brücke)" } else { &relay.role }));
                            role.set_xalign(0.0);
                            role.style_context().add_class("dim-label");
                            let flag = gtk::Label::new(Some(&relay.country.as_deref().map(crate::tor::flag).unwrap_or_else(|| "🌐".into())));
                            flag.style_context().add_class("circuit-flag");
                            let place = match relay.country.as_deref() {
                                Some(code) => crate::countries::name(code).map(String::from).unwrap_or_else(|| code.to_uppercase()),
                                None if bridge => "Deine Brücke".into(),
                                None => "Land unbekannt".into(),
                            };
                            let text = gtk::Box::new(Orientation::Vertical, 1);
                            let place_label = gtk::Label::new(Some(&place));
                            place_label.set_xalign(0.0);
                            text.pack_start(&place_label, false, false, 0);
                            if let Some(ip) = &relay.ip {
                                let ip_label = gtk::Label::new(Some(ip));
                                ip_label.set_xalign(0.0);
                                ip_label.style_context().add_class("dim-label");
                                ip_label.set_selectable(true);
                                text.pack_start(&ip_label, false, false, 0);
                            }
                            text.set_tooltip_text(Some(&format!("Fingerabdruck: {}", relay.fingerprint)));
                            grid.attach(&role, 0, row as i32, 1, 1);
                            grid.attach(&flag, 1, row as i32, 1, 1);
                            grid.attach(&text, 2, row as i32, 1, 1);
                        }
                        let note = gtk::Label::new(Some(
                            "Tor benutzt mit Absicht nur wenige feste Eingangsknoten – das schützt dich vor bösartigen Knoten. Mitte und Ausgang wechseln bei jeder neuen Verbindung.",
                        ));
                        note.set_line_wrap(true);
                        note.set_max_width_chars(42);
                        note.set_xalign(0.0);
                        note.style_context().add_class("dim-label");
                        grid.attach(&note, 0, relays.len() as i32, 3, 1);
                        body.pack_start(&grid, false, false, 0);
                    }
                    Err(e) => {
                        let label = gtk::Label::new(Some(&e));
                        label.set_line_wrap(true);
                        label.set_max_width_chars(40);
                        body.pack_start(&label, false, false, 0);
                    }
                }
                body.show_all();
            }
        };
        let lookup_host = host.clone();
        glib::MainContext::default().spawn_local(async move {
            let result = gio::spawn_blocking(move || crate::tor::circuit_for(&lookup_host)).await.unwrap_or_else(|_| Err("Fehler".into()));
            fill(result);
        });

        let w = self.weak();
        let p = popover.clone();
        renew.connect_clicked(move |_| {
            let w = w.clone();
            let p = p.clone();
            p.popdown();
            with(&w, |w| {
                w.app.new_tor_circuits();
                w.with_page(|page| page.reload(true));
            });
        });
    }

    pub fn tor_status_changed(&self) {
        self.update_mode_look(self.current_mode());
    }

    pub fn has_view(&self, view: &webkit2gtk::WebView) -> bool {
        self.tabs.borrow().iter().any(|t| t.page.borrow().as_ref().and_then(|p| p.webview()).as_ref() == Some(view))
    }

    pub fn update_password_button(&self) {
        let view = self.current_tab().and_then(|t| t.page.borrow().as_ref().and_then(|p| p.webview()));
        let info = view.map(|v| self.app.passwords.page_info(&v)).unwrap_or_default();
        let style = self.password_button.style_context();
        if info.known && self.current_mode() != Mode::Tor {
            style.add_class("has-login");
            self.password_button.set_tooltip_text(Some(&format!("Gespeicherte Logins für {} – klicken zum Ausfüllen", info.host)));
        } else {
            style.remove_class("has-login");
            self.password_button.set_tooltip_text(Some(if info.signup {
                "Registrierung erkannt – klicken, um ein sicheres Passwort zu erzeugen"
            } else if info.login {
                "Login-Formular erkannt – klicken für Passwörter"
            } else {
                "Passwörter"
            }));
        }
    }

    pub fn show_prompt(&self, question: &str, yes: &str, no: &str, answer: impl Fn(bool) + 'static) {
        for child in self.prompt_holder.children() {
            self.prompt_holder.remove(&child);
        }
        let bar = gtk::InfoBar::new();
        bar.style_context().add_class("poezi-prompt");
        bar.set_message_type(gtk::MessageType::Question);
        let label = gtk::Label::new(Some(question));
        label.set_xalign(0.0);
        label.set_line_wrap(true);
        bar.content_area().add(&label);
        bar.add_button(no, gtk::ResponseType::No);
        if let Some(button) = bar.add_button(yes, gtk::ResponseType::Yes) {
            button.style_context().add_class("prompt-yes");
        }
        let answered = Rc::new(Cell::new(false));
        let a = answered.clone();
        bar.connect_response(move |bar, response| {
            if !a.replace(true) {
                answer(response == gtk::ResponseType::Yes);
            }
            bar.hide();
            if let Some(parent) = bar.parent() {
                if let Ok(container) = parent.downcast::<gtk::Container>() {
                    container.remove(bar);
                }
            }
        });
        self.prompt_holder.pack_start(&bar, false, false, 0);
        bar.show_all();
        self.fade_in(&bar);
        let b = bar.downgrade();
        glib::timeout_add_local_once(std::time::Duration::from_secs(90), move || {
            if let Some(bar) = b.upgrade() {
                bar.response(gtk::ResponseType::No);
            }
        });
    }

    fn update_mode_look(&self, mode: Mode) {
        self.titlebar.set_mode(mode);
        self.circuit_button.set_visible(mode == Mode::Tor);
        self.password_button.set_sensitive(mode != Mode::Tor);
        if mode == Mode::Tor {
            for prompt in self.prompt_holder.children() { self.prompt_holder.remove(&prompt); }
        }
        for name in ["passwords", "history"] {
            if let Some(action) = self.window.lookup_action(name).and_then(|a| a.downcast::<gio::SimpleAction>().ok()) {
                action.set_enabled(mode != Mode::Tor);
            }
        }
        for (name, button) in &self.panel_toggles {
            if name == "history" { button.set_sensitive(mode != Mode::Tor); }
        }
        if mode == Mode::Tor && self.panel_holder.is_visible()
            && self.panel_stack.visible_child_name().as_deref() == Some("history") {
            self.hide_panel();
        }
        if Shelf::from(mode) != self.favorites_shelf.get() {
            if let Some(me) = self.me.upgrade() {
                me.rebuild_favorites();
                if me.panel_holder.is_visible() && me.panel_stack.visible_child_name().as_deref() == Some("bookmarks") {
                    me.refresh_bookmarks_panel();
                }
            }
        }
        let badge = self.mode_badge.style_context();
        if mode == Mode::Normal && self.design.get() != Some(Design::Classic) {
            badge.add_class("engine-badge");
        } else {
            badge.remove_class("engine-badge");
        }
        match mode {
            Mode::Normal => {
                if let Some(engine) = self.current_tab().and_then(|t| t.engine()).filter(|_| EngineKind::Chromium.available()) {
                    self.mode_badge.set_text(engine.label());
                    self.mode_badge.style_context().remove_class("tor-badge");
                    self.mode_badge.set_tooltip_text(Some("Aktive Browser-Engine. WebKit und Chromium haben getrennte Cookies und Anmeldungen."));
                    self.mode_badge.show();
                } else {
                    self.mode_badge.hide();
                }
            }
            Mode::Private => {
                self.mode_badge.set_text("Privat");
                self.mode_badge.style_context().remove_class("tor-badge");
                self.mode_badge.set_tooltip_text(Some("Privater Tab: kein Verlauf, Cookies werden beim Schließen des letzten privaten Tabs gelöscht"));
                self.mode_badge.show();
            }
            Mode::Tor => {
                let status = self.app.tor.status();
                self.mode_badge.set_text(&format!("Tor · {}", status.label()));
                self.mode_badge.style_context().add_class("tor-badge");
                self.mode_badge.set_tooltip_text(Some(&status.summary));
                self.mode_badge.show();
            }
        }
        self.entry.set_placeholder_text(Some(match mode {
            Mode::Normal => "Suchen oder Adresse eingeben",
            Mode::Private => "Privat suchen oder Adresse eingeben",
            Mode::Tor => "Über Tor suchen oder Adresse eingeben",
        }));
    }
}

fn with<T>(weak: &Weak<T>, f: impl FnOnce(&Rc<T>)) {
    if let Some(strong) = weak.upgrade() {
        f(&strong);
    }
}

fn icon_button(icon: &str, tooltip: &str) -> gtk::Button {
    let b = gtk::Button::from_icon_name(Some(icon), gtk::IconSize::Button);
    b.set_tooltip_text(Some(tooltip));
    b.set_valign(Align::Center);
    b
}

fn main_menu() -> gio::Menu {
    let menu = gio::Menu::new();
    let windows = gio::Menu::new();
    windows.append(Some("Neuer Tab"), Some("win.new-tab"));
    windows.append(Some("Neues Fenster"), Some("win.new-window"));
    windows.append(Some("Neuer privater Tab"), Some("win.new-private-tab"));
    windows.append(Some("Neuer Tor-Tab"), Some("win.new-tor-tab"));
    menu.append_section(None, &windows);

    let page = gio::Menu::new();
    page.append(Some("Auf der Seite suchen …"), Some("win.find"));
    page.append(Some("Drucken …"), Some("win.print"));
    page.append(Some("Vollbild"), Some("win.fullscreen"));
    let zoom = gio::Menu::new();
    zoom.append(Some("Vergrößern"), Some("win.zoom-in"));
    zoom.append(Some("Verkleinern"), Some("win.zoom-out"));
    zoom.append(Some("Originalgröße"), Some("win.zoom-reset"));
    page.append_submenu(Some("Zoom"), &zoom);
    menu.append_section(None, &page);

    let view = gio::Menu::new();
    view.append(Some("Favoritenleiste ein/aus"), Some("win.toggle-favorites"));
    view.append(Some("Seitenleiste ein/aus"), Some("win.toggle-sidebar"));
    view.append(Some("Hintergrund-Tabs schlafen legen"), Some("win.sleep-tab"));
    view.append(Some("In anderer Engine öffnen (neuer Tab)"), Some("win.switch-engine"));
    menu.append_section(None, &view);

    let misc = gio::Menu::new();
    misc.append(Some("Lesezeichen"), Some("win.bookmarks"));
    misc.append(Some("Verlauf"), Some("win.history"));
    misc.append(Some("Downloads"), Some("win.downloads"));
    misc.append(Some("Einstellungen"), Some("win.settings"));
    misc.append(Some("Entwicklerwerkzeuge"), Some("win.inspector"));
    misc.append(Some("Über PoeziBrowse"), Some("win.about"));
    menu.append_section(None, &misc);
    menu
}

#[cfg(test)]
mod tests {
    use super::{EngineKind::*, Mode::*, from_internal_to_chromium};

    #[test]
    fn only_a_normal_internal_page_can_handoff_to_chromium() {
        let home = "poezi://start";
        let login = "https://login.example.org";
        assert!(from_internal_to_chromium(Normal, Chromium, home, login));
        assert!(!from_internal_to_chromium(Private, Chromium, home, login));
        assert!(!from_internal_to_chromium(Tor, Chromium, "poezi://tor", login));
        assert!(!from_internal_to_chromium(Normal, Webkit, home, login));
        assert!(!from_internal_to_chromium(Normal, Chromium, home, "poezi://settings"));
        assert!(!from_internal_to_chromium(Normal, Chromium, login, "https://example.org/complete"));
    }
}
