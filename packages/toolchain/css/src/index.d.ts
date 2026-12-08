export interface CssDiagnostic {
  code: string;
  severity: 'error' | 'warning';
  line: number;
  col: number;
  class: string;
  message: string;
  fix: string;
}

export interface AnalyzeResult {
  extractedCount: number;
  css: string;
  diagnostics: CssDiagnostic[];
}

export interface TokenEntry {
  class: string;
  category: string;
  css: string;
}

export function resolveXmCssBinary(): string;
export function analyzeCss(source: string): AnalyzeResult;
export function compileCss(source: string): string;
export function getTokensCatalog(category?: string): TokenEntry[];
