//! 低熵设计令牌字典与高频正交规则编译器
//!
//! 仅保留受控的设计系统原语，消除 Tailwind/UnoCSS 高熵多义写法，
//! 并内置 WebView2 兼容降级（color-mix / 固态品牌变量）。

use crate::variants::{resolve_extended_utility, split_variants, wrap_with_variants};
use std::collections::BTreeMap;

/// 令牌分类，供 MCP `css_tokens` 工具按类查询
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenCategory {
    Layout,
    Spacing,
    Color,
    Border,
    Typography,
    Effect,
}

impl TokenCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Layout => "layout",
            Self::Spacing => "spacing",
            Self::Color => "color",
            Self::Border => "border",
            Self::Typography => "typography",
            Self::Effect => "effect",
        }
    }
}

/// 受控设计令牌条目
pub struct TokenSpec {
    pub class_name: &'static str,
    pub category: TokenCategory,
    pub css_body: &'static str,
}

/// 生态核心静态令牌字典（低熵、正交、1:1 映射设计系统）
pub const CORE_TOKENS: &[TokenSpec] = &[
    // Layout
    TokenSpec { class_name: "flex", category: TokenCategory::Layout, css_body: "display:flex;" },
    TokenSpec { class_name: "inline-flex", category: TokenCategory::Layout, css_body: "display:inline-flex;" },
    TokenSpec { class_name: "grid", category: TokenCategory::Layout, css_body: "display:grid;" },
    TokenSpec { class_name: "block", category: TokenCategory::Layout, css_body: "display:block;" },
    TokenSpec { class_name: "hidden", category: TokenCategory::Layout, css_body: "display:none;" },
    TokenSpec { class_name: "flex-col", category: TokenCategory::Layout, css_body: "flex-direction:column;" },
    TokenSpec { class_name: "flex-row", category: TokenCategory::Layout, css_body: "flex-direction:row;" },
    TokenSpec { class_name: "flex-wrap", category: TokenCategory::Layout, css_body: "flex-wrap:wrap;" },
    TokenSpec { class_name: "flex-1", category: TokenCategory::Layout, css_body: "flex:1 1 0%;" },
    TokenSpec { class_name: "shrink-0", category: TokenCategory::Layout, css_body: "flex-shrink:0;" },
    TokenSpec { class_name: "items-center", category: TokenCategory::Layout, css_body: "align-items:center;" },
    TokenSpec { class_name: "items-start", category: TokenCategory::Layout, css_body: "align-items:flex-start;" },
    TokenSpec { class_name: "justify-center", category: TokenCategory::Layout, css_body: "justify-content:center;" },
    TokenSpec { class_name: "justify-between", category: TokenCategory::Layout, css_body: "justify-content:space-between;" },
    TokenSpec { class_name: "justify-end", category: TokenCategory::Layout, css_body: "justify-content:flex-end;" },
    TokenSpec { class_name: "grid-cols-2", category: TokenCategory::Layout, css_body: "grid-template-columns:repeat(2,minmax(0,1fr));" },
    TokenSpec { class_name: "grid-cols-3", category: TokenCategory::Layout, css_body: "grid-template-columns:repeat(3,minmax(0,1fr));" },
    TokenSpec { class_name: "w-full", category: TokenCategory::Layout, css_body: "width:100%;" },
    TokenSpec { class_name: "h-full", category: TokenCategory::Layout, css_body: "height:100%;" },
    TokenSpec { class_name: "min-w-0", category: TokenCategory::Layout, css_body: "min-width:0;" },
    TokenSpec { class_name: "relative", category: TokenCategory::Layout, css_body: "position:relative;" },
    TokenSpec { class_name: "absolute", category: TokenCategory::Layout, css_body: "position:absolute;" },
    TokenSpec { class_name: "overflow-hidden", category: TokenCategory::Layout, css_body: "overflow:hidden;" },
    TokenSpec { class_name: "overflow-y-auto", category: TokenCategory::Layout, css_body: "overflow-y:auto;" },
    // Brand & Surface Colors (强制绑定设计令牌)
    TokenSpec { class_name: "bg-brand", category: TokenCategory::Color, css_body: "background-color:var(--brand);" },
    TokenSpec { class_name: "bg-brand-10", category: TokenCategory::Color, css_body: "background-color:var(--brand-10);" },
    TokenSpec { class_name: "bg-brand-20", category: TokenCategory::Color, css_body: "background-color:var(--brand-20);" },
    TokenSpec { class_name: "text-brand", category: TokenCategory::Color, css_body: "color:var(--brand);" },
    TokenSpec { class_name: "border-brand", category: TokenCategory::Color, css_body: "border-color:var(--brand);" },
    TokenSpec { class_name: "bg-base", category: TokenCategory::Color, css_body: "background-color:var(--bg-base,#f9fafb);" },
    TokenSpec { class_name: "bg-card", category: TokenCategory::Color, css_body: "background-color:var(--bg-card,#ffffff);" },
    TokenSpec { class_name: "bg-white", category: TokenCategory::Color, css_body: "background-color:#ffffff;" },
    TokenSpec { class_name: "text-white", category: TokenCategory::Color, css_body: "color:#ffffff;" },
    TokenSpec { class_name: "text-primary", category: TokenCategory::Color, css_body: "color:var(--text-primary,#1A1A2E);" },
    TokenSpec { class_name: "text-secondary", category: TokenCategory::Color, css_body: "color:var(--text-secondary,#4A4A6A);" },
    // Typography
    TokenSpec { class_name: "text-xs", category: TokenCategory::Typography, css_body: "font-size:0.75rem;line-height:1rem;" },
    TokenSpec { class_name: "text-sm", category: TokenCategory::Typography, css_body: "font-size:0.875rem;line-height:1.25rem;" },
    TokenSpec { class_name: "text-base", category: TokenCategory::Typography, css_body: "font-size:1rem;line-height:1.5rem;" },
    TokenSpec { class_name: "text-lg", category: TokenCategory::Typography, css_body: "font-size:1.125rem;line-height:1.75rem;" },
    TokenSpec { class_name: "text-center", category: TokenCategory::Typography, css_body: "text-align:center;" },
    TokenSpec { class_name: "text-left", category: TokenCategory::Typography, css_body: "text-align:left;" },
    TokenSpec { class_name: "text-right", category: TokenCategory::Typography, css_body: "text-align:right;" },
    TokenSpec { class_name: "font-mono", category: TokenCategory::Typography, css_body: "font-family:ui-monospace,SFMono-Regular,Menlo,Monaco,Consolas,monospace;" },
    TokenSpec { class_name: "font-medium", category: TokenCategory::Typography, css_body: "font-weight:500;" },
    TokenSpec { class_name: "font-semibold", category: TokenCategory::Typography, css_body: "font-weight:600;" },
    TokenSpec { class_name: "font-bold", category: TokenCategory::Typography, css_body: "font-weight:700;" },
    TokenSpec { class_name: "leading-relaxed", category: TokenCategory::Typography, css_body: "line-height:1.625;" },
    TokenSpec { class_name: "leading-tight", category: TokenCategory::Typography, css_body: "line-height:1.25;" },
    TokenSpec { class_name: "truncate", category: TokenCategory::Typography, css_body: "overflow:hidden;text-overflow:ellipsis;white-space:nowrap;" },
    // Border & Radius
    TokenSpec { class_name: "border", category: TokenCategory::Border, css_body: "border-width:1px;border-style:solid;border-color:var(--border,rgba(15,23,42,0.08));" },
    TokenSpec { class_name: "rounded-sm", category: TokenCategory::Border, css_body: "border-radius:0.125rem;" },
    TokenSpec { class_name: "rounded", category: TokenCategory::Border, css_body: "border-radius:0.25rem;" },
    TokenSpec { class_name: "rounded-md", category: TokenCategory::Border, css_body: "border-radius:0.375rem;" },
    TokenSpec { class_name: "rounded-lg", category: TokenCategory::Border, css_body: "border-radius:0.5rem;" },
    TokenSpec { class_name: "rounded-xl", category: TokenCategory::Border, css_body: "border-radius:0.75rem;" },
    TokenSpec { class_name: "rounded-2xl", category: TokenCategory::Border, css_body: "border-radius:1rem;" },
    TokenSpec { class_name: "rounded-full", category: TokenCategory::Border, css_body: "border-radius:9999px;" },
    // Effect
    TokenSpec { class_name: "cursor-pointer", category: TokenCategory::Effect, css_body: "cursor:pointer;" },
    TokenSpec { class_name: "select-none", category: TokenCategory::Effect, css_body: "user-select:none;" },
    TokenSpec { class_name: "transition-colors", category: TokenCategory::Effect, css_body: "transition-property:color,background-color,border-color;transition-duration:150ms;" },
    TokenSpec { class_name: "transition-all", category: TokenCategory::Effect, css_body: "transition-property:all;transition-timing-function:cubic-bezier(0.4,0,0.2,1);transition-duration:150ms;" },
    TokenSpec { class_name: "shadow-sm", category: TokenCategory::Effect, css_body: "box-shadow:0 1px 2px 0 rgb(0 0 0 / 0.05);" },
];

/// 解析单个受控类名，返回其 CSS 声明体（支持固定字典 + 正交数值缩放 + 受控任意变量）
pub fn resolve_class_css(class_name: &str) -> Option<String> {
    if let Some(spec) = CORE_TOKENS.iter().find(|t| t.class_name == class_name) {
        return Some(spec.css_body.to_string());
    }
    if let Some(arb) = resolve_controlled_arbitrary(class_name) {
        return Some(arb);
    }
    if let Some(ext) = resolve_extended_utility(class_name) {
        return Some(ext);
    }
    resolve_spacing_or_size(class_name)
}

/// 解析受控的生态任意值（如 text-[10px]、bg-[var(--brand-10)]、bg-[rgba(var(--brand-rgb),0.1)]）
fn resolve_controlled_arbitrary(cls: &str) -> Option<String> {
    let (prefix, rest) = cls.split_once("-[")?;
    let inner = rest.strip_suffix(']')?;
    let val = normalize_webview2_color(inner);

    let prop = match prefix {
        "bg" => "background-color",
        "text" if inner.ends_with("px") || inner.ends_with("rem") => "font-size",
        "text" => "color",
        "border" => "border-color",
        "w" => "width",
        "h" => "height",
        "z" => "z-index",
        _ => return None,
    };
    Some(format!("{prop}:{val};"))
}

/// WebView2 兼容降级：将 rgba(var(--brand-rgb),0.1) 自动转为 color-mix(in srgb, var(--brand) 10%, transparent)
fn normalize_webview2_color(val: &str) -> String {
    let trimmed = val.trim();
    if let Some(inner) = trimmed
        .strip_prefix("rgba(")
        .and_then(|s| s.strip_suffix(')'))
    {
        if let Some((var_part, alpha_part)) = inner.rsplit_once(',') {
            let var_trimmed = var_part.trim();
            if var_trimmed.starts_with("var(--brand") {
                let pct = parse_alpha_percent(alpha_part.trim());
                let color_var = if var_trimmed == "var(--brand-rgb)" {
                    "var(--brand)"
                } else {
                    var_trimmed
                };
                return format!("color-mix(in srgb, {color_var} {pct}%, transparent)");
            }
        }
    }
    trimmed.to_string()
}

fn parse_alpha_percent(alpha: &str) -> u32 {
    if let Some(p) = alpha.strip_suffix('%') {
        p.parse::<f32>().unwrap_or(100.0).round() as u32
    } else {
        (alpha.parse::<f32>().unwrap_or(1.0) * 100.0).round() as u32
    }
}

/// 解析标准化 4px 基准间距/宽高原语（如 p-3, px-4, gap-2, h-7, w-8）
fn resolve_spacing_or_size(cls: &str) -> Option<String> {
    let (prefix, val_str) = cls.split_once('-')?;
    let n: f32 = val_str.parse().ok()?;
    if n < 0.0 || n > 96.0 {
        return None;
    }
    let rem = format_rem(n * 0.25);
    let css = match prefix {
        "p" => format!("padding:{rem};"),
        "px" => format!("padding-left:{rem};padding-right:{rem};"),
        "py" => format!("padding-top:{rem};padding-bottom:{rem};"),
        "pt" => format!("padding-top:{rem};"),
        "pb" => format!("padding-bottom:{rem};"),
        "pl" => format!("padding-left:{rem};"),
        "pr" => format!("padding-right:{rem};"),
        "m" => format!("margin:{rem};"),
        "mx" => format!("margin-left:{rem};margin-right:{rem};"),
        "my" => format!("margin-top:{rem};margin-bottom:{rem};"),
        "mt" => format!("margin-top:{rem};"),
        "mb" => format!("margin-bottom:{rem};"),
        "gap" => format!("gap:{rem};"),
        "w" => format!("width:{rem};"),
        "h" => format!("height:{rem};"),
        _ => return None,
    };
    Some(css)
}

fn format_rem(val: f32) -> String {
    if val == 0.0 {
        "0px".to_string()
    } else {
        let s = format!("{val:.4}");
        let trimmed = s.trim_end_matches('0').trim_end_matches('.');
        format!("{trimmed}rem")
    }
}

/// 将类名集合编译为去重排序后的压缩 CSS 文本（支持响应式与交互变体前缀）
pub fn compile_classes_to_css<'a>(classes: impl IntoIterator<Item = &'a str>) -> String {
    let mut rules: BTreeMap<&'a str, String> = BTreeMap::new();
    for cls in classes {
        if rules.contains_key(cls) {
            continue;
        }
        let (variants, base) = split_variants(cls);
        if let Some(body) = resolve_class_css(base) {
            let escaped = escape_css_ident(cls);
            let final_rule = wrap_with_variants(&escaped, &variants, &body);
            rules.insert(cls, final_rule);
        }
    }
    rules.into_values().collect::<Vec<_>>().join("")
}

fn escape_css_ident(ident: &str) -> String {
    let mut out = String::with_capacity(ident.len());
    for ch in ident.chars() {
        match ch {
            ':' | '/' | '[' | ']' | '.' | '%' | '(' | ')' | ',' | '#' | '+' | '!' | '@' | '$'
            | '*' | '&' | '=' | '>' | '~' | '?' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

/// 导出低熵令牌字典 JSON（供 MCP `css_tokens` 使用）
pub fn tokens_catalog_json(category_filter: Option<&str>) -> String {
    let items: Vec<String> = CORE_TOKENS
        .iter()
        .filter(|t| category_filter.map_or(true, |c| t.category.as_str() == c))
        .map(|t| {
            format!(
                r#"{{"class":"{}","category":"{}","css":"{}"}}"#,
                t.class_name,
                t.category.as_str(),
                t.css_body
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}
