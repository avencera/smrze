import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import * as fs from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const npmDir = dirname(dirname(fileURLToPath(import.meta.url)));
const root = dirname(npmDir);
const cargo = join(root, "Cargo.toml");
const marker = join(npmDir, ".prepared.json");
const windows = process.platform === "win32";
const targets = [
  { triple: "aarch64-apple-darwin", pkg: "darwin-arm64", magic: "cffaedfe" },
  {
    triple: "x86_64-unknown-linux-gnu",
    pkg: "linux-x64-gnu",
    magic: "7f454c46",
  },
  { triple: "x86_64-pc-windows-msvc", pkg: "win32-x64-msvc", magic: "4d5a" },
].map((t) => ({
  ...t,
  name: "@smrze/" + t.pkg,
  bin: t.pkg.startsWith("win32") ? "smrze.exe" : "smrze",
  ext: t.pkg.startsWith("win32") ? "zip" : "tar.gz",
}));
const host = targets.find(
  (t) =>
    t.pkg.split("-").slice(0, 2).join("-") ===
    process.platform + "-" + process.arch,
);
const packages = [...targets, { pkg: "smrze", name: "smrze" }];
const dir = (t) => join(npmDir, "packages", t.pkg);
const manifest = (t) => join(dir(t), "package.json");
const read = (file) => fs.readFileSync(file, "utf8");
const json = (file) => JSON.parse(read(file));
const write = (file, data) =>
  fs.writeFileSync(file, JSON.stringify(data, null, 2) + "\n");
const sha = (file) =>
  createHash("sha256").update(fs.readFileSync(file)).digest("hex");

function invoke(cmd, args, cwd) {
  const options = { cwd, encoding: "utf8", maxBuffer: 8 * 1024 * 1024 };
  // windows npm and npx launch through cmd.exe
  if (windows && (/^(npm|npx)$/.test(cmd) || cmd.endsWith(".cmd"))) {
    const quote = (s) => {
      assert(!/["%\r\n]/.test(s), "invalid cmd.exe argument");
      return `"${s}"`;
    };
    const command = cmd.endsWith(".cmd") ? quote(cmd) : cmd;
    return spawnSync([command, ...args.map(quote)].join(" "), [], {
      ...options,
      shell: true,
    });
  }
  return spawnSync(cmd, args, options);
}

function run(cmd, args, cwd = root) {
  const result = invoke(cmd, args, cwd);
  if (result.error) throw result.error;
  if (result.status !== 0)
    throw Error(
      `${cmd} ${args.join(" ")} failed\n${result.stderr}${result.stdout}`,
    );
  return result.stdout.trim();
}

function temporary(fn) {
  const temp = fs.mkdtempSync(join(tmpdir(), "smrze-"));
  try {
    return fn(temp);
  } finally {
    fs.rmSync(temp, { recursive: true, force: true });
  }
}

function version(value) {
  assert(
    /^(?:0|[1-9]\d*)(?:\.(?:0|[1-9]\d*)){2}(?:-(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*))*)?$/.test(
      value,
    ),
    "expected X.Y.Z or X.Y.Z-prerelease",
  );
  return value;
}

function syncVersions(tag, update) {
  const text = read(cargo);
  const field =
    /(^\[package\][^\n]*\n(?:^(?!\[|version\s*=).*\n)*?version\s*=\s*")([^"]+)(")/m;
  const match = text.match(field);
  assert(match, "missing [package] version in Cargo.toml");
  const v = version(update ?? match[2]);
  if (tag !== undefined)
    assert(
      tag === "v" + v,
      `Cargo.toml is ${v}, expected tag v${v}, got ${tag}`,
    );
  const pins = Object.fromEntries(targets.map((t) => [t.name, v]));
  for (const t of packages) {
    const data = json(manifest(t));
    assert.equal(data.name, t.name);
    if (update) {
      data.version = v;
      if (t.pkg === "smrze") data.optionalDependencies = pins;
      write(manifest(t), data);
    } else {
      assert(
        data.version === v,
        `Cargo.toml is ${v}, ${t.name} is ${data.version}`,
      );
      if (t.pkg === "smrze") assert.deepEqual(data.optionalDependencies, pins);
    }
  }
  if (update) {
    fs.writeFileSync(
      cargo,
      text.replace(field, (_, prefix, old, suffix) => prefix + v + suffix),
    );
    if (fs.existsSync(join(root, "Cargo.lock")))
      run("cargo", ["update", "--workspace", "--offline"]);
  }
  return v;
}

function stage(t, from, v) {
  const source = join(from, t.bin);
  const header = Buffer.alloc(t.magic.length / 2);
  const fd = fs.openSync(source, "r");
  try {
    fs.readSync(fd, header);
  } finally {
    fs.closeSync(fd);
  }
  assert(
    header.toString("hex") === t.magic,
    "wrong executable format for " + t.triple,
  );
  const dest = join(dir(t), t.bin);
  fs.copyFileSync(source, dest);
  if (!windows) fs.chmodSync(dest, 0o755);
  if (t === host) assert.equal(run(dest, ["--version"]), "smrze " + v);
  for (const p of [t, { pkg: "smrze" }])
    fs.copyFileSync(join(root, "LICENSE"), join(dir(p), "LICENSE"));
}

function snapshot(v) {
  return {
    version: v,
    binaries: Object.fromEntries(
      targets.map((t) => [t.name, sha(join(dir(t), t.bin))]),
    ),
  };
}

function prepare(tag) {
  const v = syncVersions(tag);
  fs.rmSync(marker, { force: true });
  temporary((temp) => {
    for (const t of targets) {
      const archive = `smrze-${tag}-${t.triple}.${t.ext}`;
      const work = join(temp, t.pkg);
      fs.mkdirSync(work);
      run(
        "gh",
        [
          "release",
          "download",
          tag,
          "--repo",
          "avencera/smrze",
          "-p",
          archive,
          "-p",
          archive + ".sha256",
        ],
        work,
      );
      const file = join(work, archive);
      assert.equal(
        sha(file),
        read(file + ".sha256")
          .trim()
          .split(/\s+/)[0],
      );
      if (t.ext === "zip" && !windows)
        run("unzip", ["-q", archive, t.bin], work);
      else run("tar", ["-xf", archive, t.bin], work);
      stage(t, work, v);
    }
  });
  write(marker, snapshot(v));
}

function smoke() {
  assert(host, "unsupported host");
  const v = syncVersions();
  temporary((temp) => {
    write(join(temp, "package.json"), { name: "smoke-test", private: true });
    const tarballs = [packages.at(-1), host].map((t) =>
      join(
        temp,
        run("npm", ["pack", "--silent", "--ignore-scripts", dir(t)], temp),
      ),
    );
    const prefix = join(temp, "global");
    const install = [
      "install",
      "--offline",
      "--no-audit",
      "--no-fund",
      "--ignore-scripts",
    ];
    run("npm", [...install, ...tarballs], temp);
    run("npm", [...install, "--global", "--prefix", prefix, ...tarballs], temp);
    const globalBin = windows
      ? join(prefix, "smrze.cmd")
      : join(prefix, "bin", "smrze");
    for (const [cmd, ...args] of [
      ["npx", "--offline", "--no-install", "smrze"],
      [globalBin],
    ]) {
      assert.equal(run(cmd, [...args, "--version"], temp), "smrze " + v);
      assert.match(run(cmd, [...args, "--help"], temp), /usage:/i);
    }
    const isolated = join(temp, "shim");
    fs.copyFileSync(
      join(temp, "node_modules", "smrze", "bin", "smrze"),
      isolated,
    );
    fs.rmSync(join(temp, "node_modules", host.name), {
      recursive: true,
      force: true,
    });
    const missing = invoke(process.execPath, [isolated, "--version"], temp);
    assert.equal(missing.status, 1);
    assert(
      missing.stderr.includes("missing optional package " + host.name),
      missing.stderr,
    );
  });
}

function publish() {
  const v = syncVersions();
  assert.deepEqual(
    json(marker),
    snapshot(v),
    "run prepare again before publishing",
  );
  const tag = v.includes("-")
    ? ["--tag", v.split("-")[1].split(".")[0] === "rc" ? "rc" : "next"]
    : [];
  for (const t of packages) {
    const spec = t.name + "@" + v;
    const view = invoke("npm", ["view", spec, "version", "--json"], dir(t));
    if (view.status === 0) {
      assert.equal(JSON.parse(view.stdout), v);
      console.log("Already published " + spec);
      continue;
    }
    if (!/\bE404\b/.test(view.stderr + view.stdout))
      throw view.error ?? Error(view.stderr);
    console.log(run("npm", ["publish", "--access", "public", ...tag], dir(t)));
  }
}

try {
  const [command, ...args] = process.argv.slice(2);
  const [arg, from] = args;
  switch (command + ":" + args.length) {
    case "version:1":
      syncVersions(undefined, version(arg));
      break;
    case "check-versions:0":
    case "check-versions:1":
      console.log(syncVersions(arg));
      break;
    case "stage:2": {
      const t = targets.find((t) => t.triple === arg);
      assert(t, "unknown release target " + arg);
      stage(t, resolve(from), syncVersions());
      break;
    }
    case "prepare:1":
      prepare(arg);
      break;
    case "smoke:0":
      smoke();
      break;
    case "publish:0":
      publish();
      break;
    default:
      throw Error(
        "expected version X.Y.Z | check-versions [vX.Y.Z] | stage <target> <bin-dir> | prepare vX.Y.Z | smoke | publish",
      );
  }
} catch (error) {
  console.error("smrze npm: " + error.message);
  process.exitCode = 1;
}
