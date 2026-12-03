#!/usr/bin/env node
/**
 * OmniForge java-backend adapter.
 *
 * Structurally similar to go-backend/rust-backend's adapter.js (same wire
 * protocol, same path-safety checks, same input merging, same
 * "compile for real, then run the real compiled output directly" shape),
 * but the component's source is real Java: genuinely compiled by a real
 * `javac` into real `.class` bytecode, then genuinely run by a real
 * `java`, not transpiled or simulated. `validate` runs `javac` to a
 * discarded temp directory (real compile-check, writes nothing lasting).
 * `compile` compiles into this build's `app/` output and then runs the
 * resulting class directly with `java -cp app/ <ClassName>`.
 *
 * A real constraint this adapter inherits from `javac` itself, not
 * invented: the component's source file `Foo.java` must declare
 * `public class Foo` -- Java requires the public class name to match its
 * file name. The class name `java -cp` runs is always derived from the
 * source file's own base name.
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
const ADAPTER_ID = "java-backend";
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
        diagnostic("E-JAVAADAPTER-MISSING-SOURCE", `component '${name}' has no resolved source path`, "error", { component: name })
      );
      continue;
    }
    if (!isWithin(sourcePath, projectRoot)) {
      diagnostics.push(
        diagnostic(
          "E-JAVAADAPTER-UNSAFE-PATH",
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
        diagnostic("E-JAVAADAPTER-SOURCE-MISSING", `component '${name}' source file '${sourcePath}' does not exist`, "error", {
          component: name,
          file: sourcePath,
        })
      );
      continue;
    }
    if (!sourcePath.toLowerCase().endsWith(".java")) {
      diagnostics.push(
        diagnostic("E-JAVAADAPTER-NOT-JAVA-SOURCE", `component '${name}' source '${sourcePath}' is not a .java file`, "error", {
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
      diagnostics: [diagnostic("E-JAVAADAPTER-UNSAFE-PATH", `entry file '${entryPath}' resolves outside the project root`, "error", { file: entryPath })],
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
      diagnostics: [diagnostic("E-JAVAADAPTER-ENTRY-MISSING", `entry file '${entryPath}' does not exist`, "error", { file: entryPath })],
    };
  }
  let doc;
  try {
    doc = JSON.parse(fs.readFileSync(entryPath, "utf8"));
  } catch (e) {
    return {
      service: null,
      inputs: {},
      diagnostics: [diagnostic("E-JAVAADAPTER-ENTRY-INVALID", `could not read/parse entry file '${entryPath}': ${e.message}`, "error", { file: entryPath })],
    };
  }
  if (doc.schema !== BACKEND_APP_SCHEMA) {
    return {
      service: null,
      inputs: {},
      diagnostics: [
        diagnostic(
          "E-JAVAADAPTER-ENTRY-SCHEMA-VERSION",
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
        diagnostic("W-JAVAADAPTER-UNKNOWN-INPUT", `input '${inputName}' is not declared on component '${componentName}'`, "warning", {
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
          "E-JAVAADAPTER-MISSING-INPUT",
          `required input '${inputName}' for component '${componentName}' was not provided and has no default`,
          "error",
          { component: componentName }
        )
      );
    }
  }
  return { merged, diagnostics };
}

/** The class name `java -cp <dir> <ClassName>` must run: Java requires a
 * public top-level class's name to match its source file's base name, so
 * this is always derivable without parsing the source. */
function className(sourcePath) {
  return path.basename(sourcePath, ".java");
}

/** Runs the real `javac`. `outDir` is where `.class` files land (already
 * created by the caller). Returns {diagnostics}; non-empty+error means
 * the compile failed -- real `javac` diagnostic output captured as
 * `explanation`. */
function runJavac(sourcePath, outDir, timeoutMs, componentName) {
  let result;
  try {
    result = cp.spawnSync("javac", ["-d", stripVerbatimPrefix(outDir), stripVerbatimPrefix(sourcePath)], {
      timeout: timeoutMs,
      encoding: "utf8",
      maxBuffer: 16 * 1024 * 1024,
    });
  } catch (e) {
    return [diagnostic("E-JAVAADAPTER-COMPILE-FAILED", `failed to start javac: ${e.message}`, "error", { component: componentName })];
  }
  if ((result.error && result.error.code === "ETIMEDOUT") || result.signal) {
    return [diagnostic("E-JAVAADAPTER-COMPILE-TIMEOUT", `javac did not finish compiling '${sourcePath}' in time`, "error", { component: componentName })];
  }
  if (result.error) {
    return [diagnostic("E-JAVAADAPTER-COMPILE-FAILED", `failed to start javac: ${result.error.message}`, "error", { component: componentName })];
  }
  if (result.status !== 0) {
    const tail = ((result.stdout || "") + (result.stderr || "")).slice(-4000);
    return [
      diagnostic("E-JAVAADAPTER-COMPILE-FAILED", `javac reported compile errors for '${sourcePath}'`, "error", {
        component: componentName,
        explanation: tail || null,
      }),
    ];
  }
  const expectedClass = path.join(outDir, `${className(sourcePath)}.class`);
  if (!fs.existsSync(expectedClass)) {
    return [
      diagnostic(
        "E-JAVAADAPTER-COMPILE-FAILED",
        `javac exited successfully but did not produce '${expectedClass}' -- the source file's public class name must match its file name`,
        "error",
        { component: componentName }
      ),
    ];
  }
  return [];
}

function runBackendClass(classDir, mainClass, configPath, projectRoot, timeoutS, componentName) {
  const timeoutMs = Math.round(Math.max(1000, timeoutS * 1000));
  let result;
  try {
    result = cp.spawnSync("java", ["-cp", stripVerbatimPrefix(classDir), mainClass, stripVerbatimPrefix(configPath)], {
      cwd: stripVerbatimPrefix(projectRoot),
      timeout: timeoutMs,
      encoding: "utf8",
      maxBuffer: 16 * 1024 * 1024,
    });
  } catch (e) {
    return { stdoutText: null, diagnostics: [diagnostic("E-JAVAADAPTER-EXECUTION-FAILED", `failed to start 'java -cp ${classDir} ${mainClass}': ${e.message}`, "error", { component: componentName })] };
  }
  if ((result.error && result.error.code === "ETIMEDOUT") || result.signal) {
    return {
      stdoutText: null,
      diagnostics: [diagnostic("E-JAVAADAPTER-EXECUTION-TIMEOUT", `'${mainClass}' did not finish within ${timeoutS.toFixed(1)}s`, "error", { component: componentName })],
    };
  }
  if (result.error) {
    return { stdoutText: null, diagnostics: [diagnostic("E-JAVAADAPTER-EXECUTION-FAILED", `failed to start 'java -cp ${classDir} ${mainClass}': ${result.error.message}`, "error", { component: componentName })] };
  }
  if (result.status !== 0) {
    const tail = (result.stderr || "").slice(-2000);
    return {
      stdoutText: null,
      diagnostics: [
        diagnostic("E-JAVAADAPTER-EXECUTION-FAILED", `'${mainClass}' exited with status ${result.status}`, "error", {
          component: componentName,
          explanation: tail || null,
        }),
      ],
    };
  }
  return { stdoutText: result.stdout || "", diagnostics: [] };
}

function writeArtifacts(outputDir, sourcePath, classDir, mergedInputs, stdoutText, componentName) {
  const artifacts = [];
  const mainClass = className(sourcePath);
  const appDir = path.join(outputDir, "app");
  fs.mkdirSync(appDir, { recursive: true });
  // Copy every .class file javac produced (the main class plus any
  // inner/nested/anonymous classes it compiled alongside it), not just
  // the main one -- a real class using an inner class would otherwise be
  // packaged broken.
  for (const entry of fs.readdirSync(classDir)) {
    if (entry.endsWith(".class")) {
      fs.copyFileSync(path.join(classDir, entry), path.join(appDir, entry));
      artifacts.push(`app/${entry}`);
    }
  }
  artifacts.sort();

  fs.copyFileSync(sourcePath, path.join(outputDir, "source.java"));
  artifacts.push("source.java");

  fs.writeFileSync(path.join(outputDir, "run-config.json"), JSON.stringify(mergedInputs, Object.keys(mergedInputs).sort(), 2), "utf8");
  artifacts.push("run-config.json");

  fs.writeFileSync(path.join(outputDir, "output.txt"), stdoutText, "utf8");
  artifacts.push("output.txt");

  fs.writeFileSync(
    path.join(outputDir, "run.sh"),
    '#!/bin/sh\nDIR="$(cd "$(dirname "$0")" && pwd)"\n' + `exec java -cp "$DIR/app" ${mainClass} "$DIR/run-config.json"\n`,
    { encoding: "utf8" }
  );
  artifacts.push("run.sh");

  fs.writeFileSync(
    path.join(outputDir, "run.bat"),
    `@echo off\r\njava -cp "%~dp0app" ${mainClass} "%~dp0run-config.json"\r\n`,
    { encoding: "utf8" }
  );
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
    respond(requestId, "error", [diagnostic("E-JAVAADAPTER-PROTOCOL-VERSION", `unsupported protocol '${request.protocol}', expected '${PROTOCOL_VERSION}'`)]);
    return;
  }

  const operation = request.operation;
  if (operation !== "validate" && operation !== "compile") {
    respond(requestId, "error", [
      diagnostic("E-JAVAADAPTER-UNSUPPORTED-OPERATION", `operation '${operation}' is not supported by the ${ADAPTER_ID} adapter`, "error", {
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
    respond(requestId, "error", [diagnostic("E-JAVAADAPTER-NO-COMPONENTS", "no components were provided to build for the 'backend' target")]);
    return;
  }

  const { safe: safeComponents, diagnostics } = validateComponents(components, projectRoot);
  if (safeComponents.length === 0) {
    respond(requestId, "error", diagnostics);
    return;
  }

  if (!isWithin(outputDir, projectRoot)) {
    diagnostics.push(diagnostic("E-JAVAADAPTER-UNSAFE-PATH", `output directory '${outputDir}' resolves outside the project root`));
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
      diagnostics.push(diagnostic("E-JAVAADAPTER-SERVICE-NOT-FOUND", `entry file names service '${entryResult.service}', which was not resolved for this build`));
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
  const compileTimeoutMs = Math.round(Math.max(5000, totalBudgetS * 1000 * 0.85));
  const runTimeoutS = Math.max(1.0, totalBudgetS * 0.15);

  if (operation === "validate") {
    const tempDir = fs.mkdtempSync(path.join(os.tmpdir(), "omniforge-java-"));
    const compileDiags = runJavac(primary.source_path, tempDir, compileTimeoutMs, primary.name);
    fs.rmSync(tempDir, { recursive: true, force: true });
    diagnostics.push(...compileDiags);
    respond(requestId, hasError(compileDiags) ? "error" : "ok", diagnostics);
    return;
  }

  try {
    fs.mkdirSync(outputDir, { recursive: true });
  } catch (e) {
    diagnostics.push(diagnostic("E-JAVAADAPTER-WRITE-FAILED", `could not create output directory: ${e.message}`));
    respond(requestId, "error", diagnostics);
    return;
  }

  const buildDir = fs.mkdtempSync(path.join(os.tmpdir(), "omniforge-java-"));
  const compileDiags = runJavac(primary.source_path, buildDir, compileTimeoutMs, primary.name);
  diagnostics.push(...compileDiags);
  if (hasError(compileDiags)) {
    fs.rmSync(buildDir, { recursive: true, force: true });
    respond(requestId, "error", diagnostics);
    return;
  }

  const configPath = path.join(outputDir, "run-config.json");
  try {
    fs.writeFileSync(configPath, JSON.stringify(mergeResult.merged, Object.keys(mergeResult.merged).sort(), 2), "utf8");
  } catch (e) {
    fs.rmSync(buildDir, { recursive: true, force: true });
    diagnostics.push(diagnostic("E-JAVAADAPTER-WRITE-FAILED", `could not write run-config.json: ${e.message}`));
    respond(requestId, "error", diagnostics);
    return;
  }

  const runResult = runBackendClass(buildDir, className(primary.source_path), configPath, projectRoot, runTimeoutS, primary.name);
  diagnostics.push(...runResult.diagnostics);
  if (hasError(runResult.diagnostics)) {
    fs.rmSync(buildDir, { recursive: true, force: true });
    respond(requestId, "error", diagnostics);
    return;
  }

  let artifacts;
  try {
    artifacts = writeArtifacts(outputDir, primary.source_path, buildDir, mergeResult.merged, runResult.stdoutText, primary.name);
  } catch (e) {
    diagnostics.push(diagnostic("E-JAVAADAPTER-WRITE-FAILED", `could not write build artifacts: ${e.message}`));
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
      log("java-backend adapter: no request received on stdin");
      process.exitCode = 1;
      return;
    }
    let request;
    try {
      request = JSON.parse(raw);
    } catch (e) {
      log(`java-backend adapter: could not parse request JSON: ${e.message}`);
      process.exitCode = 1;
      return;
    }
    try {
      handle(request);
    } catch (e) {
      log(`java-backend adapter: unhandled exception: ${e.stack || e.message}`);
      process.exitCode = 1;
    }
  });
}

main();
