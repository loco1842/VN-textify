/// Each row: the plain vowel, then sắc, huyền, hỏi, ngã, nặng.
const TONE_ROWS: [[char; 6]; 12] = [
    ['a', 'á', 'à', 'ả', 'ã', 'ạ'],
    ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ'],
    ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ'],
    ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ'],
    ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ'],
    ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị'],
    ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ'],
    ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ'],
    ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ'],
    ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ'],
    ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự'],
    ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ'],
];

/// Position in a tone row. A stop final only allows `ACUTE` and `DOT`.
pub const ACUTE: usize = 1;
pub const DOT: usize = 5;

pub fn tone_of_key(key: char) -> Option<usize> {
    match key {
        's' => Some(ACUTE),
        'f' => Some(2),
        'r' => Some(3),
        'x' => Some(4),
        'j' => Some(DOT),
        _ => None,
    }
}

/// `vowel` must be a lowercase vowel without a tone; anything else comes back unchanged.
pub fn with_tone(vowel: char, tone: usize) -> char {
    TONE_ROWS.iter().find(|row| row[0] == vowel).map_or(vowel, |row| row[tone])
}

pub fn is_vowel(ch: char) -> bool {
    matches!(ch, 'a' | 'e' | 'i' | 'o' | 'u' | 'y') || (!ch.is_ascii() && TONE_ROWS.iter().any(|row| row.contains(&ch)))
}

/// The letter under a circumflex, breve, horn or stroke.
pub fn unmarked(ch: char) -> char {
    match ch {
        'ă' | 'â' => 'a',
        'ê' => 'e',
        'ô' | 'ơ' => 'o',
        'ư' => 'u',
        'đ' => 'd',
        _ => ch,
    }
}

pub fn lower(ch: char) -> char {
    ch.to_lowercase().next().unwrap_or(ch)
}

pub fn with_case_of(ch: char, model: char) -> char {
    if model.is_uppercase() { ch.to_uppercase().next().unwrap_or(ch) } else { ch }
}
