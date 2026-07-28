fn main() {
    if let Err(e) = io_zero::run() {
        eprintln!("错误: {}", e);
        std::process::exit(1);
    }
}
