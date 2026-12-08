//! 单进程目录批量扫描与跨文件全局去重编译器

use crate::diagnostics::{diagnose_occurrences, CssDiagnostic};
use crate::extractor::extract_classes;
use crate::tokens::compile_classes_to_css;
use crate::variants::PREFLIGHT_RESET_CSS;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

pub struct DirCompileResult {
    pub files: usize,
    pub extracted_count: usize,
    pub icons: Vec<String>,
    pub css: String,
    pub diagnostics: Vec<CssDiagnostic>,
}

/// 递归扫描目录并跨文件全局去重编译 CSS（单进程毫秒级完成）
pub fn compile_directory(root: &Path) -> DirCompileResult {
    let mut files = 0usize;
    let mut extracted_count = 0usize;
    let mut unique_classes: BTreeSet<String> = BTreeSet::new();
    let mut unique_icons: BTreeSet<String> = BTreeSet::new();
    let mut diagnostics: Vec<CssDiagnostic> = Vec::new();

    walk_dir(
        root,
        &mut files,
        &mut extracted_count,
        &mut unique_classes,
        &mut unique_icons,
        &mut diagnostics,
    );

    let compiled = compile_classes_to_css(unique_classes.iter().map(String::as_str));
    let css = format!("{PREFLIGHT_RESET_CSS}{compiled}");
    DirCompileResult {
        files,
        extracted_count,
        icons: unique_icons.into_iter().collect(),
        css,
        diagnostics,
    }
}

fn walk_dir(
    dir: &Path,
    files: &mut usize,
    extracted_count: &mut usize,
    unique_classes: &mut BTreeSet<String>,
    unique_icons: &mut BTreeSet<String>,
    diagnostics: &mut Vec<CssDiagnostic>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str == "node_modules" || name_str == "dist" || name_str.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            walk_dir(&path, files, extracted_count, unique_classes, unique_icons, diagnostics);
        } else if is_source_file(&name_str) {
            let Ok(source) = fs::read_to_string(&path) else {
                continue;
            };
            *files += 1;
            let occs = extract_classes(&source);
            diagnostics.extend(diagnose_occurrences(&occs));
            for occ in occs {
                if occ.is_dynamic_template {
                    continue;
                }
                *extracted_count += 1;
                if occ.class_name.starts_with("i-") && occ.class_name.len() > 4 {
                    unique_icons.insert(occ.class_name.clone());
                }
                unique_classes.insert(occ.class_name);
            }
        }
    }
}

fn is_source_file(name: &str) -> bool {
    (name.ends_with(".tsx")
        || name.ends_with(".jsx")
        || name.ends_with(".ts")
        || name.ends_with(".html"))
        && !name.ends_with(".d.ts")
}
