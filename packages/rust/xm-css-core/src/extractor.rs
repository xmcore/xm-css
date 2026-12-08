//! JSX/TSX 精确类名提取器（状态机扫描，不误伤普通 JS 文本与注释）

/// 提取出的单个类名引用，附带源码位置信息
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassOccurrence {
    pub class_name: String,
    pub line: usize,
    pub col: usize,
    pub is_dynamic_template: bool,
    /// 同一个 class 属性中的所有类名（用于跨类名组合规则检查，如 overflow + ring）
    pub sibling_classes: Vec<String>,
}

/// 从 TSX/JSX/HTML 源码中提取所有 `class` / `className` 属性里的类名
pub fn extract_classes(source: &str) -> Vec<ClassOccurrence> {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut line = 1usize;
    let mut line_start = 0usize;
    let mut results = Vec::new();

    while i < len {
        // 跳过行注释
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        // 跳过块注释
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                if bytes[i] == b'\n' {
                    line += 1;
                    line_start = i + 1;
                }
                i += 1;
            }
            i = (i + 2).min(len);
            continue;
        }
        if bytes[i] == b'\n' {
            line += 1;
            line_start = i + 1;
            i += 1;
            continue;
        }

        // 匹配属性边界：`class=` 或 `className=`
        if is_attr_boundary(bytes, i) {
            if let Some(attr_len) = match_class_attr(&bytes[i..]) {
                let attr_col = i - line_start + 1;
                let attr_line = line;
                i += attr_len;
                skip_ws(bytes, &mut i, &mut line, &mut line_start);
                if i < len && bytes[i] == b'=' {
                    i += 1;
                    skip_ws(bytes, &mut i, &mut line, &mut line_start);
                    parse_attr_value(
                        source,
                        bytes,
                        &mut i,
                        &mut line,
                        &mut line_start,
                        attr_line,
                        attr_col,
                        &mut results,
                    );
                }
                continue;
            }
        }
        i += 1;
    }

    results
}

fn is_attr_boundary(bytes: &[u8], idx: usize) -> bool {
    if idx == 0 {
        return true;
    }
    let prev = bytes[idx - 1];
    prev.is_ascii_whitespace() || prev == b'<'
}

fn match_class_attr(slice: &[u8]) -> Option<usize> {
    if slice.starts_with(b"className") && next_is_ws_or_eq(slice, 9) {
        Some(9)
    } else if slice.starts_with(b"class") && next_is_ws_or_eq(slice, 5) {
        Some(5)
    } else {
        None
    }
}

fn next_is_ws_or_eq(slice: &[u8], offset: usize) -> bool {
    slice
        .get(offset)
        .map_or(false, |&b| b == b'=' || b.is_ascii_whitespace())
}

fn skip_ws(bytes: &[u8], i: &mut usize, line: &mut usize, line_start: &mut usize) {
    while *i < bytes.len() && bytes[*i].is_ascii_whitespace() {
        if bytes[*i] == b'\n' {
            *line += 1;
            *line_start = *i + 1;
        }
        *i += 1;
    }
}

#[allow(clippy::too_many_arguments)]
fn parse_attr_value(
    source: &str,
    bytes: &[u8],
    i: &mut usize,
    line: &mut usize,
    line_start: &mut usize,
    attr_line: usize,
    attr_col: usize,
    results: &mut Vec<ClassOccurrence>,
) {
    if *i >= bytes.len() {
        return;
    }
    let quote = bytes[*i];
    if quote == b'"' || quote == b'\'' {
        *i += 1;
        let start = *i;
        while *i < bytes.len() && bytes[*i] != quote {
            if bytes[*i] == b'\n' {
                *line += 1;
                *line_start = *i + 1;
            }
            *i += 1;
        }
        let raw = &source[start..*i];
        if *i < bytes.len() {
            *i += 1;
        }
        push_tokens(raw, attr_line, attr_col, false, results);
    } else if quote == b'{' {
        *i += 1;
        parse_jsx_expr_classes(source, bytes, i, line, line_start, attr_line, attr_col, results);
    }
}

/// 解析 `class={...}` 任意 JSX 表达式（支持数组、对象、三元与模板字符串）
#[allow(clippy::too_many_arguments)]
fn parse_jsx_expr_classes(
    source: &str,
    bytes: &[u8],
    i: &mut usize,
    line: &mut usize,
    line_start: &mut usize,
    attr_line: usize,
    attr_col: usize,
    results: &mut Vec<ClassOccurrence>,
) {
    let mut depth = 1usize;
    while *i < bytes.len() && depth > 0 {
        let b = bytes[*i];
        if b == b'\n' {
            *line += 1;
            *line_start = *i + 1;
            *i += 1;
        } else if b == b'{' {
            depth += 1;
            *i += 1;
        } else if b == b'}' {
            depth -= 1;
            *i += 1;
        } else if b == b'"' || b == b'\'' {
            *i += 1;
            let start = *i;
            while *i < bytes.len() && bytes[*i] != b {
                if bytes[*i] == b'\\' && *i + 1 < bytes.len() {
                    *i += 2;
                    continue;
                }
                if bytes[*i] == b'\n' {
                    *line += 1;
                    *line_start = *i + 1;
                }
                *i += 1;
            }
            let raw = &source[start..*i];
            if *i < bytes.len() {
                *i += 1;
            }
            push_tokens(raw, attr_line, attr_col, false, results);
        } else if b == b'`' {
            *i += 1;
            let start = *i;
            while *i < bytes.len() && bytes[*i] != b'`' {
                if bytes[*i] == b'\n' {
                    *line += 1;
                    *line_start = *i + 1;
                }
                *i += 1;
            }
            let raw = &source[start..*i];
            if *i < bytes.len() {
                *i += 1;
            }
            if raw.contains("${") {
                results.push(ClassOccurrence {
                    class_name: "__DYNAMIC_TEMPLATE__".to_string(),
                    line: attr_line,
                    col: attr_col,
                    is_dynamic_template: true,
                    sibling_classes: vec![],
                });
            }
            let cleaned = strip_template_exprs(raw);
            push_tokens(&cleaned, attr_line, attr_col, false, results);
        } else {
            *i += 1;
        }
    }
}

fn strip_template_exprs(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'$' && bytes[i + 1] == b'{' {
            let mut depth = 1usize;
            i += 2;
            while i < bytes.len() && depth > 0 {
                match bytes[i] {
                    b'{' => depth += 1,
                    b'}' => depth -= 1,
                    _ => {}
                }
                i += 1;
            }
            out.push(' ');
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    out
}

fn push_tokens(
    raw: &str,
    line: usize,
    col: usize,
    is_dynamic: bool,
    results: &mut Vec<ClassOccurrence>,
) {
    let siblings: Vec<String> = raw
        .split_whitespace()
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .collect();
    for cls in &siblings {
        results.push(ClassOccurrence {
            class_name: cls.clone(),
            line,
            col,
            is_dynamic_template: is_dynamic,
            sibling_classes: siblings.clone(),
        });
    }
}
