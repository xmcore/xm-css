#!/usr/bin/env node
/**
 * @xm/css/mcp — 零依赖标准 stdio MCP Server（为 AI Agent 提供实时校验与令牌字典）
 */
import readline from 'node:readline';
import { analyzeCss, getTokensCatalog } from './index.mjs';

const TOOLS = [
  {
    name: 'css_validate',
    description: '校验 TSX/JSX 代码中的类名是否符合星码低熵设计系统规范，返回精确行列报错与修复建议。',
    inputSchema: {
      type: 'object',
      properties: {
        code: { type: 'string', description: '待校验的 TSX/JSX/HTML 源码片段' },
      },
      required: ['code'],
    },
  },
  {
    name: 'css_tokens',
    description: '查询受控低熵设计令牌字典（颜色、间距、布局、排版、边框、动效），避免 AI 凭空猜测类名。',
    inputSchema: {
      type: 'object',
      properties: {
        category: {
          type: 'string',
          enum: ['layout', 'spacing', 'color', 'border', 'typography', 'effect'],
          description: '可选分类过滤',
        },
      },
    },
  },
  {
    name: 'css_compile_preview',
    description: '将 TSX/JSX 代码即时编译为压缩后的确定性 CSS 并返回提取计数。',
    inputSchema: {
      type: 'object',
      properties: {
        code: { type: 'string', description: '待编译的源码片段' },
      },
      required: ['code'],
    },
  },
];

function send(msg) {
  process.stdout.write(`${JSON.stringify(msg)}\n`);
}

function handleRequest(req) {
  const { id, method, params } = req;

  if (method === 'initialize') {
    return send({
      jsonrpc: '2.0',
      id,
      result: {
        protocolVersion: '2024-11-05',
        capabilities: { tools: {} },
        serverInfo: { name: 'xm-css-mcp', version: '0.1.0' },
      },
    });
  }

  if (method === 'notifications/initialized') {
    return;
  }

  if (method === 'tools/list') {
    return send({ jsonrpc: '2.0', id, result: { tools: TOOLS } });
  }

  if (method === 'tools/call') {
    try {
      const name = params?.name;
      const args = params?.arguments || {};
      let payload;

      if (name === 'css_validate') {
        const res = analyzeCss(String(args.code || ''));
        payload = {
          valid: !res.diagnostics.some((d) => d.severity === 'error'),
          extractedCount: res.extractedCount,
          diagnostics: res.diagnostics,
        };
      } else if (name === 'css_tokens') {
        payload = getTokensCatalog(args.category);
      } else if (name === 'css_compile_preview') {
        const res = analyzeCss(String(args.code || ''));
        payload = { extractedCount: res.extractedCount, bytes: res.css.length, css: res.css };
      } else {
        throw new Error(`未知工具: ${name}`);
      }

      return send({
        jsonrpc: '2.0',
        id,
        result: { content: [{ type: 'text', text: JSON.stringify(payload, null, 2) }] },
      });
    } catch (err) {
      return send({
        jsonrpc: '2.0',
        id,
        result: { isError: true, content: [{ type: 'text', text: String(err?.message || err) }] },
      });
    }
  }

  if (id !== undefined) {
    send({ jsonrpc: '2.0', id, error: { code: -32601, message: `Method not found: ${method}` } });
  }
}

const rl = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });
rl.on('line', (line) => {
  const trimmed = line.trim();
  if (!trimmed) return;
  try {
    handleRequest(JSON.parse(trimmed));
  } catch (err) {
    send({ jsonrpc: '2.0', id: null, error: { code: -32700, message: `Parse error: ${err.message}` } });
  }
});
