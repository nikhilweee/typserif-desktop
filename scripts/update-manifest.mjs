import { readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [folder, tag, repository] = process.argv.slice(2);
if (!folder || !tag || !repository) throw new Error("Usage: update-manifest.mjs <folder> <tag> <owner/repository>");

const packages = [
  { ending: "_amd64.AppImage", targets: ["linux-x86_64", "linux-x86_64-appimage"] },
  { ending: "_amd64.deb", targets: ["linux-x86_64-deb"] },
  { ending: ".x86_64.rpm", targets: ["linux-x86_64-rpm"] },
  { ending: "_x64-setup.exe", targets: ["windows-x86_64", "windows-x86_64-nsis"] },
  { ending: "_x64_en-US.msi", targets: ["windows-x86_64-msi"] },
  { ending: "_aarch64-apple-darwin.app.tar.gz", targets: ["darwin-aarch64", "darwin-aarch64-app"] },
  { ending: "_x86_64-apple-darwin.app.tar.gz", targets: ["darwin-x86_64", "darwin-x86_64-app"] },
];

const files = readdirSync(folder);
const platforms = {};

for (const { ending, targets } of packages) {
  const matches = files.filter((file) => file.endsWith(ending));
  if (matches.length !== 1) throw new Error(`Expected one package ending in ${ending}, found ${matches.length}`);
  const [file] = matches;
  const signature = readFileSync(join(folder, `${file}.sig`), "utf8").trim();
  if (!signature) throw new Error(`The signature of ${file} is empty`);
  const url = `https://github.com/${repository}/releases/download/${tag}/${encodeURIComponent(file)}`;
  for (const target of targets) platforms[target] = { url, signature };
}

const manifest = { version: tag.replace(/^v/, ""), pub_date: new Date().toISOString(), platforms };
writeFileSync(join(folder, "latest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
for (const file of files.filter((name) => name.endsWith(".sig"))) rmSync(join(folder, file));
