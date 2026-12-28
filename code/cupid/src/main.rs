// Copyright (c) 2024 - PRESENT Georg Lauterbach
// MIT License

//! A support crate for `hermes` that packs the archive which
//! `hermes` uses for its (offline)  installation

use ::anyhow::Context as _;

/// The entrypoint of `cupid`
#[::tokio::main(flavor = "multi_thread")]
async fn main() {
    let arguments = <arguments::Arguments as ::clap::Parser>::parse();

    if let Err(error) = async {
        ::tokio::try_join!(
            programs::process(arguments.architecture),
            symlink_configuration_directory(arguments.architecture)
        )?;
        if arguments.no_archive {
            Ok(())
        } else {
            create_archive(arguments.architecture)
                .context("Could not build final archive for hermes")
        }
    }
    .await
    {
        eprintln!("{error:?}");
        ::std::process::exit(1);
    }
}

pub mod arguments {
    //! Argument parsing

    /// Information about the architecture that we
    /// pack `hermes`'s archive for
    #[derive(Debug, Clone, Copy, PartialEq, Eq, ::clap::ValueEnum)]
    pub enum Architecture {
        /// AMD64
        X86_64,
        /// ARM64
        Aarch64,
    }

    impl Architecture {
        /// The link-library name of a
        /// [target triple](https://mcyoung.xyz/2025/04/14/target-triples/)
        #[must_use]
        pub const fn link_library(&self) -> &'static str {
            match self {
                Self::X86_64 => "musl",
                Self::Aarch64 => "gnu",
            }
        }
    }

    impl ::std::fmt::Display for Architecture {
        fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::X86_64 => write!(formatter, "x86_64"),
                Self::Aarch64 => write!(formatter, "aarch64"),
            }
        }
    }

    /// Arguments accepted by `cupid`
    #[derive(Debug, clap::Parser)]
    #[command(
        bin_name=clap::crate_name!(),
        author=clap::crate_authors!(),
        about=clap::crate_description!(),
        long_about=clap::crate_description!(),
        version=clap::crate_version!(),
        propagate_version=true
    )]
    pub struct Arguments {
        /// The architecture to be used
        #[clap(short, long, default_value = "x86-64")]
        pub architecture: Architecture,
        /// Do not create the final archive file
        #[clap(long)]
        pub no_archive: bool,
    }
}

/// Copy the project configuration into the archive that is packed for `hermes`
///
/// ### Errors
///
/// All encountered errors are immediately propagated.
pub async fn symlink_configuration_directory(
    architecture: arguments::Architecture,
) -> ::anyhow::Result<()> {
    let asset_directory = asset_base_directory(architecture);
    let archive_directory = archive_directory(architecture);
    let config_directory = archive_directory.join(".config");

    let existing_config_directory = asset_directory
        .parent()
        .context("Could not get parent of asset directory")?
        .parent()
        .context("Could not get repository root directory (parent parent of asset directory)")?
        .join("data")
        .join("home")
        .join(".config");

    if !archive_directory.exists() {
        ::tokio::fs::create_dir_all(archive_directory)
            .await
            .context("Could not create archive directory")?;
    }

    // `exists` follows symbolic links and is `false` for dangling ones
    if config_directory.is_symlink() {
        ::std::fs::remove_file(&config_directory)
            .with_context(|| format!("Could not delete {}", config_directory.display()))?;
    }

    ::tokio::fs::symlink(&existing_config_directory, &config_directory)
        .await
        .with_context(|| {
            format!(
                "Could not symlink '{}' -> '{}'",
                config_directory.display(),
                existing_config_directory.display()
            )
        })?;

    Ok(())
}

/// Create the final `.tar.xz` archive
///
/// ### Errors
///
/// All encountered errors are immediately propagated.
pub fn create_archive(architecture: arguments::Architecture) -> ::anyhow::Result<()> {
    println!("Creating final archive");
    let out_file =
        ::std::fs::File::create(asset_base_directory(architecture).join("archive.tar.xz"))?;
    let mut builder = ::tar::Builder::new(::liblzma::write::XzEncoder::new(out_file, 6));
    builder.follow_symlinks(true);
    builder
        .append_dir_all("", archive_directory(architecture))
        .context("Appending archive directory to archive builder failed")?;
    builder.into_inner()?.finish()?;
    Ok(())
}

/// Get the path to the `.asset/` directory in this repository
#[must_use]
pub fn asset_base_directory(architecture: arguments::Architecture) -> ::std::path::PathBuf {
    let cargo_manifest_directory = ::std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    cargo_manifest_directory
        .parent()
        .unwrap_or(&cargo_manifest_directory)
        .parent()
        .unwrap_or(&cargo_manifest_directory)
        .join(".assets")
        .join(architecture.to_string())
}

/// [`asset_base_directory`] + `/archive`
#[must_use]
pub fn archive_directory(architecture: arguments::Architecture) -> ::std::path::PathBuf {
    asset_base_directory(architecture).join("archive")
}

pub mod programs {
    //! This module handles all programs and their associated data

    use super::arguments::Architecture;
    use ::std::collections;

    use ::anyhow::Context as _;

    /// Process all programs and their associated archived and files
    ///
    /// ### Errors
    ///
    /// All encountered errors are immediately propagated.
    pub async fn process(architecture: Architecture) -> ::anyhow::Result<()> {
        let mut join_set = ::tokio::task::JoinSet::new();
        join_set.spawn(bat(architecture));
        join_set.spawn(btop(architecture));
        join_set.spawn(delta(architecture));
        join_set.spawn(dust(architecture));
        join_set.spawn(dysk(architecture));
        join_set.spawn(eza(architecture));
        join_set.spawn(fd(architecture));
        join_set.spawn(flyline(architecture));
        join_set.spawn(fresh(architecture));
        join_set.spawn(fzf(architecture));
        join_set.spawn(jaq(architecture));
        join_set.spawn(just(architecture));
        join_set.spawn(ripgrep(architecture));
        join_set.spawn(shellcheck(architecture));
        join_set.spawn(starship(architecture));
        join_set.spawn(stinkpot(architecture));
        join_set.spawn(yazi(architecture));
        join_set.spawn(zoxide(architecture));

        while let Some(result) = join_set.join_next().await {
            match result {
                Err(join_error) => {
                    return Err(join_error).context("Could not join program-processing handle");
                }
                Ok(Err(download_error)) => {
                    return Err(download_error)
                        .context("An error occurred processing a program download");
                }
                Ok(Ok(())) => (),
            }
        }

        Ok(())
    }

    /// The type of archive we download in [`Program`]
    #[derive(Debug, Clone, Copy)]
    enum ArchiveType {
        /// Not compressed
        Uncompressed,
        /// A `.tar.gz` archive
        TarGz,
        /// A `.zip` archive
        Zip,
    }

    impl ::std::fmt::Display for ArchiveType {
        fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            let ending = match self {
                Self::Uncompressed => "",
                Self::TarGz => ".tar.gz",
                Self::Zip => ".zip",
            };
            write!(formatter, "{ending}")
        }
    }

    /// Which entries from a program's archive to unpack
    #[derive(Debug)]
    enum Entries<'a> {
        /// Unpack only specific entries
        Specific(::std::collections::HashMap<String, String>),
        /// Unpack all entries
        All(&'a str, String),
    }

    /// A structure that groups properties of a program
    #[derive(Debug)]
    struct Program<'a, 'b, 'c> {
        /// The program name
        name: &'a str,
        /// The program version
        version: &'b str,
        /// The [`ArchiveType`] that the program is packaged in
        download_archive_type: ArchiveType,
        /// The URI from which to download the archive that
        /// contains the program and its associated data
        download_uri: String,
        /// The entries inside the archive to copy into the archive
        archive_entries: Entries<'c>,
    }

    impl<'a, 'b, 'c> Program<'a, 'b, 'c> {
        /// Create a new instance of [`Program`]
        #[must_use]
        pub const fn new(
            name: &'a str,
            version: &'b str,
            download_archive_type: ArchiveType,
            download_uri: String,
            archive_entries: Entries<'c>,
        ) -> Self {
            Self {
                name,
                version,
                download_archive_type,
                download_uri,
                archive_entries,
            }
        }

        /// Process a [`Program`]
        ///
        /// 1. Download and / or read it
        /// 2. Extract the archive
        /// 3. Place the correct files for packing later
        ///
        /// ### Errors
        ///
        /// All encountered errors are immediately propagated.
        pub async fn process(self, architecture: Architecture) -> ::anyhow::Result<()> {
            let asset_directory = super::asset_base_directory(architecture);

            let archive = self
                .download_or_read(&asset_directory)
                .await
                .context("Could not download or read archive")?;

            let extracted_directory = self
                .extract(archive, &asset_directory)
                .await
                .context("Could not extract archive")?;

            self.symlink_files(&extracted_directory, architecture)
                .await
                .context("Could not place archive files for packing")
        }

        /// Download the archive described by a [`Program`] and / or read it
        async fn download_or_read(
            &self,
            asset_directory: &::std::path::Path,
        ) -> ::anyhow::Result<::bytes::Bytes> {
            let download_directory = asset_directory
                .join("downloads")
                .join(self.name)
                .join(self.version);

            if !download_directory.exists() {
                ::tokio::fs::create_dir_all(&download_directory)
                    .await
                    .context(format!(
                        "Could not create asset directory '{}'",
                        download_directory.display()
                    ))?;
            }

            let archive_file =
                download_directory.join(format!("{}{}", self.name, self.download_archive_type));

            let archive: ::bytes::Bytes = if archive_file.exists() {
                println!("Reading already existing archive for '{}'", self.name);
                ::tokio::fs::read(&archive_file)
                    .await
                    .context("Could not read archive")?
                    .into()
            } else {
                println!("Downloading and reading archive for '{}'", self.name);
                let response = ::reqwest::get(&self.download_uri)
                    .await
                    .context("Could not download archive")?;

                if !response.status().is_success() {
                    ::anyhow::bail!(
                        "Request to '{}' failed: {}",
                        self.download_uri,
                        response.status()
                    );
                }
                let response = response
                    .bytes()
                    .await
                    .context("Could not convert response into bytes")?;

                verify_checksum(&self.download_uri, &response)?;

                // An interrupted write must not leave an incomplete archive that
                // looks complete, hence we write to a temporary file first.
                let partial_file = download_directory.join("partial");
                ::tokio::fs::write(&partial_file, &response)
                    .await
                    .context("Could not write archive to disk")?;
                ::tokio::fs::rename(&partial_file, &archive_file)
                    .await
                    .context("Could not move archive to its final location")?;

                return Ok(response);
            };

            verify_checksum(&self.download_uri, &archive)
                .with_context(|| format!("Delete '{}' to retry", archive_file.display()))?;

            Ok(archive)
        }

        /// Extract a downloaded archive described by a [`Program`]
        async fn extract(
            &self,
            archive: ::bytes::Bytes,
            asset_directory: &::std::path::Path,
        ) -> ::anyhow::Result<::std::path::PathBuf> {
            let base_directory = asset_directory.join("extracted").join(self.name);
            let directory_extracted = base_directory.join(self.version);

            if directory_extracted.exists() {
                println!("Archive for '{}' already unpacked", self.name);
                return Ok(directory_extracted);
            }

            println!("Unpacking archive for '{}'", self.name);

            // We unpack into a temporary directory first, so that an error or an
            // interruption never leaves an incomplete directory that looks complete.
            let directory_partial = base_directory.join(format!("{}.partial", self.version));
            if directory_partial.exists() {
                ::tokio::fs::remove_dir_all(&directory_partial)
                    .await
                    .context("Could not remove leftovers of a previous extraction")?;
            }

            ::tokio::fs::create_dir_all(&directory_partial)
                .await
                .context("Could not create directory to unpack archive into")?;

            match self.download_archive_type {
                ArchiveType::Uncompressed => {
                    use ::std::os::unix::fs::PermissionsExt as _;

                    let file = directory_partial.join(self.name);
                    ::tokio::fs::write(&file, &archive)
                        .await
                        .context("Could not write file")?;
                    ::tokio::fs::set_permissions(&file, ::std::fs::Permissions::from_mode(0o755))
                        .await
                        .context("Could not make file executable")?;
                }
                ArchiveType::TarGz => {
                    let mut tar_archive =
                        ::tar::Archive::new(::flate2::read::GzDecoder::new(&archive[..]));
                    tar_archive.set_preserve_permissions(true);
                    tar_archive.set_preserve_mtime(true);
                    tar_archive
                        .unpack(&directory_partial)
                        .context("Could not unpack .tar.gz archive")?;
                }
                ArchiveType::Zip => ::zip::ZipArchive::new(::std::io::Cursor::new(&archive[..]))
                    .context("Could not build ZIP archive reader - ZIP malformed?")?
                    .extract(&directory_partial)
                    .context("Could not unpack .zip archive")?,
            }

            ::tokio::fs::rename(&directory_partial, &directory_extracted)
                .await
                .context("Could not move unpacked archive to its final location")?;

            Ok(directory_extracted)
        }

        /// Symlink files into the archive directory that is later packaged
        async fn symlink_files(
            &self,
            extracted_directory: &::std::path::Path,
            architecture: Architecture,
        ) -> ::anyhow::Result<()> {
            /// Actually create the symbolic link
            async fn symlink(
                name: &str,
                from: &::std::path::Path,
                to: &::std::path::Path,
            ) -> ::anyhow::Result<()> {
                if !from.exists() {
                    ::anyhow::bail!(
                        "File '{}' from archive for '{}' does not exist",
                        from.display(),
                        name
                    );
                }

                to.parent()
                    .map(::std::fs::create_dir_all)
                    .transpose()
                    .with_context(|| {
                        format!("Could not create directory to put '{}' in", to.display())
                    })?;

                // `exists` follows symbolic links and is `false` for dangling ones
                if to.is_symlink() {
                    tokio::fs::remove_file(to).await.with_context(|| {
                        format!("Could not remove existing symbolic link '{}'", to.display())
                    })?;
                }

                ::tokio::fs::symlink(&from, &to).await.with_context(|| {
                    format!(
                        "Could not create symbolic link from archive entry '{}' to '{}'",
                        from.display(),
                        to.display()
                    )
                })?;

                Ok(())
            }

            let archive_directory = super::archive_directory(architecture);
            println!("Symlinking files for {}", self.name);

            if !archive_directory.exists() {
                ::tokio::fs::create_dir_all(&archive_directory)
                    .await
                    .context(format!(
                        "Could not create archive directory '{}'",
                        archive_directory.display()
                    ))?;
            }

            match &self.archive_entries {
                Entries::All(from, to) => {
                    let from = extracted_directory.join(from);
                    let to = archive_directory.join(to);
                    symlink(self.name, &from, &to).await?;
                }
                Entries::Specific(entries) => {
                    for (from, to) in entries {
                        let from = extracted_directory.join(from);
                        let to = archive_directory.join(to);
                        symlink(self.name, &from, &to).await?;
                    }
                }
            }

            Ok(())
        }
    }

    /// The expected SHA-256 checksums of all downloads in the format
    /// `<CHECKSUM>  <URI>`
    const CHECKSUMS: &str = include_str!("../checksums.txt");

    /// Verify that `data`, which was downloaded from `uri`, has the
    /// checksum that is recorded in [`CHECKSUMS`]
    fn verify_checksum(uri: &str, data: &[u8]) -> ::anyhow::Result<()> {
        use ::sha2::Digest as _;
        use ::std::fmt::Write as _;

        let mut actual = String::new();
        for byte in ::sha2::Sha256::digest(data) {
            write!(actual, "{byte:02x}")?;
        }

        let expected = CHECKSUMS
            .lines()
            .filter_map(|line| line.split_once("  "))
            .find_map(|(checksum, entry)| (entry == uri).then_some(checksum));

        match expected {
            Some(expected) if expected == actual => Ok(()),
            Some(expected) => {
                ::anyhow::bail!("Checksum mismatch for '{uri}': expected {expected}, got {actual}")
            }
            None => ::anyhow::bail!(
                "No checksum for '{uri}' - check the download and add this line to checksums.txt:\n{actual}  {uri}"
            ),
        }
    }

    /// Download a separate completion script for Bash
    async fn download_completion_script(
        name: &str,
        version: &str,
        architecture: Architecture,
        uri: String,
    ) -> ::anyhow::Result<()> {
        let name_completion = format!("{name}-completion");
        let archive_type = ArchiveType::Uncompressed;

        Program::new(
            &name_completion,
            version,
            archive_type,
            uri,
            Entries::All(&name_completion, bash_completion(name)),
        )
        .process(architecture)
        .await
    }

    /// A helper to easily compute `.local/bin/` + `and`
    fn local_bin(and: &str) -> String {
        format!(".local/bin/{and}")
    }

    /// A helper to easily compute `.local/lib/` + `and`
    fn local_lib(and: &str) -> String {
        format!(".local/lib/{and}")
    }

    /// A helper to easily compute `.local/share/` + `and`
    fn local_share(and: &str) -> String {
        format!(".local/share/{and}")
    }

    /// A helper to easily compute `.local/share/man/man1/` + `and`
    fn local_share_man_1(and: &str) -> String {
        format!("{}/man1/{and}", local_share("man"))
    }

    /// A helper to easily compute
    /// `.local/share/bash-completion/completions/` + `and` + `.bash`
    fn bash_completion(and: &str) -> String {
        format!(".local/share/bash-completion/completions/{and}.bash")
    }

    /// <https://github.com/sharkdp/bat>
    async fn bat(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "bat";
        let version = "0.27.0";
        let file = format!("{name}-v{version}-{architecture}-unknown-linux-musl");
        let archive_type = ArchiveType::TarGz;
        let uri = format!(
            "https://github.com/sharkdp/bat/releases/download/v{version}/{file}{archive_type}"
        );

        let mut entries = collections::HashMap::new();
        entries.insert(format!("{file}/{name}"), local_bin(name));
        entries.insert(
            format!("{file}/autocomplete/{name}.bash"),
            bash_completion(name),
        );

        Program::new(name, version, archive_type, uri, Entries::Specific(entries))
            .process(architecture)
            .await
    }

    /// <https://github.com/aristocratos/btop>
    async fn btop(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "btop";
        let version = "1.4.8";
        let file = format!("{name}-{architecture}-unknown-linux-musl");
        let archive_type = ArchiveType::TarGz;
        let uri = format!(
            "https://github.com/aristocratos/btop/releases/download/v{version}/{file}{archive_type}"
        );

        let mut entries = collections::HashMap::new();
        entries.insert("./btop/bin/btop".to_owned(), local_bin(name));

        Program::new(name, version, archive_type, uri, Entries::Specific(entries))
            .process(architecture)
            .await
    }

    /// <https://github.com/dandavison/delta>
    async fn delta(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "delta";
        let version = "0.25.0";
        let file = format!(
            "{name}-{version}-{architecture}-unknown-linux-{}",
            architecture.link_library()
        );
        let archive_type = ArchiveType::TarGz;
        let uri = format!(
            "https://github.com/dandavison/delta/releases/download/{version}/{file}{archive_type}"
        );

        let mut entries = collections::HashMap::new();
        entries.insert(format!("{file}/{name}"), local_bin(name));

        Program::new(name, version, archive_type, uri, Entries::Specific(entries))
            .process(architecture)
            .await?;

        download_completion_script(name, version, architecture, format!("https://raw.githubusercontent.com/dandavison/delta/refs/tags/{version}/etc/completion/completion.bash")).await
    }

    /// <https://github.com/bootandy/dust>
    async fn dust(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "dust";
        let version = "1.2.8";
        let file = format!("{name}-v{version}-{architecture}-unknown-linux-musl");
        let archive_type = ArchiveType::TarGz;
        let uri = format!(
            "https://github.com/bootandy/dust/releases/download/v{version}/{file}{archive_type}"
        );

        let mut entries = collections::HashMap::new();
        entries.insert(format!("{file}/{name}"), local_bin(name));

        Program::new(name, version, archive_type, uri, Entries::Specific(entries))
            .process(architecture)
            .await?;

        download_completion_script(name, version, architecture, format!("https://raw.githubusercontent.com/bootandy/dust/refs/tags/v{version}/completions/dust.bash")).await
    }

    /// <https://github.com/Canop/dysk>
    async fn dysk(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "dysk";
        let version = "3.8.2";
        let archive_type = ArchiveType::TarGz;
        let file = format!("{name}-v{version}-{architecture}-unknown-linux-musl");
        let uri = format!(
            "https://github.com/Canop/dysk/releases/download/v{version}/{file}{archive_type}"
        );

        let mut entries = collections::HashMap::new();
        entries.insert(format!("{file}/{name}"), local_bin(name));
        entries.insert(
            format!("{file}/completion/{name}.bash"),
            bash_completion("dysk"),
        );

        Program::new(name, version, archive_type, uri, Entries::Specific(entries))
            .process(architecture)
            .await
    }

    /// <https://github.com/eza-community/eza>
    async fn eza(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "eza";
        let version = "0.23.5";
        let file = format!(
            "{name}_{architecture}-unknown-linux-{}",
            architecture.link_library()
        );
        let archive_type = ArchiveType::TarGz;
        let base_uri = "https://github.com/eza-community/eza/releases/download";
        let uri = format!("{base_uri}/v{version}/{file}{archive_type}");

        let mut entries = collections::HashMap::new();
        entries.insert(format!("./{name}"), local_bin(name));

        Program::new(name, version, archive_type, uri, Entries::Specific(entries))
            .process(architecture)
            .await?;

        let uri = format!("{base_uri}/v{version}/completions-{version}{archive_type}");
        let mut entries = collections::HashMap::new();
        entries.insert(
            format!("./target/completions-{version}/{name}"),
            bash_completion(name),
        );

        Program::new(
            "eza-completion",
            version,
            archive_type,
            uri,
            Entries::Specific(entries),
        )
        .process(architecture)
        .await
    }

    /// <https://github.com/sharkdp/fd>
    async fn fd(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "fd";
        let version = "10.5.2";
        let file = format!("{name}-v{version}-{architecture}-unknown-linux-musl");
        let archive_type = ArchiveType::TarGz;
        let uri = format!(
            "https://github.com/sharkdp/fd/releases/download/v{version}/{file}{archive_type}"
        );

        let mut entries = collections::HashMap::new();
        entries.insert(format!("{file}/{name}"), local_bin(name));
        entries.insert(
            format!("{file}/autocomplete/{name}.bash"),
            bash_completion(name),
        );

        Program::new(name, version, archive_type, uri, Entries::Specific(entries))
            .process(architecture)
            .await
    }

    /// <https://github.com/HalFrgrd/flyline>
    async fn flyline(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "flyline";
        let version = "1.12.0";
        let file = format!("libflyline-v{version}-{architecture}-unknown-linux-gnu");
        let archive_type = ArchiveType::TarGz;
        let uri = format!(
            "https://github.com/HalFrgrd/flyline/releases/download/v{version}/{file}{archive_type}"
        );

        let mut entries = collections::HashMap::new();
        entries.insert(
            format!("libflyline.so.{version}"),
            local_lib(&format!("libflyline.so.{version}")),
        );

        Program::new(name, version, archive_type, uri, Entries::Specific(entries))
            .process(architecture)
            .await
    }

    /// <https://github.com/sinelaw/fresh>
    async fn fresh(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "fresh";
        let version = "0.5.13";
        let file = format!("{name}-editor-{architecture}-unknown-linux-musl");
        let archive_type = ArchiveType::TarGz;
        let uri = format!(
            "https://github.com/sinelaw/fresh/releases/download/v{version}/{file}{archive_type}"
        );

        let mut entries = collections::HashMap::new();
        entries.insert(format!("{file}/{name}"), local_bin(name));
        entries.insert(
            format!("{file}/{name}.desktop"),
            local_share(&format!("applications/{name}.desktop")),
        );

        Program::new(name, version, archive_type, uri, Entries::Specific(entries))
            .process(architecture)
            .await
    }

    /// <https://github.com/junegunn/fzf>
    async fn fzf(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "fzf";
        let version = "0.77.0";
        let file = match architecture {
            Architecture::X86_64 => format!("{name}-{version}-linux_amd64"),
            Architecture::Aarch64 => format!("{name}-{version}-linux_arm64"),
        };
        let archive_type = ArchiveType::TarGz;
        let uri = format!(
            "https://github.com/junegunn/fzf/releases/download/v{version}/{file}{archive_type}"
        );

        let mut entries = collections::HashMap::new();
        entries.insert(name.to_owned(), local_bin(name));

        Program::new(name, version, archive_type, uri, Entries::Specific(entries))
            .process(architecture)
            .await?;

        download_completion_script(
            name,
            version,
            architecture,
            format!(
                "https://raw.githubusercontent.com/junegunn/fzf/refs/tags/v{version}/shell/completion.bash"
            ),
        ).await
    }

    /// <https://github.com/01mf02/jaq>
    async fn jaq(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "jaq";
        let version = "3.2.0";
        let file = match architecture {
            Architecture::X86_64 => format!("{name}-{architecture}-unknown-linux-musl"),
            Architecture::Aarch64 => format!("{name}-{architecture}-unknown-linux-gnu"),
        };
        let archive_type = ArchiveType::Uncompressed;
        let uri = format!("https://github.com/01mf02/jaq/releases/download/v{version}/{file}");

        Program::new(
            name,
            version,
            archive_type,
            uri,
            Entries::All(name, local_bin(name)),
        )
        .process(architecture)
        .await
    }

    /// <https://github.com/casey/just>
    async fn just(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "just";
        let version = "1.60.0";
        let file = format!("{name}-{version}-{architecture}-unknown-linux-musl");
        let archive_type = ArchiveType::TarGz;
        let uri = format!(
            "https://github.com/casey/just/releases/download/{version}/{file}{archive_type}"
        );

        let mut entries = collections::HashMap::new();
        entries.insert(name.to_owned(), local_bin(name));
        entries.insert(format!("completions/{name}.bash"), bash_completion(name));

        Program::new(name, version, archive_type, uri, Entries::Specific(entries))
            .process(architecture)
            .await
    }

    /// <https://github.com/BurntSushi/ripgrep>
    async fn ripgrep(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "rg";
        let version = "16.0.0";
        let file = format!(
            "ripgrep-{version}-{architecture}-unknown-linux-{}",
            architecture.link_library()
        );
        let archive_type = ArchiveType::TarGz;
        let uri = format!(
            "https://github.com/BurntSushi/ripgrep/releases/download/{version}/{file}{archive_type}"
        );

        let mut entries = collections::HashMap::new();
        entries.insert(format!("{file}/{name}"), local_bin(name));
        entries.insert(
            format!("{file}/complete/{name}.bash"),
            bash_completion(name),
        );

        Program::new(name, version, archive_type, uri, Entries::Specific(entries))
            .process(architecture)
            .await
    }

    /// <https://github.com/koalaman/shellcheck>
    async fn shellcheck(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "shellcheck";
        let version = "0.12.0";
        let file = format!("{name}-v{version}.linux.{architecture}");
        let archive_type = ArchiveType::TarGz;
        let uri = format!(
            "https://github.com/koalaman/shellcheck/releases/download/v{version}/{file}{archive_type}"
        );

        let mut entries = collections::HashMap::new();
        entries.insert(format!("{name}-v{version}/{name}"), local_bin(name));
        entries.insert(
            format!("{name}-v{version}/{name}.1"),
            local_share_man_1(&format!("{name}.1")),
        );

        Program::new(name, version, archive_type, uri, Entries::Specific(entries))
            .process(architecture)
            .await
    }

    /// <https://github.com/starship/starship>
    async fn starship(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "starship";
        let version = "1.28.1";
        let file = format!("{name}-{architecture}-unknown-linux-musl");
        let archive_type = ArchiveType::TarGz;
        let uri = format!(
            "https://github.com/starship/starship/releases/download/v{version}/{file}{archive_type}"
        );

        let mut entries = collections::HashMap::new();
        entries.insert(name.to_owned(), local_bin(name));

        Program::new(name, version, archive_type, uri, Entries::Specific(entries))
            .process(architecture)
            .await
    }

    /// <https://github.com/georglauterbach/stinkpot-rs>
    async fn stinkpot(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "stinkpot";
        let version = "0.3.1";
        let file = format!("{name}-{architecture}-unknown-linux-musl");
        let archive_type = ArchiveType::Uncompressed;
        let uri = format!(
            "https://github.com/georglauterbach/stinkpot-rs/releases/download/v{version}/{file}{archive_type}"
        );

        Program::new(
            name,
            version,
            archive_type,
            uri,
            Entries::All(name, local_bin(name)),
        )
        .process(architecture)
        .await
    }

    /// <https://github.com/sxyazi/yazi>
    async fn yazi(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "yazi";
        let version = "26.9.1";
        let file = format!("{name}-{architecture}-unknown-linux-musl");
        let archive_type = ArchiveType::Zip;
        let uri = format!(
            "https://github.com/sxyazi/yazi/releases/download/v{version}/{file}{archive_type}"
        );

        let mut entries = collections::HashMap::new();
        entries.insert(format!("{file}/ya"), local_bin("ya"));
        entries.insert(format!("{file}/{name}"), local_bin(name));
        entries.insert(format!("{file}/completions/ya.bash"), bash_completion("ya"));
        entries.insert(
            format!("{file}/completions/{name}.bash"),
            bash_completion(name),
        );

        Program::new(name, version, archive_type, uri, Entries::Specific(entries))
            .process(architecture)
            .await
    }

    /// <https://github.com/ajeetdsouza/zoxide>
    async fn zoxide(architecture: Architecture) -> ::anyhow::Result<()> {
        let name = "zoxide";
        let version = "0.11.0";
        let file = format!("{name}-{version}-{architecture}-unknown-linux-musl");
        let archive_type = ArchiveType::TarGz;
        let uri = format!(
            "https://github.com/ajeetdsouza/zoxide/releases/download/v{version}/{file}{archive_type}"
        );

        let mut entries = collections::HashMap::new();
        entries.insert(name.to_owned(), local_bin(name));
        entries.insert(format!("completions/{name}.bash"), bash_completion(name));

        Program::new(name, version, archive_type, uri, Entries::Specific(entries))
            .process(architecture)
            .await
    }

    #[cfg(test)]
    mod tests {
        use super::verify_checksum;

        #[test]
        fn rejects_wrong_and_unknown_downloads() {
            let uri = super::CHECKSUMS
                .lines()
                .find_map(|line| line.split_once("  "))
                .map(|(_, uri)| uri)
                .expect("there is at least one checksum");

            let mismatch = verify_checksum(uri, b"tampered").expect_err("data is wrong");
            assert!(mismatch.to_string().contains("Checksum mismatch"));

            let unknown = verify_checksum("https://example.com", b"").expect_err("URI is unknown");
            // the SHA-256 checksum of empty input
            assert!(
                unknown
                    .to_string()
                    .contains("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
            );
        }
    }
}
