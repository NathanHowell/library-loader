pub struct ConsoleLogger;

impl ConsoleLogger {
    pub fn new() -> Box<Self> {
        Box::new(Self)
    }
}

impl super::Logger for ConsoleLogger {
    fn info(&self, data: String) {
        println!("{}", data)
    }
    fn error(&self, data: String) {
        eprintln!("{}", data)
    }
}
