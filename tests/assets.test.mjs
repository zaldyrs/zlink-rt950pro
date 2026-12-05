import assert from "node:assert/strict";
import test from "node:test";
import { readFile, readdir, access } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

test("local web modules and styles use the deployment cache-version marker", async () => {
  const root = resolve(dirname(fileURLToPath(import.meta.url)), "../web-manager");
  const html = await readFile(resolve(root, "index.html"), "utf8");
  assert.match(html, /href="style\.css\?v=zlink-build"/);
  assert.match(html, /src="app\.js\?v=zlink-build"/);
  for (const file of (await readdir(root)).filter((name) => name.endsWith(".js"))) {
    const source = await readFile(resolve(root, file), "utf8");
    for (const match of source.matchAll(/\bfrom\s+["'](\.\/[^"']+)["']/g)) {
      assert.match(match[1], /\.js\?v=zlink-build$/, `${file}: ${match[1]}`);
      await access(resolve(root, match[1].split("?")[0]));
      assert.ok(match[1].replace("?v=zlink-build", "?v=commit-sha").endsWith("?v=commit-sha"));
    }
  }
});

test("radio preview ships the attributed upstream font used by the firmware prototype", async () => {
  const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
  const css = await readFile(resolve(root, "web-manager/style.css"), "utf8");
  const source = await readFile(resolve(root, "third_party/jetbrains-mono/JetBrainsMono-Bold.ttf"));
  const web = await readFile(resolve(root, "web-manager/assets/JetBrainsMono-Bold.ttf"));
  const license = await readFile(resolve(root, "web-manager/assets/OFL-JetBrainsMono.txt"), "utf8");
  assert.match(css, /font-family:\s*"Z-Link Mono"/);
  assert.match(css, /assets\/JetBrainsMono-Bold\.ttf/);
  assert.deepEqual(web, source);
  assert.match(license, /SIL OPEN FONT LICENSE/i);
});
