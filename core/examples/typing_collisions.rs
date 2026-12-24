//! Prints the words from standard input that decode only while typing.

use std::io::stdin;

fn main() {
    for word in stdin().lines().map_while(Result::ok) {
        if telex::decodes_only_while_typing(&word) {
            println!("{word}");
        }
    }
}
