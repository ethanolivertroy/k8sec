pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const REPO_SLUG: &str = "ethanolivertroy/k8sec";
pub const RELEASES_PAGE_URL: &str = "https://github.com/ethanolivertroy/k8sec/releases";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseAsset {
    pub name: String,
    pub download_url: String,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseUpdate {
    /// Clean semver string, e.g. `"0.2.0"`.
    pub version: String,
    /// Full Git tag, e.g. `"kube-kats/v0.2.0"`.
    pub tag_name: String,
    /// GitHub release HTML page URL.
    pub release_url: String,
    /// Optional concise summary line from the release notes.
    pub notes_preview: Option<String>,
    /// Platform-matched archive used for in-app self-updates (`.tar.gz` or `.zip`).
    pub archive_asset: Option<ReleaseAsset>,
    /// `CHECKSUMS.txt` asset from the same release for SHA-256 verification.
    pub checksums_asset: Option<ReleaseAsset>,
    /// Best manual download URL (`.dmg` on macOS, or platform archive, or release page).
    pub manual_download_url: String,
}

impl ReleaseUpdate {
    /// True when this release has both a matching platform archive and `CHECKSUMS.txt`.
    pub fn can_self_update(&self) -> bool {
        self.archive_asset.is_some() && self.checksums_asset.is_some()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum UpdateStatus {
    /// No check has run yet, or a silent startup check ended without an update.
    #[default]
    Idle,
    /// Querying GitHub Releases in the background.
    Checking { silent: bool },
    /// Checked and already running the latest published release.
    UpToDate,
    /// A newer desktop release is available.
    Available {
        release: ReleaseUpdate,
        dismissed: bool,
    },
    /// Downloading, verifying SHA-256, and installing the update.
    Installing {
        release: ReleaseUpdate,
        stage: String,
    },
    /// Update installed to disk; ready to relaunch.
    Installed {
        version: String,
        relaunch_target: Option<String>,
        dismissed: bool,
    },
    /// A manual check or installation attempt failed.
    Error {
        message: String,
        release: Option<ReleaseUpdate>,
        dismissed: bool,
    },
}

impl UpdateStatus {
    pub fn should_show_banner(&self) -> bool {
        match self {
            Self::Available { dismissed, .. } => !dismissed,
            Self::Installing { .. } => true,
            Self::Installed { dismissed, .. } => !dismissed,
            Self::Error { dismissed, .. } => !dismissed,
            Self::Idle | Self::Checking { .. } | Self::UpToDate => false,
        }
    }

    pub fn is_busy(&self) -> bool {
        matches!(self, Self::Checking { .. } | Self::Installing { .. })
    }
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallKind {
    MacOsAppBundle,
    HomebrewCask,
    LinuxBinary,
    WindowsExecutable,
    StandaloneBinary,
    Web,
}

impl InstallKind {
    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            Self::MacOsAppBundle => "macOS App Bundle",
            Self::HomebrewCask => "Homebrew Cask (macOS)",
            Self::LinuxBinary => "Linux Desktop Binary",
            Self::WindowsExecutable => "Windows Executable",
            Self::StandaloneBinary => "Standalone Binary",
            Self::Web => "WebAssembly",
        }
    }
}

mod desktop {
    use super::*;
    use flate2::read::GzDecoder;
    use semver::Version;
    use serde::Deserialize;
    use sha2::{Digest, Sha256};
    use std::fs::{self, DirBuilder, File, OpenOptions};
    use std::io::{self, Read, Write};
    use std::path::{Component, Path, PathBuf};
    use std::process::Command;
    use std::time::Duration;

    const TAG_PREFIX: &str = "kube-kats/v";
    #[allow(dead_code)]
    const APP_BUNDLE_NAME: &str = "Kube-Kats Field Manual.app";
    #[allow(dead_code)]
    const UNIX_BIN_NAME: &str = "kube-kats";
    #[allow(dead_code)]
    const WINDOWS_BIN_NAME: &str = "kube-kats.exe";
    const MAX_CHECKSUMS_BYTES: u64 = 1024 * 1024; // 1 MiB
    const MAX_ARCHIVE_BYTES: u64 = 256 * 1024 * 1024; // 256 MiB

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct TargetPlatform {
        pub os: &'static str,
        pub arch: &'static str,
    }

    impl TargetPlatform {
        pub fn current() -> Option<Self> {
            let os = match std::env::consts::OS {
                "macos" => "macos",
                "linux" => "linux",
                "windows" => "windows",
                _ => return None,
            };
            let arch = match std::env::consts::ARCH {
                "aarch64" => "arm64",
                "x86_64" => "x64",
                _ => return None,
            };
            // Release workflow builds macOS (arm64 + x64), Linux x64, Windows x64.
            match (os, arch) {
                ("macos", "arm64")
                | ("macos", "x64")
                | ("linux", "x64")
                | ("windows", "x64") => Some(Self { os, arch }),
                _ => None,
            }
        }

        pub fn archive_filename(self, version: &str) -> String {
            let ext = if self.os == "windows" { "zip" } else { "tar.gz" };
            format!(
                "Kube-Kats-Field-Manual-{version}-{}-{}.{ext}",
                self.os, self.arch
            )
        }

        pub fn manual_filename(self, version: &str) -> String {
            if self.os == "macos" {
                format!(
                    "Kube-Kats-Field-Manual-{version}-macos-{}.dmg",
                    self.arch
                )
            } else {
                self.archive_filename(version)
            }
        }
    }

    #[derive(Deserialize)]
    struct GhRelease {
        tag_name: String,
        #[serde(default)]
        html_url: String,
        #[serde(default)]
        body: Option<String>,
        #[serde(default)]
        draft: bool,
        #[serde(default)]
        prerelease: bool,
        #[serde(default)]
        assets: Vec<GhAsset>,
    }

    #[derive(Deserialize)]
    struct GhAsset {
        name: String,
        browser_download_url: String,
        #[serde(default)]
        size: u64,
    }

    struct TempDirGuard(PathBuf);

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    pub fn startup_check_disabled() -> bool {
        std::env::var("KUBE_KATS_NO_UPDATE_CHECK")
            .ok()
            .is_some_and(|v| {
                matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "1" | "true" | "yes" | "on"
                )
            })
    }

    pub fn is_allowed_release_url(url: &str) -> bool {
        let Some(rest) = url.strip_prefix("https://") else {
            return false;
        };
        let host = rest.split(['/', '?', '#']).next().unwrap_or("");
        matches!(
            host,
            "github.com"
                | "api.github.com"
                | "objects.githubusercontent.com"
                | "release-assets.githubusercontent.com"
        )
    }

    fn summarize_notes(body: Option<&str>) -> Option<String> {
        let body = body?;
        for raw_line in body.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with("<!--") {
                continue;
            }
            let cleaned = line
                .trim_start_matches(['-', '*', '+'])
                .trim()
                .replace("**", "")
                .replace('`', "");
            if cleaned.is_empty() {
                continue;
            }
            let mut out = String::new();
            for ch in cleaned.chars().take(140) {
                out.push(ch);
            }
            if cleaned.chars().count() > 140 {
                out.push('…');
            }
            return Some(out);
        }
        None
    }

    pub fn select_latest_update(
        releases_json: &str,
        current_version: &str,
        platform: Option<TargetPlatform>,
    ) -> Result<Option<ReleaseUpdate>, String> {
        let current = Version::parse(current_version.trim())
            .map_err(|e| format!("Invalid current app version '{current_version}': {e}"))?;
        let releases: Vec<GhRelease> = serde_json::from_str(releases_json)
            .map_err(|e| format!("Could not parse GitHub Releases JSON: {e}"))?;

        let mut best: Option<(Version, GhRelease)> = None;
        for rel in releases {
            if rel.draft || rel.prerelease {
                continue;
            }
            let Some(ver_str) = rel.tag_name.strip_prefix(TAG_PREFIX) else {
                continue;
            };
            let Ok(ver) = Version::parse(ver_str) else {
                continue;
            };
            if ver <= current {
                continue;
            }
            let is_newer = best.as_ref().is_none_or(|(best_ver, _)| ver > *best_ver);
            if is_newer {
                best = Some((ver, rel));
            }
        }

        let Some((ver, rel)) = best else {
            return Ok(None);
        };

        let ver_str = ver.to_string();
        let release_url = if is_allowed_release_url(&rel.html_url) {
            rel.html_url.clone()
        } else {
            format!(
                "https://github.com/{REPO_SLUG}/releases/tag/{}",
                rel.tag_name.replace('/', "%2F")
            )
        };

        let find_asset = |wanted: &str| -> Option<ReleaseAsset> {
            rel.assets.iter().find_map(|a| {
                if a.name == wanted && is_allowed_release_url(&a.browser_download_url) {
                    Some(ReleaseAsset {
                        name: a.name.clone(),
                        download_url: a.browser_download_url.clone(),
                        size: a.size,
                    })
                } else {
                    None
                }
            })
        };

        let archive_asset = platform.and_then(|p| find_asset(&p.archive_filename(&ver_str)));
        let checksums_asset = find_asset("CHECKSUMS.txt");
        let manual_download_url = platform
            .and_then(|p| find_asset(&p.manual_filename(&ver_str)))
            .map(|a| a.download_url)
            .or_else(|| archive_asset.as_ref().map(|a| a.download_url.clone()))
            .unwrap_or_else(|| release_url.clone());

        Ok(Some(ReleaseUpdate {
            version: ver_str,
            tag_name: rel.tag_name,
            release_url,
            notes_preview: summarize_notes(rel.body.as_deref()),
            archive_asset,
            checksums_asset,
            manual_download_url,
        }))
    }

    pub fn parse_checksum_for_asset(checksums_text: &str, asset_name: &str) -> Option<String> {
        for raw_line in checksums_text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.splitn(2, char::is_whitespace);
            let hash = parts.next()?.trim();
            let rest = parts.next()?.trim();
            let file = rest.trim_start_matches('*').trim_start_matches("./");
            if file == asset_name
                && hash.len() == 64
                && hash.bytes().all(|b| b.is_ascii_hexdigit())
            {
                return Some(hash.to_ascii_lowercase());
            }
        }
        None
    }

    fn random_hex_token() -> String {
        let bytes: [u8; 16] = rand::random();
        format_hex(&bytes)
    }

    pub fn create_private_temp_dir(base: &Path, prefix: &str) -> io::Result<PathBuf> {
        let mut builder = DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }

        for _ in 0..16 {
            let candidate = base.join(format!("{prefix}-{}", random_hex_token()));
            match builder.create(&candidate) {
                Ok(()) => return Ok(candidate),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "Could not allocate a unique temporary directory after multiple attempts.",
        ))
    }

    fn create_exclusive_file(path: &Path, #[allow(unused_variables)] unix_mode: u32) -> io::Result<File> {
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(unix_mode);
        }
        opts.open(path)
    }

    fn format_hex(bytes: &[u8]) -> String {
        let mut out = String::with_capacity(bytes.len() * 2);
        for b in bytes {
            use std::fmt::Write as _;
            let _ = write!(&mut out, "{b:02x}");
        }
        out
    }

    fn http_agent(timeout_secs: u64) -> ureq::Agent {
        ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(timeout_secs)))
            .build()
            .new_agent()
    }

    fn user_agent() -> String {
        format!("kube-kats/{CURRENT_VERSION}")
    }

    pub fn check_for_update() -> Result<Option<ReleaseUpdate>, String> {
        let url = format!("https://api.github.com/repos/{REPO_SLUG}/releases?per_page=20");
        let agent = http_agent(15);
        let body = agent
            .get(&url)
            .header("User-Agent", &user_agent())
            .header("Accept", "application/vnd.github+json")
            .call()
            .map_err(|e| format!("Could not reach GitHub Releases: {e}"))?
            .body_mut()
            .read_to_string()
            .map_err(|e| format!("Could not read GitHub Releases response: {e}"))?;

        select_latest_update(&body, CURRENT_VERSION, TargetPlatform::current())
    }

    fn download_to_string_limited(url: &str, max_bytes: u64) -> Result<String, String> {
        if !is_allowed_release_url(url) {
            return Err(format!("Refusing unexpected download host: {url}"));
        }
        let agent = http_agent(30);
        let mut resp = agent
            .get(url)
            .header("User-Agent", &user_agent())
            .call()
            .map_err(|e| format!("Download failed: {e}"))?;
        let mut buf = Vec::new();
        resp.body_mut()
            .as_reader()
            .take(max_bytes + 1)
            .read_to_end(&mut buf)
            .map_err(|e| format!("Failed reading response body: {e}"))?;
        if buf.len() as u64 > max_bytes {
            return Err("Checksums file exceeded maximum allowed size.".to_string());
        }
        String::from_utf8(buf).map_err(|e| format!("Checksums file is not valid UTF-8: {e}"))
    }

    fn download_file_with_sha256(url: &str, dest: &Path, max_bytes: u64) -> Result<String, String> {
        if !is_allowed_release_url(url) {
            return Err(format!("Refusing unexpected download host: {url}"));
        }
        let agent = http_agent(180);
        let mut resp = agent
            .get(url)
            .header("User-Agent", &user_agent())
            .call()
            .map_err(|e| format!("Archive download failed: {e}"))?;

        let mut reader = resp.body_mut().as_reader();
        let mut file = create_exclusive_file(dest, 0o600)
            .map_err(|e| format!("Could not create exclusive temp download file: {e}"))?;
        let mut hasher = Sha256::new();
        let mut buf = [0u8; 64 * 1024];
        let mut total: u64 = 0;

        loop {
            let n = reader
                .read(&mut buf)
                .map_err(|e| format!("Error while downloading update: {e}"))?;
            if n == 0 {
                break;
            }
            total += n as u64;
            if total > max_bytes {
                let _ = fs::remove_file(dest);
                return Err("Update archive exceeded maximum allowed size (256 MiB).".to_string());
            }
            hasher.update(&buf[..n]);
            file.write_all(&buf[..n])
                .map_err(|e| format!("Error writing update file: {e}"))?;
        }
        file.sync_all()
            .map_err(|e| format!("Error flushing update file: {e}"))?;

        Ok(format_hex(&hasher.finalize()))
    }

    pub fn detect_macos_app_bundle(exe_path: &Path) -> Option<PathBuf> {
        let macos_dir = exe_path.parent()?;
        if macos_dir.file_name()?.to_str()? != "MacOS" {
            return None;
        }
        let contents_dir = macos_dir.parent()?;
        if contents_dir.file_name()?.to_str()? != "Contents" {
            return None;
        }
        let app_dir = contents_dir.parent()?;
        if app_dir.extension()?.to_str()? != "app" {
            return None;
        }
        Some(app_dir.to_path_buf())
    }

    #[cfg(target_os = "macos")]
    fn has_homebrew_cask_install() -> bool {
        Path::new("/opt/homebrew/Caskroom/kube-kats").exists()
            || Path::new("/usr/local/Caskroom/kube-kats").exists()
    }

    pub fn detect_install_kind() -> InstallKind {
        #[cfg(target_os = "macos")]
        {
            if has_homebrew_cask_install() {
                return InstallKind::HomebrewCask;
            }
            if let Ok(exe) = std::env::current_exe()
                && detect_macos_app_bundle(&exe).is_some()
            {
                return InstallKind::MacOsAppBundle;
            }
            InstallKind::StandaloneBinary
        }
        #[cfg(target_os = "linux")]
        {
            InstallKind::LinuxBinary
        }
        #[cfg(target_os = "windows")]
        {
            InstallKind::WindowsExecutable
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
        {
            InstallKind::StandaloneBinary
        }
    }

    fn validate_relative_path(path: &Path) -> Result<PathBuf, String> {
        let mut clean = PathBuf::new();
        for comp in path.components() {
            match comp {
                Component::Normal(part) => clean.push(part),
                Component::CurDir => {}
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(format!(
                        "Refusing unsafe archive entry path: {}",
                        path.display()
                    ));
                }
            }
        }
        if clean.as_os_str().is_empty() {
            return Err("Refusing empty archive entry path.".to_string());
        }
        Ok(clean)
    }

    #[allow(dead_code)]
    pub fn extract_tar_gz_safe(archive_path: &Path, dest_dir: &Path) -> Result<(), String> {
        let file = File::open(archive_path)
            .map_err(|e| format!("Could not open downloaded archive: {e}"))?;
        let decoder = GzDecoder::new(file);
        let mut archive = tar::Archive::new(decoder);

        let entries = archive
            .entries()
            .map_err(|e| format!("Invalid .tar.gz archive: {e}"))?;

        for entry_res in entries {
            let mut entry = entry_res.map_err(|e| format!("Corrupt tar entry: {e}"))?;
            let entry_type = entry.header().entry_type();
            if entry_type.is_symlink() || entry_type.is_hard_link() {
                return Err("Refusing archive containing unexpected symbolic/hard links.".into());
            }
            let raw_path = entry
                .path()
                .map_err(|e| format!("Invalid tar entry path: {e}"))?;
            let rel = validate_relative_path(&raw_path)?;
            let out_path = dest_dir.join(&rel);

            if entry_type.is_dir() {
                fs::create_dir_all(&out_path)
                    .map_err(|e| format!("Failed creating directory {}: {e}", out_path.display()))?;
            } else if entry_type.is_file() {
                if let Some(parent) = out_path.parent() {
                    fs::create_dir_all(parent).map_err(|e| {
                        format!("Failed creating parent directory {}: {e}", parent.display())
                    })?;
                }
                let mut out_file = File::create(&out_path)
                    .map_err(|e| format!("Failed creating {}: {e}", out_path.display()))?;
                io::copy(&mut entry, &mut out_file)
                    .map_err(|e| format!("Failed extracting {}: {e}", out_path.display()))?;

                #[cfg(unix)]
                if let Ok(mode) = entry.header().mode() {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = fs::set_permissions(&out_path, fs::Permissions::from_mode(mode & 0o777));
                }
            }
        }
        Ok(())
    }

    #[allow(dead_code)]
    pub fn extract_single_file_from_tar_gz(
        archive_path: &Path,
        target_suffix: &str,
        dest_file: &Path,
    ) -> Result<(), String> {
        let file = File::open(archive_path)
            .map_err(|e| format!("Could not open downloaded archive: {e}"))?;
        let decoder = GzDecoder::new(file);
        let mut archive = tar::Archive::new(decoder);

        let entries = archive
            .entries()
            .map_err(|e| format!("Invalid .tar.gz archive: {e}"))?;

        for entry_res in entries {
            let mut entry = entry_res.map_err(|e| format!("Corrupt tar entry: {e}"))?;
            if !entry.header().entry_type().is_file() {
                continue;
            }
            let raw_path = entry
                .path()
                .map_err(|e| format!("Invalid tar entry path: {e}"))?;
            let rel = validate_relative_path(&raw_path)?;
            let rel_str = rel.to_string_lossy().replace('\\', "/");
            if rel_str == target_suffix || rel_str.ends_with(&format!("/{target_suffix}")) {
                let mut out = create_exclusive_file(dest_file, 0o755)
                    .map_err(|e| format!("Could not write staged binary: {e}"))?;
                io::copy(&mut entry, &mut out)
                    .map_err(|e| format!("Failed extracting binary: {e}"))?;
                out.sync_all()
                    .map_err(|e| format!("Failed flushing staged binary: {e}"))?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    fs::set_permissions(dest_file, fs::Permissions::from_mode(0o755))
                        .map_err(|e| format!("Could not mark updated binary executable: {e}"))?;
                }
                return Ok(());
            }
        }
        Err(format!(
            "Expected binary '{target_suffix}' was not found inside the release archive."
        ))
    }

    #[allow(dead_code)]
    pub fn extract_single_file_from_zip(
        archive_path: &Path,
        target_name: &str,
        dest_file: &Path,
    ) -> Result<(), String> {
        let file = File::open(archive_path)
            .map_err(|e| format!("Could not open downloaded zip archive: {e}"))?;
        let mut zip = zip::ZipArchive::new(file)
            .map_err(|e| format!("Invalid .zip archive: {e}"))?;

        for i in 0..zip.len() {
            let mut entry = zip
                .by_index(i)
                .map_err(|e| format!("Corrupt zip entry: {e}"))?;
            if entry.is_dir() {
                continue;
            }
            let Some(enclosed) = entry.enclosed_name() else {
                continue;
            };
            let matches_name = enclosed
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case(target_name));
            if matches_name {
                let mut out = create_exclusive_file(dest_file, 0o755)
                    .map_err(|e| format!("Could not write staged executable: {e}"))?;
                io::copy(&mut entry, &mut out)
                    .map_err(|e| format!("Failed extracting executable: {e}"))?;
                out.sync_all()
                    .map_err(|e| format!("Failed flushing staged executable: {e}"))?;
                return Ok(());
            }
        }
        Err(format!(
            "Expected executable '{target_name}' was not found inside the zip archive."
        ))
    }

    #[allow(dead_code)]
    pub fn replace_macos_app_bundle(
        archive_path: &Path,
        current_app_bundle: &Path,
    ) -> Result<PathBuf, String> {
        let parent = current_app_bundle
            .parent()
            .ok_or_else(|| "Could not determine parent folder of .app bundle.".to_string())?;
        let staging_dir = create_private_temp_dir(parent, ".kube-kats-update").map_err(|e| {
            if e.kind() == io::ErrorKind::PermissionDenied {
                format!(
                    "Cannot write to {} (permission denied). Download the .dmg from GitHub Releases or run `brew upgrade --cask kube-kats`.",
                    parent.display()
                )
            } else {
                format!("Could not prepare staging directory in {}: {e}", parent.display())
            }
        })?;
        let _staging_guard = TempDirGuard(staging_dir.clone());

        extract_tar_gz_safe(archive_path, &staging_dir)?;

        let staged_app = staging_dir.join(APP_BUNDLE_NAME);
        let staged_bin = staged_app.join("Contents/MacOS").join(UNIX_BIN_NAME);
        if !staged_bin.is_file() {
            return Err(format!(
                "Downloaded archive did not contain {APP_BUNDLE_NAME}/Contents/MacOS/{UNIX_BIN_NAME}."
            ));
        }

        // Best-effort clear quarantine attribute on macOS so Gatekeeper does not nag on relaunch.
        #[cfg(target_os = "macos")]
        {
            let _ = Command::new("xattr")
                .args(["-dr", "com.apple.quarantine"])
                .arg(&staged_app)
                .status();
        }

        let backup_app = parent.join(format!(".kube-kats-backup-{}.app", random_hex_token()));

        fs::rename(current_app_bundle, &backup_app).map_err(|e| {
            format!(
                "Could not move existing app bundle out of the way (check permissions on {}): {e}",
                parent.display()
            )
        })?;

        if let Err(e) = fs::rename(&staged_app, current_app_bundle) {
            let _ = fs::rename(&backup_app, current_app_bundle);
            return Err(format!("Could not install updated app bundle: {e}"));
        }

        let _ = fs::remove_dir_all(&backup_app);
        Ok(current_app_bundle.to_path_buf())
    }

    #[allow(dead_code)]
    pub fn replace_unix_binary(
        archive_path: &Path,
        current_exe: &Path,
        archive_entry_suffix: &str,
    ) -> Result<PathBuf, String> {
        let parent = current_exe
            .parent()
            .ok_or_else(|| "Could not determine install folder of kube-kats.".to_string())?;
        let staged_bin = parent.join(format!(".kube-kats-update-{}", random_hex_token()));

        let extract_res =
            extract_single_file_from_tar_gz(archive_path, archive_entry_suffix, &staged_bin);
        if let Err(err) = extract_res {
            let _ = fs::remove_file(&staged_bin);
            return Err(err);
        }

        if let Err(e) = fs::rename(&staged_bin, current_exe) {
            let _ = fs::remove_file(&staged_bin);
            return Err(if e.kind() == io::ErrorKind::PermissionDenied {
                format!(
                    "Cannot overwrite {} (permission denied). Re-run the installer script or download from GitHub Releases.",
                    current_exe.display()
                )
            } else {
                format!("Could not replace {}: {e}", current_exe.display())
            });
        }

        Ok(current_exe.to_path_buf())
    }

    #[allow(dead_code)]
    pub fn replace_windows_exe(
        archive_path: &Path,
        current_exe: &Path,
    ) -> Result<PathBuf, String> {
        let parent = current_exe
            .parent()
            .ok_or_else(|| "Could not determine install folder of kube-kats.exe.".to_string())?;
        let file_name = current_exe
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(WINDOWS_BIN_NAME);
        let staged_exe = parent.join(format!("{file_name}.new-{}", random_hex_token()));
        let old_exe = parent.join(format!("{file_name}.old"));

        let _ = fs::remove_file(&old_exe);

        if let Err(err) = extract_single_file_from_zip(archive_path, WINDOWS_BIN_NAME, &staged_exe) {
            let _ = fs::remove_file(&staged_exe);
            return Err(err);
        }

        if let Err(e) = fs::rename(current_exe, &old_exe) {
            let _ = fs::remove_file(&staged_exe);
            return Err(format!(
                "Could not prepare {} for update (check write permissions): {e}",
                current_exe.display()
            ));
        }

        if let Err(e) = fs::rename(&staged_exe, current_exe) {
            let _ = fs::rename(&old_exe, current_exe);
            let _ = fs::remove_file(&staged_exe);
            return Err(format!("Could not install updated executable: {e}"));
        }

        Ok(current_exe.to_path_buf())
    }

    pub fn install_update(
        release: &ReleaseUpdate,
        mut on_stage: impl FnMut(&str),
    ) -> Result<PathBuf, String> {
        let archive = release.archive_asset.as_ref().ok_or_else(|| {
            "No prebuilt update archive found for this platform. Open GitHub Releases to download manually.".to_string()
        })?;
        let checksums = release.checksums_asset.as_ref().ok_or_else(|| {
            "This release is missing CHECKSUMS.txt, so in-app verification cannot proceed. Open GitHub Releases to download manually.".to_string()
        })?;

        on_stage("Fetching SHA-256 checksums");
        let checksums_text =
            download_to_string_limited(&checksums.download_url, MAX_CHECKSUMS_BYTES)?;
        let expected_sha =
            parse_checksum_for_asset(&checksums_text, &archive.name).ok_or_else(|| {
                format!(
                    "CHECKSUMS.txt did not contain a valid SHA-256 entry for {}.",
                    archive.name
                )
            })?;

        let dl_dir = create_private_temp_dir(&std::env::temp_dir(), "kube-kats-dl")
            .map_err(|e| format!("Could not create private temp download folder: {e}"))?;
        let _dl_guard = TempDirGuard(dl_dir.clone());

        on_stage("Downloading release archive");
        let archive_path = dl_dir.join(&archive.name);
        let actual_sha =
            download_file_with_sha256(&archive.download_url, &archive_path, MAX_ARCHIVE_BYTES)?;

        on_stage("Verifying SHA-256 signature");
        if actual_sha != expected_sha {
            return Err(format!(
                "SHA-256 mismatch for {} (expected {}, got {}). Aborted.",
                archive.name,
                &expected_sha[..12],
                &actual_sha[..12]
            ));
        }

        on_stage("Installing update");
        let current_exe = std::env::current_exe()
            .map_err(|e| format!("Could not determine current executable path: {e}"))?;

        #[cfg(target_os = "macos")]
        {
            if let Some(app_bundle) = detect_macos_app_bundle(&current_exe) {
                replace_macos_app_bundle(&archive_path, &app_bundle)
            } else {
                replace_unix_binary(
                    &archive_path,
                    &current_exe,
                    &format!("Contents/MacOS/{UNIX_BIN_NAME}"),
                )
            }
        }
        #[cfg(target_os = "linux")]
        {
            replace_unix_binary(&archive_path, &current_exe, UNIX_BIN_NAME)
        }
        #[cfg(target_os = "windows")]
        {
            replace_windows_exe(&archive_path, &current_exe)
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
        {
            let _ = current_exe;
            Err("In-app self-update is only supported on macOS, Linux, and Windows.".to_string())
        }
    }

    pub fn cleanup_old_update_artifacts_near(exe_path: &Path) {
        let Some(parent) = exe_path.parent() else {
            return;
        };
        if let Some(name) = exe_path.file_name().and_then(|n| n.to_str()) {
            let old_exe = parent.join(format!("{name}.old"));
            if old_exe.exists() {
                let _ = fs::remove_file(&old_exe);
            }
        }
        // Clean up any leftover backup `.app` bundles from an interrupted update.
        if let Some(app_bundle) = detect_macos_app_bundle(exe_path)
            && let Some(app_parent) = app_bundle.parent()
            && let Ok(entries) = fs::read_dir(app_parent)
        {
            for entry in entries.flatten() {
                let fname = entry.file_name();
                let s = fname.to_string_lossy();
                if s.starts_with(".kube-kats-backup-") && s.ends_with(".app") {
                    let _ = fs::remove_dir_all(entry.path());
                }
            }
        }
    }

    pub fn cleanup_old_update_artifacts() {
        if let Ok(exe) = std::env::current_exe() {
            cleanup_old_update_artifacts_near(&exe);
        }
    }

    pub fn relaunch_and_exit(target: &Path) -> Result<(), String> {
        #[cfg(target_os = "macos")]
        {
            if target.extension().and_then(|e| e.to_str()) == Some("app") {
                Command::new("sh")
                    .args(["-c", "sleep 0.4; open -n \"$1\"", "kube-kats-relaunch"])
                    .arg(target)
                    .spawn()
                    .map_err(|e| format!("Could not relaunch updated app: {e}"))?;
                std::process::exit(0);
            }
        }
        Command::new(target)
            .spawn()
            .map_err(|e| format!("Could not relaunch {}: {e}", target.display()))?;
        std::process::exit(0);
    }

    pub fn open_url_in_browser(url: &str) -> Result<(), String> {
        if !url.starts_with("https://") {
            return Err("Refusing to open non-HTTPS URL.".to_string());
        }
        #[cfg(target_os = "macos")]
        let status = Command::new("open").arg(url).spawn();
        #[cfg(target_os = "linux")]
        let status = Command::new("xdg-open").arg(url).spawn();
        #[cfg(target_os = "windows")]
        let status = Command::new("cmd").args(["/C", "start", "", url]).spawn();
        #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
        let status: io::Result<std::process::Child> = Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Unsupported OS",
        ));

        status
            .map(|_| ())
            .map_err(|e| format!("Could not open browser for {url}: {e}"))
    }
}

pub use desktop::{
    check_for_update, cleanup_old_update_artifacts, detect_install_kind, install_update,
    open_url_in_browser, relaunch_and_exit, startup_check_disabled,
};

#[cfg(test)]
mod tests {
    use super::desktop::*;
    use flate2::Compression;
    use flate2::write::GzEncoder;
    use std::fs::{self, File};
    use std::io::Write;
    use std::path::PathBuf;

    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "kube-kats-updater-test-{label}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn selects_highest_non_draft_kube_kats_release_for_platform() {
        let payload = r###"[
          {
            "tag_name": "other-tool/v9.9.9",
            "html_url": "https://github.com/ethanolivertroy/k8sec/releases/tag/other-tool%2Fv9.9.9",
            "draft": false,
            "prerelease": false,
            "assets": []
          },
          {
            "tag_name": "kube-kats/v0.4.0-rc.1",
            "html_url": "https://github.com/ethanolivertroy/k8sec/releases/tag/kube-kats%2Fv0.4.0-rc.1",
            "draft": false,
            "prerelease": true,
            "assets": []
          },
          {
            "tag_name": "kube-kats/v0.5.0",
            "html_url": "https://github.com/ethanolivertroy/k8sec/releases/tag/kube-kats%2Fv0.5.0",
            "draft": true,
            "prerelease": false,
            "assets": []
          },
          {
            "tag_name": "kube-kats/v0.2.0",
            "html_url": "https://github.com/ethanolivertroy/k8sec/releases/tag/kube-kats%2Fv0.2.0",
            "body": "## What's Changed\n- Added CKS labs and faster Mermaid rendering\n- Bug fixes",
            "draft": false,
            "prerelease": false,
            "assets": [
              {
                "name": "Kube-Kats-Field-Manual-0.2.0-macos-arm64.tar.gz",
                "browser_download_url": "https://github.com/ethanolivertroy/k8sec/releases/download/kube-kats%2Fv0.2.0/Kube-Kats-Field-Manual-0.2.0-macos-arm64.tar.gz",
                "size": 12345
              },
              {
                "name": "Kube-Kats-Field-Manual-0.2.0-macos-arm64.dmg",
                "browser_download_url": "https://github.com/ethanolivertroy/k8sec/releases/download/kube-kats%2Fv0.2.0/Kube-Kats-Field-Manual-0.2.0-macos-arm64.dmg",
                "size": 12000
              },
              {
                "name": "CHECKSUMS.txt",
                "browser_download_url": "https://github.com/ethanolivertroy/k8sec/releases/download/kube-kats%2Fv0.2.0/CHECKSUMS.txt",
                "size": 512
              }
            ]
          },
          {
            "tag_name": "kube-kats/v0.3.0",
            "html_url": "https://github.com/ethanolivertroy/k8sec/releases/tag/kube-kats%2Fv0.3.0",
            "body": "## Highlights\n* **In-app auto-updater** with SHA-256 verification",
            "draft": false,
            "prerelease": false,
            "assets": [
              {
                "name": "Kube-Kats-Field-Manual-0.3.0-macos-arm64.tar.gz",
                "browser_download_url": "https://github.com/ethanolivertroy/k8sec/releases/download/kube-kats%2Fv0.3.0/Kube-Kats-Field-Manual-0.3.0-macos-arm64.tar.gz",
                "size": 22222
              },
              {
                "name": "Kube-Kats-Field-Manual-0.3.0-macos-arm64.dmg",
                "browser_download_url": "https://github.com/ethanolivertroy/k8sec/releases/download/kube-kats%2Fv0.3.0/Kube-Kats-Field-Manual-0.3.0-macos-arm64.dmg",
                "size": 22000
              },
              {
                "name": "CHECKSUMS.txt",
                "browser_download_url": "https://github.com/ethanolivertroy/k8sec/releases/download/kube-kats%2Fv0.3.0/CHECKSUMS.txt",
                "size": 600
              }
            ]
          },
          {
            "tag_name": "v0.1.0",
            "html_url": "https://github.com/ethanolivertroy/k8sec/releases/tag/v0.1.0",
            "draft": false,
            "prerelease": false,
            "assets": []
          }
        ]"###;

        let mac_arm = Some(TargetPlatform {
            os: "macos",
            arch: "arm64",
        });
        let update = select_latest_update(payload, "0.1.0", mac_arm)
            .unwrap()
            .expect("expected v0.3.0 update");
        assert_eq!(update.version, "0.3.0");
        assert_eq!(update.tag_name, "kube-kats/v0.3.0");
        assert!(update.can_self_update());
        assert_eq!(
            update.archive_asset.as_ref().unwrap().name,
            "Kube-Kats-Field-Manual-0.3.0-macos-arm64.tar.gz"
        );
        assert!(update.manual_download_url.ends_with(".dmg"));
        assert_eq!(
            update.notes_preview.as_deref(),
            Some("In-app auto-updater with SHA-256 verification")
        );

        // Already on 0.3.0 -> no update.
        assert!(select_latest_update(payload, "0.3.0", mac_arm).unwrap().is_none());
    }

    #[test]
    fn parses_checksums_in_gnu_and_binary_formats() {
        let sha_a = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let sha_b = "ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789";
        let txt = format!(
            "{sha_a}  Kube-Kats-Field-Manual-0.2.0-linux-x64.tar.gz\n\
             {sha_b} *./Kube-Kats-Field-Manual-0.2.0-windows-x64.zip\n\
             not-a-hash  Kube-Kats-Field-Manual-0.2.0-macos-arm64.tar.gz\n"
        );

        assert_eq!(
            parse_checksum_for_asset(&txt, "Kube-Kats-Field-Manual-0.2.0-linux-x64.tar.gz")
                .as_deref(),
            Some(sha_a)
        );
        assert_eq!(
            parse_checksum_for_asset(&txt, "Kube-Kats-Field-Manual-0.2.0-windows-x64.zip")
                .as_deref(),
            Some(sha_b.to_ascii_lowercase().as_str())
        );
        assert!(
            parse_checksum_for_asset(&txt, "Kube-Kats-Field-Manual-0.2.0-macos-arm64.tar.gz")
                .is_none()
        );
    }

    #[test]
    fn url_allowlist_blocks_non_github_hosts() {
        assert!(is_allowed_release_url(
            "https://github.com/ethanolivertroy/k8sec/releases/download/kube-kats%2Fv0.2.0/foo.tar.gz"
        ));
        assert!(is_allowed_release_url(
            "https://objects.githubusercontent.com/github-production-release-asset/foo"
        ));
        assert!(!is_allowed_release_url(
            "http://github.com/ethanolivertroy/k8sec/releases"
        ));
        assert!(!is_allowed_release_url(
            "https://github.com.evil.example/foo.tar.gz"
        ));
    }

    #[test]
    fn detects_macos_app_bundle_from_executable_path() {
        let bundle_exe =
            PathBuf::from("/Applications/Kube-Kats Field Manual.app/Contents/MacOS/kube-kats");
        assert_eq!(
            detect_macos_app_bundle(&bundle_exe),
            Some(PathBuf::from("/Applications/Kube-Kats Field Manual.app"))
        );

        let standalone = PathBuf::from("/Users/me/.local/bin/kube-kats");
        assert_eq!(detect_macos_app_bundle(&standalone), None);
    }

    #[test]
    fn replaces_unix_binary_atomically_from_tar_gz() {
        let dir = temp_dir("unix-replace");
        let exe = dir.join("kube-kats");
        fs::write(&exe, b"old-binary").unwrap();

        let archive_path = dir.join("release.tar.gz");
        {
            let f = File::create(&archive_path).unwrap();
            let enc = GzEncoder::new(f, Compression::default());
            let mut tar = tar::Builder::new(enc);
            let data = b"new-binary-v0.2.0";
            let mut header = tar::Header::new_gnu();
            header.set_size(data.len() as u64);
            header.set_mode(0o755);
            header.set_cksum();
            tar.append_data(&mut header, "kube-kats", &data[..]).unwrap();
            tar.into_inner().unwrap().finish().unwrap();
        }

        let updated = replace_unix_binary(&archive_path, &exe, "kube-kats").unwrap();
        assert_eq!(updated, exe);
        assert_eq!(fs::read(&exe).unwrap(), b"new-binary-v0.2.0");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn replaces_macos_app_bundle_from_tar_gz() {
        let dir = temp_dir("macos-bundle");
        let app = dir.join("Kube-Kats Field Manual.app");
        fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
        fs::write(app.join("Contents/MacOS/kube-kats"), b"v0.1.0").unwrap();
        fs::write(app.join("Contents/Info.plist"), b"old-plist").unwrap();

        let archive_path = dir.join("macos.tar.gz");
        {
            let f = File::create(&archive_path).unwrap();
            let enc = GzEncoder::new(f, Compression::default());
            let mut tar = tar::Builder::new(enc);

            for (rel, bytes) in [
                (
                    "Kube-Kats Field Manual.app/Contents/MacOS/kube-kats",
                    &b"v0.2.0-bin"[..],
                ),
                (
                    "Kube-Kats Field Manual.app/Contents/Info.plist",
                    &b"new-plist"[..],
                ),
            ] {
                let mut header = tar::Header::new_gnu();
                header.set_size(bytes.len() as u64);
                header.set_mode(0o755);
                header.set_cksum();
                tar.append_data(&mut header, rel, bytes).unwrap();
            }
            tar.into_inner().unwrap().finish().unwrap();
        }

        let updated = replace_macos_app_bundle(&archive_path, &app).unwrap();
        assert_eq!(updated, app);
        assert_eq!(
            fs::read(app.join("Contents/MacOS/kube-kats")).unwrap(),
            b"v0.2.0-bin"
        );
        assert_eq!(fs::read(app.join("Contents/Info.plist")).unwrap(), b"new-plist");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn replaces_windows_exe_from_zip_and_cleans_up_old_file() {
        let dir = temp_dir("windows-zip");
        let exe = dir.join("kube-kats.exe");
        fs::write(&exe, b"old-exe").unwrap();

        let zip_path = dir.join("release.zip");
        {
            let f = File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("kube-kats.exe", opts).unwrap();
            zw.write_all(b"new-exe-v0.2.0").unwrap();
            zw.finish().unwrap();
        }

        let updated = replace_windows_exe(&zip_path, &exe).unwrap();
        assert_eq!(updated, exe);
        assert_eq!(fs::read(&exe).unwrap(), b"new-exe-v0.2.0");
        assert!(dir.join("kube-kats.exe.old").exists());

        cleanup_old_update_artifacts_near(&exe);
        assert!(!dir.join("kube-kats.exe.old").exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_path_traversal_in_tar_gz() {
        let dir = temp_dir("tar-traversal");
        let archive_path = dir.join("evil.tar.gz");
        {
            let f = File::create(&archive_path).unwrap();
            let enc = GzEncoder::new(f, Compression::default());
            let mut tar = tar::Builder::new(enc);
            let data = b"evil";
            let mut header = tar::Header::new_gnu();
            header.set_size(data.len() as u64);
            header.set_mode(0o644);
            // Write raw `../escape.txt` directly into the header name bytes.
            header.as_gnu_mut().unwrap().name[..13].copy_from_slice(b"../escape.txt");
            header.set_cksum();
            tar.append(&header, &data[..]).unwrap();
            tar.into_inner().unwrap().finish().unwrap();
        }

        let out_dir = dir.join("extract");
        fs::create_dir_all(&out_dir).unwrap();
        let err = extract_tar_gz_safe(&archive_path, &out_dir).unwrap_err();
        assert!(err.contains("unsafe archive entry path"), "unexpected err: {err}");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn creates_exclusive_private_temp_dir() {
        let base = temp_dir("private-dl-dir");
        let first = create_private_temp_dir(&base, "kube-kats-dl").unwrap();
        let second = create_private_temp_dir(&base, "kube-kats-dl").unwrap();

        assert_ne!(first, second);
        assert!(first.is_dir());
        assert!(second.is_dir());

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&first).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o700, "temp dir must be private (0700), got {mode:o}");
        }

        let _ = fs::remove_dir_all(&base);
    }
}
