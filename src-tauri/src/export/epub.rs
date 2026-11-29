use super::html::markdown_to_html;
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

pub fn export_epub(
    content: &str,
    theme_css: &str,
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
                format!("aura_export_{}.epub", timestamp)
            } else {
                format!("{}_{}.epub", safe_title, timestamp)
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
        .map_err(|e| format!("Failed to create EPUB file '{}': {}", out_file_path, e))?;
    let mut zip = ZipWriter::new(file);

    // 1. mimetype: MUST be stored uncompressed as the first entry
    let stored_options =
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("mimetype", stored_options)
        .map_err(|e| format!("Zip error: {}", e))?;
    zip.write_all(b"application/epub+zip")
        .map_err(|e| format!("Zip write error: {}", e))?;

    let deflated_options =
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    // 2. META-INF/container.xml
    let container_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#;
    zip.start_file("META-INF/container.xml", deflated_options)
        .map_err(|e| format!("Zip error: {}", e))?;
    zip.write_all(container_xml.as_bytes())
        .map_err(|e| format!("Zip write error: {}", e))?;

    // 3. OEBPS/style.css
    let base_css = r#"
body {
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.6;
  margin: 1.5rem;
  color: #1e1e2e;
}
h1, h2, h3 { line-height: 1.3; margin-top: 1.5rem; margin-bottom: 0.5rem; }
pre, code { font-family: monospace; background: #f1f5f9; }
pre { padding: 0.8rem; border-radius: 4px; overflow-x: auto; }
blockquote { border-left: 3px solid #3b82f6; margin-left: 0; padding-left: 1rem; color: #64748b; }
table { width: 100%; border-collapse: collapse; margin: 1rem 0; }
th, td { border: 1px solid #cbd5e1; padding: 0.5rem; }
"#;
    let full_css = format!("{}\n{}", base_css, theme_css);
    zip.start_file("OEBPS/style.css", deflated_options)
        .map_err(|e| format!("Zip error: {}", e))?;
    zip.write_all(full_css.as_bytes())
        .map_err(|e| format!("Zip write error: {}", e))?;

    // 4. OEBPS/chapter.xhtml
    let rendered_html = markdown_to_html(content);
    let chapter_xhtml = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
<head>
  <title>{}</title>
  <link rel="stylesheet" type="text/css" href="style.css"/>
</head>
<body>
  <h1>{}</h1>
  {}
</body>
</html>"#,
        escape_xml(title),
        escape_xml(title),
        rendered_html
    );
    zip.start_file("OEBPS/chapter.xhtml", deflated_options)
        .map_err(|e| format!("Zip error: {}", e))?;
    zip.write_all(chapter_xhtml.as_bytes())
        .map_err(|e| format!("Zip write error: {}", e))?;

    // 5. OEBPS/nav.xhtml
    let nav_xhtml = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
<head>
  <title>Table of Contents</title>
  <link rel="stylesheet" type="text/css" href="style.css"/>
</head>
<body>
  <nav epub:type="toc" id="toc">
    <h1>Table of Contents</h1>
    <ol>
      <li><a href="chapter.xhtml">{}</a></li>
    </ol>
  </nav>
</body>
</html>"#,
        escape_xml(title)
    );
    zip.start_file("OEBPS/nav.xhtml", deflated_options)
        .map_err(|e| format!("Zip error: {}", e))?;
    zip.write_all(nav_xhtml.as_bytes())
        .map_err(|e| format!("Zip write error: {}", e))?;

    // 6. OEBPS/toc.ncx
    let toc_ncx = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1">
  <head>
    <meta name="dtb:uid" content="urn:uuid:aura-md-export"/>
    <meta name="dtb:depth" content="1"/>
    <meta name="dtb:totalPageCount" content="0"/>
    <meta name="dtb:maxPageNumber" content="0"/>
  </head>
  <docTitle><text>{}</text></docTitle>
  <navMap>
    <navPoint id="navpoint-1" playOrder="1">
      <navLabel><text>{}</text></navLabel>
      <content src="chapter.xhtml"/>
    </navPoint>
  </navMap>
</ncx>"#,
        escape_xml(title),
        escape_xml(title)
    );
    zip.start_file("OEBPS/toc.ncx", deflated_options)
        .map_err(|e| format!("Zip error: {}", e))?;
    zip.write_all(toc_ncx.as_bytes())
        .map_err(|e| format!("Zip write error: {}", e))?;

    // 7. OEBPS/content.opf
    let content_opf = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" unique-identifier="BookId" version="3.0">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="BookId">urn:uuid:aura-md-export</dc:identifier>
    <dc:title>{}</dc:title>
    <dc:language>en</dc:language>
    <dc:creator>Aura MD</dc:creator>
    <meta property="dcterms:modified">2026-01-01T00:00:00Z</meta>
  </metadata>
  <manifest>
    <item id="style" href="style.css" media-type="text/css"/>
    <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
    <item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
    <item id="chapter" href="chapter.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine toc="ncx">
    <itemref idref="chapter"/>
  </spine>
</package>"#,
        escape_xml(title)
    );
    zip.start_file("OEBPS/content.opf", deflated_options)
        .map_err(|e| format!("Zip error: {}", e))?;
    zip.write_all(content_opf.as_bytes())
        .map_err(|e| format!("Zip write error: {}", e))?;

    zip.finish()
        .map_err(|e| format!("Zip finish error: {}", e))?;

    Ok(out_file_path)
}
