import { spawnSync } from "node:child_process";
import fs from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const rootDir = path.resolve(__dirname, "..");
const require = createRequire(import.meta.url);

function resolveTailwindCli() {
  const pkgPath = require.resolve("@tailwindcss/cli/package.json");
  const pkg = JSON.parse(fs.readFileSync(pkgPath, "utf8"));
  const binRel = typeof pkg.bin === "string" ? pkg.bin : pkg.bin["tailwindcss"];
  return path.resolve(path.dirname(pkgPath), binRel);
}

const inputCss = path.join(rootDir, "src", "styles", "global.css");
const outputCss = path.join(rootDir, "public", "styles.css");
fs.mkdirSync(path.dirname(outputCss), { recursive: true });

const tailwindCli = resolveTailwindCli();

console.log("[build] Compiling minified Tailwind CSS v4...");
const cssBuild = spawnSync(
  process.execPath,
  [tailwindCli, "-i", inputCss, "-o", outputCss, "--minify"],
  {
    cwd: rootDir,
    stdio: "inherit",
  }
);

if (cssBuild.status !== 0) {
  process.exit(cssBuild.status ?? 1);
}

console.log("[build] Running trunk build --release...");
const trunkBuild = spawnSync("trunk", ["build", "--release"], {
  cwd: rootDir,
  stdio: "inherit",
});

process.exit(trunkBuild.status ?? 0);
