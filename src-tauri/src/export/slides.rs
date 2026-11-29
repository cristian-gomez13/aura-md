use super::html::markdown_to_html;
use std::fs;
use std::path::Path;

pub fn export_slides(
    content: &str,
    theme_css: &str,
    title: &str,
    output_path: Option<String>,
) -> Result<String, String> {
    // Split markdown by horizontal rule delimiters ('\n---\n' or '---' at line start)
    let raw_slides: Vec<&str> = content
        .split("\n---")
        .map(|s| s.trim_start_matches('\n').trim_start_matches("---").trim())
        .filter(|s| !s.is_empty())
        .collect();

    let slides_content = if raw_slides.is_empty() {
        vec![content]
    } else {
        raw_slides
    };

    let total_slides = slides_content.len();
    let mut slides_html = String::new();

    for (index, slide_md) in slides_content.iter().enumerate() {
        let body = markdown_to_html(slide_md);
        let active_class = if index == 0 { " active" } else { "" };
        slides_html.push_str(&format!(
            r#"<section class="aura-slide{active_class}" data-index="{index}">
  <div class="aura-slide-content">
    {body}
  </div>
</section>
"#,
            active_class = active_class,
            index = index,
            body = body
        ));
    }

    let presentation_html = format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>{title} - Aura MD Presentation</title>
  <style>
    :root {{
      --slide-bg: #1e1e2e;
      --slide-fg: #cdd6f4;
      --slide-accent: #89b4fa;
      --slide-font: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif;
      --slide-font-mono: 'JetBrains Mono', Consolas, monospace;
    }}

    * {{
      box-sizing: border-box;
      margin: 0;
      padding: 0;
    }}

    body {{
      background: var(--slide-bg);
      color: var(--slide-fg);
      font-family: var(--slide-font);
      overflow: hidden;
      height: 100vh;
      width: 100vw;
      user-select: none;
    }}

    .aura-deck {{
      position: relative;
      width: 100vw;
      height: 100vh;
      overflow: hidden;
    }}

    .aura-slide {{
      position: absolute;
      top: 0;
      left: 0;
      width: 100%;
      height: 100%;
      display: flex;
      align-items: center;
      justify-content: center;
      opacity: 0;
      visibility: hidden;
      transform: scale(0.96) translateY(20px);
      transition: opacity 0.35s cubic-bezier(0.16, 1, 0.3, 1), transform 0.35s cubic-bezier(0.16, 1, 0.3, 1), visibility 0.35s;
      padding: 3rem;
    }}

    .aura-slide.active {{
      opacity: 1;
      visibility: visible;
      transform: scale(1) translateY(0);
      z-index: 2;
    }}

    .aura-slide-content {{
      max-width: 960px;
      width: 100%;
      font-size: 1.75rem;
      line-height: 1.5;
    }}

    .aura-slide-content h1 {{
      font-size: 3.2rem;
      margin-bottom: 1.5rem;
      color: var(--slide-accent);
      line-height: 1.2;
    }}

    .aura-slide-content h2 {{
      font-size: 2.4rem;
      margin-bottom: 1.2rem;
      color: #bac2de;
    }}

    .aura-slide-content h3 {{
      font-size: 1.8rem;
      margin-bottom: 1rem;
    }}

    .aura-slide-content p {{
      margin-bottom: 1.5rem;
    }}

    .aura-slide-content ul, .aura-slide-content ol {{
      margin: 1.5rem 0 1.5rem 2.5rem;
    }}

    .aura-slide-content li {{
      margin-bottom: 0.6rem;
    }}

    .aura-slide-content pre {{
      background: #11111b;
      padding: 1.5rem;
      border-radius: 8px;
      font-family: var(--slide-font-mono);
      font-size: 1.1rem;
      overflow-x: auto;
      border: 1px solid rgba(255, 255, 255, 0.1);
      margin: 1.5rem 0;
    }}

    .aura-slide-content blockquote {{
      border-left: 5px solid var(--slide-accent);
      padding: 0.8rem 1.5rem;
      font-style: italic;
      color: #a6adc8;
      background: rgba(137, 180, 250, 0.05);
      border-radius: 0 6px 6px 0;
      margin: 1.5rem 0;
    }}

    /* Progress bar */
    .aura-progress-bar {{
      position: fixed;
      top: 0;
      left: 0;
      height: 4px;
      background: var(--slide-accent);
      transition: width 0.3s ease;
      z-index: 100;
    }}

    /* Slide Navigation UI */
    .aura-nav-controls {{
      position: fixed;
      bottom: 1.5rem;
      right: 1.5rem;
      display: flex;
      align-items: center;
      gap: 0.75rem;
      background: rgba(24, 24, 37, 0.75);
      backdrop-filter: blur(8px);
      padding: 0.4rem 0.8rem;
      border-radius: 20px;
      border: 1px solid rgba(255, 255, 255, 0.1);
      z-index: 50;
    }}

    .aura-nav-btn {{
      background: transparent;
      border: none;
      color: var(--slide-fg);
      cursor: pointer;
      font-size: 1.1rem;
      padding: 0.2rem 0.6rem;
      border-radius: 4px;
      transition: background 0.15s;
    }}
    .aura-nav-btn:hover {{
      background: rgba(255, 255, 255, 0.15);
    }}

    .aura-counter {{
      font-size: 0.85rem;
      color: #a6adc8;
      padding: 0 0.4rem;
    }}

    /* User Theme Injected Styles */
    {theme_css}
  </style>
</head>
<body>
  <div class="aura-progress-bar" id="progressBar"></div>

  <div class="aura-deck" id="deck">
    {slides_html}
  </div>

  <div class="aura-nav-controls">
    <button class="aura-nav-btn" id="prevBtn" title="Previous (Left Arrow / Backspace)">&#8592;</button>
    <span class="aura-counter" id="slideCounter">1 / {total_slides}</span>
    <button class="aura-nav-btn" id="nextBtn" title="Next (Right Arrow / Space)">&#8594;</button>
    <button class="aura-nav-btn" id="fsBtn" title="Fullscreen (F)">&#x26F6;</button>
  </div>

  <script>
    (function() {{
      const slides = Array.from(document.querySelectorAll('.aura-slide'));
      const total = slides.length;
      let current = 0;

      const counter = document.getElementById('slideCounter');
      const progressBar = document.getElementById('progressBar');

      function updateSlide(index) {{
        if (index < 0) index = 0;
        if (index >= total) index = total - 1;
        current = index;

        slides.forEach((slide, i) => {{
          if (i === current) {{
            slide.classList.add('active');
          }} else {{
            slide.classList.remove('active');
          }}
        }});

        counter.textContent = `${{current + 1}} / ${{total}}`;
        progressBar.style.width = `${{((current + 1) / total) * 100}}%`;
      }}

      document.getElementById('prevBtn').onclick = () => updateSlide(current - 1);
      document.getElementById('nextBtn').onclick = () => updateSlide(current + 1);

      document.getElementById('fsBtn').onclick = () => {{
        if (!document.fullscreenElement) {{
          document.documentElement.requestFullscreen().catch(() => {{}});
        }} else {{
          document.exitFullscreen().catch(() => {{}});
        }}
      }};

      window.addEventListener('keydown', (e) => {{
        if (e.key === 'ArrowRight' || e.key === ' ' || e.key === 'PageDown' || e.key === 'Enter') {{
          updateSlide(current + 1);
        }} else if (e.key === 'ArrowLeft' || e.key === 'Backspace' || e.key === 'PageUp') {{
          updateSlide(current - 1);
        }} else if (e.key === 'Home') {{
          updateSlide(0);
        }} else if (e.key === 'End') {{
          updateSlide(total - 1);
        }} else if (e.key.toLowerCase() === 'f') {{
          document.getElementById('fsBtn').click();
        }}
      }});

      updateSlide(0);
    }})();
  </script>
</body>
</html>"#,
        title = title,
        theme_css = theme_css,
        slides_html = slides_html,
        total_slides = total_slides
    );

    if let Some(path) = output_path {
        let p = Path::new(&path);
        if let Some(parent) = p.parent() {
            if !parent.as_os_str().is_empty() && !parent.exists() {
                let _ = fs::create_dir_all(parent);
            }
        }
        fs::write(&path, &presentation_html)
            .map_err(|e| format!("Failed to write presentation slides to '{}': {}", path, e))?;
        Ok(path)
    } else {
        Ok(presentation_html)
    }
}
