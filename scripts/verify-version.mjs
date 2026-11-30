import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const requested = process.argv[2]?.replace(/^v/, "");
if (!requested) {
  console.error("usage: node scripts/verify-version.mjs <version>");
  process.exit(1);
}

const root = resolve(import.meta.dirname, "..");
const packageJson = JSON.parse(
  await readFile(resolve(root, "package.json"), "utf8"),
);
const cargo = await readFile(resolve(root, "src-tauri/Cargo.toml"), "utf8");
const tauri = JSON.parse(
  await readFile(resolve(root, "src-tauri/tauri.conf.json"), "utf8"),
);

const packageSection = cargo.match(
  /^\[package\][\s\S]*?^version\s*=\s*"([^"]+)"/m,
);
const versions = {
  "package.json": packageJson.version,
  "src-tauri/Cargo.toml": packageSection?.[1] ?? "(missing)",
  "src-tauri/tauri.conf.json": tauri.version,
};

const mismatches = Object.entries(versions).filter(
  ([, version]) => version !== requested,
);
if (mismatches.length > 0) {
  console.error(`Version ${requested} does not match:`);
  for (const [file, version] of mismatches) {
    console.error(`  ${file}: ${version}`);
  }
  process.exit(1);
}

console.log(`Version ${requested} matches all manifests.`);
