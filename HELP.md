# IO-Zero 帮助文档

IO-Zero 是一个功能强大的文件管理命令行工具，支持文件搜索、匹配、移动、复制等操作。

## 目录

1. [安装](#安装)
2. [基本用法](#基本用法)
3. [子命令](#子命令)
4. [通用参数](#通用参数)
5. [匹配模式](#匹配模式)
6. [配置文件](#配置文件)
7. [使用案例](#使用案例)

---

## 安装

```bash
# 克隆项目
git clone <repository-url>
cd io-zero

# 编译
cargo build --release

# 使用
./target/release/io-zero --help
```

---

## 基本用法

```bash
io-zero <SUBCOMMAND> [OPTIONS] [PATTERN] [PATH] [DIR_NAME]
```

---

## 子命令

### move - 移动匹配的文件

将匹配的文件移动到目标文件夹。

```bash
io-zero move [OPTIONS] [PATTERN] [PATH] [DIR_NAME]
```

### copy - 复制匹配的文件

将匹配的文件复制到目标文件夹（原文件保留）。

```bash
io-zero copy [OPTIONS] [PATTERN] [PATH] [DIR_NAME]
```

### symlink - 创建符号链接

为匹配的文件创建符号链接。

```bash
io-zero symlink [OPTIONS] [PATTERN] [PATH] [DIR_NAME]
```

### hardlink - 创建硬链接

为匹配的文件创建硬链接。

```bash
io-zero hardlink [OPTIONS] [PATTERN] [PATH] [DIR_NAME]
```

### undo - 撤销操作

根据操作日志撤销上次操作。

```bash
io-zero undo [OPTIONS] <LOG_FILE>
```

---

## 通用参数

| 参数 | 简写 | 说明 |
|------|------|------|
| `--force` | `-f` | 强制覆盖已存在的目标文件 |
| `--dry-run` | `-n` | 模拟运行（只显示操作，不实际执行） |
| `--recursive` | `-r` | 递归扫描子目录 |
| `--regex` | - | 使用正则表达式匹配 |
| `--glob` | - | 使用通配符匹配 |
| `--ignore-case` | - | 大小写不敏感匹配 |
| `--extension <EXT>` | - | 按文件扩展名过滤（逗号分隔） |
| `--file-type <TYPE>` | - | 按文件类型过滤 |
| `--config <NAME>` | - | 使用配置文件中的规则 |
| `--yes` | `-y` | 跳过确认提示 |
| `--parallel` | - | 并行处理文件 |
| `--log-file <PATH>` | - | 输出操作日志到文件 |
| `--verbose` | `-v` | 详细输出 |

### 文件类型过滤 (`--file-type`)

支持的文件类型：
- `image` - 图片文件（JPG, PNG, GIF 等）
- `video` - 视频文件（MP4, AVI, MKV 等）
- `audio` - 音频文件（MP3, WAV, FLAC 等）
- `document` - 文档文件（PDF, DOC, TXT 等）
- `archive` - 压缩文件（ZIP, TAR, RAR 等）

---

## 匹配模式

IO-Zero 支持多种文件匹配模式：

### 1. 子串匹配（默认）

匹配文件名中包含指定子串的文件。

```bash
io-zero move doc .           # 移动文件名包含 "doc" 的文件
```

### 2. 正则表达式匹配

使用正则表达式进行精确匹配。

```bash
io-zero move ".*\.log$" . logs --regex    # 匹配所有 .log 文件
```

### 3. 通配符匹配（Glob）

使用 shell 风格的通配符匹配。

```bash
io-zero move "*.txt" . text_files --glob  # 匹配所有 .txt 文件
```

### 4. 大小写不敏感匹配

```bash
io-zero move IMAGE . images --ignore-case  # 匹配 image, Image, IMAGE 等
```

### 5. 文件扩展名过滤

```bash
io-zero move "." . images --extension jpg,png,gif  # 只处理图片扩展名
```

---

## 配置文件

IO-Zero 支持通过配置文件预设操作规则。配置文件支持 TOML 和 JSON 格式。

### 配置文件格式

```toml
# io-zero.toml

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

### 使用配置文件

```bash
io-zero move --config images -y
io-zero copy --config documents -y
```

### 配置项说明

| 配置项 | 类型 | 说明 |
|--------|------|------|
| `pattern` | string | 匹配模式（必需） |
| `path` | string | 工作目录（默认当前目录） |
| `dir_name` | string | 目标文件夹名（默认等于 pattern） |
| `force` | bool | 强制覆盖（默认 false） |
| `recursive` | bool | 递归扫描（默认 false） |
| `regex` | bool | 使用正则表达式（默认 false） |
| `glob` | bool | 使用通配符（默认 false） |
| `ignore_case` | bool | 大小写不敏感（默认 false） |
| `extension` | array | 文件扩展名列表 |
| `file_type` | string | 文件类型（image/video/audio/document/archive） |

---

## 使用案例

### 案例 1：基础文件整理

将当前目录下所有包含 "temp" 的文件移动到 temp 文件夹。

```bash
io-zero move temp . -y
```

### 案例 2：递归扫描

递归扫描下载目录，将所有图片文件移动到图片文件夹。

```bash
io-zero move "." ~/Downloads ~/Pictures -r --extension jpg,png,gif -y
```

### 案例 3：正则表达式匹配

将所有日期格式命名的文件移动到归档文件夹。

```bash
io-zero move ".*202[4-9]-\d{2}-\d{2}.*" . archives --regex -y
```

### 案例 4：复制文件

复制所有 PDF 文档到文档文件夹。

```bash
io-zero copy "." ~/Downloads ~/Documents --extension pdf -y
```

### 案例 5：模拟运行

预览操作，不实际执行。

```bash
io-zero move log . --dry-run
```

### 案例 6：强制覆盖

移动文件并覆盖已存在的同名文件。

```bash
io-zero move report . reports -f -y
```

### 案例 7：操作日志与撤销

执行操作并保存日志，之后可以撤销。

```bash
# 执行操作并保存日志
io-zero move img . images --log-file op.log -y

# 撤销操作
io-zero undo op.log
```

### 案例 8：使用配置文件

使用预设规则整理文件。

```bash
io-zero move --config images -y
```

### 案例 9：并行处理

大量文件时使用并行处理提高速度。

```bash
io-zero move img . images -r --parallel -y
```

### 案例 10：按文件类型过滤

移动所有图片文件（根据 MIME 类型检测）。

```bash
io-zero move "." ~/Downloads ~/Pictures --file-type image -r -y
```

---

## 输出示例

### 操作完成摘要

```
找到 5 个匹配的文件:
  /home/user/Downloads/image1.jpg
  /home/user/Downloads/image2.png
  /home/user/Downloads/photos/image3.jpg
  /home/user/Downloads/photos/image4.gif
  /home/user/Downloads/archive/image5.webp

操作完成！
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
成功: 5 个文件
跳过: 0 个文件
失败: 0 个文件
总耗时: 0.52 秒
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
```

### 模拟运行输出

```
[模拟] 会创建目录: ./images
[模拟] Move '/home/user/Downloads/image1.jpg' -> './images/image1.jpg'
[模拟] Move '/home/user/Downloads/image2.png' -> './images/image2.png'
```

### 操作日志格式

```json
[
  {
    "op_type": "Move",
    "source": "/home/user/Downloads/image1.jpg",
    "destination": "./images/image1.jpg",
    "timestamp": 1704067200
  }
]
```

---

## 退出码

| 退出码 | 说明 |
|--------|------|
| 0 | 操作成功 |
| 1 | 发生错误 |
| 2 | CLI 参数错误 |

---

## 技术说明

### 跨文件系统支持

当源文件和目标目录不在同一文件系统时，`move` 操作会自动回退到 `copy + remove` 方式。

### 并行处理

使用 `--parallel` 参数时，文件操作会使用 Rayon 并行执行，适用于大量文件处理。

### 文件类型检测

使用 `infer` 库进行文件类型检测，基于文件内容的魔术字节（magic bytes）识别，比仅依赖扩展名更准确。
