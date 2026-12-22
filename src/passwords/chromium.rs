//! Uses exactly the existing unlock, lock and persistence policy. Chromium
//! receives only the login selected by the user, never the vault or master key.
use super::*;
use crate::engine::chromium::credentials;

impl PasswordManager {
    pub(super) fn fill_chromium(&self, target: credentials::Target, host: String, username: String,
                               password: Zeroizing<String>, creating: bool) {
        let me = self.me.clone();
        let generation = self.generation.get();
        glib::MainContext::default().spawn_local(async move {
            let permitted = || me.upgrade().is_some_and(|m|
                m.enabled() && !m.locked.get() && m.generation.get() == generation);
            let result = target.fill(&host, &username, &password, creating, permitted).await;
            if result == Some(true) || !permitted() || target.uri().is_none() { return; }
            if let Some(window) = target.window() {
                info_dialog(&window, "Ausfüllen nicht möglich", if result == Some(false) {
                    "Klicke in ein sichtbares Passwortfeld auf dieser HTTPS-Seite. Eingebettete Formulare und abweichende Formularziele werden nicht ausgefüllt."
                } else {
                    "Das aktive Chromium-Dokument konnte nicht bestätigt werden. Bitte prüfe die Adresse und öffne den Schlüssel erneut."
                });
            }
        });
    }

    // An explicit native editor instead of collecting form submissions or
    // trusting a credential message supplied by a web page.
    pub(super) fn edit_login(self: &Rc<Self>, parent: &gtk::Window, target: &Target, host: &str) {
        let Target::Chromium(target) = target.clone() else { return };
        let dialog = gtk::Dialog::with_buttons(Some("Login im Tresor speichern"), Some(parent),
            gtk::DialogFlags::MODAL | gtk::DialogFlags::DESTROY_WITH_PARENT,
            &[("Abbrechen", gtk::ResponseType::Cancel), ("Speichern", gtk::ResponseType::Accept)]);
        let area = dialog.content_area();
        area.set_spacing(10);
        area.set_margin_top(12);
        area.set_margin_bottom(12);
        area.set_margin_start(16);
        area.set_margin_end(16);
        let user = gtk::Entry::new();
        user.set_placeholder_text(Some("Benutzername oder E-Mail"));
        let pass = password_entry();
        pass.set_placeholder_text(Some("Passwort"));
        let generate = gtk::Button::with_label("Sicheres Passwort erzeugen");
        let p = pass.clone();
        generate.connect_clicked(move |_| {
            let p = p.clone();
            glib::MainContext::default().spawn_local(async move {
                if let Ok(value) = gio::spawn_blocking(vault::generate_password).await {
                    if value.len() >= 20 && p.is_mapped() { p.set_text(&value); }
                }
            });
        });
        let fill = gtk::CheckButton::with_label("Danach in neue Passwortfelder einfügen");
        let error = dim_label("");
        area.add(&gtk::Label::new(Some(&format!("https://{host}"))));
        area.add(&user);
        area.add(&pass);
        area.add(&generate);
        area.add(&fill);
        area.add(&error);
        let me = self.clone();
        let generation = self.generation.get();
        let host = host.to_owned();
        let parent = parent.clone();
        dialog.connect_response(move |dialog, response| {
            if response != gtk::ResponseType::Accept || generation != me.generation.get()
                || target.uri().is_none() || !me.enabled() {
                pass.set_text("");
                dialog.close();
                return;
            }
            if pass.text_length() == 0 { error.set_text("Gib ein Passwort ein oder erzeuge eines."); return; }
            let username = user.text().to_string();
            let password = Zeroizing::new(pass.text().to_string());
            pass.set_text("");
            let insert = fill.is_active();
            dialog.close();
            let (me, parent, target, host) = (me.clone(), parent.clone(), target.clone(), host.clone());
            let Some(location) = me.location() else { return };
            me.clone().with_logins(&parent.clone(), move |logins, master| {
                if generation != me.generation.get() || target.uri().is_none() { return; }
                let mut matches = logins.iter().filter(|l| vault::host_matches(&l.url, &host) && l.username == username);
                let path = matches.next().map(|l| l.entry_path.clone());
                if matches.next().is_some() {
                    info_dialog(&parent, "Mehrere passende Einträge", "Bitte wähle den gewünschten Eintrag in KeePassXC aus.");
                    return;
                }
                let save = move |path: Option<String>, window: gtk::Window| {
                    if generation != me.generation.get() || target.uri().is_none() || !me.enabled() { return; }
                    glib::MainContext::default().spawn_local(async move {
                        let (domain, name, value) = (host.clone(), username.clone(), password.clone());
                        let result = gio::spawn_blocking(move || match path {
                            Some(path) => vault::update_password(&location, &master, &path, &value),
                            None => vault::add_login(&location, &master, &domain, &name, &format!("https://{domain}"), &value),
                        }).await;
                        match result {
                            Ok(Ok(())) => {
                                me.index.take();
                                if insert && generation == me.generation.get() && target.uri().is_some() {
                                    me.fill_chromium(target, host, username, password, true);
                                }
                            }
                            Ok(Err(e)) => error_dialog(&window, "Speichern fehlgeschlagen", &e),
                            Err(_) => error_dialog(&window, "Speichern fehlgeschlagen", "Der Tresor konnte nicht aktualisiert werden."),
                        }
                    });
                };
                if path.is_none() { save(None, parent); return; }
                let confirm = gtk::MessageDialog::new(Some(&parent), gtk::DialogFlags::MODAL | gtk::DialogFlags::DESTROY_WITH_PARENT,
                    gtk::MessageType::Question, gtk::ButtonsType::None, "Das vorhandene Passwort für diesen Login ersetzen?");
                confirm.add_buttons(&[("Abbrechen", gtk::ResponseType::Cancel), ("Ersetzen", gtk::ResponseType::Accept)]);
                confirm.set_default_response(gtk::ResponseType::Cancel);
                let once = RefCell::new(Some(save));
                confirm.connect_response(move |d, r| {
                    d.close();
                    if r == gtk::ResponseType::Accept {
                        if let Some(save) = once.take() { save(path.clone(), parent.clone()); }
                    }
                });
                confirm.show_all();
            });
        });
        dialog.show_all();
    }
}
