
use std::io::Write;
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn is_tty() -> bool {
    unsafe { libc_isatty(2) != 0 }
}

unsafe extern "C" {
    #[link_name = "isatty"]
    fn libc_isatty(fd: i32) -> i32;
}

fn no_color() -> bool {
    std::env::var_os("NO_COLOR").is_some()
}

struct Style {
    color: bool,
}

impl Style {
    fn new() -> Self {
        Self { color: !no_color() }
    }

    fn bold(&self, s: &str) -> String {
        if self.color { format!("\x1b[1m{}\x1b[0m", s) } else { s.to_string() }
    }

    fn dim(&self, s: &str) -> String {
        if self.color { format!("\x1b[2m{}\x1b[0m", s) } else { s.to_string() }
    }

    fn green(&self, s: &str) -> String {
        if self.color { format!("\x1b[32m{}\x1b[0m", s) } else { s.to_string() }
    }

    fn bold_green(&self, s: &str) -> String {
        if self.color { format!("\x1b[1;32m{}\x1b[0m", s) } else { s.to_string() }
    }

    fn dim_italic(&self, s: &str) -> String {
        if self.color { format!("\x1b[2;3m{}\x1b[0m", s) } else { s.to_string() }
    }

    fn bold_white(&self, s: &str) -> String {
        if self.color { format!("\x1b[1;37m{}\x1b[0m", s) } else { s.to_string() }
    }
}

pub enum ProgressMsg {
    CompileProgress {
        step: usize,
        total_steps: usize,
        file_index: usize,
        total_files: usize,
        filename: String,
        functions: Vec<String>,
    },
    StepUpdate {
        step: usize,
        total_steps: usize,
        name: String,
        detail: String,
    },
    StepFinish {
        step: usize,
        total_steps: usize,
        name: String,
        summary: String,
    },
    Done {
        binary: String,
        size_bytes: u64,
        total_secs: f64,
    },
    /// Build failed.
    Failed,
}

pub struct BuildProgress {
    tx: mpsc::Sender<ProgressMsg>,
    _handle: Option<std::thread::JoinHandle<()>>,
    start: Instant,
    total_steps: usize,
}

impl BuildProgress {
    pub fn new(total_steps: usize) -> Self {
        let (tx, rx) = mpsc::channel::<ProgressMsg>();
        let handle = std::thread::spawn(move || {
            render_loop(rx);
        });
        Self {
            tx,
            _handle: Some(handle),
            start: Instant::now(),
            total_steps,
        }
    }

    pub fn send(&self, msg: ProgressMsg) {
        let _ = self.tx.send(msg);
    }

    pub fn step_update(&self, step: usize, name: &str, detail: &str) {
        self.send(ProgressMsg::StepUpdate {
            step,
            total_steps: self.total_steps,
            name: name.to_string(),
            detail: detail.to_string(),
        });
    }

    pub fn step_finish(&self, step: usize, name: &str, summary: &str) {
        self.send(ProgressMsg::StepFinish {
            step,
            total_steps: self.total_steps,
            name: name.to_string(),
            summary: summary.to_string(),
        });
    }

    pub fn compile_file(
        &self,
        step: usize,
        file_index: usize,
        total_files: usize,
        filename: &str,
        functions: &[String],
    ) {
        self.send(ProgressMsg::CompileProgress {
            step,
            total_steps: self.total_steps,
            file_index,
            total_files,
            filename: filename.to_string(),
            functions: functions.to_vec(),
        });
    }

    pub fn done(&self, binary: &str, size_bytes: u64) {
        let total = self.start.elapsed().as_secs_f64();
        self.send(ProgressMsg::Done {
            binary: binary.to_string(),
            size_bytes,
            total_secs: total,
        });
        std::thread::sleep(Duration::from_millis(20));
    }

    pub fn failed(&self) {
        self.send(ProgressMsg::Failed);
        std::thread::sleep(Duration::from_millis(20));
    }
}

impl Drop for BuildProgress {
    fn drop(&mut self) {
    }
}

fn render_loop(rx: mpsc::Receiver<ProgressMsg>) {
    let tty = is_tty();
    let style = Style::new();
    let mut lines_on_screen: usize = 0;

    loop {
        let msg = match rx.recv() {
            Ok(m) => m,
            Err(_) => break,
        };

        match msg {
            ProgressMsg::CompileProgress {
                step,
                total_steps,
                file_index,
                total_files,
                filename,
                functions,
            } => {
                if !tty {
                    continue; // non-TTY only shows finished steps
                }

                clear_block(&mut lines_on_screen);

                let short = short_filename(&filename);
                let fn_display: Vec<&str> = functions
                    .iter()
                    .rev()
                    .take(4)
                    .map(|s| s.as_str())
                    .collect();

                let mut lines = Vec::new();

                lines.push(format!(
                    "{} {}",
                    style.bold_white(&format!("[{}/{}]", step, total_steps)),
                    style.bold("Compile"),
                ));

                let is_last_file = file_index == total_files;
                let branch = if is_last_file {
                    style.dim("\u{2514}\u{2500}")
                } else {
                    style.dim("\u{251c}\u{2500}")
                };
                lines.push(format!(
                    "{} {} {}",
                    branch,
                    style.dim(&format!("[{}/{}]", file_index, total_files)),
                    short,
                ));

                let pipe = if is_last_file {
                    style.dim("   ")
                } else {
                    style.dim("\u{2502}  ")
                };
                for (i, fname) in fn_display.iter().enumerate() {
                    let sub_branch = if i == fn_display.len() - 1 {
                        style.dim("\u{2514}\u{2500}")
                    } else {
                        style.dim("\u{251c}\u{2500}")
                    };
                    lines.push(format!(
                        "{} {} {}",
                        pipe,
                        sub_branch,
                        style.dim_italic(fname),
                    ));
                }

                write_lines(&lines, &mut lines_on_screen);
            }

            ProgressMsg::StepUpdate {
                step,
                total_steps,
                name,
                detail,
            } => {
                if !tty {
                    continue;
                }

                clear_block(&mut lines_on_screen);

                let mut lines = Vec::new();
                lines.push(format!(
                    "{} {}",
                    style.bold_white(&format!("[{}/{}]", step, total_steps)),
                    style.bold(&name),
                ));
                lines.push(format!(
                    "{} {}",
                    style.dim("\u{2514}\u{2500}"),
                    style.dim(&detail),
                ));

                write_lines(&lines, &mut lines_on_screen);
            }

            ProgressMsg::StepFinish {
                step,
                total_steps,
                name,
                summary,
            } => {
                if tty {
                    clear_block(&mut lines_on_screen);
                }
                let line = if tty {
                    format!(
                        "{} {:<14} {}",
                        style.bold_white(&format!("[{}/{}]", step, total_steps)),
                        style.bold(&name),
                        style.green(&summary),
                    )
                } else {
                    format!("[{}/{}] {}: {}", step, total_steps, name, summary)
                };
                eprintln!("{}", line);
                lines_on_screen = 0;
            }

            ProgressMsg::Done {
                binary,
                size_bytes,
                total_secs,
            } => {
                if tty {
                    clear_block(&mut lines_on_screen);
                }
                let size_str = format_size(size_bytes);
                let line = if tty {
                    format!(
                        "    {}",
                        style.bold_green(&format!(
                            "{}    {}    {:.1}s total",
                            binary, size_str, total_secs
                        )),
                    )
                } else {
                    format!(
                        "Done: {} ({}) in {:.1}s",
                        binary, size_str, total_secs
                    )
                };
                eprintln!("{}", line);
                break;
            }

            ProgressMsg::Failed => {
                if tty {
                    clear_block(&mut lines_on_screen);
                }
                break;
            }
        }
    }
}

fn clear_block(lines_on_screen: &mut usize) {
    if *lines_on_screen > 0 {
        let mut stderr = std::io::stderr().lock();
        for _ in 0..*lines_on_screen {
            let _ = write!(stderr, "\x1b[1A\x1b[2K");
        }
        let _ = stderr.flush();
        *lines_on_screen = 0;
    }
}

fn write_lines(lines: &[String], lines_on_screen: &mut usize) {
    let mut stderr = std::io::stderr().lock();
    for line in lines {
        let _ = writeln!(stderr, "{}", line);
    }
    let _ = stderr.flush();
    *lines_on_screen = lines.len();
}

fn short_filename(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .and_then(|f| f.to_str())
        .unwrap_or(path)
        .to_string()
}

fn format_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1}M", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{}K", bytes / 1024)
    } else {
        format!("{}B", bytes)
    }
}
