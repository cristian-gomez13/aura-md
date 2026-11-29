use aura_md_lib::plugins_and_session::*;

#[tokio::test]
async fn test_plugins_crud() {
    let test_id = format!(
        "test-plugin-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    );
    let manifest = PluginManifest {
        id: test_id.clone(),
        name: "Test Word Counter".to_string(),
        version: "0.1.0".to_string(),
        description: "A test plugin".to_string(),
        author: "Tester".to_string(),
        enabled: true,
        entry_script: Some("console.log('test');".to_string()),
        settings_schema: None,
        created_at: None,
    };

    save_installed_plugin(manifest.clone()).expect("Failed to save plugin");

    let list = list_installed_plugins().expect("Failed to list plugins");
    assert!(list.iter().any(|p| p.id == test_id));

    delete_installed_plugin(test_id.clone()).expect("Failed to delete plugin");
    let after_delete = list_installed_plugins().expect("Failed to list plugins after delete");
    assert!(!after_delete.iter().any(|p| p.id == test_id));
}

#[tokio::test]
async fn test_themes_crud() {
    let test_id = format!(
        "test-theme-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    );
    let theme = CustomTheme {
        id: test_id.clone(),
        name: "Midnight Purple".to_string(),
        description: Some("Deep purple accent".to_string()),
        is_dark: true,
        css_variables: ":root { --aura-accent: #9333ea; }".to_string(),
        author: Some("Tester".to_string()),
        created_at: None,
    };

    save_installed_theme(theme.clone()).expect("Failed to save theme");

    let list = list_installed_themes().expect("Failed to list themes");
    assert!(list.iter().any(|t| t.id == test_id));

    delete_installed_theme(test_id.clone()).expect("Failed to delete theme");
    let after_delete = list_installed_themes().expect("Failed to list themes after delete");
    assert!(!after_delete.iter().any(|t| t.id == test_id));
}

#[tokio::test]
async fn test_template_catalog_and_installation() {
    let catalog = get_template_catalog().expect("Failed to get template catalog");
    assert!(
        !catalog.plugins.is_empty(),
        "Catalog should have curated plugins"
    );
    assert!(
        !catalog.themes.is_empty(),
        "Catalog should have curated themes"
    );

    assert!(catalog.plugins.iter().any(|p| p.id == "word-count-goal"));
    assert!(catalog.themes.iter().any(|t| t.id == "dracula"));

    // Install a template plugin
    let res_plugin = install_template("plugin".to_string(), "word-count-goal".to_string())
        .expect("Failed to install plugin template");
    assert!(res_plugin.contains("Word Count Goal Tracker"));

    let installed_plugins = list_installed_plugins().expect("Failed to list installed plugins");
    assert!(installed_plugins.iter().any(|p| p.id == "word-count-goal"));

    // Install a template theme
    let res_theme = install_template("theme".to_string(), "dracula".to_string())
        .expect("Failed to install theme template");
    assert!(res_theme.contains("Dracula"));

    let installed_themes = list_installed_themes().expect("Failed to list installed themes");
    assert!(installed_themes.iter().any(|t| t.id == "dracula"));
}

#[tokio::test]
async fn test_session_persistence() {
    let sample_session = r#"{
        "activeTabIndex": 1,
        "tabs": [
            { "id": "tab-1", "path": "C:/docs/note1.md", "title": "note1.md", "isDirty": false },
            { "id": "tab-2", "path": null, "title": "Untitled-1", "isDirty": true }
        ]
    }"#;

    save_session(sample_session.to_string()).expect("Failed to save session");

    let loaded = load_session().expect("Failed to load session");
    assert!(loaded.is_some());
    assert_eq!(loaded.unwrap(), sample_session);
}
