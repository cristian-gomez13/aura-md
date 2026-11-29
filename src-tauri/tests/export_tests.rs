use aura_md_lib::export::export_document;
use aura_md_lib::fs_commands::{list_directory, read_file, write_file_atomic};

#[tokio::test]
async fn test_atomic_file_io() {
    let temp_dir = std::env::temp_dir();
    let test_file = temp_dir.join("aura_md_test_atomic.txt");
    let test_path = test_file.to_string_lossy().to_string();

    let sample_content = "Hello from Aura MD atomic write test!\nLine 2.";
    write_file_atomic(test_path.clone(), sample_content.to_string())
        .expect("write_file_atomic failed");

    let read_back = read_file(test_path.clone()).expect("read_file failed");
    assert_eq!(read_back, sample_content);

    // Overwrite atomically
    let updated_content = "Updated content.";
    write_file_atomic(test_path.clone(), updated_content.to_string())
        .expect("second write_file_atomic failed");
    let read_updated = read_file(test_path.clone()).expect("read_file failed");
    assert_eq!(read_updated, updated_content);

    let _ = std::fs::remove_file(test_file);
}

#[tokio::test]
async fn test_list_directory() {
    let temp_dir = std::env::temp_dir();
    let sub = temp_dir.join("aura_md_test_dir");
    let _ = std::fs::create_dir_all(&sub);
    let f1 = sub.join("doc.md");
    std::fs::write(&f1, "# Test").unwrap();

    let list = list_directory(sub.to_string_lossy().to_string()).expect("list_directory failed");
    assert!(list.iter().any(|e| e.name == "doc.md" && !e.is_dir));

    let _ = std::fs::remove_dir_all(sub);
}

#[tokio::test]
async fn test_universal_exports() {
    let temp_dir = std::env::temp_dir();
    let sample_md = r#"# Aura MD Architecture

Welcome to **Aura MD**, the crème de la crème of markdown editors.

## Features
- Blazing fast Rust core
- Live in-place Typora WYSIWYG
- Universal themed exports

> Minimalist aesthetic with distraction-free design.

```rust
fn main() {
    println!("Hello Aura MD");
}
```

---
# Slide 2: Next Level Theming
- Catppuccin
- Tokyo Night
- Obsidian Mono
"#;

    let theme_css = ":root { --aura-accent: #89b4fa; } body { font-family: sans-serif; }";
    let title = "Aura Architecture Spec";

    // 1. HTML export
    let html_path = temp_dir
        .join("test_aura.html")
        .to_string_lossy()
        .to_string();
    let res_html = export_document(
        sample_md.to_string(),
        "html".to_string(),
        theme_css.to_string(),
        title.to_string(),
        Some(html_path.clone()),
    )
    .await
    .expect("HTML export failed");
    assert_eq!(res_html, html_path);
    let html_content = std::fs::read_to_string(&html_path).unwrap();
    assert!(html_content.contains("Aura MD Architecture"));
    assert!(html_content.contains(theme_css));

    // 2. PDF export
    let pdf_path = temp_dir.join("test_aura.pdf").to_string_lossy().to_string();
    let res_pdf = export_document(
        sample_md.to_string(),
        "pdf".to_string(),
        theme_css.to_string(),
        title.to_string(),
        Some(pdf_path.clone()),
    )
    .await
    .expect("PDF export failed");
    assert_eq!(res_pdf, pdf_path);
    assert!(std::path::Path::new(&pdf_path).exists());
    assert!(std::fs::metadata(&pdf_path).unwrap().len() > 100);

    // 3. DOCX export
    let docx_path = temp_dir
        .join("test_aura.docx")
        .to_string_lossy()
        .to_string();
    let res_docx = export_document(
        sample_md.to_string(),
        "docx".to_string(),
        theme_css.to_string(),
        title.to_string(),
        Some(docx_path.clone()),
    )
    .await
    .expect("DOCX export failed");
    assert_eq!(res_docx, docx_path);
    assert!(std::path::Path::new(&docx_path).exists());
    assert!(std::fs::metadata(&docx_path).unwrap().len() > 100);

    // 4. EPUB export
    let epub_path = temp_dir
        .join("test_aura.epub")
        .to_string_lossy()
        .to_string();
    let res_epub = export_document(
        sample_md.to_string(),
        "epub".to_string(),
        theme_css.to_string(),
        title.to_string(),
        Some(epub_path.clone()),
    )
    .await
    .expect("EPUB export failed");
    assert_eq!(res_epub, epub_path);
    assert!(std::path::Path::new(&epub_path).exists());
    assert!(std::fs::metadata(&epub_path).unwrap().len() > 100);

    // 5. Slides export
    let slides_path = temp_dir
        .join("test_aura_slides.html")
        .to_string_lossy()
        .to_string();
    let res_slides = export_document(
        sample_md.to_string(),
        "slides".to_string(),
        theme_css.to_string(),
        title.to_string(),
        Some(slides_path.clone()),
    )
    .await
    .expect("Slides export failed");
    assert_eq!(res_slides, slides_path);
    let slides_content = std::fs::read_to_string(&slides_path).unwrap();
    assert!(slides_content.contains("aura-deck"));
    assert!(slides_content.contains("Slide 2: Next Level Theming"));

    // Cleanup
    let _ = std::fs::remove_file(html_path);
    let _ = std::fs::remove_file(pdf_path);
    let _ = std::fs::remove_file(docx_path);
    let _ = std::fs::remove_file(epub_path);
    let _ = std::fs::remove_file(slides_path);
}
