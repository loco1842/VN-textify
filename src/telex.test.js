import { describe, it } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { telexTransform } from "./telex.js";

const unescape = (text) => text.replace(/\\([nt\\])/g, (_, ch) => ({ n: "\n", t: "\t" })[ch] ?? ch);
const readCases = (file) =>
  readFileSync(new URL(`../tests/${file}`, import.meta.url), "utf8")
    .split("\n")
    .filter((line) => line && !line.startsWith("#"))
    .map((line) => line.split("\t").map(unescape));
const testCases = readCases("cases.tsv");

describe("telexTransform", () => {
  for (const [input, expected] of testCases) {
    it(`${input} → ${expected}`, () => {
      assert.strictEqual(telexTransform(input), expected);
    });
  }
});

describe("telexTransform with tonesAnywhere", () => {
  for (const [input, expected] of readCases("cases-tones-anywhere.tsv")) {
    it(`${input} → ${expected}`, () => {
      assert.strictEqual(telexTransform(input, [], { tonesAnywhere: true }), expected);
    });
  }
});

describe("telexTransform invariants", () => {
  it("leaves its own output unchanged", () => {
    for (const [input] of testCases) {
      const once = telexTransform(input);
      assert.strictEqual(telexTransform(once), once);
    }
  });
  it("handles long input without slowing down per character", () => {
    const words = "tooi ddang hocj code ".repeat(20_000);
    const start = performance.now();
    telexTransform(words);
    telexTransform("a".repeat(400_000));
    telexTransform("a/".repeat(200_000));
    assert.ok(performance.now() - start < 3000);
  });
});

describe("telexTransform with skipWords", () => {
  it("exact match", () => {
    assert.strictEqual(telexTransform("max", ["max"]), "max");
  });
  it("prefix match — 'core' skips 'cores'", () => {
    assert.strictEqual(telexTransform("cores", ["core"]), "cores");
  });
  it("prefix match — multiple tokens", () => {
    assert.strictEqual(telexTransform("core cores cored", ["core"]), "core cores cored");
  });
  it("cais still transforms even with unrelated skip word", () => {
    assert.strictEqual(telexTransform("cais", ["core"]), "cái");
  });
  it("prefix match with punctuation — 'core.'", () => {
    assert.strictEqual(telexTransform("core.", ["core"]), "core.");
  });
});
