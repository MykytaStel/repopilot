#!/usr/bin/env node

const crypto = require("node:crypto");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { spawn } = require("node:child_process");
const { execFile } = require("node:child_process");
const { promisify } = require("node:util");
const readline = require("node:readline");

const execFileAsync = promisify(execFile);
const PAGE_SIZE = 50;
const FILES = 200;
const MARKERS_PER_FILE = 5;

function parseArgs(argv) {
  const options = { binary: null, output: null, profile: null };
  for (let index = 0; index < argv.length; index += 1) {
    if (argv[index] === "--binary") options.binary = argv[++index];
    else if (argv[index] === "--output") options.output = argv[++index];
    else if (argv[index] === "--profile") options.profile = argv[++index];
    else throw new Error(`unknown argument: ${argv[index]}`);
  }
  if (!options.binary) throw new Error("--binary PATH is required");
  options.binary = path.resolve(options.binary);
  if (options.profile && os.platform() !== "darwin") {
    throw new Error("--profile uses macOS sample and is available only on Darwin");
  }
  if (options.profile) options.profile = path.resolve(options.profile);
  return options;
}

function writeCorpus(root) {
  const source = path.join(root, "src");
  fs.mkdirSync(source, { recursive: true });
  for (let index = 0; index < FILES; index += 1) {
    const previous = Math.max(0, index - 1);
    const markers = Array.from(
      { length: MARKERS_PER_FILE },
      (_, marker) => `// TODO: mcp benchmark ${index}-${marker}`,
    ).join("\n");
    fs.writeFileSync(
      path.join(source, `module${index}.ts`),
      `import { value${previous} } from "./module${previous}";\n${markers}\nexport const value${index} = ${index} + value${previous};\n`,
    );
  }
}

function median(values) {
  const sorted = [...values].sort((left, right) => left - right);
  return sorted[Math.floor(sorted.length / 2)];
}

function percentile(values, fraction) {
  const sorted = [...values].sort((left, right) => left - right);
  return sorted[Math.min(sorted.length - 1, Math.floor((sorted.length - 1) * fraction))];
}

function stableJson(value, workspaceRoot) {
  if (typeof value === "string") return JSON.stringify(value.split(workspaceRoot).join("<workspace>"));
  if (Array.isArray(value)) return `[${value.map((item) => stableJson(item, workspaceRoot)).join(",")}]`;
  if (value && typeof value === "object") {
    const entries = Object.keys(value).sort().map((key) => `${JSON.stringify(key)}:${stableJson(value[key], workspaceRoot)}`);
    return `{${entries.join(",")}}`;
  }
  return JSON.stringify(value);
}

function startRssSampler(pid) {
  const state = { peakKb: 0, stopped: false };
  const run = async () => {
    while (!state.stopped) {
      try {
        const { stdout } = await execFileAsync("ps", ["-o", "rss=", "-p", String(pid)]);
        const rssKb = Number(stdout.trim());
        if (Number.isFinite(rssKb)) state.peakKb = Math.max(state.peakKb, rssKb);
      } catch {
        // The server may exit between polling and reading its RSS.
      }
      await new Promise((resolve) => setTimeout(resolve, 25));
    }
  };
  const task = run();
  return { state, task };
}

async function main() {
  const options = parseArgs(process.argv.slice(2));
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "repopilot-mcp-pagination-"));
  const server = spawn(options.binary, ["mcp", "--root", root], { stdio: ["pipe", "pipe", "inherit"] });
  const lines = readline.createInterface({ input: server.stdout });
  let requestId = 0;
  let lineWake;
  let serverError = null;
  let serverExit;
  const serverClosed = new Promise((resolve) => {
    server.once("close", (code, signal) => {
      serverExit = { code, signal };
      if ((code !== 0 || signal) && !serverError) {
        serverError = new Error(`MCP server exited with code ${code ?? "none"}${signal ? ` (${signal})` : ""}`);
      }
      lineWake?.();
      resolve();
    });
  });

  const lineQueue = [];
  lines.on("line", (line) => {
    lineQueue.push(line);
    lineWake?.();
  });
  server.on("error", (error) => { serverError = error; lineWake?.(); });

  async function readLine() {
    while (!lineQueue.length) {
      if (serverError) throw serverError;
      await new Promise((resolve) => { lineWake = resolve; });
      lineWake = null;
    }
    return lineQueue.shift();
  }

  async function request(method, params, timed = false) {
    const id = ++requestId;
    const started = process.hrtime.bigint();
    server.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
    while (true) {
      const line = await readLine();
      const response = JSON.parse(line);
      if (response.id !== id) continue;
      if (response.error) throw new Error(`${method}: ${response.error.message}`);
      const elapsedMs = Number(process.hrtime.bigint() - started) / 1e6;
      return timed ? { result: response.result, elapsedMs, responseBytes: Buffer.byteLength(line) } : response.result;
    }
  }

  let sampler;
  let profiler;
  try {
    writeCorpus(root);
    await request("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "rp30-18-benchmark", version: "1" } });
    server.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
    sampler = startRssSampler(server.pid);
    if (options.profile) {
      const profilerProcess = spawn("sample", [String(server.pid), "8", "10", "-fullPaths", "-file", options.profile], { stdio: "ignore" });
      profiler = new Promise((resolve, reject) => {
        profilerProcess.once("error", reject);
        profilerProcess.once("exit", (code) => code === 0 ? resolve() : reject(new Error(`sample exited ${code}`)));
      });
    }

    const first = await request("tools/call", {
      name: "repopilot_scan",
      arguments: { path: ".", profile: "strict", scope: "full", offset: 0, limit: PAGE_SIZE },
    }, true);
    if (first.result.isError) throw new Error(first.result.content?.[0]?.text || "initial scan failed");
    const handle = first.result.analysisHandle;
    const total = first.result.pagination?.total;
    if (!handle || !Number.isInteger(total) || total < PAGE_SIZE) {
      throw new Error(`expected a paginated scan, received ${JSON.stringify(first.result.pagination)}`);
    }

    const pages = [first];
    const findings = [...(first.result.structuredContent?.findings || [])];
    for (let offset = PAGE_SIZE; offset < total; offset += PAGE_SIZE) {
      const page = await request("tools/call", {
        name: "repopilot_scan",
        arguments: { analysis_handle: handle, offset, limit: PAGE_SIZE },
      }, true);
      if (page.result.isError) throw new Error(page.result.content?.[0]?.text || `page ${offset} failed`);
      if (page.result.pagination?.offset !== offset) throw new Error(`unexpected offset at page ${offset}`);
      pages.push(page);
      findings.push(...(page.result.structuredContent?.findings || []));
    }

    const orderedFindingKeys = findings.map((finding) => stableJson(finding, root));
    const findingKeys = [...orderedFindingKeys].sort();
    const unique = new Set(findingKeys);
    if (findings.length !== total || unique.size !== total) {
      throw new Error(`page coverage mismatch: expected ${total}, received ${findings.length} (${unique.size} unique)`);
    }
    const output = {
      schema_version: 1,
      workload: "200-ts-files-1000-todo-findings-v1",
      host_profile: `${os.platform()}-${os.arch()}`,
      files: FILES,
      markers_per_file: MARKERS_PER_FILE,
      page_size: PAGE_SIZE,
      findings: total,
      pages: pages.length,
      initial_scan_page_ms: Number(first.elapsedMs.toFixed(2)),
      continuation_page_median_ms: Number(median(pages.slice(1).map((page) => page.elapsedMs)).toFixed(2)),
      continuation_page_p95_ms: Number(percentile(pages.slice(1).map((page) => page.elapsedMs), 0.95).toFixed(2)),
      page_response_bytes_median: Math.round(median(pages.map((page) => page.responseBytes))),
      page_response_bytes_total: pages.reduce((sum, page) => sum + page.responseBytes, 0),
      peak_server_rss_kb_sampled: sampler.state.peakKb,
      findings_sha256: crypto.createHash("sha256").update(findingKeys.join("\n")).digest("hex"),
      ordered_findings_sha256: crypto.createHash("sha256").update(orderedFindingKeys.join("\n")).digest("hex"),
    };
    if (options.profile) output.cpu_profile = options.profile;
    const text = `${JSON.stringify(output, null, 2)}\n`;
    if (options.output) fs.writeFileSync(options.output, text);
    process.stdout.write(text);
  } finally {
    let profilerError = null;
    try {
      if (profiler) await profiler;
    } catch (error) {
      profilerError = error;
    }
    if (sampler) {
      sampler.state.stopped = true;
      await sampler.task;
    }
    server.stdin.end();
    await serverClosed;
    lines.close();
    fs.rmSync(root, { recursive: true, force: true });
    if (profilerError) throw profilerError;
    if (serverExit.code !== 0 || serverExit.signal) {
      throw serverError || new Error(`MCP server exited with code ${serverExit.code ?? "none"}`);
    }
  }
}

main().catch((error) => {
  process.stderr.write(`${error.stack || error}\n`);
  process.exitCode = 1;
});
