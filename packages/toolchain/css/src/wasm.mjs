/**
 * @xm/css — 跨平台零依赖 WASM 同步运行时（Windows / macOS / Linux 全端开箱即用）
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const encoder = new TextEncoder();
const decoder = new TextDecoder();

let wasmInstance = null;

function getWasmInstance() {
  if (wasmInstance) return wasmInstance;
  const wasmPath = path.resolve(__dirname, '../wasm/xm_css.wasm');
  const bytes = fs.readFileSync(wasmPath);
  const mod = new WebAssembly.Module(bytes);
  wasmInstance = new WebAssembly.Instance(mod, {});
  return wasmInstance;
}

function callWasmUtf8(fnName, inputStr) {
  const { exports } = getWasmInstance();
  const bytes = encoder.encode(inputStr);
  const ptr = exports.xm_alloc(bytes.length);
  try {
    new Uint8Array(exports.memory.buffer, ptr, bytes.length).set(bytes);
    const outLen = exports[fnName](ptr, bytes.length);
    const outPtr = exports.xm_result_ptr();
    return decoder.decode(new Uint8Array(exports.memory.buffer, outPtr, outLen));
  } finally {
    exports.xm_free(ptr, bytes.length);
  }
}

export function analyzeCssWasm(source) {
  return JSON.parse(callWasmUtf8('xm_analyze_utf8', source));
}

export function getTokensCatalogWasm(category = '') {
  return JSON.parse(callWasmUtf8('xm_tokens_utf8', category || ''));
}
