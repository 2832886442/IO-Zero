use clap::Parser;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "io-zero",
    version,
    about = "强大的文件管理 CLI 工具",
    long_about = r#"
IO-Zero: 一个功能强大的文件管理命令行工具，支持文件搜索、匹配、移动、复制等操作。

主要功能:
  - 支持多种匹配模式（子串、正则、通配符）
  - 递归扫描子目录
  - 跨文件系统文件操作
  - 进度条和统计摘要
  - 配置文件支持
  - 操作日志和撤销功能

使用示例:
  io-zero move doc .              # 移动当前目录下文件名含 "doc" 的文件到 ./doc
  io-zero move img ./pics -r      # 递归扫描 ./pics 下文件名含 "img" 的文件到 ./img
  io-zero copy log . logs -f      # 复制并强制覆盖 logs 目录中的同名文件
  io-zero move tmp -n             # 预览将要执行的操作（不实际执行）
  io-zero move --config images    # 使用配置文件中定义的规则
  io-zero undo operation.log      # 撤销上次操作
"#
)]
#[command(subcommand_required = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Parser)]
pub enum Commands {
    /// 移动匹配的文件
    Move(MoveArgs),
    /// 复制匹配的文件
    Copy(CopyArgs),
    /// 创建符号链接
    Symlink(SymlinkArgs),
    /// 创建硬链接
    Hardlink(HardlinkArgs),
    /// 撤销上次操作
    Undo(UndoArgs),
}

#[derive(Debug, Parser)]
pub struct CommonArgs {
    /// 文件名中共通的子串或匹配模式
    #[arg(required_unless_present = "config")]
    pub pattern: Option<String>,

    /// 工作目录（默认当前目录）
    #[arg(default_value = ".", required_unless_present = "config")]
    pub path: Option<PathBuf>,

    /// 目标文件夹名（默认为匹配模式）
    pub dir_name: Option<String>,

    /// 强制覆盖已存在的目标文件
    #[arg(short, long)]
    pub force: bool,

    /// 模拟运行（只显示操作，不实际执行）
    #[arg(short, long)]
    pub dry_run: bool,

    /// 递归扫描子目录
    #[arg(short, long)]
    pub recursive: bool,

    /// 使用正则表达式匹配
    #[arg(long)]
    pub regex: bool,

    /// 使用通配符匹配（glob）
    #[arg(long)]
    pub glob: bool,

    /// 大小写不敏感匹配
    #[arg(long)]
    pub ignore_case: bool,

    /// 按文件扩展名过滤（逗号分隔）
    #[arg(long, value_delimiter = ',')]
    pub extension: Option<Vec<String>>,

    /// 按文件类型过滤（image/video/audio/document/archive）
    #[arg(long)]
    pub file_type: Option<String>,

    /// 使用配置文件
    #[arg(long)]
    pub config: Option<String>,

    /// 跳过确认提示
    #[arg(short, long)]
    pub yes: bool,

    /// 并行处理文件
    #[arg(long)]
    pub parallel: bool,

    /// 输出日志文件
    #[arg(long)]
    pub log_file: Option<PathBuf>,

    /// 详细输出
    #[arg(short, long)]
    pub verbose: bool,
}

#[derive(Debug, Parser)]
pub struct MoveArgs {
    #[command(flatten)]
    pub common: CommonArgs,
}

#[derive(Debug, Parser)]
pub struct CopyArgs {
    #[command(flatten)]
    pub common: CommonArgs,
}

#[derive(Debug, Parser)]
pub struct SymlinkArgs {
    #[command(flatten)]
    pub common: CommonArgs,
}

#[derive(Debug, Parser)]
pub struct HardlinkArgs {
    #[command(flatten)]
    pub common: CommonArgs,
}

#[derive(Debug, Parser)]
pub struct UndoArgs {
    /// 操作日志文件路径
    pub log_file: PathBuf,

    /// 模拟撤销（只显示操作）
    #[arg(short, long)]
    pub dry_run: bool,

    /// 详细输出
    #[arg(short, long)]
    pub verbose: bool,
}
