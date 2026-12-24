// Regenerates src/english-words.js and core/src/words.rs: the English words that would otherwise decode into a valid
// Vietnamese syllable ("hero" → "hẻo"). A word that English uses far more than Vietnamese uses the
// syllable always stays English. The rest ("last", "car") stay English only between English words.
// Needs network and Rust: npm run build:words
import { spawnSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { telexTransform } from "../src/telex.js";

const SOURCE = "https://raw.githubusercontent.com/hermitdave/FrequencyWords/master/content/2018";

// These three lists were checked by hand, where subtitle frequencies mislead: programming terms, names, loanwords and
// words too rare in subtitles. They were chosen with the help of wordfreq, Wikipedia and NLLB frequencies.

// Words whose Vietnamese syllable is practically unused.
const ALWAYS_ENGLISH = `
  aix aks amx arya aus aux aws awx axa axis ayr baja bask bays berm bern boas boer booms boost bose bots
  bucs bunx bus caa cask chasm churn coax corm cuomo daas dad dask data dawns deems deen defer defn dens
  desc dest dias did dims dind dir dism dist doas docs doer domo dorado doran dosed dox duomo dura ecs eex
  emf enr eren exe exo gara ghana gifu gixy goran gotos guar haas hamas hara hex hexo hix hoary hoes huns
  husk imf ims inf ips ism isp kana kaur kaya kofi kops kraus krisp kronos lawns lets lisp lora lorem lyx
  maas mamas manga masan mayra meme memes mins minx mips mojang monos mora mums musk naps nara neuer nexo
  nginx nieces nips nooks noops nur nuri nus nuys nys nyx oar oas oems ons ops oren oreo os osa osm oxi paas
  pair pangs papas param parma pax pecs peeps pemex peso pex phys pips pisa pius pix pojo poops pore posco
  pows pueue puns puree quays quern queues quips quora quux refer reps reset resp reuse rims rooks rows rusk
  saas saks sanga saws seer sinx soaps sonos sops soren sosa suwon sys tanx taxa tern themes there therm
  these thongs tongs trask trims tureen tusk usn ux varma vips visa vosk xanax xanga xix xojo`;
// Words that are also the way to type a real syllable: thêm, cáp, lơ, sỉ. They never become always English.
// Leave out "sex", "conf" and "cow": sẽ, còn and cơ are so common that mixed lines would lose them.
const IN_CONTEXT = `
  ajc amr args arm ast beset bits bono boots boron bos buf caps caro cast chair char chats chest chips chown
  chums conj cori cots cur cusp dais dar dats daw def deps dips disp dodson dof dons ee ef emr eof eos esc
  eset esm eso gaps gasp gis gox guix gust guts hams haram hausa hays heex hist honor hops horan host hows
  ir ix keeps langs laos leer list locs lomo longs loom looms loon loons loops lose low lows lunr luns lux
  macs maj mama max mems mens mer mir mix mono moos mops mori moro mos mox muir muji musa must mux naan nas
  nasm nee neem nes nest ngos nist nix nor nori nots nox nums ofa omr oom oops oran orm osi ost pacs pes
  photos rafi rajan rams raps rar ras rasp ree rees ref res rest rofi roms roof roost ros rots row rungs rus
  sacs samar sams sans sar sas saxo seen seeps ses sips sir sows sus tapas tax teem theme tips toast toms
  tots trams trans trieste trix troon trust ufw uiw ur uri usp var vas vast vats vee vero xoom xor yr`;
// Words that decode only while typing (see below). Those that don't collide drop out by themselves.
const EXTRA_WHILE_TYPING = `
  apxs arc arks asar asmx asof asr asus asx barf berms bests borax borer boxset bufnr bufs bunjs burj burks
  bursa bursas carfax carmax carp casas casus chars chartjs chasms churns corsa corsair corsairs cosx darn
  dayjs deers defers defs defuse defuses deref deter deters dexes dirs dists doers dusk dusts efs ejs erf
  esf esr ester esters etfs exert exerts expr exr exts gif gifs gist gists goers gofer goof goofs gore gorse
  gurps haft hangar hangars hansa hark harks harz heft heros hexer hexes horiz husks ifr ifrs ifx inxs ipfs
  irsa isf isms isps isr ixus kafkajs karst karts kerf kors kosmos leros lexer lexers lexes lore marfan
  memfs menses monro moreso morsi nasr nerf nerfs nestjs nextjs noref oaf oafs ofs ores orf oris orix orjson
  orms orsay oses osf osr osram osx oxfam params parka parkas paros pars pastas patras peres perf perfs
  perjurer perjurers perm perms peruse peruses physfs poor posers posix purs quart quasars quest quests
  rajas ramsar refs refuser renfe resets reuses rift rifts rosas rust safran sarif sarong seers sensex serf
  sext soft sore sufis surf surfs surfy sysfs tar tarp tarps tart taxus tense tenses terex terns terse
  terser tester testfs torch torero torso tort torts tuft tufts turf ufs unsw unxz urijs uris usaf usf usfs
  usps usr utf veers vers verse verso verts vifs xeros`;
// Of those, the ones that must leave the syllable typable, because it is that common: "cor" corrected with "s" is có.
const WHILE_TYPING_IN_CONTEXT = "cors tars vars";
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

// With tone keys anywhere, which is where most collisions are. The lists protect that setting too.
const NO_WORDS = { englishWords: new Set(), contextWords: new Set(), tonesAnywhere: true };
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
const checkedInContext = words(IN_CONTEXT);
const inContext = new Set([...checkedInContext].filter((word) => decode(word) !== word));
const notWords = words(NOT_WORDS);
for (const [word, frequency] of english) {
  if (frequency < 1 || !/^[a-z]+$/.test(word) || notWords.has(word)) continue;
  const decoded = decode(word);
  if (decoded === word) continue;
  const syllable = vietnamese.get(decoded) ?? 0;
  if (isEnglish(word, frequency, syllable) && !checkedInContext.has(word)) always.add(word);
  // "có" (cos) and "tên" (teen) turn up between two English words too often to doubt them.
  else if (frequency > syllable * 0.03) inContext.add(word);
}
for (const word of always) inContext.delete(word);

// While typing, a second tone key corrects the first, so "cars" could be a corrected "cá". The
// JavaScript engine rejects such words by rule. Only the Rust decoder knows which ones they are.
// "dd" is left out: nobody types it for anything but đ.
// A plural that subtitles don't know has to be listed itself: "nors" would block nỏ corrected to nó.
const listed = [ALWAYS_ENGLISH, IN_CONTEXT, EXTRA_WHILE_TYPING]
  .flatMap((list) => [...words(list)])
  .flatMap((word) => (english.has(`${word}s`) ? [word, `${word}s`] : [word]));
const frequent = [...english].filter(([, frequency]) => frequency >= 0.1).map(([word]) => word);
const candidates = [...listed, ...frequent].filter((word) => /^(?!dd)[a-z]+$/.test(word));
const collisions = spawnSync("cargo", ["run", "--quiet", "--release", "--example", "typing_collisions"], {
  cwd: new URL("..", import.meta.url),
  input: candidates.join("\n"),
  encoding: "utf8",
});
if (collisions.status !== 0) throw new Error(collisions.stderr || "cargo is needed for the typing list");
const whileTyping = words(collisions.stdout);
const typingInContext = words(WHILE_TYPING_IN_CONTEXT);
for (const word of typingInContext) whileTyping.delete(word);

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
${rustList(new Set([...inContext, ...typingInContext]))}];

/// English words that decode only while typing, as a syllable whose tone was corrected: "cars".
#[rustfmt::skip]
pub const WHILE_TYPING: &[&str] = &[
${rustList(whileTyping)}];
`,
);
console.log(`${whileTyping.size} only while typing`);
console.log(`${always.size} always English, ${inContext.size} in context`);
