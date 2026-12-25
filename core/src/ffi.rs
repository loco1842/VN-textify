//! The C interface used by the macOS input method, declared in macos/telex.h.

use crate::composer::{Composer, Update};
use crate::decode::Tones;

/// Text in UTF-8, not terminated. Valid until the next call on the same composer.
#[repr(C)]
pub struct TelexText {
    bytes: *const u8,
    length: usize,
}

#[repr(C)]
pub struct TelexUpdate {
    commit: TelexText,
    composing: TelexText,
    handled: bool,
}

/// A composer, and the last update, which owns the text handed out.
#[derive(Default)]
pub struct TelexComposer {
    composer: Composer,
    last: Update,
}

impl TelexComposer {
    fn publish(&mut self, update: Update) -> TelexUpdate {
        self.last = update;
        let text = |value: &str| TelexText { bytes: value.as_ptr(), length: value.len() };
        TelexUpdate {
            commit: text(&self.last.commit),
            composing: text(&self.last.composing),
            handled: self.last.handled,
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn telex_composer_new() -> *mut TelexComposer {
    Box::into_raw(Box::default())
}

/// # Safety
/// `composer` must come from `telex_composer_new` and not be used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn telex_composer_free(composer: *mut TelexComposer) {
    if !composer.is_null() {
        drop(unsafe { Box::from_raw(composer) });
    }
}

/// Sets whether a tone key also counts in the middle of a word ("rust" for rút).
///
/// # Safety
/// See `telex_composer_type`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn telex_composer_set_tones_anywhere(composer: *mut TelexComposer, anywhere: bool) {
    let composer = unsafe { &mut *composer };
    composer.composer.set_tones(if anywhere { Tones::Anywhere } else { Tones::AtEnd });
}

/// Sets whether the composing text is always the final one ("good" instead of "gôd").
///
/// # Safety
/// See `telex_composer_type`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn telex_composer_set_shows_final(composer: *mut TelexComposer, shows_final: bool) {
    let composer = unsafe { &mut *composer };
    composer.composer.set_shows_final(shows_final);
}

/// # Safety
/// `composer` must be a live pointer from `telex_composer_new`, used by one thread at a time.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn telex_composer_type(composer: *mut TelexComposer, character: u32) -> TelexUpdate {
    let composer = unsafe { &mut *composer };
    let update = composer.composer.type_char(char::from_u32(character).unwrap_or('\u{fffd}'));
    composer.publish(update)
}

/// # Safety
/// See `telex_composer_type`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn telex_composer_backspace(composer: *mut TelexComposer) -> TelexUpdate {
    let composer = unsafe { &mut *composer };
    let update = composer.composer.backspace();
    composer.publish(update)
}

/// # Safety
/// See `telex_composer_type`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn telex_composer_restore(composer: *mut TelexComposer) -> TelexUpdate {
    let composer = unsafe { &mut *composer };
    let update = composer.composer.restore();
    composer.publish(update)
}

/// Ends the word and forgets the line, for when the cursor moves or the app loses focus.
///
/// # Safety
/// See `telex_composer_type`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn telex_composer_leave(composer: *mut TelexComposer) -> TelexUpdate {
    let composer = unsafe { &mut *composer };
    let commit = composer.composer.finish();
    composer.composer.reset();
    composer.publish(Update { commit, ..Update::default() })
}
