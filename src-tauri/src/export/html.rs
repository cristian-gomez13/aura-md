use pulldown_cmark::{html, Options, Parser};
use std::fs;
use std::path::Path;

pub fn markdown_to_html(markdown: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_HEADING_ATTRIBUTES);

    let parser = Parser::new_ext(markdown, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    html_output
}

pub fn render_full_html_document(title: &str, body_html: &str, theme_css: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>{title}</title>
  <style>
    /* Aura MD Base Typography & Layout */
    :root {{
      --aura-font-sans: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif;
      --aura-font-mono: 'JetBrains Mono', 'Fira Code', Menlo, Monaco, Consolas, 'Courier New', monospace;
      --aura-bg: #ffffff;
      --aura-fg: #1e1e2e;
      --aura-accent: #3b82f6;
      --aura-border: #e2e8f0;
      --aura-code-bg: #f8fafc;
    }}

    * {{
      box-sizing: border-box;
      margin: 0;
      padding: 0;
    }}

    body {{
      font-family: var(--aura-font-sans);
      background-color: var(--aura-bg);
      color: var(--aura-fg);
      line-height: 1.7;
      padding: 3rem 1.5rem;
      text-rendering: optimizeLegibility;
      -webkit-font-smoothing: antialiased;
    }}

    .aura-container {{
      max-width: 860px;
      margin: 0 auto;
    }}

    h1, h2, h3, h4, h5, h6 {{
      font-weight: 700;
      line-height: 1.3;
      margin-top: 2rem;
      margin-bottom: 0.8rem;
    }}

    h1 {{ font-size: 2.25rem; border-bottom: 1px solid var(--aura-border); padding-bottom: 0.5rem; }}
    h2 {{ font-size: 1.75rem; border-bottom: 1px solid var(--aura-border); padding-bottom: 0.4rem; }}
    h3 {{ font-size: 1.4rem; }}
    h4 {{ font-size: 1.15rem; }}

    p {{
      margin-bottom: 1.25rem;
    }}

    a {{
      color: var(--aura-accent);
      text-decoration: none;
    }}
    a:hover {{
      text-decoration: underline;
    }}

    code {{
      font-family: var(--aura-font-mono);
      font-size: 0.9em;
      background: var(--aura-code-bg);
      padding: 0.2em 0.4em;
      border-radius: 4px;
      border: 1px solid var(--aura-border);
    }}

    pre {{
      background: var(--aura-code-bg);
      padding: 1.25rem;
      border-radius: 8px;
      border: 1px solid var(--aura-border);
      overflow-x: auto;
      margin-bottom: 1.5rem;
    }}

    pre code {{
      background: transparent;
      padding: 0;
      border: none;
      font-size: 0.88rem;
    }}

    blockquote {{
      border-left: 4px solid var(--aura-accent);
      padding: 0.5rem 1rem;
      margin: 1.5rem 0;
      color: #64748b;
      background: rgba(59, 130, 246, 0.04);
      border-radius: 0 4px 4px 0;
    }}

    ul, ol {{
      margin: 1rem 0 1.5rem 1.75rem;
    }}

    li {{
      margin-bottom: 0.4rem;
    }}

    table {{
      width: 100%;
      border-collapse: collapse;
      margin: 1.5rem 0;
    }}

    th, td {{
      padding: 0.75rem 1rem;
      border: 1px solid var(--aura-border);
      text-align: left;
    }}

    th {{
      background: var(--aura-code-bg);
      font-weight: 600;
    }}

    hr {{
      border: 0;
      height: 1px;
      background: var(--aura-border);
      margin: 2.5rem 0;
    }}

    img {{
      max-width: 100%;
      height: auto;
      border-radius: 6px;
    }}

    /* Print optimization */
    @media print {{
      body {{
        padding: 0;
        background: white !important;
        color: black !important;
      }}
      .aura-container {{
        max-width: 100%;
      }}
      pre, blockquote, table {{
        page-break-inside: avoid;
      }}
    }}

    /* User Theme Injected Styles */
    {theme_css}
  </style>
</head>
<body>
  <main class="aura-container">
    {body_html}
  </main>
</body>
</html>"#,
        title = title,
        theme_css = theme_css,
        body_html = body_html
    )
}

pub fn export_html(
    content: &str,
    theme_css: &str,
    title: &str,
    output_path: Option<String>,
) -> Result<String, String> {
    let body_html = markdown_to_html(content);
    let full_html = render_full_html_document(title, &body_html, theme_css);

    if let Some(path) = output_path {
        let p = Path::new(&path);
        if let Some(parent) = p.parent() {
            if !parent.as_os_str().is_empty() && !parent.exists() {
                let _ = fs::create_dir_all(parent);
            }
        }
        fs::write(&path, &full_html)
            .map_err(|e| format!("Failed to write HTML export to '{}': {}", path, e))?;
        Ok(path)
    } else {
        Ok(full_html)
    }
}
