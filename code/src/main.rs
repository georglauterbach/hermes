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

    if let Err(error) = unpack(
        ::liblzma::read::XzDecoder::new(ARCHIVE),
        &home_directory,
        arguments.force,
        exclude_pattern.as_ref(),
    ) {
        log_and_exit_with_error(&error);
    }

    ::tracing::info!("Finished");
}

/// Unpack the `.tar` archive read from `archive` into `home_directory`
///
/// Existing files are only overwritten with `force`. Files whose
/// path matches `exclude_pattern` are not unpacked.
fn unpack(
    archive: impl ::std::io::Read,
    home_directory: &::std::path::Path,
    force: bool,
    exclude_pattern: Option<&::regex::Regex>,
) -> Result<(), String> {
    let mut archive = ::tar::Archive::new(archive);
    archive.set_preserve_permissions(true);
    archive.set_preserve_mtime(true);

    let entries = archive
        .entries()
        .map_err(|error| format!("Could not turn archive into iterator over entries: {error}"))?;

    for entry in entries {
        let mut entry =
            entry.map_err(|error| format!("Could not get entry from archive: {error}"))?;

        let entry_path = entry
            .path()
            .map_err(|error| format!("Could not get path of entry: {error}"))?
            .into_owned();

        let local_path = home_directory.join(&entry_path);

        if local_path.is_dir() {
            continue;
        }

        if exclude_pattern.is_some_and(|pattern| pattern.is_match(&local_path.to_string_lossy())) {
            ::tracing::info!(
                "Not unpacking '{}' because of exclude pattern",
                local_path.display()
            );
            continue;
        }

        if !force && local_path.exists() {
            ::tracing::info!("Not overwriting '{}'", local_path.display());
            continue;
        }

        if let Some(parent) = local_path.parent() {
            ::std::fs::create_dir_all(parent).map_err(|error| {
                format!("Could not create parent directory for new file: {error}")
            })?;
        }

        entry.unpack(&local_path).map_err(|error| {
            format!(
                "Could not unpack entry '{}' to '{}': {error}",
                entry_path.display(),
                local_path.display()
            )
        })?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use ::std::fs;

    /// Unpack an archive with the files `a` and `b` (content: `new`) into a
    /// directory where `a` (content: `old`) exists; return the content of both
    fn unpack(name: &str, force: bool, exclude: Option<&str>) -> (String, Option<String>) {
        let mut builder = ::tar::Builder::new(Vec::new());
        for path in [".config/a", ".config/b"] {
            let mut header = ::tar::Header::new_gnu();
            header.set_size(3);
            header.set_mode(0o644);
            builder
                .append_data(&mut header, path, &b"new"[..])
                .expect("archive is written to memory");
        }
        let archive = builder.into_inner().expect("archive is written to memory");

        let home =
            ::std::env::temp_dir().join(format!("hermes-test-{}-{name}", ::std::process::id()));
        let config = home.join(".config");
        fs::create_dir_all(&config).expect("temporary directory is writable");
        fs::write(config.join("a"), "old").expect("temporary directory is writable");

        let exclude = exclude.map(|regex| ::regex::Regex::new(regex).expect("regex is valid"));
        super::unpack(archive.as_slice(), &home, force, exclude.as_ref())
            .expect("archive can be unpacked");

        let content = (
            fs::read_to_string(config.join("a")).expect("file existed before"),
            fs::read_to_string(config.join("b")).ok(),
        );
        fs::remove_dir_all(home).expect("temporary directory is writable");
        content
    }

    #[test]
    fn keeps_existing_files_by_default() {
        let content = unpack("default", false, None);
        assert_eq!(content, ("old".to_owned(), Some("new".to_owned())));
    }

    #[test]
    fn overwrites_existing_files_with_force() {
        let content = unpack("force", true, None);
        assert_eq!(content, ("new".to_owned(), Some("new".to_owned())));
    }

    #[test]
    fn skips_excluded_files_even_with_force() {
        let content = unpack("exclude", true, Some("/(a|b)$"));
        assert_eq!(content, ("old".to_owned(), None));
    }
}
