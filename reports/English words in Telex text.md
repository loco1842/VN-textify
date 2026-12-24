# Neighbouring words expose English inside Telex

No spelling pattern separates `max` from mã. What works is a list of known colliding words plus the language of the surrounding line. Tested on held-out text, a prototype that combines the two cut wrongly changed English words from 122.4 to 3.5 per 10,000 in everyday English and from 133.2 to 0.9 in technical English. In plain Vietnamese it left 3.5 to 5.9 words per 10,000 as raw keys, depending on typing order, against 3.7 to 13.8 today. The three example words need three different treatments. `hero` is already on the engine's list and stays English, `last` should join that list, and `max` should stay English only when its surroundings are English. The main limit is a single colliding word in a Vietnamese sentence, such as "chiếc car này": none of the tested context rules recovers it. All Vietnamese typing in these tests was simulated, and the final design was chosen after some test results had been seen, so the direction of the gains is more reliable than the exact figures.

## Two errors pull in opposite directions

Every rule here trades one error for another, so this report counts them separately. A Vietnamese word is **left raw** when `last` stays `last` although the writer meant lát. An English word is **changed** when `last` becomes lát although the writer meant "last". Left-raw rates are per 10,000 Vietnamese words with marks. Changed rates are per 10,000 words without marks, which in Vietnamese text includes toneless words such as "cho".

The left-raw rate depends on when the writer types the tone key, so each was measured for four typing orders:

| Order | Tone key goes | học | lát |
|---|---|---|---|
| End | at the end of the word | `hocj` | `lats` |
| Cluster | after the vowel group | `hojc` | `last` |
| Vowel | straight after the marked vowel | `hojc` | `last` |
| Late | at the end, with vowel modifiers also after the final consonant (`theme` for thêm) | `hocj` | `lats` |

The current engine already handles Vietnamese well. Across all the Vietnamese sentences it leaves about 4 to 5 words per 10,000 raw in the first three orders and 14 in the late order. English is the weak side, with 120 to 128 changed words per 10,000. **A handful of words cause most of that**: `as`, `been`, `too`, `last` and `car` account for 71% of the errors in everyday English, and `as` and `its` for 78% in technical English.

## Existing engines disagree on these exact words

Vietnamese input engines agree on the easy part. Many restore the raw keys when the result is not a possible syllable, and several also require sắc or nặng before a final stop consonant. This project already does both. Neither check helps with real collisions, because hẻo, lát and mã are all valid syllables. OpenKey and ibus-bamboo have no knowledge of English, so by their code they turn all three words into Vietnamese ([OpenKey](https://github.com/tuyenvm/OpenKey/blob/89c2fd3bf258562f2349f89b49d81e2f140c3fc3/Sources/OpenKey/engine/Engine.cpp#L1204-L1225), [ibus-bamboo](https://github.com/BambooEngine/ibus-bamboo/blob/49e03d7a36b8a8b796950c158b545af8cf9707d4/engine_preedit.go#L121-L161)).

Key order is the most tempting pattern, and engines draw opposite conclusions from it. emi-key treats a tone key before a consonant in a common English word as proof of English, because "Telex typists put the tone last" ([source](https://github.com/emi2git/emi-key/blob/65d2c7abf062c036a741cdbdf007cd33561e2f20/Sources/EmiKeyCore/Composer.swift#L215-L250)). Neokey treats the same position as ordinary Vietnamese typing, and its tests require `hero` to become hẻo ([source](https://github.com/hoanglinh221191/vietnamese-tsf-ime/blob/0a568a59bb17821179cd4190e4cf5e5ed5e546c7/tests/core_tests.cpp#L10425-L10450)). User complaints support Neokey's view that such typists exist: Gõ Nhanh had to repair `aro` (ảo), `ura` (ủa) and `theme` (thêm) after wrongly restoring them ([issue #26](https://github.com/khaphanspace/gonhanh.org/issues/26)).

Newer engines rely on frequency and context instead. Nevikey picks English when the Vietnamese syllable is rarer than about 10 per million and the English word is at least ten times as common. After a clearly English word, a threefold lead is enough ([source](https://github.com/Neteko/Nevikey/blob/a304b80fd62d59c0d55dda7bffcad18b3d785431/Engine/Engine.cpp#L1639-L1657)). ngosen uses two lists: one is always English, and the other, which includes `hero` and `last`, is English only after another English word ([always](https://github.com/ngosen/ngosen/blob/644bd81247ac061d266f2b3eec988d3f783fac91/bamboo-rs/src/engine/english-over-syllables.txt), [after English](https://github.com/ngosen/ngosen/blob/644bd81247ac061d266f2b3eec988d3f783fac91/bamboo-rs/src/engine/english-after-english.txt)). These findings come from reading source code; no engine was run. A tool that converts selected text has one advantage over all of them, because it can also see the word that follows.

## Published research supports context, with limits

Studies of other language pairs show the same order of usefulness. On Turkish-Dutch forum posts, a dictionary alone labelled 85.8% of words correctly, adding character patterns reached 94.6%, and adding neighbouring words reached 96.7% to 97.6% ([Nguyen & Doğruöz 2013](https://aclanthology.org/D13-1084.pdf)). The benefit of context varies widely. On Bengali-Hindi-English posts it raised accuracy only from 95.21% to 95.76%, and in cross-validation one word on each side worked better than two ([Barman et al. 2014](https://aclanthology.org/W14-3902.pdf)).

The closest parallel is Pinyin mixed with English, where the simple rule "valid Pinyin means Pinyin" resembles converting every valid Telex syllable. For English words, that rule scored an F1 of 0.652 on Weibo posts. A classifier using the word itself, its capitalisation and its neighbours scored 0.960 ([Xia & Cheung 2016](https://aclanthology.org/W16-5809.pdf)). The authors did not test features separately, so the share due to neighbours is unknown.

**No published accuracy figure was found for Vietnamese-English collisions typed in Telex**, so the figures above are analogies. One Vietnamese finding matters for the design: in a sample from online youth newspapers, 82.8% of English insertions were single words ([Le Thi Thuy Vinh](https://jltr.academypublication.com/index.php/jltr/article/download/8338/6800/25714)). The case that context rules cannot solve may therefore be the most common form of mixing, although many inserted nouns do not collide with Telex at all.

## Line context fixes English text; lone words stay lost

### Key order gives strong evidence only for known typists

One key shape never occurred in Vietnamese in any simulated order: a doubled vowel split by a tone key, as in `these` and `there`. It covers 5.0% of English collisions. Other shapes depend on the writer. A tone key followed by a vowel, as in `hero`, almost never occurs for end or cluster typists but makes up 19.9% of decodable Vietnamese words for vowel typists. A tone key before the final consonant, as in `last`, never occurs for end typists but makes up 38.9% for cluster and vowel typists. **`max`, `car`, `six` and `own` carry no shape evidence in any order**.

### Each added rule solves a different problem

The table shows held-out results. "Mixed word" and "mixed phrase" are Vietnamese sentences with one English word, or two to four, inserted at random. "Real technical" is translated documentation and Wikipedia articles.

**English words changed**, as counts:

| Configuration | Everyday English | Technical English | Mixed phrase | Mixed word | Real technical | Plain Vietnamese |
|---|---|---|---|---|---|---|
| Current engine | 2,803 | 1,932 | 626 | 195 | 62 | 35 |
| + `as`, `last`, `lost` on the main list | 1,679 | 701 | 421 | 138 | 51 | 35 |
| + 24 rarer words and three shape rules | 1,631 | 689 | 405 | 127 | 32 | 30 |
| + context-only list, line over 70% English | 82 | 13 | 404 | 127 | 32 | 30 |
| + both neighbours English | 79 | 13 | 270 | 127 | 31 | 30 |
| Full design (+ late-modifier and capital rules) | 79 | 13 | 270 | 127 | 31 | 30 |

**Vietnamese words left raw**, per 10,000, for end / cluster / vowel / late typists:

| Configuration | Plain Vietnamese | Real technical | Mixed phrase |
|---|---|---|---|
| Current engine | 3.7 / 4.4 / 4.0 / 13.8 | 0.7 / 0.2 / 0.2 / 26.6 | 3.7 / 4.3 / 4.0 / 13.8 |
| + `as`, `last`, `lost` on the main list | 4.9 / 6.9 / 6.6 / 15.0 | 2.2 / 1.7 / 1.7 / 28.1 | 4.7 / 6.7 / 6.4 / 14.8 |
| + 24 rarer words and three shape rules | 5.1 / 7.3 / 7.0 / 15.2 | 2.2 / 1.7 / 1.7 / 28.1 | 5.0 / 7.1 / 6.8 / 15.0 |
| + context-only list, line over 70% English | 5.1 / 7.3 / 7.0 / 15.2 | 2.2 / 1.7 / 1.7 / 28.1 | 6.5 / 8.4 / 8.2 / 16.5 |
| + both neighbours English | 5.1 / 7.3 / 7.0 / 15.3 | 2.6 / 2.1 / 2.1 / 28.4 | 6.6 / 8.5 / 8.3 / 16.6 |
| Full design (+ late-modifier and capital rules) | 3.6 / 5.9 / 5.5 / 3.5 | 1.1 / 0.6 / 0.6 / 1.4 | 5.1 / 7.0 / 6.8 / 4.9 |

The line rule fixes English lines, the neighbour rule fixes English phrases, and the late-modifier rule fixes `theme`-style typing. The cost to cluster and vowel typists in plain Vietnamese is about 1.5 more raw words per 10,000 than today.

### A lone colliding word has no context to use

The mixed-word column stays at 127 once context rules are added: **neither the line rule nor the neighbour rule recovered a single extra word there**. The earlier drop from 195 came from treating more words as English everywhere, which costs the Vietnamese reading of each one. For `last` that cost is real, since the Vietnamese test texts contained lát 31 times and English "last" 4 times.

There is one narrow exception. An earlier version also inferred the writer's typing order from the rest of the selection, which lowered mixed-word errors from 121 to 106 for a perfectly consistent writer. This helps only words whose shape conflicts with the writer's habit, such as `its` for a cluster typist. It does nothing for `max`, `car` or `own`. With 10% of words typed in another order, it raised left-raw words in plain Vietnamese from 6.8 to 10.1 per 10,000.

### Looser context rules damage Vietnamese

In tuning runs, accepting English evidence on just one side raised left-raw words in real technical text from 0.7 to 86.7 per 10,000 for end typists. Applying the both-sides rule to every decodable word, not only listed ones, raised them from 1.0 to 34.0 across the first three typing orders, because và, của and một often stand between two English terms. A small statistical model scored slightly better on the combined tuning measure (11.35 against 11.83, lower is better), but it changed 189 everyday English words against 31 for the simple rules, so it is not worth its complexity.

## The engine needs six changes, line context first

The order below is my recommendation, based on errors removed against Vietnamese words lost. It departs from the research notes, which would add `as`, `last` and `lost` first. The line rule removes more: with today's main list unchanged and those three words made context-only, the context rules cut everyday English errors from 2,803 to 110.

| Priority | Change to `src/telex.js` | Main effect on held-out text |
|---|---|---|
| 1 | Add a context-only list of about 104 words (`been`, `its`, `too`, `own`, `car`, `max`, `six`, `sex` and others). Keep them English when the line has at least three evidence words and over 70% are English. | Everyday English 1,631 → 82 changed; no measured cost in plain Vietnamese |
| 2 | Put `as`, `last` and `lost` on the main list, together with a rule that a capital "As" or "Mix" inside a mostly Vietnamese line is Vietnamese (châu Á, Mĩ). | Mixed words 195 → 138 changed; the capital rule recovers most of the cost of `as` |
| 3 | Keep a context-only word English when the evidence on both sides is English. | Mixed phrases 404 → 270 changed |
| 4 | When at least three words show where modifiers go, and 80% put them after the final consonant, read `theme` and `mono` as Vietnamese. | Late typists, plain Vietnamese: 15.3 → 5.0 left raw |
| 5 | Decode `giuawx` as giữa. It currently stays raw, while `giuwax` and `giuwxa` work. | Late typists only: 308 failures across all Vietnamese and technical text, not counted in the left-raw rates above |
| 6 | Treat three shapes as English: a doubled vowel split by a tone key; initial `p` without `h`; final `k` with a tone. Exempt Đắk Lắk in every typing order (see below). | Small, but covers unlisted words and makes 79 list entries unnecessary |

Three details decide whether the context rules are safe. Count evidence per line, so that an English line inside a Vietnamese selection is not outvoted; this is reasoned, not tested separately. Treat toneless words such as "cho" as Vietnamese in the neighbour rule but leave them out of the line share. Ignore capitalised English neighbours, because names are common in Vietnamese text. One word on each side is enough, since two changed 270 mixed-phrase words against 272 for one.

The final-`k` shape needs a fix before it ships. I ran the prototype on the place name and it left `Lawsk` raw, although the current engine correctly gives Lắk; `Lawks` and `Lakws` still worked. The exemption must cover `aw` with the tone key on either side of the `k`.

The design meets the project's limits. It uses a fixed number of passes, so time stays O(n), and it needs no dependencies. On 2,000 characters the prototype took about 0.63 ms against 0.40 to 0.48 ms, measured on a heavily loaded machine. With the shape rules, both lists total 1,906 bytes against 1,675 today. All 161 table cases in `telex.test.js` passed, but the prototype did not implement the `skipWords` option, so that needs its own tests.

Do not add automatic typing-order detection, one-sided context or a statistical model. Also check the origin of the context-only list before shipping it. Its word rates drew partly on technical documentation that includes javascript.info, whose licence is non-commercial. Rebuilding the list from the project's existing [FrequencyWords](https://github.com/hermitdave/FrequencyWords) source (CC BY-SA 4.0) plus hand-picked words avoids the question.

## The evidence is measured on simulated typing

| Status | What it covers |
|---|---|
| Measured on real text | Changed-word rates in everyday English, technical English, plain Vietnamese and real technical text; word counts; list sizes |
| Simulated | Every left-raw rate, because finished Vietnamese was converted back into keys; every mixed-word and mixed-phrase result, because the English was inserted at random; all typing-order results |
| Read from source code | How other engines treat each word; nothing was built or run |
| Inference | The priority order; counting by line instead of by selection; how closely any of this matches your own typing |

**The held-out half was not a blind test.** Results from earlier versions on that half were printed before the final design was settled, although choices were based on the tuning half. Some items were picked by looking at both halves: the words `nist`, `xor` and `exe`, and the capital rule. `nist` and `xor` alone explain 13 of the 31 errors removed in real technical text, and the full design's left-raw figures are optimistic for the same reason. The cleaner comparison there is the second table row, 62 to 51.

Differences of 1 to 3 left-raw words per 10,000 rest on roughly 10 to 50 words and should be read as "about the same". Randomly inserted English also overstates the mixed-text problem: the current engine changes 0.25% of unmarked words in real technical text, against 0.55% and 0.87% in the synthetic mixes. Chat, social media, typing mistakes and Vietnamese typed without marks were not tested.

## Conclusion

The choice for a lone colliding word is a product decision about which mistake annoys the user less, and more pattern research will not settle it. Selected text makes an English default easier to defend than it is in a live keyboard, because the user can see the result and undo it. That argument weakens for words such as `car` and `max`, whose Vietnamese readings are far more common.

The most useful missing fact is how you type. In the simulation, for a writer who always puts the tone key last, `last` is English by about 1,500 to 1, assuming one word in ten is English. The odds fall to 13 to 1 if 10% of words break the habit. For a writer who puts the tone key before the final consonant, they are close to even. A single setting for typing order would supply that evidence without guessing, and a few hundred words of your own Telex text would be a better test than any corpus used here.
