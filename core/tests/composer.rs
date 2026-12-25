use telex::{Composer, Tones, Update};

/// Types `keys` and returns what the composer shows after each one.
fn shown(keys: &str) -> Vec<String> {
    let mut composer = Composer::new();
    keys.chars().map(|key| composer.type_char(key).composing).collect()
}

/// Types `keys`, where "<" is Backspace, and returns the final text.
fn typed(keys: &str) -> String {
    typed_with(Tones::AtEnd, keys)
}

fn typed_with(tones: Tones, keys: &str) -> String {
    let mut composer = Composer::new();
    composer.set_tones(tones);
    let mut text = String::new();
    for key in keys.chars() {
        let update = if key == '<' { composer.backspace() } else { composer.type_char(key) };
        text.push_str(&update.commit);
        if !update.handled {
            if key == '<' {
                text.pop();
            } else {
                text.push(key);
            }
        }
    }
    text + &composer.finish()
}

#[test]
fn shows_vietnamese_at_every_key() {
    assert_eq!(shown("tieengs"), ["t", "ti", "tie", "tiê", "tiên", "tiêng", "tiếng"]);
    assert_eq!(shown("nguwowif"), ["n", "ng", "ngu", "ngư", "ngưo", "ngươ", "ngươi", "người"]);
    assert_eq!(shown("dduowcj"), ["d", "đ", "đu", "đuo", "đuơ", "đươc", "được"]);
    assert_eq!(shown("tienges"), ["t", "ti", "tie", "tien", "tieng", "tiêng", "tiếng"]);
}

#[test]
fn settles_each_word_when_it_ends() {
    assert_eq!(typed("tooi ddang hocj code, fix bug cho user"), "tôi đang học code, fix bug cho user");
    assert_eq!(typed("book data hero. status"), "book data hero. status");
    assert_eq!(typed("thuowr quyeets VIEETJ"), "thuở quyết VIỆT");
    assert_eq!(typed("he's let's didn't isn't"), "he's let's didn't isn't");
}

#[test]
fn a_later_tone_corrects_an_earlier_one() {
    assert_eq!(typed("tooisf"), "tồi");
    assert_eq!(typed("tooisz"), "tôi");
    assert_eq!(typed("cars virus boss tests horses"), "cars virus boss tests horses");
}

#[test]
fn a_tone_can_follow_the_final_consonant() {
    assert_eq!(typed("tieengsf"), "tiềng");
    assert_eq!(typed("tieengsz vieejtz hocjz"), "tiêng viêt hoc");
    assert_eq!(typed("tieengs<g vietje truongfw"), "tiếng việt trường");
    assert_eq!(typed("sense Perez Hafiz quartz defer defers horst"), "sense Perez Hafiz quartz defer defers horst");
    assert_eq!(typed("lexer posix gifs tars terse nextjs params"), "lexer posix gifs tars terse nextjs params");
}

#[test]
fn leaves_the_start_of_code_alone() {
    let code = "hungs@gmail.com car_id max_size caf2 cos=1 src/cos/x";
    assert_eq!(typed(code), code);
}

#[test]
fn leaves_acronyms_with_dd_alone() {
    assert_eq!(typed("DDR5 DDL DDT DDD DDNS ddl"), "DDR5 DDL DDT DDD DDNS ddl");
    assert_eq!(typed("DDAWNG DDi"), "ĐĂNG Đi");
}

#[test]
fn an_apostrophe_waits_for_the_next_key() {
    assert_eq!(typed("Max's car's didn't isn’t"), "Max's car's didn't isn’t");
    assert_eq!(typed("'taast car' nhes"), "'tất cả' nhé");
    assert_eq!(typed("car'<s"), "cars");
    assert_eq!(typed("car'"), "cả'");
}

#[test]
fn leaves_names_with_an_apostrophe_alone() {
    assert_eq!(typed("O'Hara D'Angelos O’Hara he'll"), "O'Hara D'Angelos O’Hara he'll");
    assert_eq!(typed("O'H<Hara cais"), "O'Hara cái");
}

#[test]
fn takes_marks_back_when_the_word_turns_out_to_be_code() {
    let code = "hoaf.nguyen@gmail.com cais-dat@x.vn hoaf+cos@x.vn cos/src/main caf.js cos-cais_x src-cos/a/b";
    assert_eq!(typed(code), code);
    assert_eq!(
        typed("vaf/hoawcj cais-ddos xong rooif. Tooi ddi... cais-, tooi+banj"),
        "và/hoặc cái-đó xong rồi. Tôi đi... cái-, tôi+bạn"
    );
    assert_eq!(typed("hoaf.1990@x.vn hoaf-90a cais-20 cais+1<<x"), "hoaf.1990@x.vn hoaf-90a cái-20 cãi");
    assert_eq!(typed("ta-cos-cais-car's"), "ta-có-cái-car's");
    assert_eq!(shown("vaf/hoawcj").last().unwrap(), "và/hoặc");
}

#[test]
fn backspace_returns_to_a_held_word() {
    assert_eq!(typed("cais-<f"), "cài");
    assert_eq!(typed("cais-d<<<"), "cá");
    assert_eq!(typed("cais.<. cos"), "cái. có");
}

#[test]
fn a_long_line_still_recognizes_code() {
    for length in 200..600 {
        let line = "ta ".repeat(length / 3) + &"-".repeat(length % 3);
        for code in ["hungs@cos.com", "https://a.vn/cos-cais/caf"] {
            assert_eq!(typed(&format!("{line}{code} cais")), format!("{line}{code} cái"));
        }
    }
    let url = format!("https://a.vn/{}/cos-", "x1".repeat(400));
    assert_eq!(typed(&format!("{url}cais cais")), format!("{url}cais cái"));
}

#[test]
fn control_keys_start_afresh() {
    for key in ['\r', '\t', '\u{3}', '\u{19}'] {
        assert_eq!(typed(&format!("a@b.vn{key}cais")), format!("a@b.vn{key}cái"));
    }
}

#[test]
fn deleting_the_space_after_a_url_returns_to_it() {
    assert_eq!(typed("https://a.vn/ <caf "), "https://a.vn/caf ");
    assert_eq!(typed("https://a.vn/ caf "), "https://a.vn/ cà ");
}

#[test]
fn long_runs_pass_through() {
    let run = "a".repeat(100_000);
    assert_eq!(typed(&format!("{run} cais")), format!("{run} cái"));
}

#[test]
fn deleting_a_long_run_starts_afresh() {
    let run = "a".repeat(40);
    assert_eq!(typed(&format!("{run}{}cais tieengs", "<".repeat(40))), "cái tiếng");
}

#[test]
fn letters_after_a_finished_word_belong_to_it() {
    assert_eq!(typed("cais  <<ter mas <ter cais"), "cáiter master cái");
    assert_eq!(typed("dd <aay"), "đây");
    assert_eq!(typed("bna <<<anj 'bna <<<anj Tooi <<<ooi quar <<as nghi <<ir"), "bạn 'bạn Tôi quá nghỉ");
}

#[test]
fn keeps_abbreviations_with_dd() {
    assert_eq!(typed("ddc 50k dd"), "đc 50k đ");
}

#[test]
fn leaves_code_alone() {
    assert_eq!(typed("a@cos.com /usr/cos x.cos mp3s"), "a@cos.com /usr/cos x.cos mp3s");
    assert_eq!(typed("vaf/hoawcj"), "và/hoặc");
}

#[test]
fn backspace_deletes_the_letter_shown() {
    assert_eq!(typed("tieengs<"), "tiến");
    assert_eq!(typed("hoaf<"), "hò");
    assert_eq!(typed("cuar<"), "củ");
    assert_eq!(typed("vieetj<tj"), "việt");
    assert_eq!(typed("ddi<"), "đ");
    assert_eq!(typed("a<bas"), "bá");
    assert_eq!(typed("cais <<"), "cá");
}

#[test]
fn backspace_with_nothing_composed_goes_to_the_app() {
    assert_eq!(Composer::new().backspace(), Update::default());
}

#[test]
fn restore_brings_back_the_keys() {
    let mut composer = Composer::new();
    "sex".chars().for_each(|key| _ = composer.type_char(key));
    assert_eq!(composer.composing(), "sẽ");
    assert_eq!(composer.restore(), Update { commit: "sex".into(), handled: true, ..Update::default() });
    // The rest of the word stays as typed too.
    assert_eq!(composer.type_char('y'), Update::default());
    composer.type_char(' ');
    // Nothing to restore, so Escape keeps its meaning in the app.
    composer.type_char('t');
    assert_eq!(composer.restore(), Update { commit: "t".into(), ..Update::default() });
}

#[test]
fn words_common_in_both_languages_follow_the_line() {
    assert_eq!(typed("the last car"), "the last car");
    assert_eq!(typed("chieesc car nayf"), "chiếc cả này");
    assert_eq!(typed("this is the car\ncar nhaf"), "this is the car\ncả nhà");
}

#[test]
fn restore_spares_the_words_before() {
    let mut composer = Composer::new();
    "vaf/sex".chars().for_each(|key| _ = composer.type_char(key));
    assert_eq!(composer.composing(), "và/sẽ");
    assert_eq!(composer.restore().commit, "và/sex");
}

/// Backspace must remove exactly one letter from any decoded word. (From raw keys it may bring the
/// Vietnamese word back: "vieetje" → "việt".)
#[test]
fn backspace_always_removes_one_letter() {
    let keys = ['a', 'e', 'i', 'o', 'u', 'w', 's', 'j', 'z', 'd', 'n', 'g', 't'];
    let mut seed = 7_u32;
    for _ in 0..200_000 {
        let mut composer = Composer::new();
        let mut raw = String::new();
        for _ in 0..(seed >> 20) % 9 + 1 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            raw.push(keys[(seed >> 16) as usize % keys.len()]);
            composer.type_char(raw.chars().last().unwrap());
        }
        let before = composer.composing();
        if before == raw {
            continue;
        }
        let after = composer.backspace().composing;
        assert_eq!(after.chars().count() + 1, before.chars().count(), "{before} → {after}");
    }
}

#[test]
fn numbers_with_joiners_after_a_word_may_still_be_code() {
    for code in ["hoaf.100+123@gmail.com", "hoaf.1990-vn@gmail.com", "hoaf.1.2@gmail.com", "hoaf-12/3+4@x.vn"] {
        assert_eq!(typed(code), code);
    }
    assert_eq!(typed("hoaf.100+123 vaf"), "hòa.100+123 và");
    assert_eq!(typed("hoaf.12/3 nhes"), "hòa.12/3 nhé");
    // Deleting them one at a time returns to the word.
    assert_eq!(typed("hoaf.100+<<<<<s"), "hóa");
    assert_eq!(typed("hoaf.100+1<<2 "), "hòa.1002 ");
}

#[test]
fn an_onset_left_in_the_text_counts_as_part_of_the_word() {
    assert_eq!(typed("co <<of co <<or ga <<if Co <<of"), "cò cỏ gì Cò");
    assert_eq!(typed("tho <<ose thi <<ere bo <<us"), "those there bus");
    assert_eq!(typed("dda <<aay ddi <<uwowcj qu <ar qu <<uar"), "đây được quả quả");
    assert_eq!(typed("co <<ofs co <<of< co <<of-ddos"), "có c cò-đó");
    assert_eq!(typed("co <<of-<s co <<of.a@x.vn"), "có cof.a@x.vn");
    // The "d" is already in the text, so it can't become "đ" any more.
    assert_eq!(typed("d  <<d d  <<aay"), "dd dây");
}

#[test]
fn more_code_takes_its_marks_back() {
    for code in ["cos://x", "hoaf--x@y.vn", "hoaf:cos@x.vn", "hoaf..cos@x.vn", "hoaf-1990.jpg"] {
        assert_eq!(typed(code), code);
    }
    let long = format!("{}@x.vn", ["mas"; 16].join("-"));
    assert_eq!(typed(&long), long);
    assert_eq!(typed("goomf: cais, rooif... thees--ddos 1.Cais"), "gồm: cái, rồi... thế--đó 1.Cái");
    assert_eq!(typed("rooi...<<<f"), "rồi");
}

#[test]
fn restore_reaches_back_over_a_joiner() {
    let restored = |keys: &str| {
        let mut composer = Composer::new();
        keys.chars().for_each(|key| _ = composer.type_char(key));
        let update = composer.restore();
        (update.commit, update.handled)
    };
    assert_eq!(restored("cais-"), ("cais-".into(), true));
    assert_eq!(restored("cais-dat"), ("cais-dat".into(), true));
    assert_eq!(restored("vaf/cais-"), ("và/cais-".into(), true));
    assert_eq!(restored("dat"), ("dat".into(), false));
}

#[test]
fn a_tone_key_in_the_middle_is_an_english_letter() {
    assert_eq!(typed("rust ruts must muts last lats"), "rust rút must mút last lát");
    assert_eq!(shown("rust"), ["r", "ru", "rú", "rust"]);
    // A word with a mark can't be English.
    assert_eq!(typed("tieesng nguwowfi ddasnh"), "tiếng người đánh");
    let mut composer = Composer::new();
    composer.set_tones(Tones::Anywhere);
    composer.type_char('\t');
    "rust".chars().for_each(|key| _ = composer.type_char(key));
    assert_eq!(composer.composing(), "rút", "starting afresh keeps the setting");
    assert_eq!(typed_with(Tones::Anywhere, "rust ruts tasn cura hero"), "rút rút tán của hero");
}

#[test]
fn a_letter_typed_after_backspace_takes_the_place_of_the_old_one() {
    assert_eq!(typed("ruts<t cacs<t tieengs<<m"), "rút cát tiếm");
    assert_eq!(typed("ruts-<<t"), "rút");
    // Nothing is left of the old word here, or it never showed marks.
    assert_eq!(typed("ruts<<ust rustt< rust<t"), "rust rust rust");
}

#[test]
fn words_typed_with_their_marks_at_the_end() {
    assert_eq!(typed("theme nuwax hocj mono vaats var"), "thêm nữa học môn vất vả");
    assert_eq!(typed("dark theme cais themes"), "dark theme cái themes");
}

#[test]
fn a_backtick_is_only_punctuation() {
    assert_eq!(typed("`tieengs vieetj` `cais` ``hocj``"), "`tiếng việt` `cái` ``học``");
    assert_eq!(typed("`/usr/cos` `cos_x` `hoaf@x.vn`"), "`/usr/cos` `cos_x` `hoaf@x.vn`");
}

#[test]
fn a_corrected_tone_wins_over_cors() {
    assert_eq!(typed("tooi cors"), "tôi có");
    assert_eq!(typed("baatj cors  leen"), "bật cors lên");
    assert_eq!(typed("enable the cors headers"), "enable the cors headers");
    assert_eq!(typed("nors lyxs tars vars"), "nó lý tá vá");
}

#[test]
fn a_second_space_brings_back_an_english_word() {
    assert_eq!(typed("theme nuwax"), "thêm nữa");
    assert_eq!(typed("ddooir theme  nuwax"), "đổi theme nữa");
    assert_eq!(typed("Theme  car  cais-theme  xong"), "Theme car cái-theme xong");
    assert_eq!(shown("theme  ")[4..], ["thêm", "thêm ", ""]);
    // The third space is an ordinary one, and so is every space after other words.
    assert_eq!(typed("theme   cais  hero  book  "), "theme  cái  hero  book  ");
    // Whatever else comes next settles the Vietnamese word.
    assert_eq!(
        typed("theme `cais` theme 2 theme - theme \ttheme \rtheme "),
        "thêm `cái` thêm 2 thêm - thêm \tthêm \rthêm "
    );
    // Backspace takes the space back, and the word goes on.
    assert_eq!(typed("mono <f "), "mồn ");
    assert_eq!(typed("theme < nuwax"), "thêm nữa");
}

#[test]
fn escape_after_the_space_brings_back_the_word_too() {
    let mut composer = Composer::new();
    "theme ".chars().for_each(|key| _ = composer.type_char(key));
    assert_eq!(composer.restore(), Update { commit: "theme ".into(), handled: true, ..Update::default() });
}

#[test]
fn a_corrected_typo_in_an_english_word_stays_english() {
    assert_eq!(typed("see you soom<n the roon<m "), "see you soon the room ");
    // A second space brings the English word back here too.
    assert_eq!(typed("tooi< nuwax"), "tô nữa");
    assert_eq!(typed("tooi<  nuwax"), "too nữa");
}

#[test]
fn english_words_that_are_vietnamese_too_say_nothing_about_the_line() {
    assert_eq!(typed("Do car hai, so car nhaf"), "Do cả hai, so cả nhà");
    assert_eq!(typed("the car"), "the car");
}

#[test]
fn deleted_words_say_nothing_about_the_line() {
    assert_eq!(typed("hello <<<<<<car nhaf"), "cả nhà");
    assert_eq!(typed("hello car"), "hello car");
    // Only the deleted word is forgotten.
    assert_eq!(typed("hello world <<<<<<car"), "hello car");
    assert_eq!(typed("didn't <<<<<<<car"), "cả");
    let long = "status ".repeat(60);
    assert_eq!(typed(&format!("{long}{}car", "<".repeat(100))), format!("{}car", &long[..long.len() - 100]));
}

#[test]
fn a_restored_word_says_nothing_about_the_line() {
    let mut composer = Composer::new();
    "sex".chars().for_each(|key| _ = composer.type_char(key));
    composer.restore();
    " car".chars().for_each(|key| _ = composer.type_char(key));
    assert_eq!(composer.finish(), "cả");
}

#[test]
fn a_path_after_an_english_word_stays_as_typed() {
    assert_eq!(typed("chieesc src/max nayf"), "chiếc src/max này");
    assert_eq!(typed("vaf-src/max"), "và-src/max");
}

#[test]
fn can_show_only_what_would_be_final() {
    let composer = |keys: &str| {
        let mut composer = Composer::new();
        composer.set_shows_final(true);
        let mut text = String::new();
        for key in keys.chars() {
            let update = if key == '<' { composer.backspace() } else { composer.type_char(key) };
            text = update.composing;
        }
        (text, composer)
    };
    for line in [
        "tooi ddang hocj",
        "very good book",
        "check the new theme  ",
        "hoaf.nguyen@x.vn",
        "vaf/hoawcj",
        "Max's car",
        "soom<n",
        "muoons<n",
        "tieengs<<<",
        "dduwowcj<<",
        "chuyeenj<<",
    ] {
        for (end, _) in line.char_indices() {
            let (shown, mut composer) = composer(&line[..end]);
            assert_eq!(shown, composer.finish(), "{}", &line[..end]);
        }
    }
    assert_eq!(composer("good").0, "good");
    assert_eq!(composer("see<").0, "se", "a word shown as typed loses one letter");
    for (keys, shown) in [
        ("tieengs<", "tiến"),
        ("tieengs<<", "tiế"),
        ("muoons<", "muố"),
        ("muoons<n", "muốn"),
        ("chuyeenj<", "chuyệ"),
        ("dduwowcj<", "đượ"),
        ("soom<n", "soon"),
    ] {
        assert_eq!(composer(keys).0, shown, "{keys}");
    }
    let escaped = |keys: &str| {
        let update = composer(keys).1.restore();
        (update.commit, update.handled)
    };
    assert_eq!(escaped("book"), ("book".to_owned(), false), "nothing to undo, so the app gets the key");
    assert_eq!(escaped("sex"), ("sex".to_owned(), true));
}

#[test]
fn deleting_the_space_reopens_the_word() {
    assert_eq!(typed("gi <f"), "gì");
    assert_eq!(typed("la <f nhes"), "là nhé");
    assert_eq!(typed("soom <<n "), "soon ");
    assert_eq!(typed("cais <z"), "cai");
    assert_eq!(typed("good <s "), "goods ");
    assert_eq!(typed("see <<"), "se", "a word shown as typed loses one letter");
    assert_eq!(typed("gi  <<f"), "gif", "only the last space is held back");
    assert_eq!(shown("see n"), ["s", "se", "sê", "see ", "n"]);
    let mut composer = Composer::new();
    "see ".chars().for_each(|key| _ = composer.type_char(key));
    assert_eq!(composer.backspace().composing, "see");
}

#[test]
fn a_deletion_alone_never_makes_a_word_english() {
    for (keys, expected) in
        [("hats<", "há"), ("maays<", "mấ"), ("hats <<", "há"), ("treets <<", "trế"), ("muoons<", "muố")]
    {
        assert_eq!(typed(keys), expected, "{keys}");
    }
    assert_eq!(typed("soom<n hats<y "), "soon háy ");
}

#[test]
fn deletes_the_letter_shown() {
    for keys in ["thuwor", "huwor"] {
        let mut composer = Composer::new();
        composer.set_shows_final(true);
        keys.chars().for_each(|key| _ = composer.type_char(key));
        assert_eq!(composer.backspace().composing, keys[..keys.len() - 3].to_owned());
    }
    assert_eq!(typed("thuwor <<"), "thu");
}

#[test]
fn deleting_a_joiner_keeps_the_word_as_it_was() {
    assert_eq!(typed("hats<.<"), "há");
    assert_eq!(typed("maays<-<"), "mấ");
    assert_eq!(typed("soom<n.<"), "soon");
    assert_eq!(typed("theme.<  "), "theme ", "a second space still asks for English");
}

/// Types `keys`, where "<" is Backspace. Returns what is shown after each one and the final text.
fn replay(keys: &str, shows_final: bool) -> (Vec<String>, String) {
    let mut composer = Composer::new();
    composer.set_shows_final(shows_final);
    let mut text = String::new();
    let mut shown = Vec::new();
    for key in keys.chars() {
        let update = if key == '<' { composer.backspace() } else { composer.type_char(key) };
        text.push_str(&update.commit);
        match key {
            _ if update.handled => {}
            '<' => _ = text.pop(),
            _ => text.push(key),
        }
        shown.push(format!("{text}{}", update.composing));
    }
    (shown, text + &composer.finish())
}

/// Words of every kind, also with their last letter deleted, retyped or replaced.
fn edited_words() -> Vec<String> {
    let mut words = Vec::new();
    for onset in ["", "b", "dd", "gi", "h", "k", "m", "ng", "qu", "s", "t", "th"] {
        for rhyme in [
            "a", "ai", "at", "aat", "aay", "awn", "am", "e", "ee", "eem", "eeo", "eep", "i", "ieeng", "o", "oa", "oai",
            "oi", "oo", "oom", "oon", "ow", "u", "uoon", "uow", "uwo", "uwow", "uwowc", "uwowi", "uyeen", "y",
        ] {
            for tone in ["", "s", "r", "j"] {
                let word = format!("{onset}{rhyme}{tone}");
                for edit in ["", "<", "<<", "<n", "<p", "<q<"] {
                    words.push(format!("{word}{edit}"));
                }
            }
        }
    }
    words.extend(["theme", "soom<n", "see", "book", "cars", "mas", "vaf/hoawcj", "hats<y"].map(String::from));
    words
}

#[test]
fn typing_and_deleting_a_mark_changes_nothing() {
    for word in edited_words() {
        for shows_final in [false, true] {
            let expected = replay(&word, shows_final).1;
            for mark in [" ", ".", "-", "/", "'", ".1", " <."] {
                // A second slash makes it a path, which stays as typed for good.
                if mark == "/" && word.contains('/') {
                    continue;
                }
                let keys = format!("{word}{mark}{}", "<".repeat(mark.trim_start_matches(" <").len()));
                assert_eq!(replay(&keys, shows_final).1, expected, "{keys}, shows_final: {shows_final}");
            }
        }
    }
}

#[test]
fn a_deleted_word_leaves_nothing_behind() {
    for word in edited_words() {
        for mark in ["", " <", ".<"] {
            for shows_final in [false, true] {
                let mut keys = format!("{word}{mark}");
                let letters = replay(&keys, shows_final).0.last().map_or(0, |shown| shown.chars().count());
                keys.push_str(&"<".repeat(letters));
                let start = keys.chars().count();
                for next in ["vieetj", "thuwor", "see"] {
                    let (shown, text) = replay(&format!("{keys}{next}"), shows_final);
                    let expected = replay(next, shows_final);
                    assert_eq!((&shown[start..], text), (&expected.0[..], expected.1), "{keys}{next}");
                }
            }
        }
    }
}

#[test]
fn shows_the_final_text_after_any_edit() {
    for word in edited_words() {
        for mark in ["", " ", ".", " <", ".<"] {
            let (shown, text) = replay(&format!("{word}{mark}"), true);
            assert_eq!(shown.last(), Some(&text), "{word}{mark}");
        }
    }
}

#[test]
fn a_replaced_letter_is_judged_like_any_other() {
    for shows_final in [false, true] {
        assert_eq!(replay("keeo<p", shows_final).1, "keep");
        assert_eq!(replay("thuwor.<", shows_final).1, "thuở");
    }
}
