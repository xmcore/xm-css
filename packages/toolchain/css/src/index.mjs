/**
 * @xm/css — Rust 驱动的 AI 原生 CSS 编译器桥接层
 */
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { compileIconsCss } from './icons.mjs';
import { analyzeCssWasm, getTokensCatalogWasm } from './wasm.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, '../../../..');

/**
 * 定位 xm-css Rust 二进制文件（优先 release，其次 debug）
 */
export function resolveXmCssBinary() {
  const ext = process.platform === 'win32' ? '.exe' : '';
  const candidates = [
    path.join(REPO_ROOT, 'target', 'release', `xm-css${ext}`),
    path.join(REPO_ROOT, 'target', 'debug', `xm-css${ext}`),
    process.env.XM_CSS_BIN || '',
  ].filter(Boolean);

  for (const bin of candidates) {
    if (fs.existsSync(bin)) {
      return bin;
    }
  }
  return null;
}

/**
 * 分析源码并返回 extractedCount、css 与 AI 防呆诊断列表（优先原生二进制，无二进制自动走内置 WASM）
 * @param {string} source
 * @returns {{ extractedCount: number, css: string, diagnostics: Array<{ code: string, severity: 'error'|'warning', line: number, col: number, class: string, message: string, fix: string }> }}
 */
export function analyzeCss(source) {
  const bin = resolveXmCssBinary();
  if (!bin) {
    return analyzeCssWasm(source);
  }
  const stdout = execFileSync(bin, ['analyze', '--stdin'], {
    input: source,
    encoding: 'utf8',
    maxBuffer: 16 * 1024 * 1024,
    windowsHide: true,
  });
  return JSON.parse(stdout);
}

/**
 * 仅编译源码中的受控类名并返回压缩 CSS
 * @param {string} source
 * @returns {string}
 */
export function compileCss(source) {
  return analyzeCss(source).css;
}

/**
 * 查询低熵令牌字典
 * @param {string} [category]
 * @returns {Array<{ class: string, category: string, css: string }>}
 */
export function getTokensCatalog(category) {
  const bin = resolveXmCssBinary();
  if (!bin) {
    return getTokensCatalogWasm(category);
  }
  const args = category ? ['tokens', category] : ['tokens'];
  const stdout = execFileSync(bin, args, {
    encoding: 'utf8',
    windowsHide: true,
  });
  return JSON.parse(stdout);
}

/**
 * 扫描并编译指定源码目录，单进程跨文件去重输出完整静态 CSS（含按需图标，用于 @xmcore/ui 样式内聚）
 * @param {string} targetDir
 * @returns {{ files: number, extractedCount: number, iconsCount: number, diagnosticsCount: number, css: string }}
 */
export function buildDirectoryCss(targetDir) {
  const bin = resolveXmCssBinary();
  if (!bin) {
    // 跨平台 WASM 兜底：无原生二进制时用 WASM 逐文件扫描并聚合
    let files = 0;
    let extractedCount = 0;
    let diagnosticsCount = 0;
    const cssSet = new Set();
    const iconsSet = new Set();
    const walk = (dir) => {
      if (!fs.existsSync(dir)) return;
      for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
        if (entry.name === 'node_modules' || entry.name === 'dist' || entry.name.startsWith('.')) continue;
        const full = path.join(dir, entry.name);
        if (entry.isDirectory()) walk(full);
        else if (/\.(tsx|jsx|ts|html)$/.test(entry.name) && !entry.name.endsWith('.d.ts')) {
          files++;
          const res = analyzeCssWasm(fs.readFileSync(full, 'utf8'));
          extractedCount += res.extractedCount;
          diagnosticsCount += res.diagnostics.length;
          if (res.css) cssSet.add(res.css);
          for (const ic of res.icons || []) iconsSet.add(ic);
        }
      }
    };
    walk(targetDir);
    return {
      files,
      extractedCount,
      iconsCount: iconsSet.size,
      diagnosticsCount,
      css: `${[...cssSet].join('')}${compileIconsCss(iconsSet)}`,
    };
  }
  const stdout = execFileSync(bin, ['dir', targetDir], {
    encoding: 'utf8',
    maxBuffer: 32 * 1024 * 1024,
    windowsHide: true,
  });
  const parsed = JSON.parse(stdout);
  const iconsCss = compileIconsCss(parsed.icons || []);
  return {
    files: parsed.files,
    extractedCount: parsed.extractedCount,
    iconsCount: (parsed.icons || []).length,
    diagnosticsCount: parsed.diagnosticsCount,
    css: `${parsed.css}${iconsCss}`,
  };
}
