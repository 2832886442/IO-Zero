use std::io::{self, Write};
use crate::error::{IoZeroError, Result};

pub fn confirm_move(count: usize, dir_name: &str, auto_confirm: bool) -> Result<bool> {
    if auto_confirm {
        return Ok(true);
    }

    print!("找到 {} 个文件，是否移动到 '{}'？(y/N): ", count, dir_name);
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    let trimmed = input.trim();
    if trimmed == "y" || trimmed == "Y" {
        Ok(true)
    } else {
        Err(IoZeroError::UserCancelled)
    }
}

pub fn confirm_with_details(
    count: usize,
    dir_name: &str,
    total_size: u64,
    auto_confirm: bool,
) -> Result<bool> {
    if auto_confirm {
        return Ok(true);
    }

    let size_str = format_size(total_size);
    println!("\n操作摘要:");
    println!("  匹配文件数: {}", count);
    println!("  总大小: {}", size_str);
    println!("  目标目录: {}", dir_name);
    print!("\n确认执行操作？(y/N): ");
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    let trimmed = input.trim();
    if trimmed == "y" || trimmed == "Y" {
        Ok(true)
    } else {
        Err(IoZeroError::UserCancelled)
    }
}

fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}
