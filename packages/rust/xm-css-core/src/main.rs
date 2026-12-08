//! `xm-css` CLI 入口（支持文件模式与 `--stdin` 管道模式，供 Vite 与 MCP 高速调用）

use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::Path;
use std::process;
use xm_css_core::{
    compile_directory, compile_source, diagnostics_to_json, tokens_catalog_json, Severity,
};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("用法: xm-css <check|compile|analyze|dir|tokens> [file_or_dir|--stdin]");
        process::exit(2);
    }

    match args[1].as_str() {
        "tokens" => {
            let category = args.get(2).map(String::as_str);
            println!("{}", tokens_catalog_json(category));
        }
        "dir" => {
            let Some(dir_path) = args.get(2) else {
                eprintln!("缺少目录路径参数");
                process::exit(2);
            };
            let res = compile_directory(Path::new(dir_path));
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
            println!(
                r#"{{"files":{},"extractedCount":{},"icons":[{}],"diagnosticsCount":{},"css":"{}"}}"#,
                res.files,
                res.extracted_count,
                icons_json,
                res.diagnostics.len(),
                css_escaped
            );
        }
        cmd @ ("check" | "compile" | "analyze") => {
            let Some(target) = args.get(2) else {
                eprintln!("缺少文件路径或 --stdin 参数");
                process::exit(2);
            };
            let source = if target == "--stdin" {
                let mut buf = String::new();
                if let Err(e) = io::stdin().read_to_string(&mut buf) {
                    eprintln!("读取标准输入失败: {e}");
                    process::exit(1);
                }
                buf
            } else {
                match fs::read_to_string(target) {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("读取文件失败 {target}: {e}");
                        process::exit(1);
                    }
                }
            };

            let res = compile_source(&source);
            match cmd {
                "compile" => println!("{}", res.css),
                "check" => println!("{}", diagnostics_to_json(&res.diagnostics)),
                _ => {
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
                    println!(
                        r#"{{"extractedCount":{},"icons":[{}],"css":"{}","diagnostics":{}}}"#,
                        res.extracted_count, icons_json, css_escaped, diags_json
                    );
                }
            }
            if cmd == "check" && res.diagnostics.iter().any(|d| d.severity == Severity::Error) {
                process::exit(1);
            }
        }
        other => {
            eprintln!("未知子命令: {other}");
            process::exit(2);
        }
    }
}
