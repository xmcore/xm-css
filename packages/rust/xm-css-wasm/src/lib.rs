//! `xm-css-wasm` — 供浏览器端演练场与跨平台 Node 运行时零依赖调用的 WASM 入口

use std::alloc::{alloc, dealloc, Layout};
use std::cell::RefCell;
use std::slice;
use xm_css_core::{compile_source, diagnostics_to_json, tokens_catalog_json};

thread_local! {
    static LAST_RESULT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// 分析 TSX/JSX 源码，返回 JSON 格式的 `{ extractedCount, icons, css, diagnostics }`
pub fn analyze_css_json(source: &str) -> String {
    let res = compile_source(source);
    let diags_json = diagnostics_to_json(&res.diagnostics);
    let icons_json = res
        .icons
        .iter()
        .map(|i| format!(r#""{}""#, i.replace('"', "\\\"")))
        .collect::<Vec<_>>()
        .join(",");
    let css_escaped = res
        .css
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    format!(
        r#"{{"extractedCount":{},"icons":[{}],"css":"{}","diagnostics":{}}}"#,
        res.extracted_count, icons_json, css_escaped, diags_json
    )
}

/// 仅返回编译后的确定性压缩 CSS
pub fn compile_css(source: &str) -> String {
    compile_source(source).css
}

/// 导出低熵设计令牌字典 JSON
pub fn get_tokens_json(category: Option<String>) -> String {
    tokens_catalog_json(category.as_deref())
}

// ==================== 纯 C-ABI 零胶水导出（兼容任意 WebAssembly 运行时） ====================

#[no_mangle]
pub extern "C" fn xm_alloc(len: usize) -> *mut u8 {
    let layout = Layout::from_size_align(len.max(1), 1).expect("valid layout");
    unsafe { alloc(layout) }
}

#[no_mangle]
pub extern "C" fn xm_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    let layout = Layout::from_size_align(len.max(1), 1).expect("valid layout");
    unsafe { dealloc(ptr, layout) }
}

#[no_mangle]
pub extern "C" fn xm_analyze_utf8(ptr: *const u8, len: usize) -> usize {
    let bytes = unsafe { slice::from_raw_parts(ptr, len) };
    let source = std::str::from_utf8(bytes).unwrap_or("");
    let json = analyze_css_json(source);
    LAST_RESULT.with(|cell| {
        let mut buf = cell.borrow_mut();
        *buf = json.into_bytes();
        buf.len()
    })
}

#[no_mangle]
pub extern "C" fn xm_tokens_utf8(ptr: *const u8, len: usize) -> usize {
    let cat = if ptr.is_null() || len == 0 {
        None
    } else {
        let bytes = unsafe { slice::from_raw_parts(ptr, len) };
        std::str::from_utf8(bytes).ok().filter(|s| !s.is_empty()).map(ToString::to_string)
    };
    let json = get_tokens_json(cat);
    LAST_RESULT.with(|cell| {
        let mut buf = cell.borrow_mut();
        *buf = json.into_bytes();
        buf.len()
    })
}

#[no_mangle]
pub extern "C" fn xm_result_ptr() -> *const u8 {
    LAST_RESULT.with(|cell| cell.borrow().as_ptr())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_api_returns_valid_json_and_css() {
        let json = analyze_css_json(r#"<div class="flex gap-2 bg-brand/10">test</div>"#);
        assert!(json.contains("XM_CSS_SLASH_OPACITY"));
        assert!(json.contains(".flex{display:flex;}"));
        let tokens = get_tokens_json(Some("color".to_string()));
        assert!(tokens.contains("bg-brand"));
    }
}
