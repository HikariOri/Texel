import fs from 'node:fs';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import type { DiagnosticsReportV3, EngineConfigPayload, EngineDiagnosticV3 } from './types.js';
import { IR_V3_SCHEMA_VERSION } from './types.js';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

/**
 * Resolve the native `texel-engine` binary path following `COMPILER_SPEC.md` §4:
 * 1. `TEXEL_ENGINE_BIN` environment override
 * 2. Installed platform package `@texel/engine-<platform>-<arch>`
 * 3. Monorepo development fallback (`target/release` or `target/debug`)
 */
export function resolveEngineBinary(): string {
  const exe = process.platform === 'win32' ? 'texel-engine.exe' : 'texel-engine';

  const envBin = process.env.TEXEL_ENGINE_BIN?.trim();
  if (envBin) {
    if (fs.existsSync(envBin)) return envBin;
    throw new Error(`TEXEL_ENGINE_BIN points to a missing file: ${envBin}`);
  }

  const pkgName = platformEnginePackageName();
  if (pkgName) {
    try {
      const require = createRequire(import.meta.url);
      const pkgJsonPath = require.resolve(`${pkgName}/package.json`);
      const binPath = path.join(path.dirname(pkgJsonPath), 'bin', exe);
      if (fs.existsSync(binPath)) return binPath;
    } catch {
      // Fall through to workspace dev build lookup.
    }
  }

  // Monorepo dev fallback: walk upward from `packages/texel/dist` looking for `target/{release,debug}/texel-engine(.exe)`
  let dir = path.resolve(__dirname);
  for (let i = 0; i < 6; i++) {
    for (const profile of ['release', 'debug']) {
      const candidate = path.join(dir, 'target', profile, exe);
      if (fs.existsSync(candidate)) return candidate;
    }
    const parent = path.dirname(dir);
    if (parent === dir) break;
    dir = parent;
  }

  throw new Error(
    `Could not locate native \`${exe}\` binary for ${process.platform}-${process.arch}. ` +
      `Install the platform package (${pkgName ?? 'unsupported platform'}), build \`cargo build -p texel-engine\`, ` +
      `or set TEXEL_ENGINE_BIN.`,
  );
}

function platformEnginePackageName(): string | null {
  const key = `${process.platform}-${process.arch}`;
  switch (key) {
    case 'win32-x64':
      return '@texel/engine-win32-x64';
    case 'darwin-arm64':
      return '@texel/engine-darwin-arm64';
    case 'darwin-x64':
      return '@texel/engine-darwin-x64';
    case 'linux-x64':
      return '@texel/engine-linux-x64-gnu';
    case 'linux-arm64':
      return '@texel/engine-linux-arm64-gnu';
    default:
      return null;
  }
}

export interface EngineInvocationResult {
  exitCode: number;
  ok: boolean;
  stdout: string;
  stderr: string;
  diagnostics: DiagnosticsReportV3;
}

export function resolveWorkerDir(): string | undefined {
  const envDir = process.env.TEXEL_WORKER_DIR?.trim();
  if (envDir) return envDir;
  const bundled = path.resolve(__dirname, '../workers/python');
  if (fs.existsSync(bundled)) return bundled;
  return undefined;
}

/**
 * Execute `texel-engine` with optional JSON config delivered over stdin.
 */
export function invokeEngine(
  args: string[],
  engineConfig?: EngineConfigPayload,
): Promise<EngineInvocationResult> {
  const bin = resolveEngineBinary();
  const workerDir = resolveWorkerDir();
  return new Promise((resolve, reject) => {
    const child = spawn(bin, args, {
      stdio: ['pipe', 'pipe', 'pipe'],
      env: {
        ...process.env,
        ...(workerDir ? { TEXEL_WORKER_DIR: workerDir } : {}),
        // Guard Windows debug binary stack watermark when processing large CSL locales.
        RUST_MIN_STACK: process.env.RUST_MIN_STACK ?? '16777216',
      },
    });

    let stdout = '';
    let stderr = '';
    child.stdout.setEncoding('utf8');
    child.stderr.setEncoding('utf8');
    child.stdout.on('data', (chunk: string) => {
      stdout += chunk;
    });
    child.stderr.on('data', (chunk: string) => {
      stderr += chunk;
    });
    child.on('error', (err) => reject(err));
    child.on('close', (code) => {
      const exitCode = code ?? 1;
      const diagnostics = parseEngineDiagnostics(stdout, stderr, exitCode);
      resolve({
        exitCode,
        ok: exitCode === 0,
        stdout,
        stderr,
        diagnostics,
      });
    });

    if (engineConfig !== undefined) {
      child.stdin.write(JSON.stringify(engineConfig));
    }
    child.stdin.end();
  });
}

function parseEngineDiagnostics(stdout: string, stderr: string, exitCode: number): DiagnosticsReportV3 {
  const trimmed = stdout.trim();
  if (trimmed.startsWith('{')) {
    try {
      const parsed = JSON.parse(trimmed) as {
        schema_version?: number;
        diagnostics?: EngineDiagnosticV3[];
      };
      if (Array.isArray(parsed.diagnostics)) {
        return {
          schema_version: parsed.schema_version ?? IR_V3_SCHEMA_VERSION,
          diagnostics: parsed.diagnostics,
        };
      }
    } catch {
      // Fallback below.
    }
  }
  if (exitCode !== 0 && stderr.trim()) {
    return {
      schema_version: IR_V3_SCHEMA_VERSION,
      diagnostics: [
        {
          code: exitCode === 2 ? 'E0002' : 'E0003',
          severity: 'error',
          key: 'engine_error',
          fallback_message: stderr.trim(),
        },
      ],
    };
  }
  return { schema_version: IR_V3_SCHEMA_VERSION, diagnostics: [] };
}
