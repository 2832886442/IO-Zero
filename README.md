# IO-Zero

<p align="center">
  <strong>强大的文件管理命令行工具</strong>
</p>

<p align="center">
  <a href="#功能特性">功能特性</a> ·
  <a href="#安装">安装</a> ·
  <a href="#快速开始">快速开始</a> ·
  <a href="#使用文档">使用文档</a> ·
  <a href="#配置文件">配置文件</a>
</p>

---

## 功能特性

- **多种匹配模式** — 支持子串匹配、正则表达式、通配符（glob）
- **递归扫描** — 支持递归扫描子目录中的文件
- **多种操作** — 移动、复制、创建符号链接、创建硬链接
- **跨文件系统** — 自动处理跨文件系统的文件移动（copy + remove 回退）
- **并行处理** — 使用 Rayon 并行处理大量文件
- **进度显示** — 实时进度条和操作统计摘要
- **操作日志** — 记录操作历史，支持撤销
- **配置文件** — 支持 TOML 配置文件预设规则
- **文件类型过滤** — 按扩展名或 MIME 类型过滤
- **模拟运行** — 预览操作而不实际执行
- **大小写不敏感** — 灵活的文件名匹配

## 安装

### 从源码编译

```bash
git clone https://github.com/2832886442/IO-Zero.git
cd IO-Zero
cargo build --release
```

编译完成后，二进制文件位于 `./target/release/io-zero`。

### 前置要求

- Rust 1.85+（使用 Edition 2024）

## 快速开始

```bash
# 移动文件名包含 "doc" 的文件到 doc 文件夹
io-zero move doc .

# 递归扫描，将所有图片移动到 images 文件夹
io-zero move "." ~/Downloads ~/Pictures -r --extension jpg,png,gif -y

# 模拟运行，预览操作
io-zero move log . --dry-run

# 使用配置文件规则
io-zero move --config images -y
```

## 使用文档

详细的使用文档请参考 [HELP.md](HELP.md)。

### 子命令

| 命令 | 说明 |
|------|------|
| `move` | 移动匹配的文件 |
| `copy` | 复制匹配的文件 |
| `symlink` | 创建符号链接 |
| `hardlink` | 创建硬链接 |
| `undo` | 撤销上次操作 |

### 通用参数

| 参数 | 简写 | 说明 |
|------|------|------|
| `--force` | `-f` | 强制覆盖已存在的目标文件 |
| `--dry-run` | `-n` | 模拟运行（只显示操作，不实际执行） |
| `--recursive` | `-r` | 递归扫描子目录 |
| `--regex` | - | 使用正则表达式匹配 |
| `--glob` | - | 使用通配符匹配 |
| `--ignore-case` | - | 大小写不敏感匹配 |
| `--extension <EXT>` | - | 按文件扩展名过滤（逗号分隔） |
| `--file-type <TYPE>` | - | 按文件类型过滤（image/video/audio/document/archive） |
| `--config <NAME>` | - | 使用配置文件中的规则 |
| `--yes` | `-y` | 跳过确认提示 |
| `--parallel` | - | 并行处理文件 |
| `--log-file <PATH>` | - | 输出操作日志到文件 |
| `--verbose` | `-v` | 详细输出 |

### 匹配模式示例

```bash
# 子串匹配（默认）
io-zero move doc . documents

# 正则表达式匹配
io-zero move ".*\.log$" . logs --regex

# 通配符匹配
io-zero move "*.txt" . text_files --glob

# 大小写不敏感
io-zero move IMAGE . images --ignore-case

# 扩展名过滤
io-zero move "." . photos --extension jpg,png,gif
```

## 配置文件

在项目根目录创建 `io-zero.toml` 文件：

```toml
[images]
pattern = "image"
path = "./photos"
dir_name = "./images"
recursive = true
ignore_case = true
extension = ["jpg", "png", "gif"]

[documents]
pattern = "report"
path = "./docs"
dir_name = "./reports"
force = true
extension = ["pdf", "docx"]

[logs]
pattern = ".*\\.log$"
path = "./"
dir_name = "./logs"
regex = true
recursive = true
```

使用配置文件：

```bash
io-zero move --config images -y
io-zero copy --config documents -y
```

## 操作日志与撤销

```bash
# 执行操作并保存日志
io-zero move img . images --log-file op.log -y

# 撤销操作
io-zero undo op.log

# 模拟撤销
io-zero undo op.log --dry-run
```

## 项目结构

```
src/
├── main.rs        # 程序入口
├── lib.rs         # 模块组织和核心流程
├── cli.rs         # CLI 参数定义（clap derive）
├── error.rs       # 自定义错误类型（thiserror）
├── scanner.rs     # 目录扫描（支持递归）
├── matcher.rs     # 文件匹配（子串/正则/glob/文件类型）
├── operations.rs  # 文件操作（移动/复制/链接/撤销）
├── confirm.rs     # 用户确认交互
├── progress.rs    # 进度条和统计摘要（indicatif）
├── config.rs      # 配置文件支持（TOML）
└── logger.rs      # 日志模块（tracing）
```

## 技术栈

| 库 | 用途 |
|----|------|
| [clap](https://crates.io/crates/clap) | CLI 参数解析 |
| [thiserror](https://crates.io/crates/thiserror) | 自定义错误类型 |
| [regex](https://crates.io/crates/regex) | 正则表达式匹配 |
| [globset](https://crates.io/crates/globset) | 通配符匹配 |
| [indicatif](https://crates.io/crates/indicatif) | 进度条 |
| [rayon](https://crates.io/crates/rayon) | 并行处理 |
| [tracing](https://crates.io/crates/tracing) | 结构化日志 |
| [serde](https://crates.io/crates/serde) / [toml](https://crates.io/crates/toml) | 序列化和配置文件 |
| [infer](https://crates.io/crates/infer) | 文件类型检测 |

## License

[MIT](LICENSE)
