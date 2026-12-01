import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const rootDir = path.resolve(__dirname, "..");
const require = createRequire(import.meta.url);

function loadEnvFile(filePath) {
  const result = {};
  if (!fs.existsSync(filePath)) {
    return result;
  }

  const lines = fs.readFileSync(filePath, "utf8").split(/\r?\n/);
  for (const rawLine of lines) {
    const line = rawLine.trim();
    if (!line || line.startsWith("#")) {
      continue;
    }
    const eqIndex = line.indexOf("=");
    if (eqIndex === -1) {
      continue;
    }
    const key = line.slice(0, eqIndex).trim();
    let value = line.slice(eqIndex + 1).trim();
    if (
      (value.startsWith('"') && value.endsWith('"')) ||
      (value.startsWith("'") && value.endsWith("'"))
    ) {
      value = value.slice(1, -1);
    }
    if (key) {
      result[key] = value;
    }
  }
  return result;
}

function resolveTailwindCli() {
  const pkgPath = require.resolve("@tailwindcss/cli/package.json");
  const pkg = JSON.parse(fs.readFileSync(pkgPath, "utf8"));
  const binRel = typeof pkg.bin === "string" ? pkg.bin : pkg.bin["tailwindcss"];
  return path.resolve(path.dirname(pkgPath), binRel);
}

const fileEnv = loadEnvFile(path.join(rootDir, ".env"));
const env = { ...fileEnv, ...process.env };
const port = process.env.PORT || fileEnv.PORT || "5000";
env.PORT = port;

const inputCss = path.join(rootDir, "src", "styles", "global.css");
const outputCss = path.join(rootDir, "public", "styles.css");
fs.mkdirSync(path.dirname(outputCss), { recursive: true });

const tailwindCli = resolveTailwindCli();

console.log("[dev] Building initial Tailwind CSS v4 bundle...");
const initialCss = spawnSync(process.execPath, [tailwindCli, "-i", inputCss, "-o", outputCss], {
  cwd: rootDir,
  stdio: "inherit",
  env,
});

if (initialCss.status !== 0) {
  process.exit(initialCss.status ?? 1);
}

console.log(`[dev] Starting Tailwind watcher & Trunk server on http://0.0.0.0:${port}`);

const tailwindWatcher = spawn(
  process.execPath,
  [tailwindCli, "-i", inputCss, "-o", outputCss, "--watch"],
  {
    cwd: rootDir,
    stdio: "inherit",
    env,
  }
);

const trunkServer = spawn("trunk", ["serve", "--address", "0.0.0.0", "--port", String(port)], {
  cwd: rootDir,
  stdio: "inherit",
  env,
});

let shuttingDown = false;
function shutdown(code = 0) {
  if (shuttingDown) {
    return;
  }
  shuttingDown = true;
  if (!tailwindWatcher.killed) {
    tailwindWatcher.kill();
  }
  if (!trunkServer.killed) {
    trunkServer.kill();
  }
  process.exit(code);
}

process.on("SIGINT", () => shutdown(0));
process.on("SIGTERM", () => shutdown(0));

trunkServer.on("exit", (code) => {
  shutdown(code ?? 0);
});

tailwindWatcher.on("exit", (code) => {
  if (!shuttingDown && code !== 0) {
    shutdown(code ?? 1);
  }
});
