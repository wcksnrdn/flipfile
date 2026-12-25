// Serves the translation models from a folder of this computer, to try the Workshop's
// downloads without fetching gigabytes again (src-tauri/src/translate/models.rs):
//
//   node scripts/serve-models.mjs <folder with the .gguf files> [MB per second]
//   FLIPFILE_MODELS_URL=http://127.0.0.1:8790 npm run tauri dev
//
// Only debug builds read FLIPFILE_MODELS_URL. Ranges work as on Hugging Face, so a paused
// download can be resumed.

import { createReadStream, statSync } from "node:fs";
import { createServer } from "node:http";
import { basename, join } from "node:path";
import { setTimeout as wait } from "node:timers/promises";

const [folder, speed = "200"] = process.argv.slice(2);
if (!folder) {
  console.error("usage: node scripts/serve-models.mjs <folder> [MB per second]");
  process.exit(1);
}
const PORT = 8790;
const CHUNK = 1 << 20;

createServer(async (req, res) => {
  const name = basename(decodeURIComponent(req.url ?? ""));
  let size;
  try {
    if (!name.endsWith(".gguf")) throw new Error("not a model");
    size = statSync(join(folder, name)).size;
  } catch {
    res.writeHead(404).end();
    return;
  }
  const from = Number(/^bytes=(\d+)-$/.exec(req.headers.range ?? "")?.[1] ?? 0);
  if (from >= size) {
    res.writeHead(416).end();
    return;
  }
  const headers = { "Content-Length": size - from };
  if (from > 0) headers["Content-Range"] = `bytes ${from}-${size - 1}/${size}`;
  res.writeHead(from > 0 ? 206 : 200, headers);
  const file = createReadStream(join(folder, name), { start: from, highWaterMark: CHUNK });
  res.on("close", () => file.destroy());
  try {
    for await (const chunk of file) {
      if (!res.write(chunk)) await new Promise((go) => res.once("drain", go).once("close", go));
      if (res.destroyed) return;
      await wait(chunk.length / (Number(speed) * 1000));
    }
    res.end();
  } catch {
    res.destroy();
  }
}).listen(PORT, "127.0.0.1", () => console.log(`Models from ${folder} on http://127.0.0.1:${PORT} at ${speed} MB/s`));
