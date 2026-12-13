// Copyright (c) 2024 - PRESENT Georg Lauterbach
// MIT License

//! A glorified tar-decompressor

/// The arguments `hermes` takes
#[derive(Debug, ::clap::Parser)]
#[command(
    bin_name=::clap::crate_name!(),
    author=::clap::crate_authors!(),
    about=::clap::crate_description!(),
    long_about=::clap::crate_description!(),
    version=::clap::crate_version!(),
    propagate_version=true
)]
struct Arguments {
    /// Define the log verbosity
    #[clap(flatten)]
    verbosity: ::clap_verbosity_flag::Verbosity<::clap_verbosity_flag::InfoLevel>,
    /// Overwrite existing files
    #[clap(short, long)]
    force: bool,
    /// A regular expression to exclude files from being unpacked
    #[clap(short, long)]
    exclude: Option<String>,
}

impl Arguments {
    /// Initializes the [`::tracing_subscriber`] based on the verbosity level.
    pub fn init_tracing(&self) {
        ::tracing_subscriber::fmt()
            .with_max_level(self.verbosity)
            .with_target(false)
            .init();
    }
}

/// The `.tar.xz` archive created by `cupid`
#[cfg(target_arch = "x86_64")]
const ARCHIVE: &[u8] = include_bytes!("../../.assets/x86_64/archive.tar.xz");
#[cfg(target_arch = "aarch64")]
const ARCHIVE: &[u8] = include_bytes!("../../.assets/aarch64/archive.tar.xz");

/// Log a message and terminate `hermes`
fn log_and_exit_with_error(message: &str) -> ! {
    ::tracing::error!("{message}");
    ::std::process::exit(1);
}

/// _hermes_' entrypoint
fn main() {
    let arguments = <Arguments as ::clap::Parser>::parse();
    arguments.init_tracing();

    let exclude_pattern = arguments.exclude.as_ref().map_or_else(
        || None,
        |exclude_pattern| match <::regex::Regex as ::std::str::FromStr>::from_str(exclude_pattern) {
            Ok(exclude_pattern) => Some(exclude_pattern),
            Err(error) => {
                log_and_exit_with_error(&format!(
                    "Exclude pattern is not a valid regular expression: {error}"
                ));
            }
        },
    );

    ::tracing::info!("Starting hermes {}", ::clap::crate_version!());

    if arguments.force {
        ::tracing::info!("Overwriting existing files as '--force' was specified");
    }

    let Some(home_directory) = ::std::env::home_dir() else {
        log_and_exit_with_error("Could not locate home directory");
    };

    let mut archive = ::tar::Archive::new(::liblzma::read::XzDecoder::new(ARCHIVE));
    archive.set_preserve_permissions(true);
    archive.set_preserve_mtime(true);
    archive.set_unpack_xattrs(true);

    let Ok(entries) = archive.entries() else {
        log_and_exit_with_error("Could not turn archive into iterator over entries");
    };

    for entry in entries {
        let mut entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                log_and_exit_with_error(&format!("Could not get entry from archive: {error}"));
            }
        };

        let entry_path_str = match entry.path() {
            Ok(path) => path.to_string_lossy().to_string(),
            Err(error) => {
                log_and_exit_with_error(&format!("Could get acquire path of entry: '{error}'"));
            }
        };

        let local_path = home_directory.join(&entry_path_str);

        if local_path.is_dir() {
            continue;
        }

        if let Some(exclude_pattern) = &exclude_pattern
            && exclude_pattern.is_match(&local_path.to_string_lossy())
        {
            ::tracing::info!(
                "Not unpacking '{}' because of exclude pattern",
                local_path.display()
            );
            continue;
        }

        if !arguments.force && local_path.exists() {
            ::tracing::info!("Not overwriting '{}'", local_path.display());
            continue;
        }

        if let Some(parent) = local_path.parent()
            && let Err(error) = ::std::fs::create_dir_all(parent)
        {
            log_and_exit_with_error(&format!(
                "Could not create parent directory for new file '{error}'"
            ));
        }

        if let Err(error) = entry.unpack(&local_path) {
            log_and_exit_with_error(&format!(
                "Could not unpack entry '{entry_path_str}' to '{}': {error}",
                local_path.display()
            ));
        }
    }

    ::tracing::info!("Finished");
}
