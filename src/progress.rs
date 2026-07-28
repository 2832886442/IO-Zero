use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use std::time::Instant;

pub struct ProgressTracker {
    progress: ProgressBar,
    start_time: Instant,
    success_count: usize,
    skip_count: usize,
    fail_count: usize,
}

impl ProgressTracker {
    pub fn new(total: usize) -> Self {
        let progress = ProgressBar::new(total as u64);
        progress.set_style(ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({percent}%)")
            .unwrap()
            .progress_chars("#>-"));

        ProgressTracker {
            progress,
            start_time: Instant::now(),
            success_count: 0,
            skip_count: 0,
            fail_count: 0,
        }
    }

    pub fn increment_success(&mut self) {
        self.success_count += 1;
        self.progress.inc(1);
    }

    pub fn increment_skip(&mut self) {
        self.skip_count += 1;
        self.progress.inc(1);
    }

    pub fn increment_fail(&mut self) {
        self.fail_count += 1;
        self.progress.inc(1);
    }

    pub fn finish(&mut self) {
        self.progress.finish();
    }

    pub fn print_summary(&self) {
        let elapsed = self.start_time.elapsed();
        let elapsed_secs =
            elapsed.as_secs() as f64 + elapsed.subsec_nanos() as f64 / 1_000_000_000.0;

        println!("\n操作完成！");
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        println!("成功: {} 个文件", self.success_count);
        println!("跳过: {} 个文件", self.skip_count);
        println!("失败: {} 个文件", self.fail_count);
        println!("总耗时: {:.2} 秒", elapsed_secs);
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    }
}

pub struct MultiProgressTracker {
    multi: MultiProgress,
    bars: Vec<ProgressBar>,
}

impl MultiProgressTracker {
    pub fn new() -> Self {
        MultiProgressTracker {
            multi: MultiProgress::new(),
            bars: Vec::new(),
        }
    }

    pub fn add_progress(&mut self, total: usize, message: &str) -> usize {
        let bar = self.multi.add(ProgressBar::new(total as u64));
        bar.set_style(
            ProgressStyle::default_bar()
                .template("{msg} [{elapsed_precise}] [{bar:30.cyan/blue}] {pos}/{len}")
                .unwrap(),
        );
        bar.set_message(message.to_string());
        self.bars.push(bar);
        self.bars.len() - 1
    }

    pub fn increment(&mut self, index: usize) {
        if let Some(bar) = self.bars.get_mut(index) {
            bar.inc(1);
        }
    }

    pub fn finish_all(&mut self) {
        for bar in &mut self.bars {
            bar.finish();
        }
    }
}
