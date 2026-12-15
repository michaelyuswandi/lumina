import fs from "node:fs";
import path from "node:path";

const ignoredDirs = new Set(["node_modules", "dist", "target", ".git"]);
const bad = [];

function walk(dir) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (ignoredDirs.has(entry.name)) continue;
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      walk(full);
    } else if (/\.(rs|ts|svelte|css)$/.test(entry.name)) {
      const count = fs.readFileSync(full, "utf8").split("\n").length;
      if (count > 300) bad.push(`${full}: ${count}`);
    }
  }
}

walk(".");
if (bad.length > 0) {
  console.error(`Over 300 lines:\n${bad.join("\n")}`);
  process.exit(1);
}
console.log("All source files <= 300 lines.");
