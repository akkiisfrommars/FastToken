from fasttext_tokenizer import tokenize

if __name__ == "__main__":
    text = "this is a sample text for tokenization"
    min_n = 2
    max_n = 3
    tokens = tokenize(text, min_n, max_n)
    print(f"Original text: {text}")
    print(f"Tokens (min_n={min_n}, max_n={max_n}): {tokens}")
