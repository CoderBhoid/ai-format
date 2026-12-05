use aif::crypto::*;
use aif::tui::*;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::backend::TestBackend;
use ratatui::Terminal;
use std::fs;
use std::path::PathBuf;

fn unique_test_dir(label: &str) -> PathBuf {
    let ts = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("aif_tui_test_{}_{}", label, ts));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn tui_slash_command_autocomplete_and_lifecycle() {
    let ws = unique_test_dir("lifecycle");
    let home = ws.join("aif_home");
    fs::create_dir_all(&home).unwrap();
    let idx = home.join("bridges.idx");

    fs::write(ws.join("main.rs"), "fn main() { println!(\"v1\"); }\n").unwrap();

    let key = [42u8; 32];
    let keys = derive_keys(&key);

    let mut app = TuiApp::new(
        ws.clone(),
        "demo_tui".to_string(),
        "test-model".to_string(),
        home,
        idx,
        keys,
    )
    .expect("TuiApp::new should succeed");

    // 1. Slash command autocomplete matching
    let cp_matches = matching_slash_commands("/ch");
    assert!(cp_matches.iter().any(|s| s.name == "/checkpoint"));
    let pr_matches = matching_slash_commands("/pr");
    assert!(pr_matches.len() >= 2);
    assert!(matching_slash_commands("plain summary").is_empty());

    // 2. Plain text in command bar saves a checkpoint effortlessly
    app.execute_command("Initial architecture baseline");
    assert_eq!(app.visible_dag_nodes().len(), 1);
    assert_eq!(app.status_tone, StatusTone::Success);

    // 3. Edit workspace file and run /checkpoint via slash command
    fs::write(ws.join("main.rs"), "fn main() { println!(\"v2\"); }\n").unwrap();
    app.execute_command("/checkpoint Update main greeting to v2");
    assert_eq!(app.visible_dag_nodes().len(), 2);
    assert!(
        app.selected_diff_bundle
            .as_ref()
            .is_some_and(|b| b.text_diffs.contains_key("main.rs")),
        "Sidecar diff viewer should load main.rs unified diff"
    );

    // 4. Lock HEAD into True Vacuum via /tv
    app.execute_command("/tv");
    let (tv_count, total) = app.tv_stats();
    assert_eq!(tv_count, 1);
    assert_eq!(total, 2);

    // 5. Hawking Evaporation via /evaporate
    let head_prefix = hex::encode(app.selected_dag_node().unwrap().node_hash)[..12].to_string();
    app.execute_command(&format!("/evaporate {}", head_prefix));
    assert_eq!(app.tv_stats().0, 0);

    // 6. Spawn Ephemeral24h sandbox via /larp and promote via /pr merge
    app.execute_command("/larp exp_auth");
    assert_eq!(app.sandboxes.len(), 1);
    assert_eq!(app.active_tab, TuiTab::Sandboxes);

    app.execute_command("/pr merge exp_auth");
    assert_eq!(app.sandboxes.len(), 0);
    assert_eq!(app.visible_dag_nodes().len(), 3);
    assert!(app.selected_dag_node().unwrap().merge_parent_hash.is_some());

    // 7. Blame filter and clear
    app.execute_command("/blame greeting");
    assert_eq!(app.visible_dag_nodes().len(), 2);
    app.execute_command("/clear");
    assert_eq!(app.visible_dag_nodes().len(), 3);

    // 8. GC and Optimize
    app.execute_command("/gc");
    assert_eq!(app.status_tone, StatusTone::Success);
    app.execute_command("/optimize");
    assert_eq!(app.status_tone, StatusTone::Success);

    let _ = fs::remove_dir_all(&ws);
}

#[test]
fn tui_switches_projects_via_bridges_idx_and_cd() {
    use aif::bridge_v2::register_project_uuid;
    use aif::config::{ensure_project_tier_dirs, project_aif_path};
    use aif::v45::{append_checkpoint_v45, write_file_v45, AifHeaderV45, StabilityClass};
    use std::collections::BTreeMap;

    let root = unique_test_dir("switch_projects");
    let home = root.join("aif_home");
    fs::create_dir_all(&home).unwrap();
    std::env::set_var("AIF_HOME", &home);
    let idx = home.join("bridges.idx");

    let ws_a = root.join("ws_alpha");
    let ws_b = root.join("ws_beta");
    fs::create_dir_all(&ws_a).unwrap();
    fs::create_dir_all(&ws_b).unwrap();

    // Project A
    let proj_a = "alpha_proj";
    let model = "test-model";
    let key_a = load_or_create_key(proj_a, model).unwrap();
    let keys_a = derive_keys(&key_a);
    ensure_project_tier_dirs(&ws_a, proj_a, &[]).unwrap();
    let file_a = project_aif_path(&ws_a, proj_a);
    let hdr_a = AifHeaderV45::new(proj_a, model);
    write_file_v45(&file_a, hdr_a.clone(), &BTreeMap::new(), &keys_a).unwrap();
    append_checkpoint_v45(
        &file_a,
        &keys_a,
        model,
        "Alpha node 1",
        None,
        0.9,
        vec![],
        None,
        None,
        StabilityClass::Standard,
        None,
    )
    .unwrap();
    register_project_uuid(&idx, &hdr_a.project_uuid, proj_a, model, &ws_a, &file_a).unwrap();

    // Project B
    let proj_b = "beta_proj";
    let key_b = load_or_create_key(proj_b, model).unwrap();
    let keys_b = derive_keys(&key_b);
    ensure_project_tier_dirs(&ws_b, proj_b, &[]).unwrap();
    let file_b = project_aif_path(&ws_b, proj_b);
    let hdr_b = AifHeaderV45::new(proj_b, model);
    write_file_v45(&file_b, hdr_b.clone(), &BTreeMap::new(), &keys_b).unwrap();
    append_checkpoint_v45(
        &file_b,
        &keys_b,
        model,
        "Beta node 1",
        None,
        0.9,
        vec![],
        None,
        None,
        StabilityClass::Standard,
        None,
    )
    .unwrap();
    append_checkpoint_v45(
        &file_b,
        &keys_b,
        model,
        "Beta node 2",
        None,
        0.8,
        vec![],
        None,
        None,
        StabilityClass::Standard,
        None,
    )
    .unwrap();
    register_project_uuid(&idx, &hdr_b.project_uuid, proj_b, model, &ws_b, &file_b).unwrap();

    let mut app = TuiApp::new(
        ws_a.clone(),
        proj_a.to_string(),
        model.to_string(),
        home.clone(),
        idx.clone(),
        keys_a,
    )
    .expect("TuiApp::new should succeed");

    assert_eq!(app.project_id, proj_a);
    assert_eq!(app.visible_dag_nodes().len(), 1);

    // /project with empty arg switches to Bridges tab
    app.execute_command("/project");
    assert_eq!(app.active_tab, TuiTab::Bridges);
    assert_eq!(app.status_tone, StatusTone::Info);

    // /project beta_proj switches active project and loads its DAG nodes
    app.execute_command("/project beta_proj");
    assert_eq!(app.status_tone, StatusTone::Success);
    assert_eq!(app.project_id, proj_b);
    assert_eq!(app.workspace_root, ws_b);
    assert_eq!(app.visible_dag_nodes().len(), 2);

    // /cd back to ws_a switches back to alpha_proj
    app.execute_command(&format!("/cd {}", ws_a.display()));
    assert_eq!(app.status_tone, StatusTone::Success);
    assert_eq!(app.project_id, proj_a);
    assert_eq!(app.visible_dag_nodes().len(), 1);

    // /list switches to Bridges tab
    app.execute_command("/list");
    assert_eq!(app.active_tab, TuiTab::Bridges);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn tui_renders_cleanly_at_desktop_and_compact_terminal_sizes() {
    let ws = unique_test_dir("render");
    let home = ws.join("aif_home");
    fs::create_dir_all(&home).unwrap();
    let idx = home.join("bridges.idx");

    let keys = derive_keys(&[7u8; 32]);
    let mut app = TuiApp::new(
        ws.clone(),
        "render_proj".to_string(),
        "local-llm".to_string(),
        home,
        idx,
        keys,
    )
    .unwrap();

    app.execute_command("Render verification checkpoint");

    for (cols, rows) in [(120u16, 36u16), (80u16, 24u16)] {
        let backend = TestBackend::new(cols, rows);
        let mut terminal = Terminal::new(backend).unwrap();

        // Render all 5 tabs (including centered ASCII logo Home view)
        for tab in TuiTab::ALL {
            app.active_tab = tab;
            terminal.draw(|f| render_tui(f, &app)).unwrap();
        }

        // Verify Home screen renders the centered AIF ASCII logo & banner
        app.active_tab = TuiTab::Home;
        let mask = decode_aif_logo_mask();
        assert_eq!(mask.len(), 96 * 96);
        assert!(mask.iter().any(|&v| v >= 6), "Logo mask should contain white inner star");
        assert!(mask.iter().any(|&v| (1..=5).contains(&v)), "Logo mask should contain coral star rays");
        let logo_lines = build_aif_logo_lines(&mask, 13, 26, 0);
        assert_eq!(logo_lines.len(), 13);
        terminal.draw(|f| render_tui(f, &app)).unwrap();

        // Render slash command palette
        app.handle_key(KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE));
        assert_eq!(app.input_mode, InputMode::Command);
        terminal.draw(|f| render_tui(f, &app)).unwrap();

        // Close command mode and render help overlay
        app.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        app.handle_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE));
        assert!(app.show_help);
        terminal.draw(|f| render_tui(f, &app)).unwrap();

        // Dismiss help overlay
        app.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        assert!(!app.show_help);
    }

    let _ = fs::remove_dir_all(&ws);
}
