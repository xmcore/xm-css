//! AI-First 编译期防呆诊断器
//!
//! 将生态设计规范直接编码为确定性静态检查，输出结构化 JSON 供 MCP 与 IDE 消费。

use crate::extractor::ClassOccurrence;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }
}

/// 面向 AI Agent 的结构化诊断条目（自带精确修复建议）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CssDiagnostic {
    pub code: &'static str,
    pub severity: Severity,
    pub line: usize,
    pub col: usize,
    pub class_name: String,
    pub message: String,
    pub fix_suggestion: String,
}

impl CssDiagnostic {
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"code":"{}","severity":"{}","line":{},"col":{},"class":"{}","message":"{}","fix":"{}"}}"#,
            self.code,
            self.severity.as_str(),
            self.line,
            self.col,
            escape_json(&self.class_name),
            escape_json(&self.message),
            escape_json(&self.fix_suggestion),
        )
    }
}

const FORBIDDEN_PALETTES: &[&str] = &[
    "emerald-", "green-", "teal-", "blue-", "indigo-", "violet-", "purple-", "sky-", "cyan-",
];

/// 对提取出的类名执行全套 AI 防呆规则校验
pub fn diagnose_occurrences(occurrences: &[ClassOccurrence]) -> Vec<CssDiagnostic> {
    let mut diags = Vec::new();
    let mut checked_overflow_lines: HashSet<(usize, usize)> = HashSet::new();

    for occ in occurrences {
        if occ.is_dynamic_template {
            diags.push(CssDiagnostic {
                code: "XM_CSS_DYNAMIC_TEMPLATE",
                severity: Severity::Warning,
                line: occ.line,
                col: occ.col,
                class_name: occ.class_name.clone(),
                message: "检测到模板字符串动态拼接类名，静态编译器无法保证产物覆盖".to_string(),
                fix_suggestion: "改用数组语法 class={['base', { active: cond() }]} 或显式完整类名分支".to_string(),
            });
            continue;
        }

        let cls = occ.class_name.as_str();

        // 1. 禁止暗色模式 dark:
        if cls.starts_with("dark:") {
            diags.push(CssDiagnostic {
                code: "XM_CSS_FORBIDDEN_DARK",
                severity: Severity::Error,
                line: occ.line,
                col: occ.col,
                class_name: cls.to_string(),
                message: "全生态锁定单一纯净浅色主题，严禁使用 dark: 类名".to_string(),
                fix_suggestion: "直接删除 dark: 前缀类名".to_string(),
            });
        }

        // 2. 禁止毛玻璃 backdrop-blur
        if cls.contains("backdrop-blur") {
            diags.push(CssDiagnostic {
                code: "XM_CSS_FORBIDDEN_BLUR",
                severity: Severity::Error,
                line: occ.line,
                col: occ.col,
                class_name: cls.to_string(),
                message: "严禁使用 backdrop-filter / backdrop-blur 毛玻璃特效（WebView2 性能与渲染黑斑隐患）".to_string(),
                fix_suggestion: "改用纯色背景 bg-card 或 bg-base".to_string(),
            });
        }

        // 3. 禁止斜杠透明度写法 bg-brand/10 等
        if cls.contains("brand/") {
            diags.push(CssDiagnostic {
                code: "XM_CSS_SLASH_OPACITY",
                severity: Severity::Error,
                line: occ.line,
                col: occ.col,
                class_name: cls.to_string(),
                message: "禁止使用斜杠透明度语法，WebView2 旧内核易出现实心黑斑".to_string(),
                fix_suggestion: "改用固态品牌令牌 bg-brand-10 / bg-brand-20 或 bg-[var(--brand-10)]".to_string(),
            });
        }

        // 4. 禁止硬编码 Tailwind 调色板
        if is_forbidden_palette(cls) {
            diags.push(CssDiagnostic {
                code: "XM_CSS_HARDCODED_PALETTE",
                severity: Severity::Error,
                line: occ.line,
                col: occ.col,
                class_name: cls.to_string(),
                message: "禁止硬编码调色板颜色作为主题高亮或交互色".to_string(),
                fix_suggestion: "改用品牌设计令牌 bg-brand / text-brand / border-brand 或 @xm/ui 语义变体".to_string(),
            });
        }

        // 5. 滚动容器 + 外扩 ring 裁切冲突检测
        if (cls == "overflow-y-auto" || cls == "overflow-hidden")
            && checked_overflow_lines.insert((occ.line, occ.col))
        {
            let has_outer_ring = occ
                .sibling_classes
                .iter()
                .any(|s| s.starts_with("ring-") && !s.contains("ring-inset"));
            if has_outer_ring {
                diags.push(CssDiagnostic {
                    code: "XM_CSS_OVERFLOW_RING_CLIP",
                    severity: Severity::Warning,
                    line: occ.line,
                    col: occ.col,
                    class_name: cls.to_string(),
                    message: "overflow 容器与外扩 ring-* 同用会导致焦点环/边框被横向裁切".to_string(),
                    fix_suggestion: "移除外扩 ring-*，改用 border-brand 或 ring-inset".to_string(),
                });
            }
        }
    }

    diags
}

fn is_forbidden_palette(cls: &str) -> bool {
    let prefixes = ["bg-", "text-", "border-", "ring-"];
    for p in prefixes {
        if let Some(rest) = cls.strip_prefix(p) {
            if FORBIDDEN_PALETTES.iter().any(|pal| rest.starts_with(pal)) {
                return true;
            }
        }
    }
    false
}

fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}
