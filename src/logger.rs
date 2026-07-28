use crate::error::Result;
use std::path::Path;
use tracing::{debug, error, info, warn};
use tracing_subscriber;

pub fn init_logger(verbose: bool, log_file: Option<&Path>) -> Result<()> {
    let log_level = if verbose { "debug" } else { "info" };

    let filter = tracing_subscriber::EnvFilter::new(format!("io_zero={}", log_level));

    if let Some(log_path) = log_file {
        let file = std::fs::File::create(log_path)?;
        tracing_subscriber::fmt()
            .with_writer(file)
            .with_env_filter(filter)
            .with_ansi(false)
            .init();
        return Ok(());
    }

    tracing_subscriber::fmt().with_env_filter(filter).init();
    Ok(())
}

pub fn log_info(message: &str) {
    info!("{}", message);
}

pub fn log_warn(message: &str) {
    warn!("{}", message);
}

pub fn log_error(message: &str) {
    error!("{}", message);
}

pub fn log_debug(message: &str) {
    debug!("{}", message);
}

pub fn log_file_operation(source: &str, destination: &str, success: bool, error_msg: Option<&str>) {
    if success {
        info!("成功: {} -> {}", source, destination);
    } else {
        if let Some(msg) = error_msg {
            error!("失败: {} -> {} - {}", source, destination, msg);
        } else {
            error!("失败: {} -> {}", source, destination);
        }
    }
}
