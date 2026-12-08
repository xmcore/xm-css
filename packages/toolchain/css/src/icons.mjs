/**
 * @xm/css — 编译期按需图标提取器（替代 UnoCSS presetIcons 与人工 safelist）
 */
import fs from 'node:fs';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const collectionCache = new Map();

function loadCollection(collectionName) {
  if (collectionCache.has(collectionName)) {
    return collectionCache.get(collectionName);
  }
  try {
    const jsonPath = require.resolve(`@iconify-json/${collectionName}/icons.json`);
    const data = JSON.parse(fs.readFileSync(jsonPath, 'utf8'));
    collectionCache.set(collectionName, data);
    return data;
  } catch {
    collectionCache.set(collectionName, null);
    return null;
  }
}

function escapeCssIdent(ident) {
  return ident.replace(/[:/[\].%]/g, (ch) => `\\${ch}`);
}

/**
 * 按需将提取出的图标类名列表（如 ['i-carbon-add']）编译为内联 SVG Mask CSS
 * @param {Iterable<string>} iconClasses
 * @returns {string}
 */
export function compileIconsCss(iconClasses) {
  const unique = [...new Set(iconClasses)].sort();
  let out = '';

  for (const cls of unique) {
    if (!cls.startsWith('i-')) continue;
    const rest = cls.slice(2);
    const sep = rest.indexOf('-');
    if (sep <= 0) continue;

    const collection = rest.slice(0, sep);
    const name = rest.slice(sep + 1);
    const data = loadCollection(collection);
    const icon = data?.icons?.[name];
    if (!icon?.body) continue;

    const width = icon.width || data.width || 32;
    const height = icon.height || data.height || 32;
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}">${icon.body}</svg>`;
    const encoded = encodeURIComponent(svg);
    const escapedCls = escapeCssIdent(cls);

    out += `.${escapedCls}{--xm-icon:url("data:image/svg+xml;utf8,${encoded}");-webkit-mask:var(--xm-icon) no-repeat;mask:var(--xm-icon) no-repeat;-webkit-mask-size:100% 100%;mask-size:100% 100%;background-color:currentColor;color:inherit;display:inline-block;vertical-align:middle;width:1.2em;height:1.2em;}`;
  }

  return out;
}
