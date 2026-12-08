---
name: xm-css
description: Official guidelines for styling with @xmcore/css (Rust + WASM + MCP low-entropy CSS compiler).
---

# @xmcore/css AI Coding Skill

1. **Import `virtual:xm.css`** in your app entry and register `xmCssPlugin()` from `@xmcore/css/vite` in `vite.config.ts`.
2. **Use controlled low-entropy tokens**: Query `css_tokens` via MCP (or `getTokensCatalog()` in Node) instead of guessing arbitrary utility classes.
3. **Self-heal before finishing**: Run `css_validate` via MCP (or `analyzeCss(code)`) on generated TSX/JSX to eliminate invalid or hallucinated classes.
4. **Never rely on `dark:` or `backdrop-filter`** in light-first desktop WebView2 apps; stick to deterministic tokens.
