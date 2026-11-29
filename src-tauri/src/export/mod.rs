pub mod docx;
pub mod epub;
pub mod html;
pub mod pdf;
pub mod slides;

#[tauri::command]
pub async fn export_document(
    content: String,
    format: String,
    theme_css: String,
    title: String,
    output_path: Option<String>,
) -> Result<String, String> {
    let format_clean = format.trim().to_lowercase();
    let doc_title = if title.trim().is_empty() {
        "Untitled Document".to_string()
    } else {
        title
    };

    match format_clean.as_str() {
        "html" | "standalone_html" => {
            html::export_html(&content, &theme_css, &doc_title, output_path)
        }
        "pdf" => pdf::export_pdf(&content, &theme_css, &doc_title, output_path),
        "docx" => docx::export_docx(&content, &theme_css, &doc_title, output_path),
        "epub" => epub::export_epub(&content, &theme_css, &doc_title, output_path),
        "slides" | "slide" | "presentation" => {
            slides::export_slides(&content, &theme_css, &doc_title, output_path)
        }
        unknown => Err(format!(
            "Unsupported export format: '{}'. Supported formats are: html, pdf, docx, epub, slides",
            unknown
        )),
    }
}
