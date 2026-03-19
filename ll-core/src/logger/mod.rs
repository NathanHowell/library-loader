mod console;

pub use console::ConsoleLogger;

pub trait Logger: Send + Sync {
    fn info(&self, data: String);
    fn error(&self, data: String);
}

#[macro_export]
macro_rules! log_info {
    ($loggers:expr, $msg:expr) => {
        for l in $loggers {
            l.info(format!("{}", $msg))
        }
    };
}

#[macro_export]
macro_rules! log_error {
    ($loggers:expr, $msg:expr) => {
        for l in $loggers {
            l.error(format!("{}", $msg))
        }
    };
}

#[macro_export]
macro_rules! log_if_error {
    ($loggers:expr, $res:expr) => {
        if let Err(e) = $res {
            for l in $loggers {
                l.error(format!("{:?}", e))
            }
        }
    };
}
