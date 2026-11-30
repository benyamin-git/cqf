import { readdir, readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const tag = process.argv[2];
const directory = process.argv[3];
if (!tag?.startsWith("v") || !directory) {
  console.error("usage: node scripts/updater-manifest.mjs <vX.Y.Z> <artifact-dir>");
  process.exit(1);
}

const version = tag.slice(1);
const root = resolve(import.meta.dirname, "..");
const dir = resolve(root, directory);
const repository = process.env.GITHUB_REPOSITORY ?? "benyamin-git/cqf";
const files = await readdir(dir);

const assets = {
  "linux-x86_64": `CQF-${tag}-linux-x86_64.AppImage`,
  "windows-x86_64": `CQF-${tag}-windows-x64-setup.exe`,
};

const platforms = {};
for (const [target, asset] of Object.entries(assets)) {
  const signatureAsset = `${asset}.sig`;
  if (!files.includes(asset) || !files.includes(signatureAsset)) {
    console.error(`updater-manifest: missing ${asset} or ${signatureAsset}`);
    process.exit(1);
  }

  platforms[target] = {
    signature: (await readFile(resolve(dir, signatureAsset), "utf8")).trim(),
    url: `https://github.com/${repository}/releases/download/${tag}/${asset}`,
  };
}

const manifest = {
  version,
  notes: process.env.CQF_UPDATE_NOTES ?? "",
  pub_date: new Date().toISOString(),
  platforms,
};

await writeFile(resolve(dir, "latest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
console.log(`updater-manifest: wrote latest.json for ${tag}`);
