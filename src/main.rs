// main.rs (snippet for Q&A)
mod docx_loader;
mod tokenizer;
mod model;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let text = docx_loader::load_docx("sample.txt")?;
    let tokens = tokenizer::tokenize(&text);

    println!("DOCX content:\n{}\n", text);
    println!("Tokens: {:?}\n", tokens);

    // Use the stub model
    let model = model::QAModel::new();
    let question = "What is the date of the graduation?";
    let answer = model.predict(question, &text);
    println!("Q: {}", question);
    println!("A: {}", answer);

    Ok(())
}