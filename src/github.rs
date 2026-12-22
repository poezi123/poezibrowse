//! GitHub release assets use the installed GitHub CLI. Only browser chrome can
//! initiate the chooser. No site script, cookies, page-supplied paths or token.
use crate::{config::Mode, window::BrowserWindow};
use gtk::{gio, glib, prelude::*, ResponseType};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;

const GH: &str = "/usr/bin/gh";
const SETUP: &str = "Installiere die GitHub-CLI (Arch: github-cli, Debian: gh) und melde dich mit „gh auth login --hostname github.com --web“ an.";

fn component(s: &str) -> bool {
    !s.is_empty() && s.len() <= 128 && !s.starts_with(['-', '.']) && !s.ends_with('.')
        && !s.contains("..") && s.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
}

pub fn repo(uri: &str) -> Option<String> {
    let url = url::Url::parse(uri).ok()?;
    if url.origin().ascii_serialization() != "https://github.com" ||
        !url.username().is_empty() || url.password().is_some() { return None; }
    let mut segments = url.path_segments()?;
    let owner = segments.next()?;
    let name = segments.next()?;
    if !component(owner) || !component(name) || segments.next()? != "releases" { return None; }
    Some(format!("{owner}/{name}"))
}

fn file_name(path: &Path) -> Result<&str, String> {
    let name = path.file_name().and_then(|n| n.to_str()).ok_or("Ungültiger Dateiname.")?;
    // gh treats '#' as a label separator. Avoid implicit renaming on GitHub.
    if !path.is_absolute() || path.to_str().is_none_or(|s| s.contains('#') || s.chars().any(char::is_control))
        || name.len() > 255 || name.starts_with('.') || name.ends_with('.')
        || !name.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c)) {
        return Err("Nutze einfache Dateinamen mit Buchstaben, Zahlen, Punkt, Unterstrich oder Bindestrich und einen Pfad ohne #.".into());
    }
    Ok(name)
}

fn digest(path: &Path) -> Result<(u64, String), String> {
    let meta = path.symlink_metadata().map_err(|_| "Datei fehlt.")?;
    if !meta.is_file() || meta.len() == 0 || meta.len() >= 2_147_483_648 {
        return Err("Wähle reguläre, nicht leere Dateien unter 2 GiB.".into());
    }
    let mut file = std::fs::File::open(path).map_err(|_| "Die Datei lässt sich nicht öffnen.")?;
    let mut hash = Sha256::new();
    use std::io::Read;
    let mut bytes = vec![0u8; 128 * 1024];
    loop {
        let n = file.read(&mut bytes).map_err(|_| "Lesefehler.")?;
        if n == 0 { break; }
        hash.update(&bytes[..n]);
    }
    let hex = hash.finalize().iter().map(|b| format!("{b:02x}")).collect::<String>();
    Ok((meta.len(), format!("sha256:{hex}")))
}

#[derive(serde::Deserialize)]
struct Remote {
    id: u64,
    draft: bool,
    assets: Vec<Asset>,
}

#[derive(serde::Deserialize)]
struct Asset {
    name: String,
    size: u64,
    state: String,
    digest: Option<String>,
}

fn gh(args: &[&str]) -> Result<String, String> {
    let result = Command::new(GH).args(args).current_dir("/")
        .env("GH_HOST", "github.com").env("GH_PROMPT_DISABLED", "1")
        .env_remove("GH_DEBUG").env_remove("GH_REPO")
        .stdin(Stdio::null()).stderr(Stdio::null()).output().map_err(|_| SETUP)?;
    if !result.status.success() {
        return Err("GitHub hat den Vorgang nicht bestätigt. Prüfe Anmeldung, Tag, Schreibrechte und Netzwerk. Du kannst dieselben Dateien erneut auswählen.".into());
    }
    String::from_utf8(result.stdout).map_err(|_| "Ungültige GitHub-Antwort.".into())
}

fn find(repo: &str, tag: &str, run: &impl Fn(&[&str]) -> Result<String, String>) -> Result<Option<Remote>, String> {
    // Only validated ASCII components are interpolated into this filter.
    let filter = format!(r#".[] | select(.tag_name == "{tag}") | {{id,draft,assets:[.assets[] | {{name,state,size,digest}}]}}"#);
    let output = run(&["api", &format!("repos/{repo}/releases?per_page=100"), "--paginate", "--jq", &filter])?;
    let mut releases = serde_json::Deserializer::from_str(&output).into_iter::<Remote>();
    let result = releases.next().transpose().map_err(|_| "Unvollständige GitHub-Antwort.")?;
    if releases.next().is_some() || result.as_ref().is_some_and(|r| !r.draft) {
        return Err("Dieser Tag gehört zu einem veröffentlichten oder nicht eindeutigen Release. Es werden nur Entwürfe unterstützt.".into());
    }
    Ok(result)
}

fn upload(repo: &str, tag: &str, paths: &[PathBuf], run: impl Fn(&[&str]) -> Result<String, String>) -> Result<String, String> {
    if !component(tag) || !repo.split_once('/').is_some_and(|(o,r)| component(o) && component(r))
        || paths.is_empty() || paths.len() > 32 { return Err("Ungültiges Ziel oder zu viele Dateien.".into()); }
    let mut names = std::collections::HashSet::new();
    let mut files = Vec::new();
    for path in paths {
        let name = file_name(path)?;
        if !names.insert(name) { return Err(format!("Doppelter Dateiname: {name}")); }
        files.push((path, name, digest(path)?));
    }
    let mut remote = match find(repo, tag, &run)? {
        Some(r) => r,
        None => {
            run(&["release","create",tag,"-R",repo,"--verify-tag","--draft","--title",tag,"--notes",""])?;
            find(repo, tag, &run)?.ok_or("Entwurf noch nicht verfügbar. Bitte erneut versuchen.")?
        }
    };
    let id = remote.id;
    let mut count = 0;
    for (path, name, (size, hash)) in files {
        if !remote.assets.iter().any(|a| a.name == name) {
            run(&["release","upload",tag,"-R",repo,"--",path.to_str().ok_or("Ungültiger Pfad.")?])
                .map_err(|e| format!("{name} – {e}"))?;
            remote = find(repo, tag, &run)?.filter(|r| r.id == id).ok_or("Der Entwurf hat sich geändert.")?;
        }
        let asset = remote.assets.iter().find(|a| a.name == name).ok_or_else(|| format!("{name} wurde von GitHub nicht bestätigt."))?;
        if asset.state != "uploaded" || asset.size != size || asset.digest.as_ref() != Some(&hash) {
            return Err(format!("{name} konnte anhand von Größe und SHA-256 nicht bestätigt werden. Prüfe die Datei im Entwurf. Es wurde nichts überschrieben."));
        }
        count += 1;
    }
    Ok(format!("{count} Datei(en) mit SHA-256 bestätigt. Öffne den Entwurf unter github.com/{repo}/releases, um Titel und Beschreibung zu prüfen und ihn zu veröffentlichen."))
}

fn message(parent: &gtk::ApplicationWindow, title: &str, detail: &str) {
    let dialog = gtk::MessageDialog::new(Some(parent), gtk::DialogFlags::DESTROY_WITH_PARENT,
        gtk::MessageType::Info, gtk::ButtonsType::Close, title);
    dialog.set_secondary_text(Some(detail));
    dialog.connect_response(|d, _| d.close());
    dialog.show_all();
}

pub fn choose(window: &Rc<BrowserWindow>, button: &gtk::Button) {
    let Some(tab) = window.current_tab() else { return };
    let uri = tab.uri();
    let Some(repository) = repo(&uri).filter(|_| tab.mode == Mode::Normal) else { return };
    if !Path::new(GH).is_file() { message(&window.window, "GitHub-CLI benötigt", SETUP); return; }
    let dialog = gtk::FileChooserDialog::with_buttons(Some("Release-Dateien auswählen"), Some(&window.window),
        gtk::FileChooserAction::Open, &[("Abbrechen", ResponseType::Cancel), ("Weiter", ResponseType::Accept)]);
    dialog.set_modal(true);
    dialog.set_select_multiple(true);
    dialog.set_local_only(true);
    let tag = gtk::Entry::new();
    tag.set_placeholder_text(Some("Vorhandener Git-Tag, z. B. v0.10.4"));
    let extra = gtk::Box::new(gtk::Orientation::Vertical, 6);
    extra.add(&gtk::Label::new(Some(&format!("GitHub · {repository} · Release-Entwurf"))));
    extra.add(&tag);
    extra.show_all();
    dialog.set_extra_widget(&extra);
    let window = Rc::downgrade(window);
    let button = button.clone();
    dialog.connect_response(move |d, r| {
        if r != ResponseType::Accept { d.close(); return; }
        let Some(w) = window.upgrade() else { d.close(); return };
        let tag = tag.text().trim().to_owned();
        if !component(&tag) {
            message(&w.window, "Git-Tag fehlt oder ist ungültig", "Gib einen vorhandenen Tag wie v0.10.4 ein.");
            return;
        }
        let paths = d.filenames();
        if paths.is_empty() || paths.len() > 32 { message(&w.window, "Dateiauswahl", "Wähle 1 bis 32 Dateien."); return; }
        for path in &paths {
            if let Err(e) = file_name(path) { message(&w.window, "Dateiauswahl", &e); return; }
        }
        d.close();
        let confirm = gtk::MessageDialog::new(Some(&w.window), gtk::DialogFlags::MODAL | gtk::DialogFlags::DESTROY_WITH_PARENT,
            gtk::MessageType::Question, gtk::ButtonsType::None, &format!("Zu github.com/{repository} · {tag} hochladen?"));
        confirm.set_secondary_text(Some("Verwendet dein Konto in der GitHub-CLI. Ein fehlender Entwurf wird neu angelegt. Du veröffentlichst ihn anschließend selbst."));
        let files = gtk::Label::new(Some(&paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n")));
        files.set_xalign(0.0);
        files.set_line_wrap(true);
        files.set_line_wrap_mode(gtk::pango::WrapMode::Char);
        files.set_max_width_chars(64);
        let scroll = gtk::ScrolledWindow::builder().min_content_width(370).max_content_height(220)
            .propagate_natural_height(true).hscrollbar_policy(gtk::PolicyType::Never).build();
        scroll.add(&files);
        confirm.content_area().add(&scroll);
        confirm.add_buttons(&[("Abbrechen", ResponseType::Cancel), ("In Entwurf hochladen", ResponseType::Accept)]);
        confirm.set_default_response(ResponseType::Cancel);
        let (repo, window, button, uri, id) = (repository.clone(), window.clone(), button.clone(), uri.clone(), tab.id);
        confirm.connect_response(move |d, r| {
            d.close();
            if r != ResponseType::Accept || !button.is_sensitive() { return; }
            let Some(w) = window.upgrade() else { return };
            if !w.current_tab().is_some_and(|t| t.id == id && t.mode == Mode::Normal && t.uri() == uri) {
                message(&w.window, "Upload abgebrochen", "Die Zielseite hat sich geändert."); return;
            }
            button.set_sensitive(false);
            button.set_label("Lädt hoch …");
            let (repo, tag, paths, button) = (repo.clone(), tag.clone(), paths.clone(), button.clone());
            glib::MainContext::default().spawn_local(async move {
                let result = gio::spawn_blocking(move || {
                    gh(&["auth","status","--hostname","github.com"]).map_err(|_| SETUP.to_owned())?;
                    upload(&repo, &tag, &paths, gh)
                }).await;
                button.set_sensitive(true);
                button.set_label("Release-Upload");
                match result {
                    Ok(Ok(s)) => message(&w.window, "Release-Entwurf bereit", &s),
                    Ok(Err(e)) => message(&w.window, "Upload nicht abgeschlossen", &e),
                    Err(_) => message(&w.window, "Upload unterbrochen", "Bitte prüfe den Entwurf auf GitHub."),
                }
            });
        });
        confirm.show_all();
    });
    dialog.show_all();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn only_release_pages_get_a_button() {
        for suffix in ["", "/new", "/edit/v0.10.4", "/tag/v0.10.4?test=1"] {
            assert_eq!(repo(&format!("https://github.com/Test-user/p.b/releases{suffix}")).as_deref(), Some("Test-user/p.b"));
        }
        for u in ["http://github.com/a/b/releases", "https://github.com.example/a/b/releases",
            "https://user@github.com/a/b/releases", "https://github.com:9090/a/b/releases",
            "https://github.com/a/b/issues", "https://github.com/a/b/releasesfoo",
            "https://github.com/a/%2Fb/releases", "https://github.com/a/-b/releases"] {
            assert!(repo(u).is_none());
        }
        for tag in ["--draft", "release..x", "test/something", "x'\"","a b","a\n"] {
            assert!(!component(tag));
        }
    }

    fn local_asset() -> PathBuf { std::env::current_dir().unwrap().join("Cargo.toml") }

    #[test]
    fn create_then_resume_without_overwriting() {
        let path = local_asset();
        let data = RefCell::new(serde_json::Value::Null);
        let calls = Cell::new(0);
        let run = |args: &[&str]| {
            assert!(!args.contains(&"--clobber"));
            match args[0] {
                "api" => Ok(if data.borrow().is_null() {String::new()} else {data.borrow().to_string()}),
                "release" if args[1]=="create" => {
                    assert!(args.contains(&"--verify-tag") && args.contains(&"--draft"));
                    data.replace(serde_json::json!({"id":7,"draft":true,"assets":[]}));
                    Ok(String::new())
                },
                "release" if args[1]=="upload" => {
                    assert_eq!(&args[2..6], &["v0.10.4","-R","owner/name","--"]);
                    assert_eq!(args[6], path.to_str().unwrap());
                    let (size,hash) = digest(&path).unwrap();
                    data.borrow_mut()["assets"]=serde_json::json!([{"name":"Cargo.toml","size":size,"digest":hash,"state":"uploaded"}]);
                    calls.set(calls.get()+1);
                    Ok(String::new())
                },
                _ => panic!("unexpected command"),
            }
        };
        for _ in 0..2 {
            assert!(upload("owner/name","v0.10.4",std::slice::from_ref(&path),run).is_ok());
        }
        data.borrow_mut()["assets"][0]["digest"] = serde_json::json!("sha256:mismatch");
        assert!(upload("owner/name","v0.10.4",std::slice::from_ref(&path),run).is_err());
        assert_eq!(calls.get(),1);
    }

    #[test]
    fn no_public_release_or_ambiguous_destinations() {
        for response in [r#"{"id":7,"draft":false,"assets":[]}"#,
            r#"{"id":1,"draft":true,"assets":[]}{"id":2,"draft":true,"assets":[]}"#,"bad response"] {
            let result = upload("org/name","v1",&[local_asset()],|args| {
                assert_eq!(args[0],"api");
                Ok(response.to_string())
            });
            assert!(result.is_err());
        }
        for bad in ["relative", "/tmp/bad#name.deb", "/tmp/ab\ncd","/tmp/.hidden"] {
            assert!(file_name(Path::new(bad)).is_err());
        }
        assert!(upload("org/name","v1",&[local_asset(),local_asset()],|_| unreachable!()).is_err());
        assert!(upload("org/name","--flag",&[local_asset()],|_| unreachable!()).is_err());
    }
}
