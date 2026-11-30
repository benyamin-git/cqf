import { existsSync } from "node:fs";
import { rm, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "..");
const target = resolve(root, "src-tauri/tauri.release.conf.json");
const pubkey = process.env.CQF_UPDATER_PUBKEY?.trim();

if (!pubkey) {
  if (existsSync(target)) await rm(target);
  console.log("release-config: no CQF_UPDATER_PUBKEY; updater artifacts disabled");
  process.exit(0);
}

const config = {
  bundle: {
    createUpdaterArtifacts: true,
  },
  plugins: {
    updater: {
      endpoints: [
        "https://github.com/benyamin-git/cqf/releases/latest/download/latest.json",
      ],
      pubkey,
    },
  },
};

await writeFile(target, `${JSON.stringify(config, null, 2)}\n`);
console.log(`release-config: wrote ${target}`);
