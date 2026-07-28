use clap::Parser;
pub mod cli;
pub mod config;
pub mod confirm;
pub mod error;
pub mod logger;
pub mod matcher;
pub mod operations;
pub mod progress;
pub mod scanner;

use cli::{Cli, Commands, CommonArgs};
use config::Config;
use confirm::confirm_with_details;
use error::{IoZeroError, Result};
use logger::{init_logger, log_info};
use matcher::{Matcher, MatcherConfig};
use operations::{FileOperations, OperationLog, OperationRecord, OperationType};
use progress::ProgressTracker;
use rayon::prelude::*;
use scanner::Scanner;
use std::io::Write;
use std::path::PathBuf;

pub fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Move(args) => execute_operation(OperationType::Move, args.common),
        Commands::Copy(args) => execute_operation(OperationType::Copy, args.common),
        Commands::Symlink(args) => execute_operation(OperationType::Symlink, args.common),
        Commands::Hardlink(args) => execute_operation(OperationType::Hardlink, args.common),
        Commands::Undo(args) => execute_undo(args),
    }
}

fn execute_operation(op_type: OperationType, mut args: CommonArgs) -> Result<()> {
    let (pattern, base_path, dir_name) = resolve_args(&args)?;

    init_logger(args.verbose, None)?;

    log_info(&format!("工作目录: {}", base_path.display()));
    log_info(&format!("匹配模式: {}", pattern));
    log_info(&format!("目标文件夹: {}", dir_name));
    if args.dry_run {
        log_info("[模拟运行] 不会实际执行操作");
    }

    let scanner = Scanner::new(&base_path, args.recursive);
    let all_files = scanner.scan()?;
    log_info(&format!("扫描到 {} 个文件", all_files.len()));

    let config_name = args.config.clone();
    if let Some(config_name) = config_name {
        apply_config_options(&mut args, &config_name)?;
    }

    let matcher_config = MatcherConfig {
        pattern: pattern.clone(),
        use_regex: args.regex,
        use_glob: args.glob,
        ignore_case: args.ignore_case,
        extensions: args.extension.clone(),
        file_type: args.file_type.clone(),
    };

    let matcher = Matcher::new(matcher_config)?;
    let matched_files = matcher.filter(&all_files);

    if matched_files.is_empty() {
        return Err(IoZeroError::NoMatchingFiles);
    }

    let total_size = calculate_total_size(&matched_files);

    println!("找到 {} 个匹配的文件:", matched_files.len());
    for f in &matched_files {
        println!("  {}", f.display());
    }

    let target_dir = base_path.join(&dir_name);
    if !args.dry_run {
        std::fs::create_dir_all(&target_dir)?;
        log_info(&format!("目录 '{}' 已准备就绪", target_dir.display()));
    } else {
        println!("[模拟] 会创建目录: {}", target_dir.display());
    }

    if !args.dry_run && !args.yes {
        confirm_with_details(matched_files.len(), &dir_name, total_size, false)?;
    }

    let mut log = OperationLog::new();
    let file_ops = FileOperations::new(op_type, args.force, args.dry_run);

    let mut progress = ProgressTracker::new(matched_files.len());

    let target_dir_clone = target_dir.clone();
    let log_path_opt = args.log_file.clone();

    let (results, logs): (Vec<bool>, Vec<Vec<OperationRecord>>) = if args.parallel {
        matched_files
            .par_iter()
            .map(|file| {
                let dst = target_dir_clone.join(file.file_name().unwrap());
                let mut local_log = OperationLog::new();
                let result = file_ops.execute(file, &dst, Some(&mut local_log));
                (result.is_ok(), local_log.records().to_vec())
            })
            .unzip()
    } else {
        let mut results = Vec::new();
        for file in matched_files.iter() {
            let dst = target_dir.join(file.file_name().unwrap());
            let result = file_ops.execute(file, &dst, Some(&mut log));
            results.push(result.is_ok());
        }
        (results, Vec::new())
    };

    for local_records in logs {
        log.extend(local_records.as_slice());
    }

    for success in results {
        if success {
            progress.increment_success();
        } else {
            progress.increment_fail();
        }
    }

    progress.finish();
    progress.print_summary();

    if let Some(log_path) = log_path_opt {
        log.save(&log_path)?;
        log_info(&format!("操作日志已保存到: {}", log_path.display()));
    }

    Ok(())
}

fn execute_undo(args: cli::UndoArgs) -> Result<()> {
    init_logger(args.verbose, None)?;

    log_info(&format!("加载操作日志: {}", args.log_file.display()));
    let records = OperationLog::load(&args.log_file)?;

    println!("找到 {} 条操作记录，将按逆序撤销", records.len());

    if !args.dry_run {
        print!("确认撤销？(y/N): ");
        std::io::stdout().flush()?;
        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;
        if input.trim() != "y" && input.trim() != "Y" {
            return Err(IoZeroError::UserCancelled);
        }
    }

    FileOperations::undo(&records, args.dry_run)?;

    if !args.dry_run {
        println!("撤销完成！");
        std::fs::remove_file(&args.log_file)?;
        log_info(&format!("操作日志已删除: {}", args.log_file.display()));
    }

    Ok(())
}

fn resolve_args(args: &CommonArgs) -> Result<(String, PathBuf, String)> {
    if let Some(config_name) = &args.config {
        let config_path = config::find_config_file()
            .ok_or_else(|| IoZeroError::ConfigError("未找到配置文件".to_string()))?;

        let config = Config::load_toml(&config_path)?;
        let rule = config.get_rule(config_name)?;

        let pattern = rule.pattern.clone();
        let path = PathBuf::from(rule.path.as_deref().unwrap_or("."));
        let dir_name = rule.dir_name.clone().unwrap_or_else(|| pattern.clone());

        Ok((pattern, path, dir_name))
    } else {
        let pattern = args
            .pattern
            .clone()
            .ok_or_else(|| IoZeroError::InvalidPath("必须提供匹配模式".to_string()))?;
        let path = args
            .path
            .clone()
            .ok_or_else(|| IoZeroError::InvalidPath("必须提供工作目录".to_string()))?;
        let dir_name = args.dir_name.clone().unwrap_or_else(|| pattern.clone());

        Ok((pattern, path, dir_name))
    }
}

fn apply_config_options(args: &mut CommonArgs, config_name: &str) -> Result<()> {
    let config_path = config::find_config_file()
        .ok_or_else(|| IoZeroError::ConfigError("未找到配置文件".to_string()))?;

    let config = Config::load_toml(&config_path)?;
    let rule = config.get_rule(config_name)?;

    args.recursive = rule.recursive.unwrap_or(false);
    args.ignore_case = rule.ignore_case.unwrap_or(false);
    args.regex = rule.regex.unwrap_or(false);
    args.glob = rule.glob.unwrap_or(false);
    args.extension = rule.extension.clone();
    args.file_type = rule.file_type.clone();

    Ok(())
}

fn calculate_total_size(files: &[PathBuf]) -> u64 {
    files
        .iter()
        .filter_map(|f| std::fs::metadata(f).ok())
        .map(|m| m.len())
        .sum()
}
