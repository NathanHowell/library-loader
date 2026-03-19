use {
    crate::{config::Config, cse::CSE, epw::Epw, error::Result, format::Format},
    event::WatcherEvent,
    notify::{
        event::CreateKind as NotifyCreateKind, EventKind as NotifyEventKind,
        Watcher as NotifyWatcher,
    },
    std::{
        ffi::OsString,
        path::PathBuf,
        sync::{mpsc, Arc},
        thread::{self, JoinHandle},
    },
};

mod event;

pub struct Watcher {
    token: String,
    watch_path: PathBuf,
    formats: Arc<Vec<Format>>,
    thread: Option<(
        JoinHandle<()>,
        mpsc::Sender<WatcherEvent>,
        notify::RecommendedWatcher,
    )>,
    recursive: bool,
}

impl Watcher {
    pub fn new(config: Config, token: String) -> Result<Self> {
        Ok(Self {
            token,
            watch_path: PathBuf::from(shellexpand::full(&config.settings.watch_path)?.as_ref()),
            formats: Arc::new(config.formats()?),
            thread: None,
            recursive: config.settings.recursive,
        })
    }

    pub fn start(&mut self) -> Result<()> {
        let (tx, rx) = mpsc::channel();
        let ntx = tx.clone();

        let mut w: notify::RecommendedWatcher = notify::Watcher::new(
            move |evt| {
                if let Err(e) = ntx.send(WatcherEvent::NotifyResult(evt)) {
                    log::error!("{:?}", e);
                }
            },
            notify::Config::default(),
        )?;

        let token = self.token.clone();
        let formats = Arc::clone(&self.formats);
        let jh = thread::spawn(move || loop {
            match rx.recv() {
                Ok(WatcherEvent::NotifyResult(Ok(event))) => {
                    if let NotifyEventKind::Create(NotifyCreateKind::File) = event.kind {
                        for file in event.paths {
                            if file.extension().map(|e| e.to_ascii_lowercase())
                                == Some(OsString::from("zip"))
                            {
                                log::info!("Detected {:?}", file);
                                let token = token.clone();
                                let formats = Arc::clone(&formats);
                                std::thread::sleep(std::time::Duration::from_millis(100));
                                match (move || -> Result<()> {
                                    let epw = Epw::from_file(file)?;
                                    for res in CSE::new(token, formats).get(epw)? {
                                        match res.save() {
                                            Ok(save_path) => {
                                                log::info!("Saved to {:?}", save_path)
                                            }
                                            Err(e) => log::error!("{}", e),
                                        }
                                    }
                                    Ok(())
                                })() {
                                    Ok(()) => log::info!("Done"),
                                    Err(e) => log::error!("{:?}", e),
                                }
                            }
                        }
                    }
                }
                Ok(WatcherEvent::NotifyResult(Err(error))) => {
                    log::error!("{:#?}", error)
                }
                Ok(WatcherEvent::Stop) => break,
                Err(_recv_error) => {
                    log::error!("TX has gone away")
                }
            }
        });

        w.watch(
            self.watch_path.as_path(),
            if self.recursive {
                notify::RecursiveMode::Recursive
            } else {
                notify::RecursiveMode::NonRecursive
            },
        )?;

        self.thread = Some((jh, tx, w));

        log::info!("Started watching {:?}", self.watch_path);

        log::info!("Active formats:");
        for f in &*self.formats {
            log::info!("\t{} => {:?}", f.ecad, f.output_path);
        }

        Ok(())
    }

    pub fn stop(&mut self) {
        if let Some((jh, tx, mut w)) = self.thread.take() {
            if let Err(e) = w.unwatch(self.watch_path.as_path()) {
                log::error!("{:?}", e);
            }
            if let Err(e) = tx.send(WatcherEvent::Stop) {
                log::error!("{:?}", e);
            }
            if let Err(e) = jh.join() {
                log::error!("{:?}", e);
            }
            log::info!("Stopped watching {:?}", self.watch_path);
        }
    }
}
