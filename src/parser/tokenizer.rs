// Perform lexical analysis with tokenizer
// Then parser creates AST and applies grammar rules
enum Token {
    IDENTIFIER,
    INTEGER,
    SELECT,
    SEMICOLON
}

struct Tokenizer<T> {
   source: Vec<T>,
}

impl <T>Tokenizer<T> {
    fn new(source: Vec<T>) -> Self {
        Self { source }
    }

    fn next(self) -> Option<Token> {

        if let Some(c) = self.source.iter().next() {
            match c {
                'a' => Some(Token::SELECT),
                _ => Some(Token::INTEGER)
            }

        }

        None
    }
    
    fn peek() -> Option<Token> {
        unimplemented!();
    }

}

#[test]
fn tokenize_select() {
    let input_upper: Vec<&str> = "SELECT 1;".split_whitespace().collect();
    let expected = [Token::SELECT, Token::INTEGER, Token::SEMICOLON]; 
    let actual = Tokenizer::new(input_upper);
    assert!(actual.tokens.iter().eq(expected.iter()));
    
    let input_lower = "select 1;".split("");
    let t2 = Tokenizer::new(input_upper);

}
