// Packages the Windows release build as an MSIX for the Microsoft Store.
//
// Runs on Windows after `tauri build` (the release workflow does this): it lays out
// flipfile.exe with the same resources the NSIS/MSI installers bundle (tauri.conf.json
// merged with tauri.windows.conf.json), adds src-tauri/msix/AppxManifest.xml and its
// logos, and packs it all with the Windows SDK's makeappx. The package is left
// unsigned: Partner Center signs it when it is uploaded.
//
// The app itself notices it runs from this package (src-tauri/src/platform/store.rs)
// and leaves updating to the Store.
//
//   node scripts/package-msix.mjs [target]     (default x86_64-pc-windows-msvc)
//
// Set WINDOWS_SDK_BIN to the folder with makeappx.exe and makepri.exe to skip the search.

import { execFileSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const TAURI = join(dirname(fileURLToPath(import.meta.url)), "..", "src-tauri");
const target = process.argv[2] ?? "x86_64-pc-windows-msvc";
const release = join(TAURI, "target", target, "release");
const outDir = join(release, "bundle", "msix");
const layout = join(outDir, "layout");
const priRoot = join(outDir, "pri");

const readJson = (file) => JSON.parse(readFileSync(join(TAURI, file), "utf8"));
const base = readJson("tauri.conf.json");
const windows = readJson("tauri.windows.conf.json");

// The Store wants four numbers with the last one 0
const version = `${base.version}.0`;

/** The highest Windows SDK version folder that has both tools */
function sdkBin() {
  if (process.env.WINDOWS_SDK_BIN) return process.env.WINDOWS_SDK_BIN;
  const root = "C:\\Program Files (x86)\\Windows Kits\\10\\bin";
  const versions = existsSync(root)
    ? readdirSync(root)
        .filter((v) => /^10\.\d+\.\d+\.\d+$/.test(v))
        .sort((a, b) => a.localeCompare(b, undefined, { numeric: true }))
        .reverse()
    : [];
  for (const v of versions) {
    const dir = join(root, v, "x64");
    if (existsSync(join(dir, "makeappx.exe")) && existsSync(join(dir, "makepri.exe"))) return dir;
  }
  throw new Error("makeappx.exe not found: install the Windows SDK or set WINDOWS_SDK_BIN");
}

/** "pdfium/*pdfium.*" -> the files in pdfium/ whose names match */
function expandGlob(source) {
  const dir = dirname(source);
  const pattern = new RegExp(
    "^" + basename(source).replace(/[.+^${}()|[\]\\]/g, "\\$&").replace(/\*/g, ".*") + "$",
  );
  return readdirSync(join(TAURI, dir))
    .filter((name) => pattern.test(name))
    .map((name) => join(dir, name));
}

/** Copies one `bundle.resources` entry the way Tauri's installers place it */
function copyResource(source, dest) {
  if (source.includes("*")) {
    const matches = expandGlob(source);
    if (matches.length === 0) throw new Error(`No file matches the resource ${source}`);
    for (const file of matches) cpSync(join(TAURI, file), join(layout, dest, basename(file)));
    return;
  }
  const from = join(TAURI, source);
  if (!existsSync(from)) throw new Error(`Missing resource ${source}: run the fetch scripts first`);
  const to = statSync(from).isFile() && dest.endsWith("/") ? join(layout, dest, basename(source)) : join(layout, dest);
  cpSync(from, to, { recursive: true });
}

const exe = join(release, "flipfile.exe");
if (!existsSync(exe)) throw new Error(`${exe} not found: build the app first (tauri build --target ${target})`);

rmSync(outDir, { recursive: true, force: true });
mkdirSync(layout, { recursive: true });

cpSync(exe, join(layout, "flipfile.exe"));
const resources = { ...base.bundle.resources, ...windows.bundle.resources };
for (const [source, dest] of Object.entries(resources)) copyResource(source, dest);

const manifest = readFileSync(join(TAURI, "msix", "AppxManifest.xml"), "utf8").replace("{{VERSION}}", version);
writeFileSync(join(layout, "AppxManifest.xml"), manifest);
cpSync(join(TAURI, "msix", "Assets"), join(layout, "Assets"), { recursive: true });

// resources.pri lets Windows pick the logo for each size and scale (Assets\*.scale-200.png,
// *.targetsize-*). Indexed from a copy holding just the logos, not the whole app.
const bin = sdkBin();
mkdirSync(priRoot, { recursive: true });
cpSync(join(TAURI, "msix", "Assets"), join(priRoot, "Assets"), { recursive: true });
writeFileSync(join(priRoot, "AppxManifest.xml"), manifest);
const priConfig = join(outDir, "priconfig.xml");
const run = (tool, args) => execFileSync(join(bin, tool), args, { stdio: "inherit" });
run("makepri.exe", ["createconfig", "/cf", priConfig, "/dq", "en-US", "/pv", "10.0.0", "/o"]);
run("makepri.exe", [
  "new", "/pr", priRoot, "/cf", priConfig, "/mn", join(priRoot, "AppxManifest.xml"),
  "/of", join(layout, "resources.pri"), "/o",
]);

const msix = join(outDir, `flipfile_${version}_x64.msix`);
run("makeappx.exe", ["pack", "/d", layout, "/p", msix, "/o"]);
console.log(`\nMicrosoft Store package: ${msix}`);
