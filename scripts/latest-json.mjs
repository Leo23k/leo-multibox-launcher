// Tạo latest.json cho Tauri updater từ bộ cài NSIS và file .sig.
// node scripts/latest-json.mjs <setup.exe> <asset-name> [notes]
import { readFileSync, writeFileSync } from "node:fs";
const [, , exe, asset, notes = ""] = process.argv;
const conf = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
const v = conf.version;
const out = {
  version: v,
  notes,
  pub_date: new Date().toISOString(),
  platforms: {
    "windows-x86_64": {
      signature: readFileSync(`${exe}.sig`, "utf8").trim(),
      url: `https://github.com/Leo23k/leo-multibox-launcher/releases/download/v${v}/${asset}`,
    },
  },
};
writeFileSync("latest.json", JSON.stringify(out, null, 2));
console.log("latest.json for", v);
