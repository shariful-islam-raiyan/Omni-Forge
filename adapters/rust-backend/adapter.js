#!/usr/bin/env node
/**
 * OmniForge rust-backend adapter.
 *
 * Structurally identical to go-backend/node-backend/typescript-backend's
 * adapter.js (same wire protocol, same path-safety checks, same input
 * merging), but the component's source is real Rust, genuinely compiled by
 * a real `rustc` into a real, standalone native executable -- not run
 * through an interpreter at all. `validate` runs `rustc --emit=metadata`
 * (a real type/borrow-check that writes no runnable binary) to a discarded
 * temp directory. `compile` builds the real executable into this build's
 * `app/` output and then runs it directly. See
 * docs/decisions/0017-rust-backend-adapter.md.
 *
 * Uses only Node's built-in modules for its own logic.
 */
"use strict";

const fs = require("fs");
const path = require("path");
const os = require("os");
const cp = require("child_process");

const PROTOCOL_VERSION = "omniforge.dev/adapter-protocol/v1";
const BACKEND_APP_SCHEMA = "omniforge.dev/backend-app/v1";
const ADAPTER_ID = "rust-backend";
const ADAPTER_VERSION = "0.1.0";

function log(message) {
  process.stderr.write(String(message) + "\n");
}

function diagnostic(code, message, severity, extra) {
  const entry = { code, severity: severity || "error", message };
  if (extra) {
    for (const key of Object.keys(extra)) {
      if (extra[key] !== null && extra[key] !== undefined) {
        entry[key] = extra[key];
      }
    }
  }
  return entry;
}

function respond(requestId, status, diagnostics, artifacts) {
  const payload = {
    protocol: PROTOCOL_VERSION,
    request_id: requestId,
    status,
    diagnostics: diagnostics || [],
    artifacts: artifacts || [],
  };
  process.stdout.write(JSON.stringify(payload) + "\n");
}

function stripVerbatimPrefix(p) {
  if (process.platform !== "win32" || typeof p !== "string") {
    return p;
  }
  if (p.startsWith("\\\\?\\UNC\\")) {
    return "\\\\" + p.slice("\\\\?\\UNC\\".length);
  }
  if (p.startsWith("\\\\?\\")) {
    return p.slice("\\\\?\\".length);
  }
  return p;
}

function isWithin(p, root) {
  let pr;
  let rr;
  try {
    pr = fs.realpathSync.native(p);
    rr = fs.realpathSync.native(root);
  } catch {
    return false;
  }
  const rel = path.relative(rr, pr);
  return rel === "" || (!rel.startsWith("..") && !path.isAbsolute(rel));
}

function hasError(diagnostics) {
  return diagnostics.some((d) => d.severity === "error");
}

function validateComponents(components, projectRoot) {
  const diagnostics = [];
  const safe = [];
  for (const component of components) {
    const name = component.name || "<unknown>";
    const sourcePath = component.source_path;
    if (!sourcePath) {
      diagnostics.push(
        diagnostic("E-RUSTADAPTER-MISSING-SOURCE", `component '${name}' has no resolved source path`, "error", { component: name })
      );
      continue;
    }
    if (!isWithin(sourcePath, projectRoot)) {
      diagnostics.push(
        diagnostic(
          "E-RUSTADAPTER-UNSAFE-PATH",
          `component '${name}' source path '${sourcePath}' resolves outside the project root`,
          "error",
          { component: name }
        )
      );
      continue;
    }
    let isFile = false;
    try {
      isFile = fs.statSync(sourcePath).isFile();
    } catch {
      isFile = false;
    }
    if (!isFile) {
      diagnostics.push(
        diagnostic("E-RUSTADAPTER-SOURCE-MISSING", `component '${name}' source file '${sourcePath}' does not exist`, "error", {
          component: name,
          file: sourcePath,
        })
      );
      continue;
    }
    if (!sourcePath.toLowerCase().endsWith(".rs")) {
      diagnostics.push(
        diagnostic("E-RUSTADAPTER-NOT-RUST-SOURCE", `component '${name}' source '${sourcePath}' is not a .rs file`, "error", {
          component: name,
          file: sourcePath,
        })
      );
      continue;
    }
    safe.push(component);
  }
  return { safe, diagnostics };
}

function readEntry(entryPath, projectRoot) {
  if (!entryPath) {
    return { service: null, inputs: {}, diagnostics: [] };
  }
  if (!isWithin(entryPath, projectRoot)) {
    return {
      service: null,
      inputs: {},
      diagnostics: [diagnostic("E-RUSTADAPTER-UNSAFE-PATH", `entry file '${entryPath}' resolves outside the project root`, "error", { file: entryPath })],
    };
  }
  let isFile = false;
  try {
    isFile = fs.statSync(entryPath).isFile();
  } catch {
    isFile = false;
  }
  if (!isFile) {
    return {
      service: null,
      inputs: {},
      diagnostics: [diagnostic("E-RUSTADAPTER-ENTRY-MISSING", `entry file '${entryPath}' does not exist`, "error", { file: entryPath })],
    };
  }
  let doc;
  try {
    doc = JSON.parse(fs.readFileSync(entryPath, "utf8"));
  } catch (e) {
    return {
      service: null,
      inputs: {},
      diagnostics: [diagnostic("E-RUSTADAPTER-ENTRY-INVALID", `could not read/parse entry file '${entryPath}': ${e.message}`, "error", { file: entryPath })],
    };
  }
  if (doc.schema !== BACKEND_APP_SCHEMA) {
    return {
      service: null,
      inputs: {},
      diagnostics: [
        diagnostic(
          "E-RUSTADAPTER-ENTRY-SCHEMA-VERSION",
          `unsupported backend app manifest schema '${doc.schema}', expected '${BACKEND_APP_SCHEMA}'`,
          "error",
          { file: entryPath }
        ),
      ],
    };
  }
  return { service: doc.service || null, inputs: doc.inputs || {}, diagnostics: [] };
}

function mergeInputs(iface, entryInputs, componentName) {
  const declared = (iface && iface.inputs) || {};
  const merged = {};
  const diagnostics = [];
  for (const inputName of Object.keys(declared)) {
    const spec = declared[inputName];
    if (spec.default !== null && spec.default !== undefined) {
      merged[inputName] = spec.default;
    }
  }
  for (const inputName of Object.keys(entryInputs)) {
    if (!(inputName in declared)) {
      diagnostics.push(
        diagnostic("W-RUSTADAPTER-UNKNOWN-INPUT", `input '${inputName}' is not declared on component '${componentName}'`, "warning", {
          component: componentName,
        })
      );
      continue;
    }
    merged[inputName] = entryInputs[inputName];
  }
  for (const inputName of Object.keys(declared)) {
    const spec = declared[inputName];
    if (spec.required && !(inputName in merged)) {
      diagnostics.push(
        diagnostic(
          "E-RUSTADAPTER-MISSING-INPUT",
          `required input '${inputName}' for component '${componentName}' was not provided and has no default`,
          "error",
          { component: componentName }
        )
      );
    }
  }
  return { merged, diagnostics };
}

function exeName(baseName) {
  return process.platform === "win32" ? `${baseName}.exe` : baseName;
}

/** Runs a real `rustc --emit=metadata` type/borrow-check only -- writes no
 * runnable binary, honoring the `validate()` "must not write any lasting
 * files" contract the same way go-backend's discarded temp build and
 * typescript-backend's `tsc --noEmit` do. Returns {diagnostics}. */
function runRustcCheck(sourcePath, tempDir, timeoutMs, componentName) {
  const metadataPath = path.join(tempDir, "check.rmeta");
  let result;
  try {
    result = cp.spawnSync(
      "rustc",
      ["--edition", "2021", "--crate-type", "bin", "--emit=metadata", "-o", stripVerbatimPrefix(metadataPath), stripVerbatimPrefix(sourcePath)],
      { timeout: timeoutMs, encoding: "utf8", maxBuffer: 16 * 1024 * 1024 }
    );
  } catch (e) {
    return [diagnostic("E-RUSTADAPTER-BUILD-FAILED", `failed to start rustc: ${e.message}`, "error", { component: componentName })];
  }
  if ((result.error && result.error.code === "ETIMEDOUT") || result.signal) {
    return [diagnostic("E-RUSTADAPTER-BUILD-TIMEOUT", `rustc did not finish checking '${sourcePath}' in time`, "error", { component: componentName })];
  }
  if (result.error) {
    return [diagnostic("E-RUSTADAPTER-BUILD-FAILED", `failed to start rustc: ${result.error.message}`, "error", { component: componentName })];
  }
  if (result.status !== 0) {
    const tail = ((result.stdout || "") + (result.stderr || "")).slice(-4000);
    return [
      diagnostic("E-RUSTADAPTER-BUILD-FAILED", `rustc reported compile errors for '${sourcePath}'`, "error", {
        component: componentName,
        explanation: tail || null,
      }),
    ];
  }
  return [];
}

/** Runs the real `rustc -O -o <outBinary> <sourcePath>` to produce a real
 * native executable. */
function runRustcBuild(sourcePath, outBinary, timeoutMs, componentName) {
  let result;
  try {
    result = cp.spawnSync(
      "rustc",
      ["--edition", "2021", "-O", "-o", stripVerbatimPrefix(outBinary), stripVerbatimPrefix(sourcePath)],
      { timeout: timeoutMs, encoding: "utf8", maxBuffer: 16 * 1024 * 1024 }
    );
  } catch (e) {
    return [diagnostic("E-RUSTADAPTER-BUILD-FAILED", `failed to start rustc: ${e.message}`, "error", { component: componentName })];
  }
  if ((result.error && result.error.code === "ETIMEDOUT") || result.signal) {
    return [diagnostic("E-RUSTADAPTER-BUILD-TIMEOUT", `rustc did not finish compiling '${sourcePath}' in time`, "error", { component: componentName })];
  }
  if (result.error) {
    return [diagnostic("E-RUSTADAPTER-BUILD-FAILED", `failed to start rustc: ${result.error.message}`, "error", { component: componentName })];
  }
  if (result.status !== 0) {
    const tail = ((result.stdout || "") + (result.stderr || "")).slice(-4000);
    return [
      diagnostic("E-RUSTADAPTER-BUILD-FAILED", `rustc reported compile errors for '${sourcePath}'`, "error", {
        component: componentName,
        explanation: tail || null,
      }),
    ];
  }
  if (!fs.existsSync(outBinary)) {
    return [diagnostic("E-RUSTADAPTER-BUILD-FAILED", `rustc exited successfully but did not produce '${outBinary}'`, "error", { component: componentName })];
  }
  return [];
}

function runBackendBinary(binaryPath, configPath, projectRoot, timeoutS, componentName) {
  const timeoutMs = Math.round(Math.max(1000, timeoutS * 1000));
  let result;
  try {
    result = cp.spawnSync(stripVerbatimPrefix(binaryPath), [stripVerbatimPrefix(configPath)], {
      cwd: stripVerbatimPrefix(projectRoot),
      timeout: timeoutMs,
      encoding: "utf8",
      maxBuffer: 16 * 1024 * 1024,
    });
  } catch (e) {
    return { stdoutText: null, diagnostics: [diagnostic("E-RUSTADAPTER-EXECUTION-FAILED", `failed to start compiled binary '${binaryPath}': ${e.message}`, "error", { component: componentName })] };
  }
  if ((result.error && result.error.code === "ETIMEDOUT") || result.signal) {
    return {
      stdoutText: null,
      diagnostics: [diagnostic("E-RUSTADAPTER-EXECUTION-TIMEOUT", `compiled binary '${binaryPath}' did not finish within ${timeoutS.toFixed(1)}s`, "error", { component: componentName })],
    };
  }
  if (result.error) {
    return { stdoutText: null, diagnostics: [diagnostic("E-RUSTADAPTER-EXECUTION-FAILED", `failed to start compiled binary '${binaryPath}': ${result.error.message}`, "error", { component: componentName })] };
  }
  if (result.status !== 0) {
    const tail = (result.stderr || "").slice(-2000);
    return {
      stdoutText: null,
      diagnostics: [
        diagnostic("E-RUSTADAPTER-EXECUTION-FAILED", `compiled binary '${binaryPath}' exited with status ${result.status}`, "error", {
          component: componentName,
          explanation: tail || null,
        }),
      ],
    };
  }
  return { stdoutText: result.stdout || "", diagnostics: [] };
}

function writeArtifacts(outputDir, sourcePath, binaryPath, mergedInputs, stdoutText, componentName) {
  const artifacts = [];
  const binBasename = path.basename(binaryPath);
  const appDir = path.join(outputDir, "app");
  fs.mkdirSync(appDir, { recursive: true });
  fs.copyFileSync(binaryPath, path.join(appDir, binBasename));
  if (process.platform !== "win32") {
    fs.chmodSync(path.join(appDir, binBasename), 0o755);
  }
  artifacts.push(`app/${binBasename}`);

  fs.copyFileSync(sourcePath, path.join(outputDir, "source.rs"));
  artifacts.push("source.rs");

  fs.writeFileSync(path.join(outputDir, "run-config.json"), JSON.stringify(mergedInputs, Object.keys(mergedInputs).sort(), 2), "utf8");
  artifacts.push("run-config.json");

  fs.writeFileSync(path.join(outputDir, "output.txt"), stdoutText, "utf8");
  artifacts.push("output.txt");

  fs.writeFileSync(
    path.join(outputDir, "run.sh"),
    '#!/bin/sh\nDIR="$(cd "$(dirname "$0")" && pwd)"\n' + `exec "$DIR/app/${binBasename}" "$DIR/run-config.json"\n`,
    { encoding: "utf8" }
  );
  artifacts.push("run.sh");

  fs.writeFileSync(path.join(outputDir, "run.bat"), `@echo off\r\n"%~dp0app\\${binBasename}" "%~dp0run-config.json"\r\n`, { encoding: "utf8" });
  artifacts.push("run.bat");

  const manifest = {
    schema: "omniforge.dev/backend-build-manifest/v1",
    adapter: { id: ADAPTER_ID, version: ADAPTER_VERSION },
    component: componentName,
    artifacts: [...artifacts, "build-manifest.json"].sort(),
  };
  fs.writeFileSync(path.join(outputDir, "build-manifest.json"), JSON.stringify(manifest, null, 2), "utf8");
  artifacts.push("build-manifest.json");

  return artifacts;
}

function handle(request) {
  const requestId = request.request_id || "unknown";

  if (request.protocol !== PROTOCOL_VERSION) {
    respond(requestId, "error", [diagnostic("E-RUSTADAPTER-PROTOCOL-VERSION", `unsupported protocol '${request.protocol}', expected '${PROTOCOL_VERSION}'`)]);
    return;
  }

  const operation = request.operation;
  if (operation !== "validate" && operation !== "compile") {
    respond(requestId, "error", [
      diagnostic("E-RUSTADAPTER-UNSUPPORTED-OPERATION", `operation '${operation}' is not supported by the ${ADAPTER_ID} adapter`, "error", {
        suggestion: "supported operations: validate, compile",
      }),
    ]);
    return;
  }

  const projectRoot = request.project_root || ".";
  const outputDir = request.output_dir || ".";
  const entryPath = request.entry_path;
  const components = (request.config && request.config.components) || [];

  if (components.length === 0) {
    respond(requestId, "error", [diagnostic("E-RUSTADAPTER-NO-COMPONENTS", "no components were provided to build for the 'backend' target")]);
    return;
  }

  const { safe: safeComponents, diagnostics } = validateComponents(components, projectRoot);
  if (safeComponents.length === 0) {
    respond(requestId, "error", diagnostics);
    return;
  }

  if (!isWithin(outputDir, projectRoot)) {
    diagnostics.push(diagnostic("E-RUSTADAPTER-UNSAFE-PATH", `output directory '${outputDir}' resolves outside the project root`));
    respond(requestId, "error", diagnostics);
    return;
  }

  const entryResult = readEntry(entryPath, projectRoot);
  diagnostics.push(...entryResult.diagnostics);
  if (hasError(entryResult.diagnostics)) {
    respond(requestId, "error", diagnostics);
    return;
  }

  let primary;
  if (entryResult.service) {
    primary = safeComponents.find((c) => c.name === entryResult.service);
    if (!primary) {
      diagnostics.push(diagnostic("E-RUSTADAPTER-SERVICE-NOT-FOUND", `entry file names service '${entryResult.service}', which was not resolved for this build`));
      respond(requestId, "error", diagnostics);
      return;
    }
  } else {
    primary = safeComponents[safeComponents.length - 1];
  }

  const mergeResult = mergeInputs(primary.interface, entryResult.inputs, primary.name);
  diagnostics.push(...mergeResult.diagnostics);
  if (hasError(mergeResult.diagnostics)) {
    respond(requestId, "error", diagnostics);
    return;
  }

  const totalBudgetS = Math.max(5.0, (request.timeout_ms || 60000) / 1000.0 - 2.0);
  const buildTimeoutMs = Math.round(Math.max(5000, totalBudgetS * 1000 * 0.85));
  const runTimeoutS = Math.max(1.0, totalBudgetS * 0.15);

  if (operation === "validate") {
    const tempDir = fs.mkdtempSync(path.join(os.tmpdir(), "omniforge-rust-"));
    const checkDiags = runRustcCheck(primary.source_path, tempDir, buildTimeoutMs, primary.name);
    fs.rmSync(tempDir, { recursive: true, force: true });
    diagnostics.push(...checkDiags);
    respond(requestId, hasError(checkDiags) ? "error" : "ok", diagnostics);
    return;
  }

  try {
    fs.mkdirSync(outputDir, { recursive: true });
  } catch (e) {
    diagnostics.push(diagnostic("E-RUSTADAPTER-WRITE-FAILED", `could not create output directory: ${e.message}`));
    respond(requestId, "error", diagnostics);
    return;
  }

  const buildDir = fs.mkdtempSync(path.join(os.tmpdir(), "omniforge-rust-"));
  const binaryPath = path.join(buildDir, exeName(path.basename(primary.source_path, ".rs")));
  const buildDiags = runRustcBuild(primary.source_path, binaryPath, buildTimeoutMs, primary.name);
  diagnostics.push(...buildDiags);
  if (hasError(buildDiags)) {
    fs.rmSync(buildDir, { recursive: true, force: true });
    respond(requestId, "error", diagnostics);
    return;
  }

  const configPath = path.join(outputDir, "run-config.json");
  try {
    fs.writeFileSync(configPath, JSON.stringify(mergeResult.merged, Object.keys(mergeResult.merged).sort(), 2), "utf8");
  } catch (e) {
    fs.rmSync(buildDir, { recursive: true, force: true });
    diagnostics.push(diagnostic("E-RUSTADAPTER-WRITE-FAILED", `could not write run-config.json: ${e.message}`));
    respond(requestId, "error", diagnostics);
    return;
  }

  const runResult = runBackendBinary(binaryPath, configPath, projectRoot, runTimeoutS, primary.name);
  diagnostics.push(...runResult.diagnostics);
  if (hasError(runResult.diagnostics)) {
    fs.rmSync(buildDir, { recursive: true, force: true });
    respond(requestId, "error", diagnostics);
    return;
  }

  let artifacts;
  try {
    artifacts = writeArtifacts(outputDir, primary.source_path, binaryPath, mergeResult.merged, runResult.stdoutText, primary.name);
  } catch (e) {
    diagnostics.push(diagnostic("E-RUSTADAPTER-WRITE-FAILED", `could not write build artifacts: ${e.message}`));
    respond(requestId, "error", diagnostics);
    return;
  } finally {
    fs.rmSync(buildDir, { recursive: true, force: true });
  }

  respond(requestId, "ok", diagnostics, artifacts);
}

function main() {
  const chunks = [];
  process.stdin.on("data", (chunk) => chunks.push(chunk));
  process.stdin.on("end", () => {
    const raw = Buffer.concat(chunks).toString("utf8").split("\n", 1)[0];
    if (!raw || !raw.trim()) {
      log("rust-backend adapter: no request received on stdin");
      process.exitCode = 1;
      return;
    }
    let request;
    try {
      request = JSON.parse(raw);
    } catch (e) {
      log(`rust-backend adapter: could not parse request JSON: ${e.message}`);
      process.exitCode = 1;
      return;
    }
    try {
      handle(request);
    } catch (e) {
      log(`rust-backend adapter: unhandled exception: ${e.stack || e.message}`);
      process.exitCode = 1;
    }
  });
}

main();
