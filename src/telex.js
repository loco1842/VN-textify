import { ENGLISH_WORDS } from "./english-words.js";

// Each row: the plain vowel, then sắc, huyền, hỏi, ngã, nặng.
const TONE_ROWS = [
  "aáàảãạ",
  "ăắằẳẵặ",
  "âấầẩẫậ",
  "eéèẻẽẹ",
  "êếềểễệ",
  "iíìỉĩị",
  "oóòỏõọ",
  "ôốồổỗộ",
  "ơớờởỡợ",
  "uúùủũụ",
  "ưứừửữự",
  "yýỳỷỹỵ",
];
const TONE_KEYS = { s: 1, f: 2, r: 3, x: 4, j: 5 };
const CIRCUMFLEX = { a: "â", e: "ê", o: "ô" };

// Any vowel → its row.
const ROW_OF = new Map();
for (const row of TONE_ROWS) {
  for (const ch of row) ROW_OF.set(ch, row);
}

const ONSETS = new Set(" b c ch d đ g gh gi h k kh kr l m n ng ngh nh p ph qu r s t th tr v x".split(" "));

// Every rhyme of the Vietnamese syllable, without its tone. The set is closed, so listing it is
// both stricter and simpler than checking vowel pairs and finals separately.
const RHYMES = new Set(
  `a ac ach ai ak am an ang anh ao ap at au ay
   ă ăc ăk ăm ăn ăng ăp ăt
   â âc âk âm ân âng âp ât âu ây
   e ec em en eng eo ep et
   ê êch êm ên ênh êp êt êu
   i ia ich im in inh ip it iu iêc iêm iên iêng iêp iêt iêu
   o oc oi ok om on ong op ot
   oa oac oach oai oam oan oang oanh oao oap oat oay oăc oăm oăn oăng oăt oe oem oen oeo oet
   ô ôc ôi ôk ôm ôn ông ôp ôt
   ơ ơi ơm ơn ơp ơt
   u ua uc ui uk um un ung up ut
   uâ uân uâng uât uây uê uêch uên uênh uêu uôc uôi uôm uôn uông uôt uơ
   uy uya uych uyn uynh uyp uyt uyu uyên uyêt
   ư ưa ưc ưi ưm ưn ưng ưt ưu ươc ươi ươm ươn ương ươp ươt ươu
   y yêm yên yêng yêt yêu`.split(/\s+/),
);

const STOP_FINAL = /(?:c|ch|k|p|t)$/;
const WORD = /[\p{L}\p{M}]+(?:['’][\p{L}\p{M}]+)*/gu;
// lower, Title and UPPER, plus the "DDi" that holding Shift a little too long produces.
const REGULAR_CASE = /^(?:\p{Lu}{0,2}\p{Ll}*|\p{Lu}+)$/u;
// URLs, emails, paths, file names, identifiers: anything a tone mark would break.
const TECHNICAL = /:\/\/|[@_=\\`]|^[~.]{0,2}\/|\/.*\/|\p{L}\.\p{L}|\p{L}\d|\d\p{L}/u;

const isVowel = (ch) => ROW_OF.has(ch);
const replaceAt = (chars, i, ch) => {
  chars[i] = chars[i] === chars[i].toUpperCase() ? ch.toUpperCase() : ch;
};

/** Bounds of the last run of vowels, leaving out the "u" of "qu". Null when there is none. */
function lastVowels(lower) {
  let end = lower.length;
  while (end > 0 && !isVowel(lower[end - 1])) end--;
  let start = end;
  while (start > 0 && isVowel(lower[start - 1])) start--;
  if (lower[start] === "u" && lower[start - 1] === "q" && end - start > 1) start++;
  return start < end ? { start, end } : null;
}

/** Applies a horn or breve for "w". Returns false when nothing can take it. */
function applyW(out, lower) {
  const span = lastVowels(lower);
  if (!span) return false;
  const vowels = lower.slice(span.start, span.end).join("");
  const set = (i, ch) => replaceAt(out, span.start + i, ch);

  const uo = vowels.search(/[uư]o/);
  if (uo !== -1) {
    set(uo, "ư");
    set(uo + 1, "ơ");
    return true;
  }
  // ua → ưa, uu → ưu: the horn goes on the first vowel.
  if (vowels === "ua" || vowels === "uu") {
    set(0, "ư");
    return true;
  }
  for (let i = vowels.length - 1; i >= 0; i--) {
    const marked = { a: "ă", o: "ơ", u: "ư" }[vowels[i]];
    if (!marked) continue;
    set(i, marked);
    return true;
  }
  return false;
}

/** Applies the second key of aa, ee, oo or dd, however far back the first one is. */
function applyDouble(out, lower, key) {
  if (key === "d") {
    if (lower[0] !== "d") return false;
    replaceAt(out, 0, "đ");
    return true;
  }
  const span = CIRCUMFLEX[key] && lastVowels(lower);
  if (!span) return false;
  // "ôa" and "ôe" don't exist, so the last o in "ngoeo" is a letter of its own.
  if (key === "o" && /^o[ae]/.test(lower.slice(span.start, span.end).join(""))) return false;
  const i = lower.lastIndexOf(key);
  if (i < span.start) return false;
  replaceAt(out, i, CIRCUMFLEX[key]);
  return true;
}

/** Splits a toneless lowercase syllable, or returns null when it can't be Vietnamese. */
function parseSyllable(word) {
  for (let size = Math.min(3, word.length - 1); size >= 0; size--) {
    const onset = word.slice(0, size);
    const rhyme = word.slice(size);
    if (!ONSETS.has(onset)) continue;
    if (!RHYMES.has(rhyme) && !(onset === "qu" && RHYMES.has("u" + rhyme))) continue;
    // These sounds are spelled k-, qu- and gh-.
    if (onset === "c" && /^(?:[eêiy]|oe)/.test(rhyme)) return null;
    if (onset === "g" && /^[eêy]/.test(rhyme)) return null;
    return { onset, rhyme };
  }
  return null;
}

/** Index inside the rhyme of the vowel that carries the tone. */
function toneIndex(rhyme) {
  // The marked vowel is the nucleus; in "ươ" that is the second one.
  for (let i = rhyme.length - 1; i >= 0; i--) if ("ăâêôơư".includes(rhyme[i])) return i;
  const vowels = [...rhyme].filter(isVowel).length;
  if (vowels === 1) return 0;
  if (vowels === 3 || vowels < rhyme.length) return 1;
  return 0;
}

/** Decodes one word, or returns it untouched when the result isn't a possible syllable. */
function decodeWord(word) {
  // No syllable needs more keys than this ("nghieengs"); the cap also keeps long input linear.
  if (word.length > 12 || !REGULAR_CASE.test(word)) return word;

  const out = [];
  let tone = 0;
  for (let i = 0; i < word.length; i++) {
    const key = word[i].toLowerCase();
    const lower = out.map((ch) => ch.toLowerCase());
    if (TONE_KEYS[key] && out.length > 0 && (i === word.length - 1 || isVowel(lower.at(-1)))) {
      // One syllable has one tone, so a second tone key means English: "boss", "cars", "virus".
      if (tone > 0) return word;
      tone = TONE_KEYS[key];
    } else if (!(key === "w" ? applyW(out, lower) : applyDouble(out, lower, key))) {
      out.push(word[i]);
    }
  }

  let plain = out.join("").toLowerCase();
  // "nguwoif" is short for "nguwowif", and an open "ươ" is spelled "uơ": thuở, huơ.
  const horn = plain.search(/ư[oơ]/);
  if (horn !== -1) {
    const open = horn + 2 === plain.length;
    replaceAt(out, horn, open ? "u" : "ư");
    replaceAt(out, horn + 1, "ơ");
    plain = out.join("").toLowerCase();
  }

  const syllable = parseSyllable(plain);
  if (!syllable) return word;
  const result = out.join("");
  if (STOP_FINAL.test(syllable.rhyme)) {
    // A stop final only takes sắc or nặng, so "data" can't be "dât". A leading "dd" is never
    // English, so let that one through without its tone.
    if (tone > 1 && tone < 5) return word;
    if (tone === 0 && result !== word && !/^dd/i.test(word)) return word;
  }
  if (tone === 0) return result;

  const at = plain.length - syllable.rhyme.length + toneIndex(syllable.rhyme);
  replaceAt(out, at, ROW_OF.get(plain[at])[tone]);
  return out.join("");
}

/** True when `word` or any prefix of it is in `skip`. */
function hasSkippedPrefix(word, skip) {
  for (let end = 1; end <= word.length; end++) if (skip.has(word.slice(0, end))) return true;
  return false;
}

/** Turns Telex typed as plain text into Vietnamese, leaving English words and code alone. */
export function telexTransform(input, skipWords = [], { englishWords = ENGLISH_WORDS } = {}) {
  const skip = new Set(skipWords.map((word) => word.toLowerCase()));

  return input.replace(/\S+/g, (chunk) => {
    if (TECHNICAL.test(chunk)) return chunk;
    return chunk.replace(WORD, (word) => {
      const key = word.toLowerCase();
      if (/['’]/.test(word) || englishWords.has(key)) return word;
      if (skip.size > 0 && hasSkippedPrefix(key, skip)) return word;
      return decodeWord(word);
    });
  });
}
