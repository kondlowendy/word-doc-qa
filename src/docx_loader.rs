use std::fs;

/// Load a text file and return its content as a string
pub fn load_docx(path: &str) -> Result<String, Box<dyn std::error::Error>> {
    let text = fs::read_to_string(path)?;
    Ok(text)
}