import { it } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { bundle, OUTPUT } from "../scripts/build-tinycast.mjs";

it("tinycast/vn-textify.js is up to date (npm run build)", () => {
  assert.strictEqual(readFileSync(OUTPUT, "utf8"), bundle());
});

it("runs in osascript", { skip: process.platform !== "darwin" }, () => {
  const text = "tooi ddang hocj code, he's a hero: quyeets ddinhj";
  const output = execFileSync("/usr/bin/osascript", ["-l", "JavaScript", fileURLToPath(OUTPUT), text], {
    encoding: "utf8",
  });
  assert.strictEqual(output.trim(), "tôi đang học code, he's a hero: quyết định");
});
