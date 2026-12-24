//! `telex TEXT…` converts its arguments, or standard input when there are none. With `--live`,
//! the text goes through the input method's composer key by key instead. With `--tones-anywhere`,
//! tone keys count in the middle of a word too.

use std::io::{Read, Write, stdin, stdout};

use telex::{Composer, Tones, transform};

fn type_out(input: &str, tones: Tones) -> String {
    let mut composer = Composer::new();
    composer.set_tones(tones);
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
    let (mut is_live, mut tones) = (false, Tones::AtEnd);
    while let Some(option) = words.first().filter(|word| word.starts_with("--")) {
        match option.as_str() {
            "--live" => is_live = true,
            "--tones-anywhere" => tones = Tones::Anywhere,
            _ => break,
        }
        words.remove(0);
    }
    let input = if words.is_empty() {
        let mut text = String::new();
        stdin().read_to_string(&mut text)?;
        text
    } else {
        words.join(" ") + "\n"
    };
    let output = if is_live { type_out(&input, tones) } else { transform(&input, &[], tones) };
    stdout().write_all(output.as_bytes())
}
