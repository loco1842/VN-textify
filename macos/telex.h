// The C interface of core/src/ffi.rs. Keep the two in step.
#ifndef TELEX_H
#define TELEX_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

typedef struct TelexComposer TelexComposer;

/// UTF-8, not terminated. Valid until the next call on the same composer.
typedef struct {
    const uint8_t *bytes;
    size_t length;
} TelexText;

typedef struct {
    TelexText commit;
    TelexText composing;
    bool handled;
} TelexUpdate;

TelexComposer *telex_composer_new(void);
void telex_composer_free(TelexComposer *composer);
/// Whether a tone key also counts in the middle of a word ("rust" for rút). Off at first.
void telex_composer_set_tones_anywhere(TelexComposer *composer, bool anywhere);
/// Whether the composing text is always the final one ("good" instead of "gôd"). Off at first.
void telex_composer_set_shows_final(TelexComposer *composer, bool shows_final);
TelexUpdate telex_composer_type(TelexComposer *composer, uint32_t character);
TelexUpdate telex_composer_backspace(TelexComposer *composer);
TelexUpdate telex_composer_restore(TelexComposer *composer);
TelexUpdate telex_composer_leave(TelexComposer *composer);

#endif
