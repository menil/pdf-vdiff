//! Checks that words parsed from real PDFs are grouped into the lines a reader sees.

use pdf_vdiff::pdf::extract::extract_document_tokens;
use pdf_vdiff::pdf::init_pdfium;
use std::path::PathBuf;

/// Returns the words of each clustered line, in reading order.
fn read_lines(fixture: &str) -> Vec<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture);
    let pdfium = init_pdfium().expect("init pdfium");
    let document = pdfium
        .load_pdf_from_file(&path, None)
        .expect("load fixture");
    let pages = extract_document_tokens(&document, 250).expect("extract tokens");

    let mut lines: Vec<String> = Vec::new();
    let mut current_line = None;
    for token in &pages[0].tokens {
        if current_line != Some(token.line_index) {
            lines.push(token.text.clone());
            current_line = Some(token.line_index);
        } else if let Some(line) = lines.last_mut() {
            line.push(' ');
            line.push_str(&token.text);
        }
    }
    lines
}

#[test]
fn test_tight_leading_base_keeps_lines_separate() {
    assert_eq!(
        read_lines("tight_leading_base.pdf"),
        [
            "Judy typed a long daily log",
            "Kelly jogged by the old dock",
            "Holly hiked by the big lake",
            "Billy kept the dry kindling",
            "Molly hugged the baby goat",
        ]
    );
}

#[test]
fn test_tight_leading_target_keeps_lines_separate() {
    assert_eq!(
        read_lines("tight_leading_target.pdf"),
        [
            "Judy typed a long daily log",
            "Kelly jogged by the old dock",
            "Holly stayed by the big lake",
            "Billy kept the dry kindling",
            "Molly hugged the baby goat",
        ]
    );
}

#[test]
fn test_tight_leading_marks_stay_on_their_own_line() {
    assert_eq!(
        read_lines("tight_quotes_base.pdf"),
        [
            "Judy typed a long daily log",
            "\" Kelly jogged by the old dock \"",
            "\" Holly hiked by the big lake \"",
            "* Billy kept the dry kindling",
            "* Molly hugged the baby goat",
        ]
    );
}

#[test]
fn test_large_punctuation_stays_on_its_line() {
    assert_eq!(
        read_lines("large_punctuation_base.pdf"),
        ["We left , then rested .", "All is well , for now ."]
    );
}

#[test]
fn test_superscript_stays_on_its_line() {
    let lines = read_lines("mixed_heights.pdf");

    assert!(lines.contains(&"Shipped the 1 st".to_string()), "{lines:?}");
}

#[test]
#[ignore = "extract.rs starts a new word at each descender in large text, on main too"]
fn test_large_heading_with_descenders_stays_whole() {
    let lines = read_lines("mixed_heights.pdf");

    assert!(
        lines.contains(&"Staff Engineering".to_string()),
        "{lines:?}"
    );
}
