import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const pkgRoot = path.resolve(__dirname, '..');
const outDir = path.join(pkgRoot, 'dist-npm');

fs.rmSync(outDir, { recursive: true, force: true });
fs.mkdirSync(outDir, { recursive: true });

fs.cpSync(path.join(pkgRoot, 'src'), path.join(outDir, 'dist'), { recursive: true });
fs.cpSync(path.join(pkgRoot, 'wasm'), path.join(outDir, 'wasm'), { recursive: true });
fs.copyFileSync(path.join(pkgRoot, 'README.md'), path.join(outDir, 'README.md'));
fs.copyFileSync(path.join(pkgRoot, 'LICENSE'), path.join(outDir, 'LICENSE'));
for (const doc of ['llms.txt', 'SKILL.md']) {
  const srcDoc = path.join(pkgRoot, doc);
  if (fs.existsSync(srcDoc)) fs.copyFileSync(srcDoc, path.join(outDir, doc));
}
if (fs.existsSync(path.join(pkgRoot, 'docs'))) {
  fs.cpSync(path.join(pkgRoot, 'docs'), path.join(outDir, 'docs'), { recursive: true });
}

const srcPkg = JSON.parse(fs.readFileSync(path.join(pkgRoot, 'package.json'), 'utf8'));
const publishPkg = {
  name: '@xmcore/css',
  version: srcPkg.version || '0.1.2',
  description: 'Rust + WASM + MCP 驱动的 AI 原生低熵原子化 CSS 编译器 · 零外部运行时依赖',
  license: 'MIT',
  type: 'module',
  homepage: 'https://xmcore.top/xm-css/',
  repository: {
    type: 'git',
    url: 'https://github.com/xmcore/xm-css.git',
    directory: 'packages/toolchain/css',
  },
  bugs: {
    url: 'https://github.com/xmcore/xm-css/issues',
  },
  author: {
    name: 'xmcore',
    url: 'https://xmcore.top',
  },
  main: './dist/index.mjs',
  types: './dist/index.d.ts',
  exports: {
    '.': {
      types: './dist/index.d.ts',
      import: './dist/index.mjs',
    },
    './vite': './dist/vite.mjs',
    './mcp': './dist/mcp.mjs',
  },
  bin: {
    'xm-css-mcp': './dist/mcp.mjs',
  },
  files: ['dist', 'wasm', 'docs', 'README.md', 'LICENSE', 'llms.txt', 'SKILL.md'],
  keywords: ['css', 'atomic-css', 'wasm', 'rust', 'mcp', 'ai-native', 'vite'],
  publishConfig: {
    access: 'public',
  },
};

fs.writeFileSync(path.join(outDir, 'package.json'), `${JSON.stringify(publishPkg, null, 2)}\n`, 'utf8');
console.log(`✅ 已生成 @xmcore/css 发布产物目录: ${outDir}`);
