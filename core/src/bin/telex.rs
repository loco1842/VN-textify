//! `telex TEXT…` converts its arguments, or standard input when there are none. With `--live`,
//! the text goes through the input method's composer key by key instead.

use std::io::{Read, Write, stdin, stdout};

use telex::{Composer, transform};

fn type_out(input: &str) -> String {
    let mut composer = Composer::new();
    let mut result = String::new();
    for ch in input.chars() {
        let update = composer.type_char(ch);
        result.push_str(&update.commit);
        if !update.handled {
            result.push(ch);
        }
    }
    result + &composer.finish()
}

fn main() -> std::io::Result<()> {
    let mut words: Vec<String> = std::env::args().skip(1).collect();
    let is_live = words.first().is_some_and(|word| word == "--live");
    if is_live {
        words.remove(0);
    }
    let input = if words.is_empty() {
        let mut text = String::new();
        stdin().read_to_string(&mut text)?;
        text
    } else {
        words.join(" ") + "\n"
    };
    let output = if is_live { type_out(&input) } else { transform(&input, &[]) };
    stdout().write_all(output.as_bytes())
}
