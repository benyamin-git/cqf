import { createHash } from "node:crypto";
import { existsSync } from "node:fs";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import AdmZip from "adm-zip";

const VERSION = "1.37.0";
const URL =
  "https://github.com/aria2/aria2/releases/download/release-1.37.0/aria2-1.37.0-win-64bit-build1.zip";
const ZIP_SHA256 =
  "67d015301eef0b612191212d564c5bb0a14b5b9c4796b76454276a4d28d9b288";
const EXE_SHA256 =
  "be2099c214f63a3cb4954b09a0becd6e2e34660b886d4c898d260febfe9d70c2";
const EXE_SIZE = 5_649_408;

const root = resolve(import.meta.dirname, "..");
const binaryPath = resolve(
  root,
  "src-tauri/binaries/aria2c-x86_64-pc-windows-msvc.exe",
);
const copyingPath = resolve(root, "src-tauri/resources/aria2-COPYING.txt");
const verifyOnly = process.argv.includes("--verify");

function sha256(bytes) {
  return createHash("sha256").update(bytes).digest("hex");
}

function fail(message) {
  console.error(`fetch-aria2-windows: ${message}`);
  process.exit(1);
}

if (verifyOnly && existsSync(binaryPath)) {
  const existing = await readFile(binaryPath);
  if (existing.length === EXE_SIZE && sha256(existing) === EXE_SHA256) {
    console.log(`aria2c.exe verified (${EXE_SIZE} bytes)`);
    process.exit(0);
  }
  fail(
    `existing binary does not match the pinned aria2 ${VERSION} build; remove it and run without --verify`,
  );
}

console.log(`Downloading aria2 ${VERSION} for Windows...`);
const response = await fetch(URL, { redirect: "follow" });
if (!response.ok) {
  fail(`download failed with HTTP ${response.status}`);
}
const archive = Buffer.from(await response.arrayBuffer());
const digest = sha256(archive);
if (digest !== ZIP_SHA256) {
  fail(`checksum mismatch\nexpected: ${ZIP_SHA256}\nactual:   ${digest}`);
}

const zip = new AdmZip(archive);
const entries = zip.getEntries();
const exeEntry = entries.find((entry) => entry.entryName.endsWith("/aria2c.exe"));
const copyingEntry = entries.find((entry) => entry.entryName.endsWith("/COPYING"));
if (!exeEntry) {
  fail("aria2c.exe was not found in the archive");
}
const exe = exeEntry.getData();
if (exe.length !== EXE_SIZE) {
  fail(`unexpected aria2c.exe size: ${exe.length} (expected ${EXE_SIZE})`);
}
if (sha256(exe) !== EXE_SHA256) {
  fail(
    `aria2c.exe checksum mismatch\nexpected: ${EXE_SHA256}\nactual:   ${sha256(exe)}`,
  );
}

await mkdir(dirname(binaryPath), { recursive: true });
await writeFile(binaryPath, exe);
if (copyingEntry) {
  await mkdir(dirname(copyingPath), { recursive: true });
  await writeFile(copyingPath, copyingEntry.getData());
}

console.log(`Wrote ${binaryPath}`);
console.log(`Wrote ${copyingPath}`);
