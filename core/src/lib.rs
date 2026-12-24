//! Vietnamese Telex in two forms: [`transform`] converts text that is already typed, and
//! [`Composer`] converts a word while it is being typed, for an input method.

mod composer;
mod decode;
mod ffi;
mod letters;
mod syllable;
mod text;
mod words;

pub use composer::{Composer, Update};
pub use text::transform;
