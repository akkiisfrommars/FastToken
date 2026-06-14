use pyo3::prelude::*;

#[pyfunction]
fn tokenize(text: &str, min_n: usize, max_n: usize) -> PyResult<Vec<String>> {
    let mut tokens = Vec::new();
    let words: Vec<&str> = text.split_whitespace().collect();

    for word in words {
        for n in min_n..=max_n {
            if word.len() >= n {
                for i in 0..=(word.len() - n) {
                    tokens.push(word[i..i + n].to_string());
                }
            }
        }
    }
    Ok(tokens)
}

#[pymodule]
fn fasttext_tokenizer(_py: Python, m: &PyModule) -> PyResult<() {
    m.add_function(wrap_pyfunction!(tokenize, m)?)?;
    Ok(())
}
