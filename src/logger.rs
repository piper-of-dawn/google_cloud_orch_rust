#[derive(Copy, Clone, Debug)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

pub fn log(component: &str, level: LogLevel, message: &str) {
    let level_str = match level {
        LogLevel::Info => "INFO",
        LogLevel::Warn => "WARN",
        LogLevel::Error => "ERROR",
    };

    println!("[{component}][{level_str}] {message}");
}
