enum Tokens {
        SELECT,
        INTEGER,
        SEMICOLON
}
struct Tokenizer<I: Iterator, T> {
   tokens: Vec<T>, 
   iter: I
}

impl <I: Iterator, T> Tokenizer<I, T> {
    fn new<K: IntoIterator<IntoIter = I>>(iter: K) -> Self {
        Self {
            tokens: Vec::new(),
            iter: iter.into_iter()
        }
    }

}

#[test]
fn tokenize_select() {
    let input_upper = "SELECT 1;".split("");
    let expected = [Tokens::SELECT, Tokens::INTEGER, Tokens::SEMICOLON]; 
    let t1 = Tokenizer::new(input_upper);
    assert!(t1.tokens.iter().eq(expected.iter()));
    
    let input_lower = "select 1;".split("");
    let t2 = Tokenizer::new(input_upper);

}
