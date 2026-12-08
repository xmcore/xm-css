//! 响应式断点、交互伪类变体解析器与极简 Preflight CSS Reset

/// 极简确定性 CSS Reset（替代 @unocss/reset，保证全端盒模型与字体继承一致）
pub const PREFLIGHT_RESET_CSS: &str = "*,::before,::after{box-sizing:border-box;border-width:0;border-style:solid;border-color:var(--border,rgba(15,23,42,0.08));}html{line-height:1.5;-webkit-text-size-adjust:100%;font-family:ui-sans-serif,system-ui,-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;}body{margin:0;line-height:inherit;}h1,h2,h3,h4,h5,h6{font-size:inherit;font-weight:inherit;margin:0;}p,pre{margin:0;}button,input,select,textarea{font-family:inherit;font-size:100%;color:inherit;margin:0;padding:0;}button{background-color:transparent;background-image:none;}";

/// 拆分变体前缀（如 `md:hover:bg-brand` -> (`["md", "hover"]`, `"bg-brand"`)）
pub fn split_variants(cls: &str) -> (Vec<&str>, &str) {
    let mut variants = Vec::new();
    let mut rest = cls;
    while let Some(idx) = find_top_level_colon(rest) {
        let prefix = &rest[..idx];
        if is_supported_variant(prefix) {
            variants.push(prefix);
            rest = &rest[idx + 1..];
        } else {
            break;
        }
    }
    (variants, rest)
}

fn find_top_level_colon(s: &str) -> Option<usize> {
    let mut bracket_depth = 0usize;
    for (i, ch) in s.char_indices() {
        match ch {
            '[' => bracket_depth += 1,
            ']' => bracket_depth = bracket_depth.saturating_sub(1),
            ':' if bracket_depth == 0 => return Some(i),
            _ => {}
        }
    }
    None
}

fn is_supported_variant(v: &str) -> bool {
    matches!(
        v,
        "sm" | "md" | "lg" | "xl" | "2xl" | "hover" | "focus" | "active" | "disabled" | "group-hover"
    )
}

/// 将单条规则体按变体链包装为最终 CSS（支持断点媒体查询 + 交互伪类 + 子代组合后缀）
pub fn wrap_with_variants(escaped_selector: &str, variants: &[&str], body: &str) -> String {
    let (selector_suffix, clean_body) = if let Some(rest) = body.strip_prefix("@CHILD|") {
        (" > :not([hidden]) ~ :not([hidden])", rest)
    } else {
        ("", body)
    };

    let mut selector = format!(".{escaped_selector}");
    let mut media_queries: Vec<&'static str> = Vec::new();

    for &v in variants {
        match v {
            "sm" => media_queries.push("@media (min-width:640px)"),
            "md" => media_queries.push("@media (min-width:768px)"),
            "lg" => media_queries.push("@media (min-width:1024px)"),
            "xl" => media_queries.push("@media (min-width:1280px)"),
            "2xl" => media_queries.push("@media (min-width:1536px)"),
            "hover" => selector.push_str(":hover"),
            "focus" => selector.push_str(":focus"),
            "active" => selector.push_str(":active"),
            "disabled" => selector.push_str(":disabled"),
            "group-hover" => selector = format!(".group:hover {selector}"),
            _ => {}
        }
    }

    let mut rule = format!("{selector}{selector_suffix}{{{clean_body}}}");
    for mq in media_queries.into_iter().rev() {
        rule = format!("{mq}{{{rule}}}");
    }
    rule
}

/// 补充高频定位、容器尺寸、阴影、排版与溢出规则
pub fn resolve_extended_utility(cls: &str) -> Option<String> {
    let static_hit = match cls {
        "inset-0" => "top:0px;right:0px;bottom:0px;left:0px;",
        "w-screen" => "width:100vw;",
        "h-screen" => "height:100vh;",
        "min-h-screen" => "min-height:100vh;",
        "min-h-0" => "min-height:0px;",
        "w-fit" => "width:fit-content;",
        "h-fit" => "height:fit-content;",
        "max-w-xs" => "max-width:20rem;",
        "max-w-sm" => "max-width:24rem;",
        "max-w-md" => "max-width:28rem;",
        "max-w-lg" => "max-width:32rem;",
        "max-w-xl" => "max-width:36rem;",
        "max-w-2xl" => "max-width:42rem;",
        "max-w-3xl" => "max-width:48rem;",
        "max-w-4xl" => "max-width:56rem;",
        "max-w-5xl" => "max-width:64rem;",
        "max-w-6xl" => "max-width:72rem;",
        "max-w-7xl" => "max-width:80rem;",
        "max-w-full" => "max-width:100%;",
        "font-black" => "font-weight:900;",
        "font-normal" => "font-weight:400;",
        "text-xl" => "font-size:1.25rem;line-height:1.75rem;",
        "text-2xl" => "font-size:1.5rem;line-height:2rem;",
        "text-3xl" => "font-size:1.875rem;line-height:2.25rem;",
        "text-4xl" => "font-size:2.25rem;line-height:2.5rem;",
        "uppercase" => "text-transform:uppercase;",
        "tracking-tight" => "letter-spacing:-0.025em;",
        "tracking-wide" => "letter-spacing:0.025em;",
        "tracking-widest" => "letter-spacing:0.1em;",
        "whitespace-nowrap" => "white-space:nowrap;",
        "whitespace-pre-wrap" => "white-space:pre-wrap;",
        "break-all" => "word-break:break-all;",
        "break-words" => "overflow-wrap:break-word;",
        "pointer-events-none" => "pointer-events:none;",
        "shadow" => "box-shadow:0 1px 3px 0 rgb(0 0 0 / 0.1),0 1px 2px -1px rgb(0 0 0 / 0.1);",
        "shadow-md" => "box-shadow:0 4px 6px -1px rgb(0 0 0 / 0.1),0 2px 4px -2px rgb(0 0 0 / 0.1);",
        "shadow-lg" => "box-shadow:0 10px 15px -3px rgb(0 0 0 / 0.1),0 4px 6px -4px rgb(0 0 0 / 0.1);",
        "shadow-none" => "box-shadow:none;",
        "ring-inset" => "--xm-ring-inset:inset;",
        "ml-auto" => "margin-left:auto;",
        "mr-auto" => "margin-right:auto;",
        "mx-auto" => "margin-left:auto;margin-right:auto;",
        "flex-wrap" => "flex-wrap:wrap;",
        "flex-nowrap" => "flex-wrap:nowrap;",
        "flex-shrink-0" => "flex-shrink:0;",
        "fixed" => "position:fixed;",
        "sticky" => "position:sticky;",
        "border-t" => "border-top-width:1px;",
        "border-b" => "border-bottom-width:1px;",
        "border-l" => "border-left-width:1px;",
        "border-r" => "border-right-width:1px;",
        "grid-cols-1" => "grid-template-columns:repeat(1,minmax(0,1fr));",
        "grid-cols-4" => "grid-template-columns:repeat(4,minmax(0,1fr));",
        "overflow-auto" => "overflow:auto;",
        "overflow-x-auto" => "overflow-x:auto;",
        "overflow-y-hidden" => "overflow-y:hidden;",
        "min-w-full" => "min-width:100%;",
        "max-h-full" => "max-height:100%;",
        "max-h-screen" => "max-height:100vh;",
        "aspect-square" => "aspect-ratio:1 / 1;",
        "aspect-video" => "aspect-ratio:16 / 9;",
        "object-cover" => "object-fit:cover;",
        "object-contain" => "object-fit:contain;",
        "divide-y" => "@CHILD|border-top-width:1px;border-bottom-width:0px;",
        "divide-x" => "@CHILD|border-left-width:1px;border-right-width:0px;",
        "divide-[var(--border)]" => "@CHILD|border-color:var(--border);",
        "-translate-x-1/2" => "transform:translateX(-50%);",
        "-translate-y-1/2" => "transform:translateY(-50%);",
        "animate-pulse" => "animation:pulse 2s cubic-bezier(0.4,0,0.6,1) infinite;",
        "animate-spin" => "animation:spin 1s linear infinite;",
        _ => "",
    };
    if !static_hit.is_empty() {
        return Some(static_hit.to_string());
    }
    resolve_numeric_extended(cls)
}

fn resolve_numeric_extended(cls: &str) -> Option<String> {
    if let Some(rest) = cls.strip_prefix("space-y-") {
        let n: f32 = rest.parse().ok()?;
        let rem = n * 0.25;
        return Some(format!("@CHILD|margin-top:{rem}rem;"));
    }
    if let Some(rest) = cls.strip_prefix("space-x-") {
        let n: f32 = rest.parse().ok()?;
        let rem = n * 0.25;
        return Some(format!("@CHILD|margin-left:{rem}rem;"));
    }
    if let Some((neg, side, val_str)) = split_position_side(cls) {
        let sign = if neg { "-" } else { "" };
        if val_str == "full" {
            return Some(format!("{side}:{sign}100%;"));
        }
        if let Some((a, b)) = val_str.split_once('/') {
            let num: f32 = a.parse().ok()?;
            let den: f32 = b.parse().ok()?;
            if den > 0.0 {
                return Some(format!("{side}:{sign}{}%;", (num / den) * 100.0));
            }
        }
        if let Ok(n) = val_str.parse::<f32>() {
            let unit = if n == 0.0 { "0px".to_string() } else { format!("{sign}{}rem", n * 0.25) };
            return Some(format!("{side}:{unit};"));
        }
    }
    if let Some(rest) = cls.strip_prefix("z-") {
        let z: i32 = rest.parse().ok()?;
        return Some(format!("z-index:{z};"));
    }
    if let Some(rest) = cls.strip_prefix("opacity-") {
        let op: f32 = rest.parse().ok()?;
        return Some(format!("opacity:{};", op / 100.0));
    }
    if let Some(rest) = cls.strip_prefix("col-span-") {
        let n: u32 = rest.parse().ok()?;
        return Some(format!("grid-column:span {n} / span {n};"));
    }
    if let Some((prefix, frac)) = cls.split_once('-') {
        if let Some((a, b)) = frac.split_once('/') {
            let num: f32 = a.parse().ok()?;
            let den: f32 = b.parse().ok()?;
            if den > 0.0 {
                let pct = format!("{:.4}", (num / den) * 100.0);
                let clean = pct.trim_end_matches('0').trim_end_matches('.');
                return match prefix {
                    "w" => Some(format!("width:{clean}%;")),
                    "h" => Some(format!("height:{clean}%;")),
                    _ => None,
                };
            }
        }
    }
    None
}

fn split_position_side(cls: &str) -> Option<(bool, &'static str, &str)> {
    let (neg, raw) = match cls.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, cls),
    };
    let (prefix, val) = raw.split_once('-')?;
    let prop = match prefix {
        "top" => "top",
        "right" => "right",
        "bottom" => "bottom",
        "left" => "left",
        _ => return None,
    };
    Some((neg, prop, val))
}
