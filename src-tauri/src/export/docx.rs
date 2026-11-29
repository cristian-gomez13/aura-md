use std::fs::File;
use std::io::Write;
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub fn export_docx(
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
                format!("aura_export_{}.docx", timestamp)
            } else {
                format!("{}_{}.docx", safe_title, timestamp)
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

    let file = File::create(&out_file_path)
        .map_err(|e| format!("Failed to create DOCX file '{}': {}", out_file_path, e))?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    // 1. [Content_Types].xml
    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
</Types>"#;
    zip.start_file("[Content_Types].xml", options)
        .map_err(|e| format!("Zip error: {}", e))?;
    zip.write_all(content_types.as_bytes())
        .map_err(|e| format!("Zip write error: {}", e))?;

    // 2. _rels/.rels
    let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#;
    zip.start_file("_rels/.rels", options)
        .map_err(|e| format!("Zip error: {}", e))?;
    zip.write_all(root_rels.as_bytes())
        .map_err(|e| format!("Zip write error: {}", e))?;

    // 3. word/_rels/document.xml.rels
    let doc_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>"#;
    zip.start_file("word/_rels/document.xml.rels", options)
        .map_err(|e| format!("Zip error: {}", e))?;
    zip.write_all(doc_rels.as_bytes())
        .map_err(|e| format!("Zip write error: {}", e))?;

    // 4. word/styles.xml
    let styles_xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:docDefaults>
    <w:rPrDefault>
      <w:rPr>
        <w:rFonts w:ascii="Segoe UI" w:hAnsi="Segoe UI"/>
        <w:sz w:val="22"/>
        <w:color w:val="1E1E2E"/>
      </w:rPr>
    </w:rPrDefault>
  </w:docDefaults>
  <w:style w:type="paragraph" w:styleId="Heading1">
    <w:name w:val="heading 1"/>
    <w:pPr><w:spacing w:before="360" w:after="160"/></w:pPr>
    <w:rPr><w:b/><w:sz w:val="44"/><w:color w:val="0F172A"/></w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Heading2">
    <w:name w:val="heading 2"/>
    <w:pPr><w:spacing w:before="280" w:after="140"/></w:pPr>
    <w:rPr><w:b/><w:sz w:val="34"/><w:color w:val="1E293B"/></w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Heading3">
    <w:name w:val="heading 3"/>
    <w:pPr><w:spacing w:before="200" w:after="100"/></w:pPr>
    <w:rPr><w:b/><w:sz w:val="28"/><w:color w:val="334155"/></w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="CodeBlock">
    <w:name w:val="Code Block"/>
    <w:pPr>
      <w:spacing w:before="120" w:after="120" w:line="240" w:lineRule="auto"/>
      <w:shd w:val="clear" w:color="auto" w:fill="F8FAFC"/>
    </w:pPr>
    <w:rPr>
      <w:rFonts w:ascii="Consolas" w:hAnsi="Consolas"/>
      <w:sz w:val="19"/>
    </w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Quote">
    <w:name w:val="Quote"/>
    <w:pPr>
      <w:ind w:left="480"/>
      <w:spacing w:before="140" w:after="140"/>
    </w:pPr>
    <w:rPr><w:i/><w:color w:val="64748B"/></w:rPr>
  </w:style>
</w:styles>"#;
    zip.start_file("word/styles.xml", options)
        .map_err(|e| format!("Zip error: {}", e))?;
    zip.write_all(styles_xml.as_bytes())
        .map_err(|e| format!("Zip write error: {}", e))?;

    // 5. word/document.xml
    let mut doc_xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:body>"#,
    );

    // Document Title
    doc_xml.push_str(&format!(
        r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>{}</w:t></w:r></w:p>"#,
        escape_xml(title)
    ));

    let mut in_code = false;
    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("```") {
            in_code = !in_code;
            continue;
        }

        if in_code {
            doc_xml.push_str(&format!(
                r#"<w:p><w:pPr><w:pStyle w:val="CodeBlock"/></w:pPr><w:r><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
                escape_xml(line)
            ));
            continue;
        }

        if trimmed.starts_with("# ") {
            let text = trimmed.trim_start_matches("# ").trim();
            doc_xml.push_str(&format!(
                r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>{}</w:t></w:r></w:p>"#,
                escape_xml(text)
            ));
        } else if trimmed.starts_with("## ") {
            let text = trimmed.trim_start_matches("## ").trim();
            doc_xml.push_str(&format!(
                r#"<w:p><w:pPr><w:pStyle w:val="Heading2"/></w:pPr><w:r><w:t>{}</w:t></w:r></w:p>"#,
                escape_xml(text)
            ));
        } else if trimmed.starts_with("### ") {
            let text = trimmed.trim_start_matches("### ").trim();
            doc_xml.push_str(&format!(
                r#"<w:p><w:pPr><w:pStyle w:val="Heading3"/></w:pPr><w:r><w:t>{}</w:t></w:r></w:p>"#,
                escape_xml(text)
            ));
        } else if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            let item = trimmed[2..].trim();
            doc_xml.push_str(&format!(
                r#"<w:p><w:pPr><w:ind w:left="360"/></w:pPr><w:r><w:t>• </w:t></w:r><w:r><w:t>{}</w:t></w:r></w:p>"#,
                escape_xml(item)
            ));
        } else if trimmed.starts_with("> ") {
            let quote = trimmed.trim_start_matches("> ").trim();
            doc_xml.push_str(&format!(
                r#"<w:p><w:pPr><w:pStyle w:val="Quote"/></w:pPr><w:r><w:t>{}</w:t></w:r></w:p>"#,
                escape_xml(quote)
            ));
        } else if trimmed.is_empty() {
            doc_xml.push_str(r#"<w:p/>"#);
        } else {
            doc_xml.push_str(&format!(
                r#"<w:p><w:r><w:t>{}</w:t></w:r></w:p>"#,
                escape_xml(trimmed)
            ));
        }
    }

    doc_xml.push_str(
        r#"<w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440"/></w:sectPr>
</w:body>
</w:document>"#,
    );

    zip.start_file("word/document.xml", options)
        .map_err(|e| format!("Zip error: {}", e))?;
    zip.write_all(doc_xml.as_bytes())
        .map_err(|e| format!("Zip write error: {}", e))?;

    zip.finish()
        .map_err(|e| format!("Zip finish error: {}", e))?;

    Ok(out_file_path)
}
