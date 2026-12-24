// Regenerates src/english-words.js and core/src/words.rs: the English words that would otherwise decode into a valid
// Vietnamese syllable ("hero" → "hẻo"). A word that English uses far more than Vietnamese uses the
// syllable always stays English. The rest ("last", "car") stay English only between English words.
// Needs network and Rust: npm run build:words
import { spawnSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { telexTransform } from "../src/telex.js";

const SOURCE = "https://raw.githubusercontent.com/hermitdave/FrequencyWords/master/content/2018";

// Checked by hand, where subtitle frequencies mislead: programming terms and common loanwords.
const ALWAYS_ENGLISH = `
  aux aws axis bits boots bots bus caps chair chips dad data def defer did dir docs
  boost gaps hex host lets lisp low meme mix mono ops os pair param ref refer reset reuse roof row rows
  theme there these tax ux var visa`;
// "sir" is how sỉ (wholesale) is typed.
const ONLY_IN_CONTEXT = "sir";
// Programming terms the subtitles are too short of.
const EXTRA_IN_CONTEXT = "args cast loops max nest trans";
// Words that decode only while typing (see below) and are too rare in subtitles: programming terms,
// then everyday ones. Those that don't collide drop out by themselves.
const EXTRA_WHILE_TYPING = `
  asar bunjs char chartjs cors dexes ejs eof expr gif hexer hexes lexer lora nerf nestjs nextjs orm oses perf
  pojo posix sarif surf tar terse terser torch turf uri usr utf xeros
  arc barf borax borer bursa carp churn corsair cusp darn defuse deter dusk ester exert gist goof gore gorse
  haft hangar hark heft husk kerf lore menses oaf oar parka perjurer perm peruse poor pore puree quart quest
  rasp refuser rift roost rusk rust sarong serf sext soft sore surfy tarp tart tense tern tester therm torero
  torso tort tuft tureen tusk verse verso`;
// Contraction fragments from the subtitles.
const NOT_WORDS = "didn doesn isn hasn wasn";

const words = (text) => new Set(text.trim().split(/\s+/));

/** Word → uses per million. */
async function frequencies(language) {
  const response = await fetch(`${SOURCE}/${language}/${language}_50k.txt`);
  if (!response.ok) throw new Error(`${language}: HTTP ${response.status}`);
  const counts = new Map();
  let total = 0;
  for (const line of (await response.text()).trim().split("\n")) {
    const [word, count] = line.split(" ");
    // The Vietnamese list has the same word in both composed and decomposed form.
    const key = word.normalize("NFC");
    counts.set(key, (counts.get(key) ?? 0) + Number(count));
    total += Number(count);
  }
  return new Map([...counts].map(([word, count]) => [word, (count / total) * 1e6]));
}

const NO_WORDS = { englishWords: new Set(), contextWords: new Set() };
const decode = (word) => telexTransform(word, [], NO_WORDS);

/** Whether the word holds its last modifier key back to the end, as in "thees" or "bus". */
const endsInKey = (word) => /[sfrxjw]$|(aa|ee|oo)[^aeiouy]*$/.test(word);

function isEnglish(word, english, vietnamese) {
  const ratio = english / (vietnamese + 0.05);
  if (ratio >= 100) return true;
  if (vietnamese >= 30) return false;
  // "hẻo" can still be typed "heor", but "bú" has no spelling other than "bus", so a word that
  // already ends in its key needs a stronger case.
  return ratio >= (endsInKey(word) ? 10 : 3);
}

const [english, vietnamese] = await Promise.all([frequencies("en"), frequencies("vi")]);
const always = new Set([...words(ALWAYS_ENGLISH)].filter((word) => decode(word) !== word));
const inContext = new Set([...words(EXTRA_IN_CONTEXT)].filter((word) => decode(word) !== word));
const notWords = words(NOT_WORDS);
const onlyInContext = words(ONLY_IN_CONTEXT);
for (const [word, frequency] of english) {
  if (frequency < 1 || !/^[a-z]+$/.test(word) || notWords.has(word)) continue;
  const decoded = decode(word);
  if (decoded === word) continue;
  const syllable = vietnamese.get(decoded) ?? 0;
  if (isEnglish(word, frequency, syllable) && !onlyInContext.has(word)) always.add(word);
  // "có" (cos) and "tên" (teen) turn up between two English words too often to doubt them.
  else if (frequency > syllable * 0.03) inContext.add(word);
}
for (const word of always) inContext.delete(word);

// While typing, a second tone key corrects the first, so "cars" could be a corrected "cá". The
// JavaScript engine rejects such words by rule. Only the Rust decoder knows which ones they are.
// "dd" is left out: nobody types it for anything but đ.
const listed = [ALWAYS_ENGLISH, EXTRA_IN_CONTEXT, EXTRA_WHILE_TYPING]
  .flatMap((list) => [...words(list)])
  .flatMap((word) => [word, `${word}s`]);
const frequent = [...english].filter(([, frequency]) => frequency >= 0.1).map(([word]) => word);
const candidates = [...listed, ...frequent].filter((word) => /^(?!dd)[a-z]+$/.test(word));
const collisions = spawnSync("cargo", ["run", "--quiet", "--release", "--example", "typing_collisions"], {
  cwd: new URL("..", import.meta.url),
  input: candidates.join("\n"),
  encoding: "utf8",
});
if (collisions.status !== 0) throw new Error(collisions.stderr || "cargo is needed for the typing list");
const whileTyping = words(collisions.stdout);

const list = (set) =>
  [...set]
    .sort()
    .join(" ")
    .replace(/(.{1,92})(?: |$)/g, "  $1\n");
writeFileSync(
  new URL("../src/english-words.js", import.meta.url),
  `// Generated by scripts/build-english-words.mjs. Don't edit: change the lists in that script.
// Derived from FrequencyWords (https://github.com/hermitdave/FrequencyWords), CC BY-SA 4.0.
const words = (text) => new Set(text.trim().split(/\\s+/));

/** Always English. */
export const ENGLISH_WORDS = words(\`
${list(always)}\`);

/** English when the words around them are, Vietnamese otherwise. */
export const CONTEXT_WORDS = words(\`
${list(inContext)}\`);
`,
);

const rustList = (set) =>
  [...set]
    .sort()
    .map((word) => `    "${word}",\n`)
    .join("");
writeFileSync(
  new URL("../core/src/words.rs", import.meta.url),
  `// Generated by scripts/build-english-words.mjs. Don't edit: change the lists in that script.
// Derived from FrequencyWords (https://github.com/hermitdave/FrequencyWords), CC BY-SA 4.0.
// Every list is sorted, for binary search.

/// Always English.
#[rustfmt::skip]
pub const ENGLISH: &[&str] = &[
${rustList(always)}];

/// English when the words around them are, Vietnamese otherwise.
#[rustfmt::skip]
pub const CONTEXT: &[&str] = &[
${rustList(inContext)}];

/// English words that decode only while typing, as a syllable whose tone was corrected: "cars".
#[rustfmt::skip]
pub const WHILE_TYPING: &[&str] = &[
${rustList(whileTyping)}];
`,
);
console.log(`${whileTyping.size} only while typing`);
console.log(`${always.size} always English, ${inContext.size} in context`);
