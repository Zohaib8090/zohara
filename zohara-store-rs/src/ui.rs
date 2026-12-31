//! The Store's browsing screens: Home, Apps, Games and search. (The Updates page is `updates_ui.rs`.)
//!
//! Every app is shown by the same card (`app_card`): icon, name, publisher, a two-line description and a Get/Remove
//! button; clicking the card opens the details dialog. All buttons for one app stay in step through the shared
//! `InstalledCache`. Search runs on an in-memory copy of the catalog, loaded once in the background, so typing never
//! starts a program or waits on one.

use adw::prelude::*;
use gtk4::prelude::*;
use libadwaita as adw;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::app_info::{get_curated_apps, AppCategory, AppInfo, AppSource};
use crate::backend::{self, InstalledCache};

type Cache = Rc<InstalledCache>;

use crate::requests::Request;

thread_local! {
    /// Set once the window exists; requests that arrive earlier (the first launch is itself a request) wait in `PENDING`.
    static HANDLER: RefCell<Option<Rc<dyn Fn(Request)>>> = const { RefCell::new(None) };
    static PENDING: RefCell<Vec<Request>> = const { RefCell::new(Vec::new()) };
}

/// Something asked the Store to do something: open an app, install a file, show a page.
pub fn handle_request(r: Request) {
    match HANDLER.with(|h| h.borrow().clone()) {
        Some(h) => h(r),
        None => PENDING.with(|p| p.borrow_mut().push(r)),
    }
}

/// The app an `appstream:` id means: an exact package or Flatpak id, the Flatpak one first (ids are not case sensitive).
fn find_by_id(catalog: &[AppInfo], curated: &[AppInfo], id: &str) -> Option<AppInfo> {
    let all = || curated.iter().chain(catalog.iter());
    all().find(|a| a.source == AppSource::Flatpak && a.package_name.eq_ignore_ascii_case(id)).or_else(|| all().find(|a| a.package_name == id)).cloned()
}

/// Most results shown for one search; more than this is a longer list than anyone reads.
const SEARCH_LIMIT: usize = 40;

const CSS: &str = r#"
.nav-pill {
    border-radius: 20px;
    padding: 5px 18px;
    font-weight: 600;
    min-height: 0;
    border: none;
    background: transparent;
}
.nav-pill:checked { background: @accent_bg_color; color: @accent_fg_color; }
.search-row { padding: 6px 20px; }

.hero {
    border-radius: 20px;
    padding: 32px 36px;
    min-height: 190px;
    color: white;
}
.hero-blue { background: linear-gradient(135deg, #1a73e8 0%, #0d47a1 100%); }
.hero-purple { background: linear-gradient(135deg, #7c3aed 0%, #4c1d95 100%); }
.hero-teal { background: linear-gradient(135deg, #0891b2 0%, #065f46 100%); }
.hero-orange { background: linear-gradient(135deg, #ea580c 0%, #7c2d12 100%); }
.hero-title { font-size: 26px; font-weight: 800; color: white; }
.hero-sub { font-size: 14px; color: alpha(white, 0.85); }
.hero-btn, .hero-btn.suggested-action, .hero-btn.destructive-action {
    background: white; color: #1a1a2e; border: none; border-radius: 20px; padding: 6px 24px; font-weight: 700;
}

.section-title { font-size: 19px; font-weight: 800; }
.section-sub { font-size: 13px; opacity: 0.65; }
.page-title { font-size: 24px; font-weight: 800; }

.app-card {
    background: @card_bg_color;
    color: @card_fg_color;
    border-radius: 14px;
    padding: 14px 16px;
    border: 1px solid alpha(currentColor, 0.1);
    transition: border-color 150ms ease, background 150ms ease;
}
.app-card:hover { border-color: alpha(@accent_bg_color, 0.7); background: mix(@card_bg_color, @accent_bg_color, 0.07); }
.card-name { font-weight: 700; font-size: 15px; }
.card-pub { font-size: 12px; opacity: 0.6; }
.card-desc { font-size: 13px; opacity: 0.85; }
.card-meta { font-size: 12px; opacity: 0.6; }
.card-btn { border-radius: 16px; padding: 4px 18px; min-height: 0; font-weight: 600; }
.card-status { font-size: 12px; opacity: 0.85; }
.card-status.error { color: @error_color; opacity: 1; }
progressbar > trough, progressbar > trough > progress { min-height: 6px; border-radius: 3px; }

.chip {
    border-radius: 16px;
    padding: 4px 14px;
    min-height: 0;
    font-size: 13px;
    font-weight: 600;
    background: alpha(currentColor, 0.07);
    border: none;
}
.chip:checked { background: @accent_bg_color; color: @accent_fg_color; }
.badge {
    font-size: 11px; font-weight: 700; padding: 2px 10px; border-radius: 10px;
    background: alpha(currentColor, 0.1);
}
"#;

// ── Window ────────────────────────────────────────────────────────────────────

pub fn build() -> gtk4::Widget {
    let provider = gtk4::CssProvider::new();
    provider.load_from_string(CSS);
    if let Some(display) = gtk4::gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(&display, &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);
    }

    let tv = adw::ToolbarView::new();

    // ── Header: title, navigation tabs, search ──
    let header = adw::HeaderBar::new();
    let app_icon = gtk4::Image::from_icon_name("system-software-install");
    app_icon.set_pixel_size(22);
    header.pack_start(&app_icon);
    let app_label = gtk4::Label::new(Some("Zohara Store"));
    app_label.add_css_class("title-4");
    header.pack_start(&app_label);

    let home_btn = nav_pill("Home", None);
    home_btn.set_active(true);
    let apps_btn = nav_pill("Apps", Some(&home_btn));
    let games_btn = nav_pill("Games", Some(&home_btn));
    let extensions_btn = nav_pill("Extensions", Some(&home_btn));
    extensions_btn.set_visible(crate::extensions::enabled());
    let library_btn = nav_pill("Library", Some(&home_btn));
    let updates_btn = nav_pill("Updates", Some(&home_btn));
    // "Updates (2)" while apps are installing or waiting their turn, so it shows from any page.
    {
        let btn = updates_btn.downgrade();
        let show = move || match btn.upgrade() {
            Some(b) => {
                match crate::downloads::active_count() {
                    0 => b.set_label("Updates"),
                    n => b.set_label(&format!("Updates ({n})")),
                }
                true
            }
            None => false,
        };
        show();
        crate::downloads::on_change(show);
    }
    let nav = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
    nav.set_halign(gtk4::Align::Center);
    for b in [&home_btn, &apps_btn, &games_btn, &extensions_btn, &library_btn, &updates_btn] {
        nav.append(b);
    }
    header.set_title_widget(Some(&nav));

    let search_toggle = gtk4::ToggleButton::new();
    search_toggle.set_icon_name("system-search-symbolic");
    search_toggle.set_tooltip_text(Some("Search (Ctrl+F)"));
    header.pack_end(&search_toggle);
    tv.add_top_bar(&header);

    let search_bar = gtk4::SearchBar::new();
    search_bar.add_css_class("search-row");
    let search_entry = gtk4::SearchEntry::new();
    search_entry.set_hexpand(true);
    search_entry.set_search_delay(200);
    search_entry.set_placeholder_text(Some("Search apps, games, and more…"));
    search_bar.set_child(Some(&search_entry));
    search_toggle.bind_property("active", &search_bar, "search-mode-enabled").bidirectional().sync_create().build();
    tv.add_top_bar(&search_bar);

    // Ctrl+F opens the search box from anywhere in the window.
    {
        let st = search_toggle.clone();
        let trigger = gtk4::ShortcutTrigger::parse_string("<Control>f");
        let action = gtk4::CallbackAction::new(move |_, _| {
            st.set_active(true);
            glib::Propagation::Stop
        });
        let sc = gtk4::ShortcutController::new();
        sc.set_scope(gtk4::ShortcutScope::Global);
        if let Some(t) = trigger {
            sc.add_shortcut(gtk4::Shortcut::new(Some(t), Some(action)));
        }
        tv.add_controller(sc);
    }

    // ── Pages ──
    let cache: Cache = Rc::new(InstalledCache::load());
    let stack = gtk4::Stack::new();
    stack.set_transition_type(gtk4::StackTransitionType::Crossfade);
    stack.set_transition_duration(120);

    // Sections' "See all" buttons switch tabs through the pills, so the highlighted tab stays right.
    let go_apps: Rc<dyn Fn()> = { let b = apps_btn.clone(); Rc::new(move || b.set_active(true)) };
    let go_games: Rc<dyn Fn()> = { let b = games_btn.clone(); Rc::new(move || b.set_active(true)) };

    stack.add_named(&build_home_page(&cache, go_apps, go_games), Some("home"));
    stack.add_named(&build_browse_page(false, &cache), Some("apps"));
    stack.add_named(&build_browse_page(true, &cache), Some("games"));
    let search_page = SearchPage::new();
    stack.add_named(&search_page.widget, Some("search"));
    stack.add_named(&build_library_page(&cache, &stack), Some("library"));
    stack.add_named(&crate::updates_ui::build_page(), Some("updates"));
    stack.add_named(&build_extensions_page(&cache), Some("extensions"));
    follow_extensions_switch(&extensions_btn, &home_btn);

    // The tab to return to when the search box is emptied.
    let last_tab = Rc::new(RefCell::new(String::from("home")));
    for (btn, name) in [(&home_btn, "home"), (&apps_btn, "apps"), (&games_btn, "games"), (&extensions_btn, "extensions"), (&library_btn, "library"), (&updates_btn, "updates")] {
        let (s, last) = (stack.clone(), last_tab.clone());
        btn.connect_toggled(move |b| {
            if b.is_active() {
                *last.borrow_mut() = name.to_string();
                s.set_visible_child_name(name);
            }
        });
    }
    // ── Search: the catalog is read once in the background, then every search is in memory ──
    let catalog: Rc<RefCell<Vec<AppInfo>>> = Rc::new(RefCell::new(Vec::new()));
    let catalog_ready = Rc::new(Cell::new(false));
    let curated = Rc::new(get_curated_apps());
    let search_page = Rc::new(search_page);

    // Names the repositories already carry, so the AUR group only shows what they do not.
    let known: Rc<RefCell<std::collections::HashSet<String>>> = Rc::new(RefCell::new(Default::default()));
    let aur_generation = Rc::new(Cell::new(0u64));

    let run_search: Rc<dyn Fn()> = {
        let (entry, stack, last, page, cache) = (search_entry.clone(), stack.clone(), last_tab.clone(), search_page.clone(), cache.clone());
        let (catalog, ready, curated) = (catalog.clone(), catalog_ready.clone(), curated.clone());
        let (known, aur_generation) = (known.clone(), aur_generation.clone());
        Rc::new(move || {
            let query = entry.text().trim().to_string();
            aur_generation.set(aur_generation.get() + 1);
            if query.is_empty() {
                stack.set_visible_child_name(&last.borrow());
                return;
            }
            if query.chars().count() < 2 {
                return;
            }
            let mut results = backend::search_catalog(&curated, &catalog.borrow(), &query, SEARCH_LIMIT);
            // extensions have their own page; the program that runs them belongs to the switch in Settings
            results.retain(|a| !crate::extensions::is_extension(&a.package_name) && a.package_name != "zohara-extensions");
            page.show(&query, results, &cache, ready.get());
            stack.set_visible_child_name("search");

            // The AUR is searched on its own server (it is far too big to keep a copy of), a moment after typing stops.
            if query.chars().count() >= 3 {
                let my = aur_generation.get();
                let (page, cache, known, generation) = (page.clone(), cache.clone(), known.clone(), aur_generation.clone());
                let q = query.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(600), move || {
                    if generation.get() != my {
                        return; // typed something else meanwhile
                    }
                    let (tx, rx) = std::sync::mpsc::channel();
                    let q2 = q.clone();
                    std::thread::spawn(move || {
                        let _ = tx.send(crate::aur::search(&q2));
                    });
                    glib::timeout_add_local(std::time::Duration::from_millis(150), move || match rx.try_recv() {
                        Ok(res) => {
                            if generation.get() == my {
                                match res {
                                    Ok(found) => {
                                        let shown = crate::aur::pick(found, &known.borrow(), 6);
                                        page.show_aur(shown.iter().map(crate::aur::to_app).collect(), &cache, None);
                                    }
                                    Err(e) => page.show_aur(Vec::new(), &cache, Some(e)),
                                }
                            }
                            glib::ControlFlow::Break
                        }
                        Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                        Err(_) => glib::ControlFlow::Break,
                    });
                });
            }
        })
    };
    {
        let run = run_search.clone();
        search_entry.connect_search_changed(move |_| run());
    }
    {
        // Read the catalog; if a source could not be read (offline), say so and try again a minute later, a few times.
        let start: Rc<RefCell<Option<Rc<dyn Fn(u32)>>>> = Rc::new(RefCell::new(None));
        let (catalog, ready, run, known, page, start2) = (catalog.clone(), catalog_ready.clone(), run_search.clone(), known.clone(), search_page.clone(), start.clone());
        let load: Rc<dyn Fn(u32)> = Rc::new(move |retries_left: u32| {
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(backend::load_catalog());
            });
            let (catalog, ready, run, known, page, start3) = (catalog.clone(), ready.clone(), run.clone(), known.clone(), page.clone(), start2.clone());
            glib::timeout_add_local(std::time::Duration::from_millis(250), move || match rx.try_recv() {
                Ok(cat) => {
                    *known.borrow_mut() = cat.apps.iter().filter(|a| a.source == AppSource::Pacman).map(|a| a.package_name.clone()).collect();
                    *catalog.borrow_mut() = cat.apps;
                    ready.set(true);
                    page.set_warning(&cat.notes.join(" "));
                    run(); // results typed before the catalog arrived get filled in now
                    if !cat.notes.is_empty() && retries_left > 0 {
                        let again = start3.borrow().clone();
                        glib::timeout_add_local_once(std::time::Duration::from_secs(60), move || {
                            if let Some(f) = again {
                                f(retries_left - 1);
                            }
                        });
                    }
                    glib::ControlFlow::Break
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                Err(_) => {
                    ready.set(true);
                    glib::ControlFlow::Break
                }
            });
        });
        *start.borrow_mut() = Some(load.clone());
        load(5);
    }

    // ── Requests from outside: appstream:// links, .flatpakref and AppImage files, --page ──
    {
        let (stack_w, cache, catalog, ready, curated) = (stack.clone(), cache.clone(), catalog.clone(), catalog_ready.clone(), curated.clone());
        let (entry, toggle, updates_btn) = (search_entry.clone(), search_toggle.clone(), updates_btn.clone());
        let extensions_btn = extensions_btn.clone();
        let handler: Rc<dyn Fn(Request)> = Rc::new(move |req: Request| {
            let from: gtk4::Widget = stack_w.clone().upcast();
            match req {
                Request::Page(p) => {
                    if p == "updates" {
                        updates_btn.set_active(true);
                    }
                    if p == "extensions" {
                        if crate::extensions::enabled() {
                            extensions_btn.set_visible(true);
                            extensions_btn.set_active(true);
                        } else {
                            say_extensions_are_off(&stack_w);
                        }
                    }
                }
                Request::AppStream(id) => open_by_id(from, catalog.clone(), ready.clone(), curated.clone(), cache.clone(), id, entry.clone(), toggle.clone(), 0),
                Request::File(path) => {
                    let search: Rc<dyn Fn(String)> = {
                        let (entry, toggle) = (entry.clone(), toggle.clone());
                        Rc::new(move |term: String| {
                            toggle.set_active(true);
                            entry.set_text(&term);
                        })
                    };
                    handle_file(from, path, catalog.clone(), ready.clone(), curated.clone(), cache.clone(), search, entry.clone(), toggle.clone());
                }
            }
        });
        HANDLER.with(|h| *h.borrow_mut() = Some(handler.clone()));
        for r in PENDING.with(|p| std::mem::take(&mut *p.borrow_mut())) {
            handler(r);
        }
    }

    tv.set_content(Some(&stack));
    tv.upcast()
}

/// Opens the page of the app an `appstream:` link names, waiting for the catalog if it is still loading.
#[allow(clippy::too_many_arguments)]
fn open_by_id(
    from: gtk4::Widget,
    catalog: Rc<RefCell<Vec<AppInfo>>>,
    ready: Rc<Cell<bool>>,
    curated: Rc<Vec<AppInfo>>,
    cache: Cache,
    id: String,
    entry: gtk4::SearchEntry,
    toggle: gtk4::ToggleButton,
    tries: u32,
) {
    if let Some(app) = find_by_id(&catalog.borrow(), &curated, &id) {
        show_details(&from, &app, &cache);
        return;
    }
    if !ready.get() && tries < 60 {
        glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || open_by_id(from, catalog, ready, curated, cache, id, entry, toggle, tries + 1));
        return;
    }
    // Not in any source the Store knows: search for it, so the person sees what is close.
    toggle.set_active(true);
    entry.set_text(&id);
}

/// A file handed to the Store: a `.flatpakref` (Flathub's "Install" button), an AppImage (GitHub releases), a `.deb`.
#[allow(clippy::too_many_arguments)]
fn handle_file(
    from: gtk4::Widget,
    path: std::path::PathBuf,
    catalog: Rc<RefCell<Vec<AppInfo>>>,
    ready: Rc<Cell<bool>>,
    curated: Rc<Vec<AppInfo>>,
    cache: Cache,
    search: Rc<dyn Fn(String)>,
    entry: gtk4::SearchEntry,
    toggle: gtk4::ToggleButton,
) {
    use crate::requests::{self, Kind};
    let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("that file").to_string();
    if !path.is_file() {
        show_error(&from, "Can't open that file", &format!("{file_name} isn't there any more."));
        return;
    }
    match requests::kind_of(&path) {
        Kind::FlatpakRef => {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            match requests::parse_flatpakref(&text.chars().take(65536).collect::<String>()) {
                None => show_error(&from, "Not a Flatpak app file", "That file doesn't describe an app the Store can install."),
                Some(r) if find_by_id(&catalog.borrow(), &curated, &r.name).is_some() || !ready.get() => {
                    open_by_id(from, catalog, ready, curated, cache, r.name, entry, toggle, 0)
                }
                Some(r) if requests::is_flathub(&r.url) || r.url.is_empty() => {
                    // Flathub's own file for an app the local list doesn't have yet (a new or beta app): offer it as it is.
                    let app = AppInfo {
                        id: r.name.clone(),
                        name: if r.title.is_empty() { r.name.clone() } else { r.title.clone() },
                        publisher: "Flathub".into(),
                        description: String::new(),
                        icon_name: r.name.clone(),
                        source: AppSource::Flatpak,
                        package_name: r.name,
                        category: AppCategory::Utilities,
                        rating: 0.0,
                    };
                    show_details(&from, &app, &cache);
                }
                Some(r) => show_error(
                    &from,
                    "That app isn't from Flathub",
                    &format!("{} comes from another Flatpak source ({}). The Store only installs Flatpak apps from Flathub.", if r.title.is_empty() { &r.name } else { &r.title }, r.url),
                ),
            }
        }
        Kind::AppImage => confirm_appimage(from, path, cache),
        Kind::FlatpakBundle => confirm_bundle(from, path, cache),
        Kind::Deb => {
            let term = requests::deb_search_term(&file_name);
            let d = adw::AlertDialog::new(
                Some("Debian packages can't be installed here"),
                Some(&format!("{file_name} is made for Debian and Ubuntu, so it can't be installed directly on Zohara. The Store can look for the same app on Flathub or the AUR.")),
            );
            d.add_responses(&[("close", "Close"), ("search", &format!("Search for “{term}”"))]);
            d.set_default_response(Some("search"));
            d.set_close_response("close");
            d.connect_response(None, move |_, r| {
                if r == "search" {
                    search(term.clone());
                }
            });
            d.present(Some(&from));
        }
        Kind::Unknown => show_error(&from, "The Store can't install that", &format!("{file_name} isn't a kind of file the Store knows how to install (Flatpak app files and AppImages are).")),
    }
}

fn human_size(bytes: u64) -> String {
    const U: [&str; 4] = ["B", "KB", "MB", "GB"];
    let (mut v, mut i) = (bytes as f64, 0);
    while v >= 1024.0 && i < U.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 { format!("{bytes} B") } else { format!("{v:.1} {}", U[i]) }
}

/// Asks before installing a `.flatpak` file (an app in a single file, e.g. from a GitHub release), then installs it for
/// this person only, showing what Flatpak says while it works.
fn confirm_bundle(from: gtk4::Widget, path: std::path::PathBuf, cache: Cache) {
    use std::io::Read;
    let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
    let mut head = Vec::new();
    let _ = std::fs::File::open(&path).and_then(|f| f.take(1 << 20).read_to_end(&mut head));
    let Some(info) = crate::requests::parse_bundle_head(&head) else {
        show_error(&from, "Not a Flatpak app file", &format!("{file_name} doesn't look like a Flatpak app. It may be damaged or only partly downloaded."));
        return;
    };
    if !info.is_app {
        show_error(&from, "That isn't an app", &format!("{file_name} holds a Flatpak runtime (shared parts apps use), not an app you can open."));
        return;
    }
    let mine = std::process::Command::new("flatpak").arg("--default-arch").output().ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    if !mine.is_empty() && mine != info.arch {
        show_error(&from, "Made for another kind of computer", &format!("{file_name} is built for {}, but this computer is {mine}. Look for the {mine} download.", info.arch));
        return;
    }
    let name = crate::requests::bundle_title(&info.id);
    let size = std::fs::metadata(&path).map(|m| human_size(m.len())).unwrap_or_default();
    let d = adw::AlertDialog::new(
        Some(&format!("Install {name}?")),
        Some(&format!(
            "{file_name} ({size}) is a Flatpak app from the internet. Zohara has not checked it. It runs inside Flatpak's sandbox, but it can ask for access to your files, so only install it if you trust where it came from. It is installed for your account only, no administrator password is needed, and parts it needs may be downloaded from Flathub."
        )),
    );
    d.add_responses(&[("cancel", "Cancel"), ("install", "Install")]);
    d.set_response_appearance("install", adw::ResponseAppearance::Suggested);
    d.set_default_response(Some("cancel"));
    d.set_close_response("cancel");
    let from2 = from.clone();
    d.connect_response(None, move |_, r| {
        if r != "install" {
            return;
        }
        let (from, cache, id, name, p) = (from2.clone(), cache.clone(), info.id.clone(), name.clone(), path.clone());
        run_with_log(&from, &format!("Installing {name}"), move |tx| backend::flatpak_install_bundle(&p, tx), move |ok| {
            if ok {
                cache.set_installed(&AppSource::Flatpak, &id, true);
            }
            ok.then(|| id.clone())
        });
    });
    d.present(Some(&from));
}

/// A small window that shows a job's output while it runs. When it succeeds, `after(true)` may return an app id, which
/// adds an Open button.
fn run_with_log(
    parent: &gtk4::Widget,
    title: &str,
    work: impl FnOnce(&std::sync::mpsc::Sender<String>) -> Result<(), String> + Send + 'static,
    after: impl Fn(bool) -> Option<String> + 'static,
) {
    let dialog = adw::Dialog::new();
    dialog.set_title(title);
    dialog.set_content_width(620);
    dialog.set_can_close(false);
    let body = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    body.set_margin_top(14);
    body.set_margin_bottom(16);
    body.set_margin_start(16);
    body.set_margin_end(16);
    let head = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    let spinner = gtk4::Spinner::new();
    spinner.start();
    head.append(&spinner);
    let status = gtk4::Label::new(Some("Working… this can take a few minutes."));
    status.set_xalign(0.0);
    status.set_wrap(true);
    status.set_hexpand(true);
    head.append(&status);
    body.append(&head);
    let log = gtk4::TextBuffer::new(None);
    let view = gtk4::TextView::with_buffer(&log);
    view.set_editable(false);
    view.set_monospace(true);
    view.set_cursor_visible(false);
    let sc = gtk4::ScrolledWindow::new();
    sc.set_min_content_height(220);
    sc.set_child(Some(&view));
    body.append(&sc);
    let actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    actions.set_halign(gtk4::Align::End);
    let open = gtk4::Button::with_label("Open");
    open.add_css_class("suggested-action");
    open.set_visible(false);
    let close = gtk4::Button::with_label("Close");
    close.set_sensitive(false);
    actions.append(&open);
    actions.append(&close);
    body.append(&actions);
    dialog.set_child(Some(&body));
    {
        let d = dialog.clone();
        close.connect_clicked(move |_| {
            d.set_can_close(true);
            d.close();
        });
    }
    dialog.present(Some(parent));

    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let (done_tx, done_rx) = std::sync::mpsc::channel::<Result<(), String>>();
    std::thread::spawn(move || {
        let r = work(&tx);
        let _ = done_tx.send(r);
    });
    glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
        while let Ok(line) = rx.try_recv() {
            let mut end = log.end_iter();
            log.insert(&mut end, &format!("{line}\n"));
            let mark = log.create_mark(None, &log.end_iter(), false);
            view.scroll_to_mark(&mark, 0.0, false, 0.0, 0.0);
            log.delete_mark(&mark);
        }
        match done_rx.try_recv() {
            Ok(result) => {
                spinner.stop();
                spinner.set_visible(false);
                close.set_sensitive(true);
                match &result {
                    Ok(()) => {
                        status.set_text("Done. It is in your app menu. To remove it later, use the Library tab.");
                        if let Some(id) = after(true) {
                            open.set_visible(true);
                            open.connect_clicked(move |_| {
                                let _ = std::process::Command::new("flatpak").args(["run", &id]).spawn();
                            });
                        }
                    }
                    Err(e) => {
                        let _ = after(false);
                        status.set_text(e);
                    }
                }
                glib::ControlFlow::Break
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
            Err(_) => glib::ControlFlow::Break,
        }
    });
}

/// Asks before installing an AppImage, then copies it in and adds it to the menu.
fn confirm_appimage(from: gtk4::Widget, path: std::path::PathBuf, cache: Cache) {
    let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
    let name = crate::appimage::guess_name(&file_name);
    let size = std::fs::metadata(&path).map(|m| human_size(m.len())).unwrap_or_default();
    let d = adw::AlertDialog::new(
        Some(&format!("Install {name}?")),
        Some(&format!(
            "{file_name} ({size}) is an AppImage: a program from the internet that runs with your account's access. Zohara has not checked it. It is copied into your own folder and added to the menu, and no administrator password is needed. Only install it if you trust where it came from."
        )),
    );
    d.add_responses(&[("cancel", "Cancel"), ("install", "Install")]);
    d.set_response_appearance("install", adw::ResponseAppearance::Suggested);
    d.set_default_response(Some("cancel"));
    d.set_close_response("cancel");
    let from2 = from.clone();
    d.connect_response(None, move |_, r| {
        if r != "install" {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let p = path.clone();
        std::thread::spawn(move || {
            let _ = tx.send(crate::appimage::install(&p, &crate::appimage::Dirs::for_user()));
        });
        let (from, cache) = (from2.clone(), cache.clone());
        glib::timeout_add_local(std::time::Duration::from_millis(150), move || match rx.try_recv() {
            Ok(Ok(done)) => {
                cache.set_installed(&AppSource::AppImage, &done.slug, true);
                let ok = adw::AlertDialog::new(Some(&format!("{} is installed", done.name)), Some("It is in your app menu. To remove it later, use the Library tab."));
                ok.add_responses(&[("ok", "OK"), ("open", "Open")]);
                ok.set_default_response(Some("open"));
                ok.set_close_response("ok");
                let slug = done.slug.clone();
                ok.connect_response(None, move |_, r| {
                    if r == "open" {
                        let _ = std::process::Command::new("gtk-launch").arg(format!("zohara-appimage-{slug}")).spawn();
                    }
                });
                ok.present(Some(&from));
                glib::ControlFlow::Break
            }
            Ok(Err(e)) => {
                show_error(&from, "Couldn't install it", &e);
                glib::ControlFlow::Break
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
            Err(_) => glib::ControlFlow::Break,
        });
    });
    d.present(Some(&from));
}

// ── Extensions ────────────────────────────────────────────────────────────────

/// The Extensions button is there while the switch in Settings is on, also when that changes while the Store is open.
fn follow_extensions_switch(button: &gtk4::ToggleButton, home: &gtk4::ToggleButton) {
    let Some(file) = crate::extensions::file() else { return };
    let watch = gtk4::gio::File::for_path(file).monitor_file(gtk4::gio::FileMonitorFlags::WATCH_MOVES, gtk4::gio::Cancellable::NONE);
    let Ok(watch) = watch else { return };
    let (button, home) = (button.downgrade(), home.clone());
    watch.connect_changed(move |_, _, _, _| {
        let Some(button) = button.upgrade() else { return };
        let on = crate::extensions::enabled();
        if !on && button.is_active() {
            home.set_active(true); // its page goes with it
        }
        button.set_visible(on);
        show_states();
    });
    // it watches for as long as it exists, and the window is there until the Store ends
    std::mem::forget(watch);
}

/// Settings, on the list of extensions, at the one of `package` if there is one.
fn open_settings(package: Option<&str>) {
    let page = package.map_or("Extensions".to_string(), |p| format!("Extensions/{}", crate::extensions::id(p)));
    if let Ok(mut child) = std::process::Command::new("zohara-settings").args(["--page", &page]).spawn() {
        std::thread::spawn(move || child.wait());
    }
}

/// What the person said yes to in the window before the installation.
#[derive(Clone)]
struct Agreed {
    offer: crate::extensions::Offer,
    allow: Vec<String>,
}

fn permission_rows(all: &[crate::extensions::Permission], hosts: &[String], optional: bool) -> (gtk4::ListBox, Vec<(String, adw::SwitchRow)>) {
    let list = gtk4::ListBox::new();
    list.set_selection_mode(gtk4::SelectionMode::None);
    list.add_css_class("boxed-list");
    let mut switches = Vec::new();
    for p in all {
        let explain = match p.id.as_str() {
            "network" => format!("{}. The servers: {}", p.explain, hosts.join(", ")),
            _ => p.explain.clone(),
        };
        let row: adw::ActionRow = if optional {
            let row = adw::SwitchRow::new();
            row.set_active(true);
            switches.push((p.id.clone(), row.clone()));
            row.upcast()
        } else {
            adw::ActionRow::new()
        };
        row.set_title(&glib::markup_escape_text(&p.title));
        row.set_subtitle(&glib::markup_escape_text(&explain));
        list.append(&row);
    }
    (list, switches)
}

/// The window before the password: what the extension may do once it is on. `go` runs on Install, and nothing at all happens on Cancel. One that
/// asks for nothing is not worth a question.
fn ask_permissions(from: &gtk4::Widget, app: &AppInfo, offer: crate::extensions::Offer, go: impl Fn(Agreed) + 'static) {
    let Some(declared) = offer.declared.clone() else {
        show_error(from, &format!("{} wasn't installed", app.name), "Its package doesn't say which permissions it needs. Install the updates in Settings, then try again.");
        return;
    };
    let words = crate::extensions::describe(&declared.needs).and_then(|needs| Ok((needs, crate::extensions::describe(&declared.optional)?)));
    let (needs, optional) = match words {
        Ok(words) => words,
        Err(unknown) => {
            let why = format!("It asks for a permission that this computer doesn't know yet (“{unknown}”). Install the updates in Settings, then try again.");
            show_error(from, &format!("{} wasn't installed", app.name), &why);
            return;
        }
    };
    if needs.is_empty() && optional.is_empty() {
        go(Agreed { offer, allow: Vec::new() });
        return;
    }
    let d = adw::AlertDialog::new(Some(&format!("Install {}?", app.name)), None);
    let all = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    let mut switches = Vec::new();
    for (title, permissions, is_optional) in [("It needs these permissions", &needs, false), ("It can do without these", &optional, true)] {
        if permissions.is_empty() {
            continue;
        }
        let heading = gtk4::Label::new(Some(title));
        heading.add_css_class("heading");
        heading.set_xalign(0.0);
        heading.set_margin_top(6);
        all.append(&heading);
        let (list, some) = permission_rows(permissions, &declared.hosts, is_optional);
        all.append(&list);
        switches.extend(some);
    }
    let after = gtk4::Label::new(Some("It stays off until you turn it on in Settings, where you can change these at any time."));
    after.add_css_class("dim-label");
    after.set_xalign(0.0);
    after.set_wrap(true);
    after.set_margin_top(6);
    all.append(&after);
    d.set_extra_child(Some(&all));
    d.add_responses(&[("cancel", "Cancel"), ("install", "Install")]);
    d.set_response_appearance("install", adw::ResponseAppearance::Suggested);
    d.set_prefer_wide_layout(true);
    d.set_default_response(Some("cancel"));
    d.set_close_response("cancel");
    d.connect_response(Some("install"), move |_, _| {
        let mut allow = declared.needs.clone();
        allow.extend(switches.iter().filter(|(_, row)| row.is_active()).map(|(id, _)| id.clone()));
        go(Agreed { offer: offer.clone(), allow });
    });
    d.present(Some(from));
}

/// Installing never turns one on, so this says what is left to do, and leads there.
fn say_what_is_left(from: &gtk4::Widget, app: &AppInfo) {
    use crate::extensions::State;
    let is_theme = crate::extensions::is_keyboard_theme(&app.package_name);
    let first = match crate::extensions::state(&app.package_name) {
        State::On => return,
        State::Off => "",
        State::AllOff => "Zohara Extensions as a whole is switched off, so turn that on first. ",
    };
    let (title, then) = if is_theme {
        ("it isn't in use yet", "Choose it in Settings, under Keyboard theme.")
    } else {
        ("it's still off", "Turn it on in Settings when you want to use it.")
    };
    let d = adw::AlertDialog::new(Some(&format!("{} is installed, but {title}", app.name)), Some(&format!("{first}{then}")));
    d.add_responses(&[("later", "Later"), ("settings", "Open Settings")]);
    d.set_response_appearance("settings", adw::ResponseAppearance::Suggested);
    d.set_default_response(Some("settings"));
    d.set_close_response("later");
    let package = app.package_name.clone();
    d.connect_response(Some("settings"), move |_, _| open_settings(Some(&package)));
    d.present(Some(from));
}

thread_local! {
    /// The lines on cards that say whether an extension is on.
    static STATES: RefCell<Vec<(glib::WeakRef<gtk4::Label>, String)>> = const { RefCell::new(Vec::new()) };
}

/// Settings writes the same file while the Store is open.
fn show_states() {
    STATES.with_borrow_mut(|all| {
        all.retain(|(label, package)| label.upgrade().map(|l| l.set_text(&extension_meta(package))).is_some());
    });
}

fn extension_meta(package: &str) -> String {
    use crate::extensions::State;
    let is_theme = crate::extensions::is_keyboard_theme(package);
    let what = if is_theme { "Keyboard theme" } else { "Extension" };
    if !crate::extensions::is_installed(package) {
        return what.into();
    }
    match (crate::extensions::state(package), is_theme) {
        (State::On, true) => "In use".into(),
        (State::On, false) => "On".into(),
        (_, true) => "Installed, not in use".into(),
        (_, false) => "Installed, still off".into(),
    }
}

/// Somebody asked for the page from outside the Store while the switch in Settings is off.
fn say_extensions_are_off(from: &impl IsA<gtk4::Widget>) {
    let d = adw::AlertDialog::new(
        Some("Extensions are off"),
        Some("To see them here, turn on Zohara Extensions in Settings, under Apps > Extensions."),
    );
    d.add_responses(&[("close", "Close"), ("settings", "Open Settings")]);
    d.set_default_response(Some("settings"));
    d.set_close_response("close");
    d.connect_response(Some("settings"), |_, _| open_settings(None));
    d.present(Some(from));
}

/// The Extensions page: every extension of Zohara's own source. Read anew each time it is shown.
fn build_extensions_page(cache: &Cache) -> gtk4::Widget {
    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    let clamp = adw::Clamp::new();
    clamp.set_maximum_size(1100);
    clamp.set_tightening_threshold(900);
    let page = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    page.set_margin_top(24);
    page.set_margin_bottom(40);
    page.set_margin_start(24);
    page.set_margin_end(24);

    let top = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    let texts = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    texts.set_hexpand(true);
    let title = gtk4::Label::new(Some("Extensions"));
    title.add_css_class("page-title");
    title.set_xalign(0.0);
    let sub = gtk4::Label::new(Some("Small programs that work on top of whatever you are using. A new one stays off until you turn it on in Settings."));
    sub.add_css_class("section-sub");
    sub.set_xalign(0.0);
    sub.set_wrap(true);
    texts.append(&title);
    texts.append(&sub);
    top.append(&texts);
    let settings = gtk4::Button::with_label("Open Settings");
    settings.set_valign(gtk4::Align::Center);
    settings.connect_clicked(|_| open_settings(None));
    top.append(&settings);
    page.append(&top);

    let holder = gtk4::Box::new(gtk4::Orientation::Vertical, 32);
    page.append(&holder);
    clamp.set_child(Some(&page));
    scroll.set_child(Some(&clamp));

    let cache = cache.clone();
    scroll.connect_map(move |_| {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(crate::extensions::all());
        });
        let (holder, cache) = (holder.downgrade(), cache.clone());
        glib::timeout_add_local(std::time::Duration::from_millis(60), move || match rx.try_recv() {
            Ok(all) => {
                let Some(holder) = holder.upgrade() else { return glib::ControlFlow::Break };
                while let Some(old) = holder.first_child() {
                    holder.remove(&old);
                }
                if all.is_empty() {
                    let none = adw::StatusPage::new();
                    none.set_icon_name(Some("zohara-store-extension"));
                    none.set_title("No extensions yet");
                    none.set_description(Some("Your update channel does not have any. Check for updates in Settings, then look again."));
                    holder.append(&none);
                } else {
                    let (themes, programs): (Vec<_>, Vec<_>) =
                        all.into_iter().partition(|a| crate::extensions::is_keyboard_theme(&a.package_name));
                    if !programs.is_empty() {
                        holder.append(&app_grid(&programs, &cache));
                    }
                    if !themes.is_empty() {
                        let about = "Looks for the on-screen keyboard of Zohara's own desktop. Install one, then choose it in Settings.";
                        holder.append(&section("Keyboard themes", about, themes, &cache, None));
                    }
                }
                glib::ControlFlow::Break
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
            Err(_) => glib::ControlFlow::Break,
        });
    });
    scroll.upcast()
}

/// The Library tab: every app installed with the Store, each with its Remove button. Rebuilt whenever the tab is shown
/// and whenever something is installed or removed.
fn build_library_page(cache: &Cache, stack: &gtk4::Stack) -> gtk4::Widget {
    let inner = gtk4::Box::new(gtk4::Orientation::Vertical, 14);
    inner.set_margin_top(16);
    inner.set_margin_bottom(24);
    inner.set_margin_start(16);
    inner.set_margin_end(16);
    let title = gtk4::Label::new(Some("Library"));
    title.add_css_class("page-title");
    title.set_xalign(0.0);
    inner.append(&title);
    let subtitle = gtk4::Label::new(Some("Apps installed on this computer."));
    subtitle.add_css_class("section-sub");
    subtitle.set_xalign(0.0);
    inner.append(&subtitle);
    let content = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    inner.append(&content);

    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    let clamp = adw::Clamp::new();
    clamp.set_maximum_size(1000);
    clamp.set_child(Some(&inner));
    scroll.set_child(Some(&clamp));

    let generation = Rc::new(Cell::new(0u32));
    let refresh: Rc<dyn Fn()> = {
        let (cache, content, subtitle, generation) = (cache.clone(), content.clone(), subtitle.clone(), generation.clone());
        Rc::new(move || {
            // Reading the Flatpak list takes a moment: do it off the UI thread and ignore answers that were
            // overtaken by a newer refresh.
            let mine = generation.get() + 1;
            generation.set(mine);
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let mut arch = crate::library::arch_apps();
                arch.extend(crate::library::appimage_apps());
                let _ = tx.send((crate::library::load_record(), arch, crate::updates::flatpak_installed()));
            });
            let (cache, content, subtitle, generation) =
                (cache.clone(), content.clone(), subtitle.clone(), generation.clone());
            glib::timeout_add_local(std::time::Duration::from_millis(100), move || match rx.try_recv() {
                Ok((recorded, arch, flatpaks)) => {
                    if generation.get() != mine {
                        return glib::ControlFlow::Break;
                    }
                    let apps = crate::library::entries(recorded, arch, &flatpaks, |s, p| cache.is_installed(s, p));
                    while let Some(c) = content.first_child() {
                        content.remove(&c);
                    }
                    if apps.is_empty() {
                        subtitle.set_text("Apps installed on this computer.");
                        let empty = adw::StatusPage::builder()
                            .icon_name("folder-download-symbolic")
                            .title("Your library is empty")
                            .description("Apps you install will show up here.")
                            .build();
                        content.append(&empty);
                    } else {
                        subtitle.set_text(&format!("{} installed on this computer.", if apps.len() == 1 { "1 app".to_string() } else { format!("{} apps", apps.len()) }));
                        // Where each app comes from: the AUR and AppImages are community-made files, so they sit apart.
                        let (aur, rest): (Vec<AppInfo>, Vec<AppInfo>) = apps.iter().cloned().partition(|a| a.source == AppSource::Aur);
                        let (images, normal): (Vec<AppInfo>, Vec<AppInfo>) = rest.into_iter().partition(|a| a.source == AppSource::AppImage);
                        let section = |title: &str, sub: &str, list: &[AppInfo]| {
                            let h = gtk4::Label::new(Some(title));
                            h.add_css_class("section-title");
                            h.set_xalign(0.0);
                            h.set_margin_top(18);
                            content.append(&h);
                            let s = gtk4::Label::new(Some(sub));
                            s.add_css_class("section-sub");
                            s.set_xalign(0.0);
                            s.set_wrap(true);
                            content.append(&s);
                            content.append(&app_grid(list, &cache));
                        };
                        if !normal.is_empty() {
                            content.append(&app_grid(&normal, &cache));
                        }
                        if !aur.is_empty() {
                            section("Installed from the AUR", "Built on this computer from community scripts. Nothing updates these automatically.", &aur);
                        }
                        if !images.is_empty() {
                            section("AppImages", "Single-file apps kept in your own folder. To update one, install the newer file.", &images);
                        }
                    }
                    glib::ControlFlow::Break
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                Err(_) => glib::ControlFlow::Break,
            });
        })
    };
    // Shown: read it fresh.
    {
        let refresh = refresh.clone();
        stack.connect_visible_child_name_notify(move |s| {
            if s.visible_child_name().as_deref() == Some("library") {
                refresh();
            }
        });
    }
    // Something was installed or removed: rebuild once the change has finished notifying (a listener must not
    // create new buttons while the cache is still going through its listeners).
    {
        let (refresh, stack) = (refresh.clone(), stack.clone());
        cache.on_change(move || {
            if stack.visible_child_name().as_deref() == Some("library") {
                let refresh = refresh.clone();
                glib::idle_add_local_once(move || refresh());
            }
            true
        });
    }
    scroll.upcast()
}

fn nav_pill(label: &str, group: Option<&gtk4::ToggleButton>) -> gtk4::ToggleButton {
    let b = gtk4::ToggleButton::with_label(label);
    b.add_css_class("nav-pill");
    if let Some(g) = group {
        b.set_group(Some(g));
    }
    b
}

// ── Home ──────────────────────────────────────────────────────────────────────

fn build_home_page(cache: &Cache, go_apps: Rc<dyn Fn()>, go_games: Rc<dyn Fn()>) -> gtk4::Widget {
    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    let clamp = adw::Clamp::new();
    clamp.set_maximum_size(1100);
    clamp.set_tightening_threshold(900);

    let page = gtk4::Box::new(gtk4::Orientation::Vertical, 30);
    page.set_margin_top(24);
    page.set_margin_bottom(40);
    page.set_margin_start(24);
    page.set_margin_end(24);

    page.append(&hero_carousel(cache));
    page.append(&section(
        "Editor's picks",
        "Good places to start",
        picks_apps(),
        cache,
        Some(go_apps.clone()),
    ));
    page.append(&own_apps_section(cache));
    page.append(&section("Top games", "Free games to try", top_games(), cache, Some(go_games)));
    page.append(&section("For developers", "Editors, version control and tools", dev_apps(), cache, Some(go_apps)));

    clamp.set_child(Some(&page));
    scroll.set_child(Some(&clamp));
    scroll.upcast()
}

/// A few featured apps, one per slide, with dots underneath; the slides turn by themselves every few seconds.
fn hero_carousel(cache: &Cache) -> gtk4::Widget {
    let outer = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    let carousel = adw::Carousel::new();
    carousel.set_allow_scroll_wheel(false);

    let all = get_curated_apps();
    let mut slides = 0;
    for (id, css) in [("firefox", "hero-blue"), ("steam", "hero-purple"), ("gimp", "hero-teal"), ("vscodium", "hero-orange")] {
        let Some(app) = all.iter().find(|a| a.id == id) else { continue };
        let slide = gtk4::Box::new(gtk4::Orientation::Horizontal, 20);
        slide.set_hexpand(true);
        slide.add_css_class("hero");
        slide.add_css_class(css);
        let icon = create_app_icon(&app.icon_name, &app.id, 84);
        icon.set_valign(gtk4::Align::Center);
        slide.append(&icon);
        let col = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        col.set_valign(gtk4::Align::Center);
        col.set_hexpand(true);
        let t = gtk4::Label::new(Some(&app.name));
        t.add_css_class("hero-title");
        t.set_xalign(0.0);
        let s = gtk4::Label::new(Some(&app.description));
        s.add_css_class("hero-sub");
        s.set_xalign(0.0);
        s.set_wrap(true);
        let btn = install_button(app, cache);
        btn.add_css_class("hero-btn");
        btn.set_halign(gtk4::Align::Start);
        btn.set_margin_top(10);
        col.append(&t);
        col.append(&s);
        col.append(&btn);
        slide.append(&col);
        carousel.append(&slide);
        slides += 1;
    }
    outer.append(&carousel);
    if slides > 1 {
        let dots = adw::CarouselIndicatorDots::new();
        dots.set_carousel(Some(&carousel));
        outer.append(&dots);
        let weak = carousel.downgrade();
        glib::timeout_add_seconds_local(7, move || {
            let Some(c) = weak.upgrade() else { return glib::ControlFlow::Break };
            let n = c.n_pages();
            if n > 1 && c.is_mapped() {
                let next = (c.position().round() as u32 + 1) % n;
                c.scroll_to(&c.nth_page(next), true);
            }
            glib::ControlFlow::Continue
        });
    }
    outer.upcast()
}

fn section(title: &str, subtitle: &str, apps: Vec<AppInfo>, cache: &Cache, see_all: Option<Rc<dyn Fn()>>) -> gtk4::Widget {
    let sec = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    let hdr = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let texts = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    texts.set_hexpand(true);
    let h = gtk4::Label::new(Some(title));
    h.add_css_class("section-title");
    h.set_xalign(0.0);
    let sub = gtk4::Label::new(Some(subtitle));
    sub.add_css_class("section-sub");
    sub.set_xalign(0.0);
    texts.append(&h);
    texts.append(&sub);
    hdr.append(&texts);
    if let Some(go) = see_all {
        let b = gtk4::Button::with_label("See all");
        b.add_css_class("flat");
        b.set_valign(gtk4::Align::Center);
        b.connect_clicked(move |_| go());
        hdr.append(&b);
    }
    sec.append(&hdr);
    sec.append(&app_grid(&apps, cache));
    sec.upcast()
}

/// Zohara's own apps. Filled in once pacman has said which ones this computer can have; the window does not wait for that.
fn own_apps_section(cache: &Cache) -> gtk4::Widget {
    let sec = section(crate::own_apps::TITLE, crate::own_apps::SUBTITLE, Vec::new(), cache, None);
    sec.set_visible(false);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(crate::own_apps::offered());
    });
    let (cache, weak) = (cache.clone(), sec.downgrade());
    glib::timeout_add_local(std::time::Duration::from_millis(100), move || match rx.try_recv() {
        Ok(offered) => {
            let grid = weak.upgrade().and_then(|s| s.last_child()).and_downcast::<gtk4::FlowBox>();
            if let (Some(sec), Some(grid)) = (weak.upgrade(), grid) {
                for (app, state) in crate::own_apps::shelf(offered.as_ref(), |p| cache.is_installed(&AppSource::Pacman, p)) {
                    grid.append(&card(&app, &cache, state.reason()));
                }
                sec.set_visible(true);
            }
            glib::ControlFlow::Break
        }
        Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
        Err(_) => glib::ControlFlow::Break,
    });
    sec
}

// ── Cards ─────────────────────────────────────────────────────────────────────

fn app_grid(apps: &[AppInfo], cache: &Cache) -> gtk4::FlowBox {
    let grid = gtk4::FlowBox::new();
    grid.set_selection_mode(gtk4::SelectionMode::None);
    grid.set_homogeneous(true);
    grid.set_min_children_per_line(1);
    grid.set_max_children_per_line(3);
    grid.set_column_spacing(14);
    grid.set_row_spacing(14);
    grid.set_valign(gtk4::Align::Start);
    for a in apps {
        grid.append(&app_card(a, cache));
    }
    grid
}

/// One app: icon, name, publisher, a two-line description, rating and the Get/Remove button. Clicking anywhere else
/// on the card opens the details dialog.
fn app_card(app: &AppInfo, cache: &Cache) -> gtk4::Widget {
    card(app, cache, None)
}

/// `missing`: why the app cannot be installed yet. The card then says so next to a button that is off, and has no details.
fn card(app: &AppInfo, cache: &Cache, missing: Option<&str>) -> gtk4::Widget {
    let card = gtk4::Box::new(gtk4::Orientation::Horizontal, 14);
    card.add_css_class("app-card");
    card.set_widget_name(app.category.label()); // read by the category chips on the Apps page
    if missing.is_none() {
        card.set_cursor_from_name(Some("pointer"));
    }

    let icon = create_app_icon(&app.icon_name, &app.id, 56);
    icon.set_valign(gtk4::Align::Start);
    card.append(&icon);

    let col = gtk4::Box::new(gtk4::Orientation::Vertical, 3);
    col.set_hexpand(true);
    let name = gtk4::Label::new(Some(&app.name));
    name.add_css_class("card-name");
    name.set_xalign(0.0);
    name.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    col.append(&name);

    let pub_lbl = gtk4::Label::new(Some(&app.publisher));
    pub_lbl.add_css_class("card-pub");
    pub_lbl.set_xalign(0.0);
    pub_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    col.append(&pub_lbl);

    let desc = gtk4::Label::new(Some(if app.description.is_empty() { "No description available." } else { &app.description }));
    desc.add_css_class("card-desc");
    desc.set_xalign(0.0);
    desc.set_yalign(0.0);
    desc.set_wrap(true);
    desc.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
    desc.set_lines(2);
    desc.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    desc.set_width_chars(24);
    desc.set_max_width_chars(40);
    desc.set_margin_top(4);
    desc.set_vexpand(true);
    col.append(&desc);

    let foot = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    foot.set_margin_top(8);
    let meta = gtk4::Label::new(Some(missing.unwrap_or(&card_meta(app))));
    meta.add_css_class("card-meta");
    meta.set_wrap(missing.is_some());
    meta.set_hexpand(true);
    meta.set_xalign(0.0);
    foot.append(&meta);
    if crate::extensions::is_extension(&app.package_name) {
        STATES.with_borrow_mut(|all| all.push((meta.downgrade(), app.package_name.clone())));
    }
    if missing.is_some() {
        let off = gtk4::Button::with_label("Get");
        off.add_css_class("card-btn");
        off.set_valign(gtk4::Align::Center);
        off.set_sensitive(false);
        foot.append(&off);
        col.append(&foot);
        card.append(&col);
        return card.upcast();
    }
    let inst = installer(app, cache);
    foot.append(&inst.button);
    col.append(&foot);
    inst.status.set_margin_top(6);
    col.append(&inst.status);
    card.append(&col);

    let click = gtk4::GestureClick::new();
    let (weak, app2, cache2) = (card.downgrade(), app.clone(), cache.clone());
    click.connect_released(move |_, _, _, _| {
        if let Some(c) = weak.upgrade() {
            show_details(c.upcast_ref(), &app2, &cache2);
        }
    });
    card.add_controller(click);
    card.upcast()
}

fn card_meta(app: &AppInfo) -> String {
    if crate::extensions::is_extension(&app.package_name) {
        return extension_meta(&app.package_name);
    }
    let src = match app.source {
        AppSource::Pacman if crate::own_apps::is_own(&app.package_name) => "", // the publisher line says it already
        AppSource::Pacman => "Arch",
        AppSource::Flatpak => "Flathub",
        AppSource::Aur => "AUR",
        AppSource::AppImage => "AppImage",
    };
    if app.rating > 0.0 {
        format!("★ {:.1}  ·  {src}", app.rating)
    } else {
        src.to_string()
    }
}

fn show_details(from: &gtk4::Widget, app: &AppInfo, cache: &Cache) {
    let dialog = adw::Dialog::new();
    dialog.set_title(&app.name);
    dialog.set_content_width(520);

    let bx = gtk4::Box::new(gtk4::Orientation::Vertical, 14);
    for set in [gtk4::Widget::set_margin_top, gtk4::Widget::set_margin_bottom, gtk4::Widget::set_margin_start, gtk4::Widget::set_margin_end] {
        set(bx.upcast_ref(), 24);
    }
    let top = gtk4::Box::new(gtk4::Orientation::Horizontal, 16);
    top.append(&create_app_icon(&app.icon_name, &app.id, 72));
    let titles = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    titles.set_valign(gtk4::Align::Center);
    titles.set_hexpand(true);
    let t = gtk4::Label::new(Some(&app.name));
    t.add_css_class("title-1");
    t.set_xalign(0.0);
    t.set_wrap(true);
    let p = gtk4::Label::new(Some(&app.publisher));
    p.add_css_class("card-pub");
    p.set_xalign(0.0);
    titles.append(&t);
    titles.append(&p);
    top.append(&titles);
    let inst = installer(app, cache);
    inst.button.set_valign(gtk4::Align::Center);
    top.append(&inst.button);
    bx.append(&top);
    bx.append(&inst.status);

    let desc = gtk4::Label::new(Some(if app.description.is_empty() { "No description available." } else { &app.description }));
    desc.set_wrap(true);
    desc.set_xalign(0.0);
    desc.set_selectable(true);
    bx.append(&desc);

    let info = adw::PreferencesGroup::new();
    let mut rows: Vec<(&str, String)> = vec![
        ("Source", match app.source { AppSource::Pacman if crate::own_apps::is_own(&app.package_name) => "Zohara's own software source".into(), AppSource::Pacman => "Arch Linux software sources".into(), AppSource::Flatpak => "Flathub".into(), AppSource::Aur => "AUR: built on your computer from a community script, not reviewed by Zohara".into(), AppSource::AppImage => "AppImage: a single file kept in your own folder, not checked by Zohara".into() }),
        ("Package", app.package_name.clone()),
        ("Category", app.category.label().to_string()),
    ];
    if let Some(d) = crate::extensions::seen(&app.package_name) {
        let titles = |ids: &[String]| match crate::extensions::describe(ids) {
            Ok(all) => all.into_iter().map(|p| p.title).collect::<Vec<_>>().join(", "),
            Err(_) => ids.join(", "),
        };
        let mut all = if d.needs.is_empty() { "None".to_string() } else { titles(&d.needs) };
        if !d.optional.is_empty() {
            all = format!("{all}. If you like, also: {}", titles(&d.optional));
        }
        rows.insert(0, ("Permissions", all));
    }
    for (k, mut v) in rows {
        if k == "Source" && crate::extensions::is_extension(&app.package_name) {
            v = "Zohara's own software source".into();
        }
        let r = adw::ActionRow::new();
        r.set_title(k);
        r.set_subtitle(&glib::markup_escape_text(&v));
        r.set_subtitle_selectable(true);
        info.add(&r);
    }
    bx.append(&info);

    let sc = gtk4::ScrolledWindow::new();
    sc.set_propagate_natural_height(true);
    sc.set_max_content_height(560);
    sc.set_child(Some(&bx));
    dialog.set_child(Some(&sc));
    dialog.present(Some(from));
}

// ── Install / remove button ───────────────────────────────────────────────────

fn set_btn_label(btn: &gtk4::Button, installed: bool) {
    btn.remove_css_class("error");
    if installed {
        btn.set_label("Remove");
        btn.remove_css_class("suggested-action");
        btn.add_css_class("destructive-action");
    } else {
        btn.set_label("Get");
        btn.remove_css_class("destructive-action");
        btn.add_css_class("suggested-action");
    }
}

/// What the button is doing: nothing, working, or failed (and what it was trying to do, so Retry repeats it).
#[derive(Clone, Copy, PartialEq)]
enum Job {
    Idle,
    Working,
    Failed { removing: bool },
}

/// The Get / Remove button of an app together with its progress area. While a job runs the area shows what it is
/// doing and a bar (filled when the package manager tells how far it is, pulsing otherwise); if the job fails the
/// reason is shown there and the button becomes Retry.
struct Installer {
    button: gtk4::Button,
    status: gtk4::Box,
}

/// The Get/Remove button for an app. It reads the shared cache, runs the job on a thread (the package manager queues
/// jobs, see `backend::PACKAGE_LOCK`), shows progress, and on success updates the cache, which re-labels every other
/// button for the same app.
fn installer(app: &AppInfo, cache: &Cache) -> Installer {
    let btn = gtk4::Button::new();
    btn.add_css_class("card-btn");
    btn.set_valign(gtk4::Align::Center);
    set_btn_label(&btn, cache.is_installed(&app.source, &app.package_name));

    let status = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    status.set_visible(false);
    let text = gtk4::Label::new(None);
    text.add_css_class("card-status");
    text.set_xalign(0.0);
    text.set_wrap(true);
    text.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
    // A long reason must wrap inside the card, not make the card (and so every card in the grid) wider.
    text.set_width_chars(20);
    text.set_max_width_chars(34);
    let bar = gtk4::ProgressBar::new();
    status.append(&text);
    status.append(&bar);

    let job = Rc::new(Cell::new(Job::Idle));
    // This app's line on the Updates page ("Downloading" list), if it has one.
    let tracked: Rc<Cell<Option<u64>>> = Rc::new(Cell::new(None));
    {
        let (weak, job, app, cache2) = (btn.downgrade(), job.clone(), app.clone(), cache.clone());
        cache.on_change(move || match weak.upgrade() {
            Some(b) => {
                if job.get() == Job::Idle {
                    set_btn_label(&b, cache2.is_installed(&app.source, &app.package_name));
                }
                true
            }
            None => false,
        });
    }

    let (job_w, cache_w, app_w) = (job.clone(), cache.clone(), app.clone());
    let (app, cache) = (app.clone(), cache.clone());
    let (status2, text2, bar2) = (status.clone(), text.clone(), bar.clone());
    // For an extension: what was agreed to, and where it comes from. Retry does not ask again.
    let agreed: Rc<RefCell<Option<Agreed>>> = Rc::default();
    let agreed_w = agreed.clone();
    let run: Rc<dyn Fn(&gtk4::Button)> = Rc::new(move |b: &gtk4::Button| {
        let removing = match job.get() {
            Job::Working => return,
            Job::Failed { removing } => removing, // Retry does the same again
            Job::Idle => cache.is_installed(&app.source, &app.package_name),
        };
        job.set(Job::Working);
        if let Some(old) = tracked.take() {
            crate::downloads::dismiss(old); // Retry: drop the failed line of the last attempt
        }
        let dl = crate::downloads::start(&app.name, removing);
        tracked.set(Some(dl));
        b.set_sensitive(false);
        b.remove_css_class("error");
        b.set_label(if removing { "Removing…" } else { "Installing…" });
        text2.remove_css_class("error");
        text2.set_text("Starting…");
        text2.set_tooltip_text(None);
        bar2.set_visible(true);
        bar2.set_fraction(0.0);
        status2.set_visible(true);

        let (tx, rx) = std::sync::mpsc::channel();
        let a = app.clone();
        let agreed = agreed.borrow().clone().filter(|_| !removing);
        let source = agreed.as_ref().map(|a| a.offer.source.clone());
        std::thread::spawn(move || backend::run_job(&a.source, &a.package_name, source.as_deref(), removing, &tx));

        let (b, job, app, cache) = (b.clone(), job.clone(), app.clone(), cache.clone());
        let (status, text, bar) = (status2.clone(), text2.clone(), bar2.clone());
        glib::timeout_add_local(std::time::Duration::from_millis(120), move || {
            loop {
                match rx.try_recv() {
                    Ok(backend::Event::Progress(p)) => {
                        crate::downloads::progress(dl, &p);
                        text.set_text(&p.text);
                        match p.fraction {
                            Some(f) => {
                                bar.set_fraction(f);
                                b.set_label(&format!("{} {:.0}%", if removing { "Removing" } else { "Installing" }, f * 100.0));
                            }
                            None => bar.pulse(),
                        }
                    }
                    Ok(backend::Event::Done(Ok(()))) => {
                        crate::downloads::finish(dl, Ok(()));
                        if removing {
                            crate::library::record_removal(&app.source, &app.package_name);
                        } else {
                            crate::library::record_install(&app);
                        }
                        job.set(Job::Idle);
                        b.set_sensitive(true);
                        status.set_visible(false);
                        cache.set_installed(&app.source, &app.package_name, !removing);
                        if crate::extensions::is_extension(&app.package_name) {
                            if let Some(Agreed { offer, allow }) = &agreed {
                                crate::extensions::agree(&app.package_name, &offer.declared.clone().unwrap_or_default(), allow);
                                say_what_is_left(b.upcast_ref(), &app);
                            } else if removing {
                                crate::extensions::forget(&app.package_name);
                            }
                            show_states();
                        }
                        return glib::ControlFlow::Break;
                    }
                    Ok(backend::Event::Done(Err(why))) => {
                        crate::downloads::finish(dl, Err(why.clone()));
                        job.set(Job::Failed { removing });
                        b.set_sensitive(true);
                        b.set_label("Retry");
                        b.remove_css_class("destructive-action");
                        b.add_css_class("suggested-action");
                        bar.set_visible(false);
                        text.add_css_class("error");
                        text.set_text(&format!("{} {}", if removing { "Couldn't remove it." } else { "Couldn't install it." }, why));
                        text.set_tooltip_text(Some(&why));
                        return glib::ControlFlow::Break;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => return glib::ControlFlow::Continue,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        crate::downloads::finish(dl, Err("The installer stopped unexpectedly.".into()));
                        job.set(Job::Failed { removing });
                        b.set_sensitive(true);
                        b.set_label("Retry");
                        bar.set_visible(false);
                        text.add_css_class("error");
                        text.set_text("The installer stopped unexpectedly.");
                        return glib::ControlFlow::Break;
                    }
                }
            }
        });
    });
    // An AUR package is built from someone else's script: ask first, and let the person read the script.
    btn.connect_clicked(move |b| {
        let removing = match job_w.get() {
            Job::Working => return,
            Job::Failed { removing } => removing,
            Job::Idle => cache_w.is_installed(&app_w.source, &app_w.package_name),
        };
        if app_w.source == AppSource::Aur && !removing {
            if !crate::aur::have_builder() {
                show_error(b.upcast_ref(), "Can't build this yet", "Building from the AUR needs the 'yay' program, which isn't installed. Install 'yay' from the Store first.");
                return;
            }
            let (run, b2) = (run.clone(), b.clone());
            confirm_aur(b.upcast_ref(), &app_w, move || run(&b2));
        } else if crate::extensions::is_extension(&app_w.package_name) && !removing && !(agreed_w.borrow().is_some() && matches!(job_w.get(), Job::Failed { .. })) {
            // what it asks for is in the package lists here: this needs no download
            let (tx, rx) = std::sync::mpsc::channel();
            let package = app_w.package_name.clone();
            std::thread::spawn(move || tx.send(crate::extensions::offer(&package)));
            b.set_sensitive(false);
            let (b, run, app, agreed) = (b.clone(), run.clone(), app_w.clone(), agreed_w.clone());
            glib::timeout_add_local(std::time::Duration::from_millis(40), move || {
                let offer = match rx.try_recv() {
                    Err(std::sync::mpsc::TryRecvError::Empty) => return glib::ControlFlow::Continue,
                    found => found.ok().flatten(),
                };
                b.set_sensitive(true);
                match offer {
                    Some(offer) => {
                        let (run, b2, agreed) = (run.clone(), b.clone(), agreed.clone());
                        ask_permissions(b.upcast_ref(), &app, offer, move |yes| {
                            agreed.replace(Some(yes));
                            run(&b2);
                        });
                    }
                    None => show_error(b.upcast_ref(), &format!("{} wasn't installed", app.name), "Zohara's software sources don't have it right now."),
                }
                glib::ControlFlow::Break
            });
        } else {
            run(b);
        }
    });
    Installer { button: btn, status }
}

/// The warning shown before an AUR package is built. `go` runs when the person agrees.
pub(crate) fn confirm_aur(from: &gtk4::Widget, app: &AppInfo, go: impl Fn() + Clone + 'static) {
    let d = adw::AlertDialog::new(
        Some(&format!("Build {} from the AUR?", app.name)),
        Some(
            "This app comes from the Arch User Repository. Community members publish it, and Zohara has not reviewed it. \
Installing it builds it on your computer by running the author's build script, which can do anything on your account. \
Only continue if you trust it. You can read the script first.",
        ),
    );
    if !app.package_name.ends_with("-bin") {
        // A package without -bin is compiled here, which can take a long time and a lot of memory.
        let note = format!(
            "This one is compiled on your computer, which can take many minutes. {}",
            crate::buildbudget::describe(&crate::buildbudget::current())
        );
        let body = d.body();
        d.set_body(&format!("{body}\n\n{note}"));
    }
    d.add_responses(&[("cancel", "Cancel"), ("script", "View script"), ("install", "Build and install")]);
    d.set_response_appearance("install", adw::ResponseAppearance::Destructive);
    d.set_default_response(Some("cancel"));
    d.set_close_response("cancel");
    let (from2, app2) = (from.clone(), app.clone());
    d.connect_response(None, move |_, r| match r {
        "install" => go(),
        "script" => show_script(&from2, &app2, go.clone()),
        _ => {}
    });
    d.present(Some(from));
}

/// The package's build script (PKGBUILD) in a window, with the same two choices as the warning.
fn show_script(from: &gtk4::Widget, app: &AppInfo, go: impl Fn() + 'static) {
    let win = adw::Window::builder().modal(true).default_width(760).default_height(560).title(&format!("Build script for {}", app.package_name)).build();
    if let Some(parent) = from.root().and_downcast::<gtk4::Window>() {
        win.set_transient_for(Some(&parent));
    }
    let header = adw::HeaderBar::new();
    let cancel = gtk4::Button::with_label("Cancel");
    let install = gtk4::Button::with_label("Build and install");
    install.add_css_class("destructive-action");
    install.set_sensitive(false);
    header.pack_start(&cancel);
    header.pack_end(&install);
    let text = gtk4::TextView::new();
    text.set_editable(false);
    text.set_cursor_visible(false);
    text.set_monospace(true);
    text.set_wrap_mode(gtk4::WrapMode::WordChar);
    text.set_left_margin(12);
    text.set_right_margin(12);
    text.set_top_margin(10);
    text.buffer().set_text("Loading the script…");
    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_child(Some(&text));
    let view = adw::ToolbarView::new();
    view.add_top_bar(&header);
    view.set_content(Some(&scroll));
    win.set_content(Some(&view));
    {
        let win = win.clone();
        cancel.connect_clicked(move |_| win.close());
    }
    {
        let win = win.clone();
        install.connect_clicked(move |_| {
            win.close();
            go();
        });
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let name = app.package_name.clone();
    let shown_for = name.clone();
    std::thread::spawn(move || {
        let _ = tx.send(crate::aur::fetch_pkgbuild(&name));
    });
    glib::timeout_add_local(std::time::Duration::from_millis(150), move || match rx.try_recv() {
        Ok(res) => {
            match res {
                Ok(script) => {
                    crate::aur::remember_viewed(&shown_for, &script);
                    text.buffer().set_text(&script);
                    install.set_sensitive(true); // only after the script could be shown
                }
                Err(e) => text.buffer().set_text(&format!("The script could not be loaded: {e}\n\nWithout reading it, it is better not to install this.")),
            }
            glib::ControlFlow::Break
        }
        Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
        Err(_) => glib::ControlFlow::Break,
    });
    win.present();
}

/// Just the button, for places with no room for the progress area (the hero banner): the button itself shows the
/// percentage and turns into Retry on failure.
fn install_button(app: &AppInfo, cache: &Cache) -> gtk4::Button {
    installer(app, cache).button
}

/// Tells the person why an install or removal didn't happen, instead of the button just quietly going back to how it was.
fn show_error(from: &gtk4::Widget, title: &str, why: &str) {
    let d = adw::AlertDialog::new(Some(title), Some(why));
    d.add_response("ok", "OK");
    d.set_default_response(Some("ok"));
    d.present(Some(from));
}

// ── Apps / Games ──────────────────────────────────────────────────────────────

fn build_browse_page(games_only: bool, cache: &Cache) -> gtk4::Widget {
    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    let clamp = adw::Clamp::new();
    clamp.set_maximum_size(1100);
    clamp.set_tightening_threshold(900);
    let page = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    page.set_margin_top(24);
    page.set_margin_bottom(40);
    page.set_margin_start(24);
    page.set_margin_end(24);

    let title = gtk4::Label::new(Some(if games_only { "Games" } else { "Apps" }));
    title.add_css_class("page-title");
    title.set_xalign(0.0);
    page.append(&title);

    let mut apps: Vec<AppInfo> = get_curated_apps().into_iter().filter(|a| a.category.is_game() == games_only).collect();
    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    // Category chips (only categories that have apps in them). Picking one hides the cards of the others.
    let mut cats: Vec<AppCategory> = Vec::new();
    for a in &apps {
        if !cats.contains(&a.category) {
            cats.push(a.category.clone());
        }
    }
    let grid = app_grid(&apps, cache);
    let selected: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    {
        let sel = selected.clone();
        grid.set_filter_func(move |child| match (&*sel.borrow(), child.child()) {
            (None, _) => true,
            (Some(want), Some(card)) => card.widget_name() == want.as_str(),
            _ => true,
        });
    }
    if cats.len() > 1 {
        let chips = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        let all = gtk4::ToggleButton::with_label("All");
        all.add_css_class("chip");
        all.set_active(true);
        {
            let (sel, grid) = (selected.clone(), grid.clone());
            all.connect_toggled(move |b| {
                if b.is_active() {
                    *sel.borrow_mut() = None;
                    grid.invalidate_filter();
                }
            });
        }
        chips.append(&all);
        for c in cats {
            let b = gtk4::ToggleButton::with_label(c.label());
            b.add_css_class("chip");
            b.set_group(Some(&all));
            let (sel, grid, label) = (selected.clone(), grid.clone(), c.label().to_string());
            b.connect_toggled(move |b| {
                if b.is_active() {
                    *sel.borrow_mut() = Some(label.clone());
                    grid.invalidate_filter();
                }
            });
            chips.append(&b);
        }
        let cs = gtk4::ScrolledWindow::new();
        cs.set_policy(gtk4::PolicyType::Automatic, gtk4::PolicyType::Never);
        cs.set_child(Some(&chips));
        page.append(&cs);
    }
    page.append(&grid);

    let hint = gtk4::Label::new(Some("Looking for something else? Use the search button at the top: it searches all of Arch Linux's software and Flathub."));
    hint.add_css_class("section-sub");
    hint.set_xalign(0.0);
    hint.set_wrap(true);
    page.append(&hint);

    clamp.set_child(Some(&page));
    scroll.set_child(Some(&clamp));
    scroll.upcast()
}

// ── Search results ────────────────────────────────────────────────────────────

struct SearchPage {
    widget: gtk4::Widget,
    title: gtk4::Label,
    note: gtk4::Label,
    warning: gtk4::Label,
    results: gtk4::Box,
    aur: gtk4::Box,
    empty: adw::StatusPage,
}

impl SearchPage {
    fn new() -> Self {
        let scroll = gtk4::ScrolledWindow::new();
        scroll.set_vexpand(true);
        scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
        let clamp = adw::Clamp::new();
        clamp.set_maximum_size(1100);
        clamp.set_tightening_threshold(900);
        let page = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
        page.set_margin_top(24);
        page.set_margin_bottom(40);
        page.set_margin_start(24);
        page.set_margin_end(24);

        let title = gtk4::Label::new(None);
        title.add_css_class("page-title");
        title.set_xalign(0.0);
        title.set_wrap(true);
        let note = gtk4::Label::new(None);
        note.add_css_class("section-sub");
        note.set_xalign(0.0);
        let warning = gtk4::Label::new(None);
        warning.add_css_class("section-sub");
        warning.add_css_class("error");
        warning.set_xalign(0.0);
        warning.set_wrap(true);
        warning.set_visible(false);
        let results = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        let aur = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        aur.set_margin_top(18);
        aur.set_visible(false);
        let empty = adw::StatusPage::new();
        empty.set_icon_name(Some("edit-find-symbolic"));
        empty.set_title("No apps found");
        empty.set_description(Some("Try another word, or part of the name."));
        empty.set_visible(false);

        page.append(&title);
        page.append(&note);
        page.append(&warning);
        page.append(&results);
        page.append(&aur);
        page.append(&empty);
        clamp.set_child(Some(&page));
        scroll.set_child(Some(&clamp));
        SearchPage { widget: scroll.upcast(), title, note, warning, results, aur, empty }
    }

    /// A line about a source that could not be read (Flathub offline, for example); empty hides it.
    fn set_warning(&self, text: &str) {
        self.warning.set_text(text);
        self.warning.set_visible(!text.is_empty());
    }

    /// The "Community (AUR)" group under the results: build-it-yourself packages the repositories do not carry.
    fn show_aur(&self, apps: Vec<AppInfo>, cache: &Cache, problem: Option<String>) {
        while let Some(c) = self.aur.first_child() {
            self.aur.remove(&c);
        }
        if apps.is_empty() && problem.is_none() {
            self.aur.set_visible(false);
            return;
        }
        let h = gtk4::Label::new(Some("Community (AUR)"));
        h.add_css_class("section-title");
        h.set_xalign(0.0);
        self.aur.append(&h);
        let sub = gtk4::Label::new(Some(&match &problem {
            Some(p) => p.clone(),
            None => "Built on your computer from scripts that community members publish. Zohara has not reviewed them, so you are asked before each one is installed.".to_string(),
        }));
        sub.add_css_class("section-sub");
        sub.set_xalign(0.0);
        sub.set_wrap(true);
        self.aur.append(&sub);
        if !apps.is_empty() {
            self.aur.append(&app_grid(&apps, cache));
            self.empty.set_visible(false);
        }
        self.aur.set_visible(true);
    }

    fn show(&self, query: &str, results: Vec<AppInfo>, cache: &Cache, catalog_ready: bool) {
        self.aur.set_visible(false);
        self.title.set_text(&format!("Results for “{query}”"));
        while let Some(c) = self.results.first_child() {
            self.results.remove(&c);
        }
        let n = results.len();
        self.empty.set_visible(n == 0 && catalog_ready);
        self.note.set_text(&match (n, catalog_ready) {
            (0, false) => "Loading the full catalog…".to_string(),
            (_, false) => format!("{n} from the Store's picks. Loading the full catalog…"),
            (n, true) if n >= SEARCH_LIMIT => format!("Showing the best {n} matches"),
            (1, true) => "1 app".to_string(),
            (n, true) => format!("{n} apps"),
        });
        if n > 0 {
            self.results.append(&app_grid(&results, cache));
        }
    }
}

// ── Curated subsets ───────────────────────────────────────────────────────────

fn picks_apps() -> Vec<AppInfo> {
    get_curated_apps()
        .into_iter()
        .filter(|a| matches!(a.id.as_str(), "firefox" | "vlc" | "gimp" | "discord" | "libreoffice" | "obsidian"))
        .collect()
}

fn top_games() -> Vec<AppInfo> {
    get_curated_apps().into_iter().filter(|a| a.category.is_game()).collect()
}

fn dev_apps() -> Vec<AppInfo> {
    get_curated_apps()
        .into_iter()
        .filter(|a| matches!(a.category, AppCategory::Development) || matches!(a.id.as_str(), "vscodium" | "git" | "htop"))
        .collect()
}

// ── Icons ─────────────────────────────────────────────────────────────────────

fn create_app_icon(icon_name: &str, app_id: &str, size: i32) -> gtk4::Image {
    // An AppImage's icon is a picture file, not a name in the icon theme.
    if icon_name.starts_with('/') && std::path::Path::new(icon_name).is_file() {
        let img = gtk4::Image::from_file(icon_name);
        img.set_pixel_size(size);
        return img;
    }
    let theme = gtk4::gdk::Display::default().map(|d| gtk4::IconTheme::for_display(&d));
    let candidates = [icon_name, icon_for(app_id), app_id, "application-x-executable", "package-x-generic"];
    let name = theme
        .and_then(|t| candidates.into_iter().find(|n| !n.is_empty() && t.has_icon(n)))
        .unwrap_or("application-x-executable");
    let img = gtk4::Image::from_icon_name(name);
    img.set_pixel_size(size);
    img
}

fn icon_for(id: &str) -> &'static str {
    match id {
        id if crate::extensions::is_extension(id) => "zohara-store-extension",
        "firefox" => "firefox",
        "chromium" => "chromium",
        "vscodium" => "vscodium",
        "git" => "git",
        "spotify" => "spotify-client",
        "discord" => "discord",
        "telegram-desktop" => "telegram",
        "vlc" => "vlc",
        "mpv" => "mpv",
        "gimp" => "gimp",
        "inkscape" => "inkscape",
        "krita" => "krita",
        "steam" => "steam",
        "lutris" => "lutris",
        "heroic" => "heroic",
        "supertuxkart" => "supertuxkart",
        "0ad" => "0ad",
        "libreoffice" => "libreoffice-main",
        "obsidian" => "obsidian",
        "htop" => "htop",
        "timeshift" => "timeshift",
        _ => "application-x-executable",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all<T: IsA<gtk4::Widget>>(root: &impl IsA<gtk4::Widget>) -> Vec<T> {
        let (mut found, mut next) = (Vec::new(), root.as_ref().first_child());
        while let Some(w) = next {
            found.extend(w.clone().downcast::<T>().ok());
            found.extend(all::<T>(&w));
            next = w.next_sibling();
        }
        found
    }

    fn run_for(ms: u64) {
        let done = Rc::new(Cell::new(false));
        let d = done.clone();
        glib::timeout_add_local_once(std::time::Duration::from_millis(ms), move || d.set(true));
        while !done.get() {
            glib::MainContext::default().iteration(true);
        }
    }

    fn picture(name: &str) {
        run_for(900);
        let Some(folder) = std::env::var_os("PICTURES") else { return };
        let file = std::path::Path::new(&folder).join(format!("{name}.png"));
        let _ = std::process::Command::new("import").args(["-window", "root"]).arg(file).status();
    }

    /// The Extensions button follows the switch in Settings while the Store is open. scripts/store-extensions-test.sh prepares for it.
    #[test]
    #[ignore = "needs a screen and scripts/store-extensions-test.sh"]
    fn live_extensions_button() {
        adw::init().unwrap();
        let file = crate::extensions::file().unwrap();
        let switch = |on: bool| {
            // as Settings writes it
            let new = file.with_extension("new");
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&new, format!("{{\"format\":1,\"enabled\":{on}}}")).unwrap();
            std::fs::rename(&new, &file).unwrap();
            run_for(1500);
        };
        switch(false);
        let window = adw::ApplicationWindow::builder().default_width(1100).default_height(750).content(&build()).build();
        window.present();
        run_for(1500);
        let pill = |name: &str| all::<gtk4::ToggleButton>(&window).into_iter().find(|b| b.label().as_deref() == Some(name)).unwrap();
        picture("1-off");
        assert!(!pill("Extensions").is_visible());
        handle_request(Request::Page("extensions".into()));
        assert!(pill("Home").is_active(), "the page cannot be opened from outside either");
        run_for(600);
        picture("2-asked-while-off");
        let said = window.visible_dialog().and_downcast::<adw::AlertDialog>().expect("it says why");
        assert_eq!(said.heading().as_deref(), Some("Extensions are off"));
        said.force_close();
        run_for(600);

        switch(true);
        assert!(pill("Extensions").is_visible(), "it comes while the Store is open");
        pill("Extensions").set_active(true);
        run_for(800);
        picture("3-on");
        let shown = |text: &str| all::<gtk4::Label>(&window).iter().any(|l| l.is_mapped() && l.text() == text);
        assert!(shown("Touch controls") && shown("Stream chat") && !shown("Evil"));
        assert!(shown("Keyboard themes") && shown("Truck art") && shown("Painted panels in the strong colours of the trucks on Karachi's roads"));
        let get = || all::<gtk4::Button>(&window).iter().filter(|b| b.is_mapped() && b.label().as_deref() == Some("Get")).count();
        assert_eq!(get(), 10, "each has a button to install it");
        for s in all::<gtk4::ScrolledWindow>(&window).iter().filter(|s| s.is_mapped()) {
            s.vadjustment().set_value(s.vadjustment().upper());
        }
        picture("4-themes");

        let card = |name: &str| {
            let cards = all::<gtk4::Box>(&window).into_iter().filter(|c| c.is_mapped() && c.has_css_class("app-card"));
            cards.into_iter().find(|c| all::<gtk4::Label>(c).iter().any(|l| l.text() == name)).unwrap_or_else(|| panic!("no card {name}"))
        };
        let press = |name: &str| {
            all::<gtk4::Button>(&card(name)).remove(0).emit_clicked();
            run_for(1200);
        };
        let dialog = || window.visible_dialog().and_downcast::<adw::AlertDialog>();
        let answer = |with: &str| {
            let d = dialog().expect("a window");
            d.emit_by_name_with_details::<()>("response", glib::Quark::from_str(with), &[&with]);
            d.force_close();
            run_for(1500);
        };
        let home = std::path::PathBuf::from(std::env::var_os("HOME").unwrap());
        let lines = |name: &str| std::fs::read_to_string(home.join(name)).unwrap_or_default();
        let choice = |id: &str| -> serde_json::Value {
            serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(&file).unwrap()).unwrap()["extensions"][id].clone()
        };

        // what it asks for comes before anything is installed, and Cancel installs nothing
        press("Stream chat");
        assert_eq!(dialog().unwrap().heading().as_deref(), Some("Install Stream chat?"));
        picture("5-stream-chat-asks");
        answer("cancel");
        press("Touch controls");
        picture("6-touch-controls-asks");
        assert_eq!(lines("installed"), "");
        let optional = all::<adw::SwitchRow>(&dialog().unwrap());
        assert_eq!((optional.len(), optional[0].title().as_str()), (1, "Move the pointer and click"));
        optional[0].set_active(false);
        answer("install");
        assert_eq!(lines("installed"), "-S --noconfirm --needed -- zohara-alpha/zohara-extension-touch-controls\n");
        assert_eq!(choice("os.zohara.touch-controls"), serde_json::json!({"on": false, "allow": ["keys", "overlay"], "asked": ["keys", "overlay", "pointer"]}));
        // and then what is left to do
        assert_eq!(dialog().unwrap().heading().as_deref(), Some("Touch controls is installed, but it's still off"));
        picture("7-installed-still-off");
        answer("settings");
        assert_eq!(lines("settings"), "--page Extensions/os.zohara.touch-controls\n");
        let says = |name: &str, text: &str| all::<gtk4::Label>(&card(name)).iter().any(|l| l.text() == text);
        assert!(says("Touch controls", "Installed, still off"));
        std::fs::write(&file, r#"{"format":1,"enabled":true,"extensions":{"os.zohara.touch-controls":{"on":true}}}"#).unwrap();
        run_for(1500);
        assert!(says("Touch controls", "On"), "it follows what Settings writes");

        // a theme asks for nothing, so there is no question
        press("Truck art");
        run_for(800);
        assert_eq!(dialog().unwrap().heading().as_deref(), Some("Truck art is installed, but it isn't in use yet"));
        picture("8-theme-installed");
        answer("settings");
        assert!(lines("settings").ends_with("--page Extensions/os.zohara.keyboard-truck-art\n") && says("Truck art", "Installed, not in use"));

        switch(false);
        let theme = crate::extensions::all().into_iter().find(|a| a.name == "Truck art").unwrap();
        say_what_is_left(window.upcast_ref(), &theme);
        run_for(600);
        assert!(dialog().unwrap().body().starts_with("Zohara Extensions as a whole is switched off"));
        picture("9-all-off");
        answer("later");
        assert!(!pill("Extensions").is_visible() && pill("Home").is_active(), "and goes, with its page");
        handle_request(Request::Page("extensions".into()));
        assert!(pill("Home").is_active());
    }

    /// "Zohara apps" on Home with the real channel ($CHANNEL), and on alpha the Terminal installed and removed with its button.
    /// scripts/store-own-apps-test.sh prepares for it.
    #[test]
    #[ignore = "installs a package; needs a screen and scripts/store-own-apps-test.sh"]
    fn live_own_apps_section() {
        adw::init().unwrap();
        let channel = std::env::var("CHANNEL").unwrap();
        let window = adw::ApplicationWindow::builder().default_width(1100).default_height(750).content(&build()).build();
        window.present();
        run_for(4000);
        let label = |text: &str| all::<gtk4::Label>(&window).into_iter().find(|l| l.is_mapped() && l.text() == text);
        let title = label(crate::own_apps::TITLE).expect("the section is on Home");
        for s in all::<gtk4::ScrolledWindow>(&window).iter().filter(|s| s.is_mapped() && title.is_ancestor(*s)) {
            let y = title.compute_point(s, &gtk4::graphene::Point::new(0.0, 0.0)).unwrap().y();
            s.vadjustment().set_value(s.vadjustment().value() + f64::from(y) - 40.0);
        }
        picture(&format!("own-apps-{channel}"));
        let card = || {
            let cards = all::<gtk4::Box>(&window).into_iter().filter(|c| c.is_mapped() && c.has_css_class("app-card"));
            cards.into_iter().find(|c| all::<gtk4::Label>(c).iter().any(|l| l.text() == "Zohara Terminal"))
        };
        if channel != "alpha" {
            assert!(card().is_none(), "{channel} does not have the Terminal, so it is not offered");
            return;
        }
        let card = card().expect("alpha has the Terminal");
        assert_eq!(all::<gtk4::Image>(&card)[0].icon_name().as_deref(), Some("zohara-store-terminal"), "its icon shows before it is installed");
        let button = all::<gtk4::Button>(&card).remove(0);
        let press_until = |label: &str| {
            button.emit_clicked();
            for _ in 0..180 {
                run_for(1000);
                if button.label().as_deref() == Some(label) {
                    return;
                }
            }
            panic!("waited for {label}, the button says {:?}", button.label());
        };
        assert_eq!(button.label().as_deref(), Some("Get"));
        press_until("Remove");
        assert!(std::path::Path::new("/usr/bin/ut-gui").is_file());
        picture("own-apps-terminal-installed");
        press_until("Get");
        assert!(!std::path::Path::new("/usr/bin/ut-gui").exists());
    }
}
