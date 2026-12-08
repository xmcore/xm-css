//! `xm-css-core` — 星码行空 AI 原生 CSS 编译器内核
//!
//! 以确定性词法/AST 提取、低熵令牌字典与 AI 防呆诊断为核心，
//! 服务于未来 Vite 插件（napi-rs）、浏览器演练场（WASM）与 MCP 校验服务。

pub mod diagnostics;
pub mod dir;
pub mod extractor;
pub mod tokens;
pub mod variants;

pub use diagnostics::{diagnose_occurrences, CssDiagnostic, Severity};
pub use dir::{compile_directory, DirCompileResult};
pub use extractor::{extract_classes, ClassOccurrence};
pub use tokens::{compile_classes_to_css, resolve_class_css, tokens_catalog_json};
pub use variants::PREFLIGHT_RESET_CSS;

use std::collections::BTreeSet;

/// 一次性完成：源码提取 ➔ 防呆诊断 ➔ 压缩 CSS 编译 ➔ 按需图标清单提取
pub struct CompileResult {
    pub css: String,
    pub icons: Vec<String>,
    pub diagnostics: Vec<CssDiagnostic>,
    pub extracted_count: usize,
}

pub fn compile_source(source: &str) -> CompileResult {
    let occurrences = extract_classes(source);
    let diagnostics = diagnose_occurrences(&occurrences);
    let mut icons_set = BTreeSet::new();
    let classes: Vec<&str> = occurrences
        .iter()
        .filter(|o| !o.is_dynamic_template)
        .map(|o| {
            let cls = o.class_name.as_str();
            if cls.starts_with("i-") && cls.len() > 4 {
                icons_set.insert(cls.to_string());
            }
            cls
        })
        .collect();
    let extracted_count = classes.len();
    let css = compile_classes_to_css(classes);
    CompileResult {
        css,
        icons: icons_set.into_iter().collect(),
        diagnostics,
        extracted_count,
    }
}

pub fn diagnostics_to_json(diags: &[CssDiagnostic]) -> String {
    let items: Vec<String> = diags.iter().map(CssDiagnostic::to_json).collect();
    format!("[{}]", items.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiles_valid_low_entropy_tokens() {
        let src = r#"
export function Card() {
  return <div class="flex flex-col gap-1.5 p-4 bg-card rounded-2xl border text-primary text-[11px] bg-[rgba(var(--brand-rgb),0.1)]">Hello</div>
}
"#;
        let res = compile_source(src);
        assert!(res.diagnostics.is_empty());
        assert!(res.css.contains(".flex{display:flex;}"));
        assert!(res.css.contains(".bg-card{background-color:var(--bg-card,#ffffff);}"));
        assert!(res.css.contains(".p-4{padding:1rem;}"));
        assert!(res.css.contains(".gap-1\\.5{gap:0.375rem;}"));
        assert!(res.css.contains("font-size:11px;"));
        assert!(res.css.contains("color-mix(in srgb, var(--brand) 10%, transparent)"));
    }

    #[test]
    fn blocks_ai_antipatterns_and_violations() {
        let src = r#"
// class="bg-emerald-500" 注释里的类名不应被误扫
export function BadCard() {
  return (
    <div class="bg-emerald-600 bg-brand/10 dark:bg-black backdrop-blur-md overflow-y-auto ring-2">
      <span class={`text-${color}-500 flex`}>bad</span>
    </div>
  )
}
"#;
        let res = compile_source(src);
        let codes: Vec<&str> = res.diagnostics.iter().map(|d| d.code).collect();
        assert!(codes.contains(&"XM_CSS_HARDCODED_PALETTE"));
        assert!(codes.contains(&"XM_CSS_SLASH_OPACITY"));
        assert!(codes.contains(&"XM_CSS_FORBIDDEN_DARK"));
        assert!(codes.contains(&"XM_CSS_FORBIDDEN_BLUR"));
        assert!(codes.contains(&"XM_CSS_OVERFLOW_RING_CLIP"));
        assert!(codes.contains(&"XM_CSS_DYNAMIC_TEMPLATE"));
        // 注释里的 bg-emerald-500 不应产生诊断（第 2 行不应出现）
        assert!(!res.diagnostics.iter().any(|d| d.line == 2));
    }

    #[test]
    fn compiles_responsive_and_state_variants() {
        let src = r#"
export function GridBox() {
  return <div class="grid grid-cols-1 md:grid-cols-2 lg:col-span-4 hover:border-brand focus:bg-brand-10 w-1/2 max-w-6xl z-50" />
}
"#;
        let res = compile_source(src);
        assert!(res.diagnostics.is_empty());
        assert!(res.css.contains("@media (min-width:768px){.md\\:grid-cols-2{grid-template-columns:repeat(2,minmax(0,1fr));}}"));
        assert!(res.css.contains(".hover\\:border-brand:hover{border-color:var(--brand);}"));
        assert!(res.css.contains(".w-1\\/2{width:50%;}"));
        assert!(res.css.contains(".z-50{z-index:50;}"));
    }

    #[test]
    fn compiles_position_space_and_divide_rules() {
        let src = r#"
export function ListPanel() {
  return <div class="top-1/2 left-4 space-y-3 divide-y divide-[var(--border)] -translate-y-1/2 md:top-0" />
}
"#;
        let res = compile_source(src);
        assert!(res.diagnostics.is_empty());
        assert!(res.css.contains(".top-1\\/2{top:50%;}"));
        assert!(res.css.contains(".left-4{left:1rem;}"));
        assert!(res.css.contains(".space-y-3 > :not([hidden]) ~ :not([hidden]){margin-top:0.75rem;}"));
        assert!(res.css.contains(".divide-y > :not([hidden]) ~ :not([hidden]){border-top-width:1px;border-bottom-width:0px;}"));
        assert!(res.css.contains("@media (min-width:768px){.md\\:top-0{top:0px;}}"));
    }

    #[test]
    fn extracts_qore_array_object_and_ternary_class_expressions() {
        let src = r#"
export function TabBtn(props) {
  return <div class={['flex gap-2', { 'bg-brand text-white': props.active }, props.compact ? 'p-2' : 'p-4']} />
}
"#;
        let res = compile_source(src);
        assert!(res.diagnostics.is_empty());
        assert!(res.css.contains(".flex{display:flex;}"));
        assert!(res.css.contains(".bg-brand{background-color:var(--brand);}"));
        assert!(res.css.contains(".text-white{color:#ffffff;}"));
        assert!(res.css.contains(".p-2{padding:0.5rem;}"));
        assert!(res.css.contains(".p-4{padding:1rem;}"));
    }
}
