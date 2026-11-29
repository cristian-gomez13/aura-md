use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub enabled: bool,
    #[serde(default)]
    pub entry_script: Option<String>,
    #[serde(default)]
    pub settings_schema: Option<String>,
    #[serde(default)]
    pub created_at: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CustomTheme {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub is_dark: bool,
    pub css_variables: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub created_at: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TemplateItem {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub category: String,
    pub version: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub preview_css: Option<String>,
    #[serde(default)]
    pub default_config: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TemplateCatalog {
    pub plugins: Vec<TemplateItem>,
    pub themes: Vec<TemplateItem>,
}

pub fn get_aura_config_dir() -> PathBuf {
    let base = if let Ok(appdata) = std::env::var("APPDATA") {
        PathBuf::from(appdata).join("aura-md")
    } else if let Ok(userprofile) = std::env::var("USERPROFILE") {
        PathBuf::from(userprofile).join(".aura-md")
    } else if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home).join(".aura-md")
    } else {
        PathBuf::from(".aura-md")
    };
    base
}

fn ensure_dirs(dir: &Path) -> Result<(), String> {
    if !dir.exists() {
        fs::create_dir_all(dir)
            .map_err(|e| format!("Failed to create directory '{}': {}", dir.display(), e))?;
    }
    Ok(())
}

fn write_atomic_file(target: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = target.parent() {
        ensure_dirs(parent)?;
    }
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let tmp_path = format!("{}.tmp.{}", target.display(), timestamp);
    let tmp = Path::new(&tmp_path);

    fs::write(tmp, content)
        .map_err(|e| format!("Failed to write tmp file '{}': {}", tmp_path, e))?;

    if target.exists() {
        let backup_path = format!("{}.bak.{}", target.display(), timestamp);
        let backup = Path::new(&backup_path);
        let _ = fs::rename(target, backup);
        if let Err(e) = fs::rename(tmp, target) {
            let _ = fs::rename(backup, target);
            let _ = fs::remove_file(tmp);
            return Err(format!("Atomic replacement failed: {}", e));
        }
        let _ = fs::remove_file(backup);
    } else {
        fs::rename(tmp, target)
            .map_err(|e| format!("Failed to rename tmp to '{}': {}", target.display(), e))?;
    }
    Ok(())
}

// ==================== Plugins ====================

#[tauri::command]
pub fn list_installed_plugins() -> Result<Vec<PluginManifest>, String> {
    let plugins_dir = get_aura_config_dir().join("plugins");
    if !plugins_dir.exists() {
        return Ok(Vec::new());
    }

    let entries =
        fs::read_dir(&plugins_dir).map_err(|e| format!("Failed to read plugins dir: {}", e))?;

    let mut plugins = Vec::new();
    for entry in entries {
        if let Ok(entry) = entry {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("json") {
                if let Ok(content) = fs::read_to_string(&path) {
                    if let Ok(manifest) = serde_json::from_str::<PluginManifest>(&content) {
                        plugins.push(manifest);
                    }
                }
            }
        }
    }
    plugins.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(plugins)
}

#[tauri::command]
pub fn save_installed_plugin(manifest: PluginManifest) -> Result<(), String> {
    let plugins_dir = get_aura_config_dir().join("plugins");
    ensure_dirs(&plugins_dir)?;

    let clean_id = manifest
        .id
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
        .collect::<String>();
    if clean_id.is_empty() {
        return Err("Plugin ID cannot be empty or invalid".to_string());
    }

    let target = plugins_dir.join(format!("{}.json", clean_id));
    let json = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("Failed to serialize plugin: {}", e))?;
    write_atomic_file(&target, &json)
}

#[tauri::command]
pub fn delete_installed_plugin(plugin_id: String) -> Result<(), String> {
    let clean_id = plugin_id
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
        .collect::<String>();
    let target = get_aura_config_dir()
        .join("plugins")
        .join(format!("{}.json", clean_id));
    if target.exists() {
        fs::remove_file(&target)
            .map_err(|e| format!("Failed to delete plugin '{}': {}", plugin_id, e))?;
    }
    Ok(())
}

// ==================== Themes ====================

#[tauri::command]
pub fn list_installed_themes() -> Result<Vec<CustomTheme>, String> {
    let themes_dir = get_aura_config_dir().join("themes");
    if !themes_dir.exists() {
        return Ok(Vec::new());
    }

    let entries =
        fs::read_dir(&themes_dir).map_err(|e| format!("Failed to read themes dir: {}", e))?;

    let mut themes = Vec::new();
    for entry in entries {
        if let Ok(entry) = entry {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("json") {
                if let Ok(content) = fs::read_to_string(&path) {
                    if let Ok(theme) = serde_json::from_str::<CustomTheme>(&content) {
                        themes.push(theme);
                    }
                }
            }
        }
    }
    themes.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(themes)
}

#[tauri::command]
pub fn save_installed_theme(theme: CustomTheme) -> Result<(), String> {
    let themes_dir = get_aura_config_dir().join("themes");
    ensure_dirs(&themes_dir)?;

    let clean_id = theme
        .id
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
        .collect::<String>();
    if clean_id.is_empty() {
        return Err("Theme ID cannot be empty or invalid".to_string());
    }

    let target = themes_dir.join(format!("{}.json", clean_id));
    let json = serde_json::to_string_pretty(&theme)
        .map_err(|e| format!("Failed to serialize theme: {}", e))?;
    write_atomic_file(&target, &json)
}

#[tauri::command]
pub fn delete_installed_theme(theme_id: String) -> Result<(), String> {
    let clean_id = theme_id
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
        .collect::<String>();
    let target = get_aura_config_dir()
        .join("themes")
        .join(format!("{}.json", clean_id));
    if target.exists() {
        fs::remove_file(&target)
            .map_err(|e| format!("Failed to delete theme '{}': {}", theme_id, e))?;
    }
    Ok(())
}

// ==================== Template Catalog ====================

#[tauri::command]
pub fn get_template_catalog() -> Result<TemplateCatalog, String> {
    let plugins = vec![
        TemplateItem {
            id: "word-count-goal".to_string(),
            name: "Word Count Goal Tracker".to_string(),
            description: "Track target daily word counts with an elegant, non-intrusive progress ring and sprint timer.".to_string(),
            author: "Aura Community".to_string(),
            category: "Productivity".to_string(),
            version: "1.2.0".to_string(),
            icon: Some("Target".to_string()),
            preview_css: None,
            default_config: Some(r#"{"targetWords": 1000, "showInStatusBar": true}"#.to_string()),
        },
        TemplateItem {
            id: "toc-generator".to_string(),
            name: "Table of Contents Generator".to_string(),
            description: "Automatically analyzes document structure to generate dynamic nested markdown TOC with anchor links.".to_string(),
            author: "Aura Community".to_string(),
            category: "Structure".to_string(),
            version: "1.1.0".to_string(),
            icon: Some("ListOrdered".to_string()),
            preview_css: None,
            default_config: Some(r#"{"maxDepth": 3, "ordered": false}"#.to_string()),
        },
        TemplateItem {
            id: "reading-progress".to_string(),
            name: "Reading Progress Bar".to_string(),
            description: "Displays a razor-thin gradient progress line at the top of the editor based on scroll depth.".to_string(),
            author: "Aura Community".to_string(),
            category: "Ergonomics".to_string(),
            version: "1.0.4".to_string(),
            icon: Some("Gauge".to_string()),
            preview_css: None,
            default_config: Some(r#"{"barHeight": 2, "color": "var(--aura-accent)"}"#.to_string()),
        },
        TemplateItem {
            id: "autopair-syntax".to_string(),
            name: "Auto-pair Syntax".to_string(),
            description: "Intelligently balances markdown symbols, brackets, parentheses, and math block delimiters as you type.".to_string(),
            author: "Aura Community".to_string(),
            category: "Syntax".to_string(),
            version: "1.3.1".to_string(),
            icon: Some("Code2".to_string()),
            preview_css: None,
            default_config: Some(r#"{"pairQuotes": true, "pairBrackets": true, "pairCodeFences": true}"#.to_string()),
        },
        TemplateItem {
            id: "markdown-linter".to_string(),
            name: "Markdown Linter & Fixer".to_string(),
            description: "Identifies stylistic flaws, dangling header levels, unescaped tokens, and inconsistent list indents.".to_string(),
            author: "Aura Community".to_string(),
            category: "Quality".to_string(),
            version: "1.0.8".to_string(),
            icon: Some("CheckCircle".to_string()),
            preview_css: None,
            default_config: Some(r#"{"checkHeaderDepth": true, "checkTrailingSpaces": true}"#.to_string()),
        },
    ];

    let themes = vec![
        TemplateItem {
            id: "dracula".to_string(),
            name: "Dracula".to_string(),
            description: "The classic vampire dark theme with rich purple, pink, and cyan neon accents.".to_string(),
            author: "Zeno Rocha".to_string(),
            category: "Dark Palette".to_string(),
            version: "1.0.0".to_string(),
            icon: Some("Palette".to_string()),
            preview_css: Some(":root { --aura-bg: #282a36; --aura-fg: #f8f8f2; --aura-accent: #bd93f9; --aura-border: #44475a; --aura-code-bg: #1e1f29; }".to_string()),
            default_config: None,
        },
        TemplateItem {
            id: "rose-pine".to_string(),
            name: "Rosé Pine".to_string(),
            description: "Natural pine, muted copper, soft rose, and subtle twilight mist for relaxed reading.".to_string(),
            author: "Rosé Pine".to_string(),
            category: "Warm Pastel".to_string(),
            version: "1.0.0".to_string(),
            icon: Some("Palette".to_string()),
            preview_css: Some(":root { --aura-bg: #191724; --aura-fg: #e0def4; --aura-accent: #eb6f92; --aura-border: #26233a; --aura-code-bg: #1f1d2e; }".to_string()),
            default_config: None,
        },
        TemplateItem {
            id: "solarized-dark".to_string(),
            name: "Solarized Dark".to_string(),
            description: "Ethan Schoonover's scientifically tuned palette minimizing chromatic aberration and eye fatigue.".to_string(),
            author: "Ethan Schoonover".to_string(),
            category: "Ergonomic".to_string(),
            version: "1.0.0".to_string(),
            icon: Some("Palette".to_string()),
            preview_css: Some(":root { --aura-bg: #002b36; --aura-fg: #839496; --aura-accent: #268bd2; --aura-border: #073642; --aura-code-bg: #073642; }".to_string()),
            default_config: None,
        },
        TemplateItem {
            id: "cyberpunk-neon".to_string(),
            name: "Cyberpunk Neon".to_string(),
            description: "Electric high-contrast theme featuring electric cyan, neon magenta, and obsidian depths.".to_string(),
            author: "Aura Community".to_string(),
            category: "High Contrast".to_string(),
            version: "1.0.0".to_string(),
            icon: Some("Palette".to_string()),
            preview_css: Some(":root { --aura-bg: #0d0f18; --aura-fg: #e2e8f0; --aura-accent: #00f0ff; --aura-border: #ff007f; --aura-code-bg: #161b2b; }".to_string()),
            default_config: None,
        },
        TemplateItem {
            id: "forest-minimalist".to_string(),
            name: "Forest Minimalist".to_string(),
            description: "Subtle forest moss greens, soothing sage text, and earthy tones for serene writing.".to_string(),
            author: "Aura Community".to_string(),
            category: "Nature Calm".to_string(),
            version: "1.0.0".to_string(),
            icon: Some("Palette".to_string()),
            preview_css: Some(":root { --aura-bg: #141c18; --aura-fg: #e3ebe6; --aura-accent: #52b788; --aura-border: #24352b; --aura-code-bg: #1b2620; }".to_string()),
            default_config: None,
        },
    ];

    Ok(TemplateCatalog { plugins, themes })
}

#[tauri::command]
pub fn install_template(kind: String, id: String) -> Result<String, String> {
    let catalog = get_template_catalog()?;
    let clean_kind = kind.to_lowercase().trim().to_string();

    match clean_kind.as_str() {
        "plugin" => {
            let item = catalog
                .plugins
                .into_iter()
                .find(|p| p.id == id)
                .ok_or_else(|| format!("Plugin template '{}' not found in catalog", id))?;

            let manifest = PluginManifest {
                id: item.id.clone(),
                name: item.name.clone(),
                version: item.version.clone(),
                description: item.description.clone(),
                author: item.author.clone(),
                enabled: true,
                entry_script: Some(format!(
                    "// Plugin entry for {}\nconsole.log('Plugin {} initialized');",
                    item.name, item.id
                )),
                settings_schema: item.default_config,
                created_at: Some(
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as u64,
                ),
            };

            save_installed_plugin(manifest)?;
            Ok(format!(
                "Successfully installed plugin template: {}",
                item.name
            ))
        }
        "theme" => {
            let item = catalog
                .themes
                .into_iter()
                .find(|t| t.id == id)
                .ok_or_else(|| format!("Theme template '{}' not found in catalog", id))?;

            let css_vars = item.preview_css.unwrap_or_else(|| {
                ":root { --aura-bg: #1e1e2e; --aura-fg: #cdd6f4; --aura-accent: #89b4fa; }"
                    .to_string()
            });

            let theme = CustomTheme {
                id: item.id.clone(),
                name: item.name.clone(),
                description: Some(item.description.clone()),
                is_dark: true,
                css_variables: css_vars,
                author: Some(item.author.clone()),
                created_at: Some(
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as u64,
                ),
            };

            save_installed_theme(theme)?;
            Ok(format!(
                "Successfully installed theme template: {}",
                item.name
            ))
        }
        unknown => Err(format!(
            "Unsupported template kind: '{}'. Must be 'plugin' or 'theme'",
            unknown
        )),
    }
}

// ==================== Multi-Tab Session Persistence ====================

#[tauri::command]
pub fn save_session(tabs_json: String) -> Result<(), String> {
    let session_file = get_aura_config_dir().join("session.json");
    write_atomic_file(&session_file, &tabs_json)
}

#[tauri::command]
pub fn load_session() -> Result<Option<String>, String> {
    let session_file = get_aura_config_dir().join("session.json");
    if !session_file.exists() {
        return Ok(None);
    }
    let content = fs::read_to_string(&session_file)
        .map_err(|e| format!("Failed to read session file: {}", e))?;
    Ok(Some(content))
}
