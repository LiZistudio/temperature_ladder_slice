use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

/// 判断一行去掉首尾空白后是否为“纯数字”（仅由 ASCII 数字组成且非空）。
/// 若是，返回该数字字符串；否则返回 None。
fn is_pure_number(line: &str) -> Option<&str> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.bytes().all(|b| b.is_ascii_digit()) {
        Some(trimmed)
    } else {
        None
    }
}

/// 处理 G-code 文件：把所有“纯数字”行替换为喷头温度指令 `M104 S<数字>`，
/// 并写回原文件。返回替换的行数。
fn process_gcode_file<P: AsRef<Path>>(file_path: P) -> std::io::Result<usize> {
    let file = File::open(&file_path)?;
    let reader = BufReader::new(file);

    let mut replaced: Vec<(String, String)> = Vec::new();
    let mut output_lines: Vec<String> = Vec::new();

    for line in reader.lines() {
        let line = line?;
        if let Some(num) = is_pure_number(&line) {
            let new_line = format!("M104 S{}", num);
            replaced.push((line.clone(), new_line.clone()));
            output_lines.push(new_line);
        } else {
            output_lines.push(line);
        }
    }

    // 写回原文件（reader 在 for 循环结束后已被释放，可安全地以写模式重新打开）
    let mut file = File::create(&file_path)?;
    writeln!(file, "{}", output_lines.join("\n"))?;

    for (old, new) in &replaced {
        println!("  替换: {} -> {}", old.trim(), new);
    }

    Ok(replaced.len())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("使用方法: {} <G代码文件路径>", args[0]);
        eprintln!("在 OrcaSlicer 中设置后处理脚本: 其他选项 > 后处理脚本 中添加此脚本");
        wait_for_key();
        std::process::exit(1);
    }

    let file_path = &args[1];

    match process_gcode_file(file_path) {
        Ok(count) => {
            println!("自定义打印温度梯度成功。🍅🍅🍅");
            println!("共替换 {} 处温度指令", count);
            if count == 0 {
                println!("警告: 未找到任何纯数字，请检查自定义 G-code 是否已正确添加。");
            }
        }
        Err(e) => {
            eprintln!("处理 {} 文件失败: {}", file_path, e);
        }
    }

    wait_for_key();
}

/// Windows 下等待“任意键”关闭窗口（无需回车）。
#[cfg(windows)]
fn wait_for_key() {
    #[link(name = "msvcrt")]
    unsafe extern "C" {
        fn _getch() -> i32;
    }
    println!("按任意键关闭窗口...");
    unsafe {
        _getch();
    }
}

/// 非 Windows 平台回退：读取一个字符（需要回车）。
#[cfg(not(windows))]
fn wait_for_key() {
    use std::io::Read;
    println!("按任意键关闭窗口...");
    let mut buf = [0u8; 1];
    let _ = std::io::stdin().read(&mut buf);
}
