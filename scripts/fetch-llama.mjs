// Downloads llama.cpp, the engine that runs the translation models (src-tauri/src/translate),
// into src-tauri/llama/, bundled as a resource on every platform. Only the engine comes with
// the app; the models themselves are downloaded in the Ring Workshop by whoever wants them.
//
// Official builds of ggml-org/llama.cpp (MIT licence): Metal on Apple silicon, Vulkan (any
// GPU, or the processor without one) on Windows and Linux. There is none for Intel Macs, so
// Translate is not offered there.
//
// Supply-chain protection, as for PDFium and ONNX Runtime: the archive is verified against
// the SHA-256 below before anything is extracted from it, and every kept file against
// llama-files.json, again on every later run. Any mismatch stops the build.
//
// Override the platform when cross-building, e.g. LLAMA_PLATFORM=mac-x64.

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { chmodSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const VERSION = "b13598";
const RELEASE = `https://github.com/ggml-org/llama.cpp/releases/download/${VERSION}`;
const ARCHIVES = {
  "mac-arm64": ["macos-arm64.tar.gz", "f01bef18b55019669e17deb988bbc14b56b5efb300d2a01c4774ded8579d39c6"],
  "win-x64": ["win-vulkan-x64.zip", "affdf5a87f6bf6cc6ace883b0c848b80b85fc5303aa399fe3834906fee840fa6"],
  "linux-x64": ["ubuntu-vulkan-x64.tar.gz", "5ef7bdaf358989e046cb9260bb35b4b2f0afcecf0e85b1a8b3cab0d3feb54843"],
  "linux-arm64": ["ubuntu-vulkan-arm64.tar.gz", "4bec8b63d496b0004f889de6eed7ef39190cdebfda8f91827c60bf3f561c50d4"],
};
const MAX_DOWNLOAD_BYTES = 64 * 1024 * 1024;

const SCRIPTS = dirname(fileURLToPath(import.meta.url));
const OUT_DIR = join(SCRIPTS, "..", "src-tauri", "llama");
/** Per platform: every file kept, and its hash */
const FILES = JSON.parse(readFileSync(join(SCRIPTS, "llama-files.json"), "utf8"));

const sha256 = (data) => createHash("sha256").update(data).digest("hex");
const intact = (dir, files) =>
  Object.entries(files).every(([name, hash]) => existsSync(join(dir, name)) && sha256(readFileSync(join(dir, name))) === hash);

function detectPlatform() {
  const arch = process.arch === "arm64" ? "arm64" : "x64";
  return `${process.platform === "darwin" ? "mac" : process.platform === "win32" ? "win" : "linux"}-${arch}`;
}

async function download(url) {
  const res = await fetch(url, { redirect: "follow" });
  if (!res.ok) throw new Error(`could not download ${url}: HTTP ${res.status}`);
  if (!res.url.startsWith("https://")) throw new Error(`download was redirected to a non-HTTPS URL: ${res.url}`);
  const data = Buffer.from(await res.arrayBuffer());
  if (data.length > MAX_DOWNLOAD_BYTES) throw new Error(`download is unexpectedly large (${data.length} bytes)`);
  return data;
}

/** The Visual C++ runtime the Windows build of llama.cpp needs, which not every PC has.
 *  Taken from the Visual Studio that builds flipfile (its licence allows shipping these
 *  files), and put beside the engine, where Windows looks first. */
const RUNTIME = ["msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll"];

function copyRuntime() {
  if (RUNTIME.every((file) => existsSync(join(OUT_DIR, file)))) return;
  const vswhere = join(process.env["ProgramFiles(x86)"] || "C:\\Program Files (x86)", "Microsoft Visual Studio", "Installer", "vswhere.exe");
  const found = execFileSync(vswhere, ["-latest", "-products", "*", "-find", "VC\\Redist\\MSVC\\**\\x64\\Microsoft.VC*.CRT\\vcruntime140_1.dll"], { encoding: "utf8" });
  // (the desktop one, not the "onecore" or debug copies beside it)
  const folder = found.split(/\r?\n/).filter((path) => path && !/onecore|debug_nonredist/i.test(path)).map(dirname).pop();
  if (!folder) throw new Error("the Visual C++ runtime was not found: install the Visual Studio C++ build tools");
  for (const file of RUNTIME) copyFileSync(join(folder, file), join(OUT_DIR, file));
}

async function main() {
  const target = process.env.LLAMA_PLATFORM || detectPlatform();
  const marker = join(OUT_DIR, ".version");
  const current = existsSync(marker) && readFileSync(marker, "utf8") === `${VERSION} ${target}`;
  if (target === "mac-x64") {
    if (current) return;
    // The bundle expects the folder; without the engine in it, Translate isn't offered
    rmSync(OUT_DIR, { recursive: true, force: true });
    mkdirSync(OUT_DIR, { recursive: true });
    writeFileSync(join(OUT_DIR, "README.txt"), "llama.cpp has no build for Intel Macs, so Translate is not available here.\n");
    writeFileSync(marker, `${VERSION} ${target}`);
    return;
  }
  // Only known platforms: the value picks the download URL
  if (!Object.hasOwn(ARCHIVES, target)) throw new Error(`unknown platform "${target}". Use one of: mac-x64, ${Object.keys(ARCHIVES).join(", ")}`);
  const files = FILES[target];
  if (current && intact(OUT_DIR, files)) return;
  if (current) console.warn("llama.cpp: files missing or changed; downloading them again.");

  const [name, pinned] = ARCHIVES[target];
  const url = `${RELEASE}/llama-${VERSION}-bin-${name}`;
  const work = mkdtempSync(join(tmpdir(), "flipfile-llama-"));
  try {
    console.log(`Downloading llama.cpp ${VERSION} (${target})…`);
    const archive = await download(url);
    const hash = sha256(archive);
    if (hash !== pinned) {
      throw new Error(`${url} does NOT match its pinned hash. Refusing to use it.\n  expected ${pinned}\n  got      ${hash}`);
    }
    writeFileSync(join(work, "archive"), archive);
    // Windows' own tar reads zip files; the .tar.gz archives hold one folder, the .zip none
    const tar = process.platform === "win32" ? join(process.env.SystemRoot || "C:\\Windows", "System32", "tar.exe") : "tar";
    const zip = name.endsWith(".zip");
    execFileSync(tar, ["-xf", join(work, "archive"), "-C", work, ...(zip ? [] : ["--strip-components=1"])], { stdio: "inherit" });
    if (!intact(work, files)) throw new Error(`the files in ${url} do NOT match their pinned hashes`);

    // Replaced only once everything is verified (copying follows the archive's symlinks)
    rmSync(OUT_DIR, { recursive: true, force: true });
    mkdirSync(OUT_DIR, { recursive: true });
    for (const file of Object.keys(files)) copyFileSync(join(work, file), join(OUT_DIR, file));
    if (!target.startsWith("win")) chmodSync(join(OUT_DIR, "llama-server"), 0o755);
    if (!intact(OUT_DIR, files)) throw new Error("files changed while being copied");
    writeFileSync(marker, `${VERSION} ${target}`);
    console.log(`llama.cpp ready and verified: ${OUT_DIR}`);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

try {
  await main();
  if (process.platform === "win32" && existsSync(join(OUT_DIR, "llama-server.exe"))) copyRuntime();
} catch (e) {
  console.error(`\nllama.cpp: ${e.message}\n`);
  process.exitCode = 1;
}
