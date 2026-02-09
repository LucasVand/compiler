use std::fs;

fn main() {
    let contents = fs::read_to_string("../files/test.c");
    match contents {
        Err(err) => println!("Error: {}", err),
        Ok(contents) => {
            let lexed = lexer::lexer::lex_contents(contents);

            for token in lexed {
                println!("Token {}", token);
            }
        }
    };

    println!("Hello, world!");
}
