<div align="center">

<img src="https://unpkg.com/@xmcore/css@latest/docs/logo.svg" alt="霓裳 xm-css" width="96" height="96" />

# 霓裳 · @xmcore/css

**Rust + WASM + MCP 驱动的 AI 原生低熵原子化 CSS 编译器 · 零外部运行时依赖**

[![npm version](https://img.shields.io/npm/v/@xmcore/css?style=flat-square&color=4f46e5)](https://www.npmjs.com/package/@xmcore/css)
[![npm downloads](https://img.shields.io/npm/dm/@xmcore/css?style=flat-square&color=4f46e5)](https://www.npmjs.com/package/@xmcore/css)
[![license](https://img.shields.io/npm/l/@xmcore/css?style=flat-square&color=4f46e5)](./LICENSE)
[![Rust + WASM](https://img.shields.io/badge/Rust%20%2B%20WASM-147%20KB-4f46e5?style=flat-square)](https://xmcore.top/xm-css/)

[官方网站](https://xmcore.top/xm-css/) · [在线演练](https://xmcore.top/xm-css/) · [源码仓库](https://github.com/xmcore/xm-css) · [问题反馈](https://github.com/xmcore/xm-css/issues)

</div>

---

## 为什么做 `@xmcore/css`？（核心价值理念）

传统 CSS 工具链是为**人类手写**设计的——语法极其自由、允许任意魔法值与正则扫描，结果导致 AI 编程助手在生成界面时频繁出现**类名幻觉、任意值失控、浏览器内核（如 WebView2）兼容黑斑**以及“写完才发现样式失效”的反复返工。

`@xmcore/css` 是专为 **AI 时代（AI-First）** 打造的确定性样式基础设施：

1. **低熵受控词表，从编译期根治 AI 幻觉**：将原子类收敛至正交、有限的语义设计令牌（Design Tokens），让 AI 只写“唯一确定写法”，非法类名在编译期直接报错并给出结构化修复建议（`fix`）。
2. **原生内置 MCP 协议（`xm-css-mcp`），打通 AI 自愈闭环**：不再被动等构建报错，而是通过标准 stdio JSON-RPC 2.0 协议把 `css_tokens`（查字典）、`css_validate`（静态诊断）与 `css_compile_preview`（即时编译预览）直接开放给 Cursor / Claude / Antigravity 等 AI Agent，实现 **“AI 查词表 ➔ 写代码 ➔ 自检自愈”** 无人闭环。
3. **Rust + WASM 极速纯血内核（仅 ~130 KB WASM）**：彻底摆脱庞大的 Node 正则与 PostCSS 生态链，零外部依赖，Windows / macOS / Linux / 浏览器全平台开箱即用。
4. **桌面级 WebView2 兼容性自动降维**：内置桌面端兼容保护，编译阶段自动规避与降维容易触发实心黑斑或渲染异常的样式写法，为 Tauri / Electron 应用提供一致稳定的浅色视觉底座。

---

## 核心特性

- **双引擎无感切换**：优先调用原生 Rust 二进制（毫秒级扫描），无本地二进制时自动无缝降级至内置 `wasm/xm_css.wasm` 核心。
- **结构化 AI 防呆诊断**：`analyzeCss(source)` 返回精确到行/列的错误码（`code`、`severity`、`line`、`col`、`message`、`fix`），可直接被工具链或 Agent 消费。
- **零配置 Vite 插件**：一行接入 `xmCssPlugin()`，自动生成 `virtual:xm.css` 并支持热更新（HMR）。
- **轻量生态矩阵**：与纯自研 AI 原生 UI 引擎 [`@xmcore/qore`](https://github.com/xmcore/xm-qore) 深度协同，共同构成星码行空（xmcore）AI-Native 前端全栈底座。

---

## 快速上手

### 1. 安装

```bash
npm install -D @xmcore/css
```

### 2. 配置 `vite.config.ts`

```ts
import { defineConfig } from 'vite'
import { xmCssPlugin } from '@xmcore/css/vite'

export default defineConfig({
  plugins: [xmCssPlugin()],
})
```

在应用入口引入虚拟样式模块：

```ts
import 'virtual:xm.css'
```

### 3. 在 Node / 工具链中直接调用诊断 API

```ts
import { analyzeCss, compileCss, getTokensCatalog } from '@xmcore/css'

const result = analyzeCss('<div class="flex items-center gap-2 p-4 bg-white">Hello</div>')
console.log(result.extractedCount, result.css, result.diagnostics)

// 查询受控令牌字典
const spacingTokens = getTokensCatalog('spacing')
```

---

## AI MCP 服务接入（Cursor / Claude / Antigravity）

直接通过包内提供的 MCP 入口启动 stdio 服务（无需单独安装）：

```json
{
  "mcpServers": {
    "xm-css": {
      "command": "node",
      "args": ["./node_modules/@xmcore/css/dist/mcp.mjs"]
    }
  }
}
```

内置开放三大 MCP 工具：
- `css_validate`：校验 TSX/JSX/HTML 中的类名是否符合低熵设计系统规范，返回行列报错与修复建议；
- `css_tokens`：按分类（`layout` / `spacing` / `color` / `border` / `typography` / `effect`）查询受控设计令牌；
- `css_compile_preview`：即时将源码片段编译为压缩后的确定性 CSS 并返回提取计数。

---

## 开源生态仓库矩阵

| 模块 | 定位 | 仓库 / 包 |
| :--- | :--- | :--- |
| **`@xmcore/css`** | TS / Vite 插件 / WASM 桥接与 stdio MCP Server | [`packages/toolchain/css`](https://github.com/xmcore/xm-css/tree/main/packages/toolchain/css) |
| **`xm-css-core`** | Rust 零外部依赖核心（AST 提取、低熵令牌编译、防呆诊断） | [`packages/rust/xm-css-core`](https://github.com/xmcore/xm-css/tree/main/packages/rust/xm-css-core) |
| **`xm-css-wasm`** | 面向浏览器与跨平台 Node 的 WASM 编译目标 | [`packages/rust/xm-css-wasm`](https://github.com/xmcore/xm-css/tree/main/packages/rust/xm-css-wasm) |

---

## 许可证

[MIT](./LICENSE) © 星码行空 (xmcore)
