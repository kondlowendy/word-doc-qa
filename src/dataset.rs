//use tokenizers::Tokenizer;

use crate::simple_tokenizer::SimpleTokenizer;

pub struct DocDataset {
    pub chunks: Vec<String>,
    pub tokenizer: SimpleTokenizer,
}

impl DocDataset {
   pub fn new(chunks: Vec<String>, tokenizer: SimpleTokenizer) -> Self {
    Self { chunks, tokenizer }
}
}