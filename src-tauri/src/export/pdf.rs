use printpdf::*;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

pub fn export_pdf(
    content: &str,
    _theme_css: &str,
    title: &str,
    output_path: Option<String>,
) -> Result<String, String> {
    let out_file_path = match output_path {
        Some(p) => p,
        None => {
            let temp_dir = std::env::temp_dir();
            let timestamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis();
            let safe_title = title
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                .collect::<String>();
            let name = if safe_title.is_empty() {
                format!("aura_export_{}.pdf", timestamp)
            } else {
                format!("{}_{}.pdf", safe_title, timestamp)
            };
            temp_dir.join(name).to_string_lossy().to_string()
        }
    };

    let p = Path::new(&out_file_path);
    if let Some(parent) = p.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            let _ = std::fs::create_dir_all(parent);
        }
    }

    let (doc, page1, layer1) = PdfDocument::new(title, Mm(210.0), Mm(297.0), "Layer 1");
    let font_regular = doc
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| format!("Failed to load PDF regular font: {}", e))?;
    let font_bold = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| format!("Failed to load PDF bold font: {}", e))?;
    let font_mono = doc
        .add_builtin_font(BuiltinFont::Courier)
        .map_err(|e| format!("Failed to load PDF monospace font: {}", e))?;

    let left_margin = 20.0;
    let mut current_y = 270.0; // Mm from bottom
    let bottom_margin = 25.0;
    let mut current_layer = doc.get_page(page1).get_layer(layer1);

    // Document Title Header
    current_layer.use_text(title, 22.0, Mm(left_margin), Mm(current_y), &font_bold);
    current_y -= 12.0;

    let lines: Vec<&str> = content.lines().collect();
    let mut in_code_block = false;

    for line in lines {
        let trimmed = line.trim();

        if current_y <= bottom_margin {
            let (new_page, new_layer) = doc.add_page(Mm(210.0), Mm(297.0), "Layer 1");
            current_layer = doc.get_page(new_page).get_layer(new_layer);
            current_y = 270.0;
        }

        if trimmed.starts_with("```") {
            in_code_block = !in_code_block;
            current_y -= 4.0;
            continue;
        }

        if in_code_block {
            let safe_line = line.replace('\t', "    ");
            current_layer.use_text(
                safe_line,
                9.5,
                Mm(left_margin + 4.0),
                Mm(current_y),
                &font_mono,
            );
            current_y -= 5.0;
            continue;
        }

        if trimmed.starts_with("# ") {
            current_y -= 6.0;
            let text = trimmed.trim_start_matches("# ").trim();
            current_layer.use_text(text, 18.0, Mm(left_margin), Mm(current_y), &font_bold);
            current_y -= 9.0;
        } else if trimmed.starts_with("## ") {
            current_y -= 5.0;
            let text = trimmed.trim_start_matches("## ").trim();
            current_layer.use_text(text, 14.0, Mm(left_margin), Mm(current_y), &font_bold);
            current_y -= 7.5;
        } else if trimmed.starts_with("### ") {
            current_y -= 4.0;
            let text = trimmed.trim_start_matches("### ").trim();
            current_layer.use_text(text, 12.0, Mm(left_margin), Mm(current_y), &font_bold);
            current_y -= 6.5;
        } else if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            let item_text = trimmed[2..].trim();
            let bullet_str = format!("• {}", item_text);
            current_layer.use_text(
                &bullet_str,
                10.0,
                Mm(left_margin + 4.0),
                Mm(current_y),
                &font_regular,
            );
            current_y -= 5.5;
        } else if trimmed.starts_with("> ") {
            let quote = trimmed.trim_start_matches("> ").trim();
            current_layer.use_text(
                quote,
                10.0,
                Mm(left_margin + 6.0),
                Mm(current_y),
                &font_regular,
            );
            current_y -= 6.0;
        } else if trimmed.is_empty() {
            current_y -= 4.0;
        } else {
            // Standard paragraph with line wrapping approximation (~75 chars per line)
            let words: Vec<&str> = trimmed.split_whitespace().collect();
            let mut current_line = String::new();

            for word in words {
                if current_line.len() + word.len() + 1 > 75 {
                    if current_y <= bottom_margin {
                        let (new_page, new_layer) =
                            doc.add_page(Mm(210.0), Mm(297.0), "Layer 1");
                        current_layer = doc.get_page(new_page).get_layer(new_layer);
                        current_y = 270.0;
                    }
                    current_layer.use_text(
                        &current_line,
                        10.5,
                        Mm(left_margin),
                        Mm(current_y),
                        &font_regular,
                    );
                    current_y -= 5.5;
                    current_line.clear();
                }
                if !current_line.is_empty() {
                    current_line.push(' ');
                }
                current_line.push_str(word);
            }

            if !current_line.is_empty() {
                if current_y <= bottom_margin {
                    let (new_page, new_layer) = doc.add_page(Mm(210.0), Mm(297.0), "Layer 1");
                    current_layer = doc.get_page(new_page).get_layer(new_layer);
                    current_y = 270.0;
                }
                current_layer.use_text(
                    &current_line,
                    10.5,
                    Mm(left_margin),
                    Mm(current_y),
                    &font_regular,
                );
                current_y -= 6.0;
            }
        }
    }

    let file = File::create(&out_file_path)
        .map_err(|e| format!("Failed to create PDF file '{}': {}", out_file_path, e))?;
    let mut writer = BufWriter::new(file);
    doc.save(&mut writer)
        .map_err(|e| format!("Failed to render PDF document: {}", e))?;

    Ok(out_file_path)
}
