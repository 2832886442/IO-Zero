use thiserror::Error;

#[derive(Error, Debug)]
pub enum IoZeroError {
    #[error("路径错误: {0}")]
    InvalidPath(String),

    #[error("路径不存在: {0}")]
    PathNotFound(String),

    #[error("不是有效的目录: {0}")]
    NotADirectory(String),

    #[error("没有找到匹配的文件")]
    NoMatchingFiles,

    #[error("文件操作失败: {0}")]
    FileOperationFailed(String),

    #[error("目标文件已存在: {0}")]
    TargetExists(String),

    #[error("无法覆盖目录: {0}")]
    CannotOverwriteDirectory(String),

    #[error("正则表达式错误: {0}")]
    RegexError(#[from] regex::Error),

    #[error("glob 模式错误: {0}")]
    GlobError(#[from] globset::Error),

    #[error("配置文件错误: {0}")]
    ConfigError(String),

    #[error("配置文件解析失败: {0}")]
    ConfigParseError(#[from] toml::de::Error),

    #[error("IO错误: {0}")]
    IoError(#[from] std::io::Error),

    #[error("用户取消操作")]
    UserCancelled,

    #[error("操作日志错误: {0}")]
    OperationLogError(String),

    #[error("无效的操作类型: {0}")]
    InvalidOperationType(String),

    #[error("文件类型检测失败: {0}")]
    FileTypeDetectionFailed(String),

    #[error("JSON 序列化错误: {0}")]
    JsonError(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, IoZeroError>;
