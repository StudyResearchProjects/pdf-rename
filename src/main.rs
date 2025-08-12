use std::env::args;

use pdf::error::PdfError;
use pdf::file::FileOptions;
use pdf::primitive::PdfString;

fn main() -> Result<(), PdfError> {
    let path = args()
        .nth(1)
        .expect("Please provide a file path to the PDF you want to explore.");

    let file = FileOptions::cached().open(&path)?;

    if let Some(ref info) = file.trailer.info_dict {
        let title = pdf_string_to_string(&info.title);
        let author = pdf_string_to_string(&info.author);

        if let (Some(title), Some(author)) = (title, author) {
            if title.is_empty() || author.is_empty() {
                eprintln!("Title or author is empty. Cannot rename file.");
                return Ok(());
            }

            let new_name = format!("{title} - {author}");
            let new_path = std::path::Path::new(&path);
            let new_name = new_path.with_file_name(new_name).with_extension("pdf");
            std::fs::rename(&path, &new_name)?;
            println!("File renamed to: {}", new_name.display());
        } else {
            eprintln!("Could not extract title or author from the PDF metadata.");
        }
    }

    Ok(())
}

fn pdf_string_to_string(pdf_string: &Option<PdfString>) -> Option<String> {
    pdf_string.to_owned().and_then(|s| s.to_string().ok())
}
