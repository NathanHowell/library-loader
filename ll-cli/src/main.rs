use {
    clap::Parser,
    ll_core::{Config, ConsoleLogger, Error, Profile, Watcher},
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
    let Cli {
        config,
        watch,
        generate,
        overwrite,
        global_config,
    } = Cli::parse();

    #[cfg(not(debug_assertions))]
    let update_handle = std::thread::spawn(|| {
        match ll_core::check_updates(env!("CARGO_PKG_VERSION"), ll_core::ClientKind::CLI) {
            Ok(None) => {} // Latest version
            Ok(Some(ui)) => {
                println!("=========================================================");
                println!("New update {} available!", ui.remote);
                println!("Currently installed: {}", ui.local);
                println!("{}", ui.url);
                println!("=========================================================");
            }
            Err(e) => {
                eprintln!("Error checking for updates: {:?}", e);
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
            eprintln!("No config Library Loader config exists.");
            eprintln!("You can generate a global config:");
            eprintln!("\t{} -g -u", env!("CARGO_PKG_NAME"));
            eprintln!("If you want go generate a local config:");
            eprintln!("\t{} -g -c {}", env!("CARGO_PKG_NAME"), ll_core::LL_CONFIG);
            return Err(Error::NoConfig);
        }
    };

    if generate {
        if config_path.exists() && !overwrite {
            eprintln!("File {:?} already exists, quitting...", config_path);
            return Err(Error::WouldOverwrite);
        } else {
            println!("Writing default config to {:?}", config_path);
            let config = Config::default();
            config.save(Some(config_path))?;
            return Ok(());
        }
    }

    println!("Using config at {:?}", config_path);
    let mut config = Config::read(Some(config_path.clone()))?;

    if let Some(watch_path) = watch {
        config.settings.watch_path = watch_path.to_string_lossy().into_owned();
    }

    let profile = Profile::from_netrc().map_err(|e| {
        eprintln!("Failed to load credentials from ~/.netrc: {e}");
        eprintln!("Add an entry for componentsearchengine.com to ~/.netrc");
        Error::NotLoggedIn
    })?;

    if profile.is_empty() {
        eprintln!("Credentials in ~/.netrc are incomplete.");
        eprintln!("Ensure login and password are set for componentsearchengine.com");
        return Err(Error::NotLoggedIn);
    }

    if config.formats.is_empty() {
        eprintln!("No formats specified in config.");
        eprintln!("This is not an error but the program is useless");
        eprintln!("without any formats specified.");
    }

    let mut watcher = Watcher::new(config, profile.token(), vec![ConsoleLogger::new()])?;
    watcher.start()?;

    println!("Stop by pressing <Enter>");
    std::io::stdin().read_line(&mut String::with_capacity(1))?;

    watcher.stop();

    #[cfg(not(debug_assertions))]
    drop(update_handle.join());

    Ok(())
}
