use {
    clap::Parser,
    ll_core::{Config, Error, Profile, Watcher},
    std::path::PathBuf,
};

#[derive(Parser, Debug)]
#[command(
    name = "Library Loader CLI",
    author,
    version,
    about = env!("CARGO_PKG_DESCRIPTION")
)]
struct Cli {
    #[arg(short, long, value_name = "config", conflicts_with = "global_config")]
    config: Option<PathBuf>,
    #[arg(short, long, value_name = "watch", conflicts_with = "generate")]
    watch: Option<PathBuf>,
    #[arg(short, long, conflicts_with = "watch")]
    generate: bool,
    #[arg(long, requires = "generate")]
    overwrite: bool,
    #[arg(short = 'u', long = "global-config", conflicts_with = "config")]
    global_config: bool,
}

fn main() -> ll_core::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let Cli {
        config,
        watch,
        generate,
        overwrite,
        global_config,
    } = Cli::parse();

    #[cfg(not(debug_assertions))]
    let update_handle = std::thread::spawn(|| {
        match ll_core::check_updates(env!("CARGO_PKG_VERSION")) {
            Ok(None) => {} // Latest version
            Ok(Some(ui)) => {
                log::info!("=========================================================");
                log::info!("New update {} available!", ui.remote);
                log::info!("Currently installed: {}", ui.local);
                log::info!("{}", ui.url);
                log::info!("=========================================================");
            }
            Err(e) => {
                log::error!("Error checking for updates: {:?}", e);
            }
        }
    });

    let config_path = match if global_config {
        Config::default_path()
    } else {
        config.or(Config::get_path()?)
    } {
        Some(path) => path,
        None => {
            log::error!("No Library Loader config exists.");
            log::error!("You can generate a global config:");
            log::error!("\t{} -g -u", env!("CARGO_PKG_NAME"));
            log::error!("If you want to generate a local config:");
            log::error!("\t{} -g -c {}", env!("CARGO_PKG_NAME"), ll_core::LL_CONFIG);
            return Err(Error::NoConfig);
        }
    };

    if generate {
        if config_path.exists() && !overwrite {
            log::error!("File {:?} already exists, quitting...", config_path);
            return Err(Error::WouldOverwrite);
        } else {
            log::info!("Writing default config to {:?}", config_path);
            let config = Config::default();
            config.save(Some(config_path))?;
            return Ok(());
        }
    }

    log::info!("Using config at {:?}", config_path);
    let mut config = Config::read(Some(config_path.clone()))?;

    if let Some(watch_path) = watch {
        config.settings.watch_path = watch_path.to_string_lossy().into_owned();
    }

    let profile = Profile::from_netrc().map_err(|e| {
        log::error!("Failed to load credentials from ~/.netrc: {e}");
        log::error!("Add an entry for componentsearchengine.com to ~/.netrc");
        Error::NotLoggedIn
    })?;

    if profile.is_empty() {
        log::error!("Credentials in ~/.netrc are incomplete.");
        log::error!("Ensure login and password are set for componentsearchengine.com");
        return Err(Error::NotLoggedIn);
    }

    if config.formats.is_empty() {
        log::warn!("No formats specified in config.");
        log::warn!("This is not an error but the program is useless");
        log::warn!("without any formats specified.");
    }

    let mut watcher = Watcher::new(config, profile.token())?;
    watcher.start()?;

    println!("Stop by pressing <Enter>");
    std::io::stdin().read_line(&mut String::with_capacity(1))?;

    watcher.stop();

    #[cfg(not(debug_assertions))]
    drop(update_handle.join());

    Ok(())
}
