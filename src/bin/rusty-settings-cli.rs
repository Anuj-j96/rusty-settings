use rusty_settings::backend::Backend;
#[cfg(not(windows))]
use rusty_settings::backend::FileBackend;
#[cfg(windows)]
use rusty_settings::backend::RegistryBackend;
use rusty_settings::catalog::Catalog;
use rusty_settings::engine::Engine;
use rusty_settings::history::default_state_dir;
use rusty_settings::model::{Setting, SettingKind};
use rusty_settings::prefs::{recent_ids, Favourites};
use rusty_settings::profile;
use rusty_settings::search::search;
use std::path::PathBuf;
use std::process::ExitCode;

struct Opts {
    state_dir: PathBuf,
    build: u32,
    force: bool,
    args: Vec<String>,
}

fn usage() -> &'static str {
    "Rusty Settings - CLI\n\
     Usage: rusty-settings-cli [--state <dir>] [--build <n>] [--force] <command>\n\
     Commands:\n\
     \x20 list [category]        list settings with current state\n\
     \x20 search <query...>      ranked fuzzy search (incl. native pages)\n\
     \x20 get <id>               show one setting in detail\n\
     \x20 set <id> on|off|<opt>  apply a toggle/enum (snapshot + verify + undo log)\n\
     \x20 open <id>              open an ms-settings: deep link (Windows)\n\
     \x20 presets                list presets\n\
     \x20 preset preview <id>    show what a preset would change\n\
     \x20 preset apply <id>      apply a preset as one undoable batch\n\
     \x20 undo                   undo the last change/preset exactly\n\
     \x20 history                show change history\n\
     \x20 fav [toggle <id>]      list or pin/unpin favourite settings\n\
     \x20 recent                 recently changed settings\n\
     \x20 history undo <id>      undo one specific batch\n\
     \x20 profile export <file>  export settings profile JSON\n\
     \x20 profile import <file>  import profile (one undoable batch)"
}

fn parse_opts() -> Result<Opts, String> {
    let mut state_dir = default_state_dir();
    // Here the tool changes a mock registry, not real settings. Its history
    // must stay out of the app's history.json, or `undo` marks real changes as
    // undone.
    #[cfg(not(windows))]
    state_dir.push("cli-mock");
    #[cfg(windows)]
    let mut build = rusty_settings::win::windows_build();
    #[cfg(not(windows))]
    let mut build = rusty_settings::DEFAULT_MOCK_BUILD;
    if build == 0 {
        build = rusty_settings::DEFAULT_MOCK_BUILD;
    }
    let mut force = false;
    let mut args = Vec::new();
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--state" => {
                let v = iter.next().ok_or("--state needs a directory")?;
                state_dir = PathBuf::from(v);
            }
            "--build" => {
                let v = iter.next().ok_or("--build needs a number")?;
                build = v.parse().map_err(|_| format!("bad --build {v:?}"))?;
            }
            "--force" => force = true,
            "-h" | "--help" | "help" => {
                println!("{}", usage());
                std::process::exit(0);
            }
            _ => args.push(arg),
        }
    }
    Ok(Opts {
        state_dir,
        build,
        force,
        args,
    })
}

fn print_setting<B: Backend>(engine: &Engine<B>, s: &Setting) {
    let state = engine
        .state(s)
        .map(|st| st.to_string())
        .unwrap_or_else(|e| format!("ERROR: {e}"));
    let gated = if s.applies_to_build(engine.windows_build) {
        ""
    } else {
        " [not for this Windows build]"
    };
    println!(
        "[{state:>8}] {:<38} {} ({}){}",
        s.id, s.title, s.category, gated
    );
}

fn run<B: Backend>(mut engine: Engine<B>, opts: &Opts) -> Result<(), String> {
    if let Some(notice) = engine.notice.take() {
        eprintln!("Note: {notice}");
    }
    let args: Vec<&str> = opts.args.iter().map(|s| s.as_str()).collect();
    match args.as_slice() {
        [] => {
            println!("{}", usage());
            Ok(())
        }
        ["list"] => {
            for s in &engine.catalog.settings {
                print_setting(&engine, s);
            }
            Ok(())
        }
        ["list", category] => {
            let mut found = false;
            for s in &engine.catalog.settings {
                if s.category.eq_ignore_ascii_case(category) {
                    print_setting(&engine, s);
                    found = true;
                }
            }
            if found {
                Ok(())
            } else {
                Err(format!(
                    "no category {category:?}; categories: {}",
                    engine.catalog.categories().join(", ")
                ))
            }
        }
        ["search", rest @ ..] if !rest.is_empty() => {
            let query = rest.join(" ");
            let results = search(&engine.catalog, &query);
            if results.is_empty() {
                println!("No settings match {query:?}.");
            }
            for s in results {
                print_setting(&engine, s);
            }
            Ok(())
        }
        ["get", id] => {
            let s = engine
                .catalog
                .get(id)
                .ok_or_else(|| format!("unknown setting id: {id}"))?
                .clone();
            println!("{} - {}", s.id, s.title);
            println!("  {}", s.description);
            println!(
                "  category: {} | kind: {:?} | risk: {} | restart: {:?}",
                s.category, s.kind, s.risk, s.restart
            );
            println!(
                "  windows build: min {:?} max {:?} (this machine: {}, applies: {})",
                s.min_build,
                s.max_build,
                engine.windows_build,
                s.applies_to_build(engine.windows_build)
            );
            println!("  state: {}", engine.state(&s)?);
            if let Some(uri) = &s.uri {
                println!("  uri: {uri}");
            }
            for t in &s.targets {
                println!(
                    "  HKCU\\{} \\ {:?}: on={:?} off={:?} default_when_absent={:?} current={:?}",
                    t.key,
                    t.value_name,
                    t.desired(true),
                    t.desired(false),
                    t.default_when_absent,
                    engine.backend.read(&t.key, &t.value_name)?
                );
            }
            for o in &s.options {
                println!("  option {}: {}", o.id, o.label);
                for t in &o.targets {
                    println!(
                        "    HKCU\\{} \\ {:?} = {} (current {:?})",
                        t.key,
                        t.value_name,
                        t.value,
                        engine.backend.read(&t.key, &t.value_name)?
                    );
                }
            }
            Ok(())
        }
        ["set", id, value] => {
            let outcome = engine.apply_setting(id, value, opts.force)?;
            #[cfg(windows)]
            if rusty_settings::is_theme_setting(id) {
                rusty_settings::win::notify_setting_change();
            }
            println!(
                "OK: {} ({} value(s) written, verified, undo batch #{})",
                outcome.description, outcome.changed_values, outcome.batch_id
            );
            for note in outcome.restart_notes {
                println!("Note: {note}");
            }
            Ok(())
        }
        ["open", id] => {
            let s = engine
                .catalog
                .get(id)
                .ok_or_else(|| format!("unknown setting id: {id}"))?;
            if s.kind != SettingKind::Link {
                return Err(format!("{id} is not a link; use `set` instead"));
            }
            let uri = s.uri.clone().unwrap_or_default();
            #[cfg(windows)]
            {
                rusty_settings::win::open_uri(&uri)?;
                println!("Opened {uri} in Windows Settings.");
            }
            #[cfg(not(windows))]
            println!("(mock) would open {uri} in Windows Settings.");
            Ok(())
        }
        ["presets"] => {
            for p in &engine.catalog.presets {
                println!("{:<16} {} - {}", p.id, p.title, p.description);
            }
            Ok(())
        }
        ["preset", "preview", id] => {
            let preset = engine
                .catalog
                .preset(id)
                .ok_or_else(|| format!("unknown preset id: {id}"))?
                .clone();
            println!("Preset {} - {}", preset.title, preset.description);
            for line in engine.preset_preview(&preset)? {
                println!("  {line}");
            }
            Ok(())
        }
        ["preset", "apply", id] => {
            let theme = engine
                .catalog
                .preset(id)
                .map(|p| {
                    p.actions
                        .iter()
                        .any(|a| rusty_settings::is_theme_setting(&a.setting))
                })
                .unwrap_or(false);
            #[cfg(not(windows))]
            let _ = theme;
            let (outcome, skipped) = engine.apply_preset(id, opts.force)?;
            #[cfg(windows)]
            if theme {
                rusty_settings::win::notify_setting_change();
            }
            println!(
                "OK: {} ({} value(s) written, verified, undo batch #{})",
                outcome.description, outcome.changed_values, outcome.batch_id
            );
            for sk in &skipped {
                println!("  skipped: {sk}");
            }
            for note in outcome.restart_notes {
                println!("Note: {note}");
            }
            Ok(())
        }
        ["undo"] => {
            let theme = engine
                .history
                .last_undoable()
                .map(|b| {
                    b.changes
                        .iter()
                        .any(|c| rusty_settings::is_theme_setting(&c.setting_id))
                })
                .unwrap_or(false);
            #[cfg(not(windows))]
            let _ = theme;
            let outcome = engine.undo_last()?;
            #[cfg(windows)]
            if theme {
                rusty_settings::win::notify_setting_change();
            }
            println!(
                "OK: {} ({} value(s) restored exactly)",
                outcome.description, outcome.changed_values
            );
            for note in outcome.restart_notes {
                println!("Note: {note}");
            }
            Ok(())
        }
        ["history"] => {
            if engine.history.batches.is_empty() {
                println!("No changes yet.");
            }
            for b in &engine.history.batches {
                println!(
                    "#{} [{}] {} - {} value(s){}",
                    b.id,
                    b.timestamp_unix,
                    b.description,
                    b.changes.len(),
                    if b.undone { " (undone)" } else { "" }
                );
                for c in &b.changes {
                    println!(
                        "    {} HKCU\\{}\\{:?}: {:?} -> {:?}",
                        c.setting_id, c.key, c.value_name, c.before, c.after
                    );
                }
            }
            Ok(())
        }
        ["fav"] => {
            let favs = Favourites::load(&opts.state_dir.join("favourites.json"));
            if favs.ids.is_empty() {
                println!("No favourites yet. Pin one: fav toggle <id>");
            }
            for id in &favs.ids {
                match engine.catalog.get(id) {
                    Some(s) => print_setting(&engine, s),
                    None => println!("{id} (not in catalog)"),
                }
            }
            Ok(())
        }
        ["fav", "toggle", id] => {
            if engine.catalog.get(id).is_none() {
                return Err(format!("unknown setting id: {id}"));
            }
            let path = opts.state_dir.join("favourites.json");
            let mut favs = Favourites::load(&path);
            let pinned = favs.toggle(id);
            favs.save(&path)?;
            println!("{} {}", if pinned { "Pinned" } else { "Unpinned" }, id);
            Ok(())
        }
        ["recent"] => {
            let ids = recent_ids(&engine.history, 20);
            if ids.is_empty() {
                println!("Nothing changed yet.");
            }
            for id in &ids {
                if let Some(s) = engine.catalog.get(id) {
                    print_setting(&engine, s);
                }
            }
            Ok(())
        }
        ["history", "undo", id] => {
            let id: u64 = id.parse().map_err(|_| format!("bad batch id {id:?}"))?;
            let o = engine.undo_batch(id)?;
            println!(
                "OK: {} ({} value(s) restored exactly)",
                o.description, o.changed_values
            );
            Ok(())
        }
        ["profile", "export", file] => {
            let prof = profile::export(&engine);
            let n = prof.settings.len();
            profile::save(&prof, std::path::Path::new(file))?;
            println!("Exported {n} setting(s) to {file}");
            Ok(())
        }
        ["profile", "import", file] => {
            let prof = profile::load(std::path::Path::new(file))?;
            let (o, skipped) = profile::import(&mut engine, &prof)?;
            println!(
                "OK: {} ({} value(s), undo batch #{})",
                o.description, o.changed_values, o.batch_id
            );
            for sk in &skipped {
                println!("  skipped: {sk}");
            }
            Ok(())
        }
        _ => Err(format!("unknown command\n\n{}", usage())),
    }
}

fn main() -> ExitCode {
    let opts = match parse_opts() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}\n\n{}", usage());
            return ExitCode::from(2);
        }
    };
    let catalog = match Catalog::embedded() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let history_path = opts.state_dir.join("history.json");
    #[cfg(windows)]
    let result = {
        let engine = Engine::new(
            catalog,
            RegistryBackend::default(),
            history_path,
            opts.build,
        );
        engine.and_then(|e| {
            eprintln!(
                "[backend: {}; windows build {}]",
                e.backend.name(),
                e.windows_build
            );
            run(e, &opts)
        })
    };
    #[cfg(not(windows))]
    let result = {
        let backend = FileBackend::open(opts.state_dir.join("mock-registry.json"));
        backend.and_then(|b| {
            let engine = Engine::new(catalog, b, history_path, opts.build)?;
            eprintln!(
                "[backend: {}; assumed windows build {} - pass --build to test gating]",
                engine.backend.name(),
                engine.windows_build
            );
            run(engine, &opts)
        })
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
