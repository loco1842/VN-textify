const VN_TELEX = {
  á: "as",
  à: "af",
  ả: "ar",
  ã: "ax",
  ạ: "aj",
  ắ: "aws",
  ằ: "awf",
  ẳ: "awr",
  ẵ: "awx",
  ặ: "awj",
  ă: "aw",
  ấ: "aas",
  ầ: "aaf",
  ẩ: "aar",
  ẫ: "aax",
  ậ: "aaj",
  â: "aa",
  đ: "dd",
  é: "es",
  è: "ef",
  ẻ: "er",
  ẽ: "ex",
  ẹ: "ej",
  ế: "ees",
  ề: "eef",
  ể: "eer",
  ễ: "eex",
  ệ: "eej",
  ê: "ee",
  í: "is",
  ì: "if",
  ỉ: "ir",
  ĩ: "ix",
  ị: "ij",
  ó: "os",
  ò: "of",
  ỏ: "or",
  õ: "ox",
  ọ: "oj",
  ố: "oos",
  ồ: "oof",
  ổ: "oor",
  ỗ: "oox",
  ộ: "ooj",
  ô: "oo",
  ớ: "ows",
  ờ: "owf",
  ở: "owr",
  ỡ: "owx",
  ợ: "owj",
  ơ: "ow",
  ú: "us",
  ù: "uf",
  ủ: "ur",
  ũ: "ux",
  ụ: "uj",
  ứ: "uws",
  ừ: "uwf",
  ử: "uwr",
  ữ: "uwx",
  ự: "uwj",
  ư: "uw",
  ý: "ys",
  ỳ: "yf",
  ỷ: "yr",
  ỹ: "yx",
  ỵ: "yj",
};

/** The keys of one word, with its tone key at the end, where the engine expects it. */
function wordToTelex(word) {
  let tone = "";
  const letters = [...word].map((char) => {
    let keys = VN_TELEX[char.toLowerCase()];
    if (!keys) return char;
    const isUpper = char !== char.toLowerCase();
    if (/[sfrxj]$/.test(keys)) {
      // A capital first letter doesn't make the end of the word one.
      tone = word.length > 1 && word === word.toUpperCase() ? keys.at(-1).toUpperCase() : keys.at(-1);
      keys = keys.slice(0, -1);
    }
    return isUpper ? keys.toUpperCase() : keys;
  });
  return letters.join("") + tone;
}

const strToTelex = (str) => str.normalize("NFC").replace(/\p{L}+/gu, wordToTelex);

const input = process.argv.slice(2).join(" ") || "";
if (!input) {
  console.log("Usage: node src/vn2telex.js <vietnamese text>");
  console.log('  e.g. node src/vn2telex.js "cái gì vậy"');
  process.exit(1);
}
console.log(strToTelex(input));
