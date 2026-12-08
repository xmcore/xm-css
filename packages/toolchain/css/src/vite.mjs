/**
 * @xm/css/vite — 接入 Vite 的零扫描延迟 CSS 插件（支持 virtual:xm.css 与 HMR）
 */
import fs from 'node:fs';
import path from 'node:path';
import { analyzeCss, buildDirectoryCss } from './index.mjs';
import { compileIconsCss } from './icons.mjs';

const VIRTUAL_IDS = new Set(['virtual:xm.css', 'virtual:uno.css']);
const RESOLVED_VIRTUAL_ID = '\0virtual:xm.css';
const SOURCE_EXT_RE = /\.(tsx|jsx|ts|html)$/;

/**
 * 创建 XM-CSS Vite 插件（build 阶段单进程批量编译 < 1s，dev 阶段单文件增量 HMR）
 * @param {{ rootDir?: string, strict?: boolean, shadow?: boolean }} [options]
 */
export function xmCssPlugin(options = {}) {
  const fileCssMap = new Map();
  const fileIconsMap = new Map();
  let rootDir = options.rootDir || process.cwd();
  let isBuild = false;

  function compileFile(filePath, code) {
    const res = analyzeCss(code);
    fileCssMap.set(filePath, res.css);
    fileIconsMap.set(filePath, res.icons || []);
    if (options.strict && res.diagnostics.some((d) => d.severity === 'error')) {
      const first = res.diagnostics.find((d) => d.severity === 'error');
      throw new Error(`[xm-css] ${filePath}:${first.line}:${first.col} ${first.code}: ${first.message} -> ${first.fix}`);
    }
    return res;
  }

  return {
    name: 'xm-css-vite',
    enforce: 'pre',

    configResolved(config) {
      rootDir = options.rootDir || path.join(config.root, 'src');
      isBuild = config.command === 'build';
    },

    resolveId(id) {
      if (VIRTUAL_IDS.has(id)) return RESOLVED_VIRTUAL_ID;
      return null;
    },

    load(id) {
      if (id !== RESOLVED_VIRTUAL_ID) return null;
      if (isBuild || fileCssMap.size === 0) {
        const dirs = [rootDir, ...resolveWorkspaceFrontendSrcDirs(path.dirname(rootDir))];
        const chunks = [];
        for (const d of dirs) {
          if (fs.existsSync(d)) chunks.push(buildDirectoryCss(d).css);
        }
        return chunks.join('');
      }
      const allIcons = [];
      for (const list of fileIconsMap.values()) {
        allIcons.push(...list);
      }
      return `${[...new Set(fileCssMap.values())].join('')}${compileIconsCss(allIcons)}`;
    },

    transform(code, id) {
      // build 阶段已在 load(virtual:xm.css) 单进程批量完成，避免 2700+ 次子进程拉起开销
      if (!isBuild && SOURCE_EXT_RE.test(id) && !id.includes('node_modules')) {
        const res = compileFile(id, code);
        if (options.shadow && res.diagnostics.length > 0) {
          console.warn(`[xm-css shadow] ${id}: 发现 ${res.diagnostics.length} 条规范诊断`);
        }
      }
      return null;
    },

    handleHotUpdate({ file, server }) {
      if (!SOURCE_EXT_RE.test(file)) return;
      const mod = server.moduleGraph.getModuleById(RESOLVED_VIRTUAL_ID);
      if (mod) {
        server.moduleGraph.invalidateModule(mod);
        return [mod];
      }
    },
  };
}

function resolveWorkspaceFrontendSrcDirs(projectRoot) {
  const pkgFile = path.join(projectRoot, 'package.json');
  if (!fs.existsSync(pkgFile)) return [];
  try {
    const pkg = JSON.parse(fs.readFileSync(pkgFile, 'utf8'));
    const deps = Object.keys({ ...(pkg.dependencies || {}), ...(pkg.devDependencies || {}) });
    const repoRoot = path.resolve(projectRoot, '../..');
    const dirs = [];
    for (const dep of deps) {
      if (!dep.startsWith('@xm/')) continue;
      const short = dep.slice(4);
      const candidate = path.join(repoRoot, 'packages', 'frontend', short, 'src');
      if (fs.existsSync(candidate)) dirs.push(candidate);
    }
    return dirs;
  } catch {
    return [];
  }
}

function scanDirSync(dir, onFile) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (entry.name === 'node_modules' || entry.name.startsWith('.')) continue;
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      scanDirSync(full, onFile);
    } else if (SOURCE_EXT_RE.test(entry.name)) {
      onFile(full, fs.readFileSync(full, 'utf8'));
    }
  }
}
