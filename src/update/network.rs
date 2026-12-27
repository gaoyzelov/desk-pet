use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use reqwest::blocking::{Client, Response};
use reqwest::header::{ETAG, IF_NONE_MATCH};
use reqwest::{StatusCode, redirect};
use ring::digest;
use serde::{Deserialize, Serialize};

use super::release::{self, RUNNING, Release};

const MAX_INFO: u64 = 1024 * 1024;
const AGENT: &str = concat!("DeskPet/", env!("CARGO_PKG_VERSION"));

#[derive(Serialize, Deserialize)]
struct Cache {
    etag: String,
    body: String,
}

fn cache_dir() -> Result<PathBuf> {
    let dirs =
        directories::ProjectDirs::from("", "", "desk-pet").context("无法确定本地缓存目录")?;
    let dir = dirs.cache_dir().join("updates");
    ensure!(dir.is_absolute(), "更新缓存路径无效");
    Ok(dir)
}

// The launched installer outlives this process, so its files cannot be
// reclaimed by Drop. Limit cleanup to our own package names and never recurse.
fn expire_packages(cache: &Path) {
    let Ok(entries) = fs::read_dir(cache) else {
        return;
    };
    for dir in entries.flatten() {
        let name = dir.file_name();
        let Some(id) = name.to_str().and_then(|v| v.strip_prefix("package-")) else {
            continue;
        };
        if id.len() != 32
            || !id.bytes().all(|b| b.is_ascii_hexdigit())
            || !dir.file_type().is_ok_and(|ty| ty.is_dir())
            || dir.path().is_symlink()
        {
            continue;
        }
        let Ok(files) = fs::read_dir(dir.path()) else {
            continue;
        };
        for file in files.flatten() {
            let name = file.file_name();
            let tag = name
                .to_str()
                .and_then(|n| n.strip_prefix("DeskPet-v"))
                .and_then(|n| n.strip_suffix("-setup-x64.exe"));
            if tag.is_some_and(|t| semver::Version::parse(t).is_ok())
                && file.file_type().is_ok_and(|ty| ty.is_file())
                && file
                    .metadata()
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|mtime| mtime.elapsed().ok())
                    .is_some_and(|age| age > Duration::from_secs(86400))
            {
                let _ = fs::remove_file(file.path());
            }
        }
        let _ = fs::remove_dir(dir.path());
    }
}

fn client() -> Result<Client> {
    Client::builder()
        .user_agent(AGENT)
        .https_only(true)
        .referer(false)
        .connect_timeout(Duration::from_secs(4))
        .timeout(Duration::from_secs(10))
        .redirect(redirect::Policy::custom(|attempt| {
            let target = attempt.url();
            let trusted = matches!(
                target.host_str(),
                Some(
                    "release-assets.githubusercontent.com"
                        | "objects.githubusercontent.com"
                        | "github-releases.githubusercontent.com"
                )
            );
            if trusted
                && target.scheme() == "https"
                && target.port_or_known_default() == Some(443)
                && target.username().is_empty()
                && target.password().is_none()
                && attempt.previous().len() <= 3
            {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .build()
        .context("无法初始化 HTTPS 更新服务")
}

fn response(response: reqwest::Result<Response>) -> Result<Response> {
    let r = response
        .map_err(|e| e.without_url())
        .context("无法连接 GitHub，请检查网络后重试")?;
    match r.status() {
        StatusCode::OK => Ok(r),
        StatusCode::FORBIDDEN | StatusCode::TOO_MANY_REQUESTS => {
            bail!("GitHub 拒绝访问或请求次数过多，请稍后重试")
        }
        StatusCode::NOT_FOUND => bail!("尚未找到公开的稳定版或配套文件"),
        code => bail!("更新服务返回 HTTP {}", code.as_u16()),
    }
}

fn bounded(r: Response, max: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    r.take(max + 1)
        .read_to_end(&mut bytes)
        .context("接收更新信息失败")?;
    ensure!(bytes.len() as u64 <= max, "更新信息超过大小限制");
    Ok(bytes)
}

pub fn check(manual: bool) -> Result<Option<Release>> {
    let path = cache_dir().ok().map(|p| p.join("latest.json"));
    if let Some(dir) = path.as_ref().and_then(|p| p.parent()) {
        expire_packages(dir);
    }
    // A cache may affect the startup hint only. Always request fresh metadata
    // for a user-initiated download, including when a startup hint was shown.
    let cache: Option<Cache> = path
        .as_ref()
        .filter(|_| !manual)
        .and_then(|p| fs::File::open(p).ok())
        .and_then(|f| serde_json::from_reader(f.take(MAX_INFO * 2)).ok())
        .filter(|item: &Cache| {
            !item.etag.is_empty()
                && item.etag.len() < 256
                && item.etag.bytes().all(|c| c.is_ascii_graphic())
                && item.body.len() <= MAX_INFO as usize
                && release::parse(item.body.as_bytes(), RUNNING).is_ok_and(|v| v.is_none())
        });
    let client = client()?;
    let mut request = client
        .get(release::metadata_url()?)
        .header("Accept", "application/vnd.github+json");
    if let Some(item) = &cache {
        request = request.header(IF_NONE_MATCH, &item.etag);
    }
    let result = request.send();
    if let Some(item) = cache
        && matches!(&result, Ok(r) if r.status()==StatusCode::NOT_MODIFIED)
    {
        return release::parse(item.body.as_bytes(), RUNNING);
    }
    let r = response(result)?;
    let etag = r
        .headers()
        .get(ETAG)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let bytes = bounded(r, MAX_INFO)?;
    let result = release::parse(&bytes, RUNNING)?;
    if let (Some(path), Some(etag), Ok(body)) = (path, etag, String::from_utf8(bytes)) {
        save_cache(&path, Cache { etag, body });
    }
    Ok(result)
}

fn save_cache(path: &Path, value: Cache) {
    if let Some(dir) = path.parent()
        && fs::create_dir_all(dir).is_ok()
        && let Ok(bytes) = serde_json::to_vec(&value)
    {
        let tmp = path.with_extension("tmp");
        if fs::write(&tmp, bytes).is_ok() {
            let _ = fs::rename(tmp, path);
        }
    }
}

pub fn download(
    release: &Release,
    cancelled: &AtomicBool,
    progress: impl FnMut(u8),
) -> Result<super::Installer> {
    download_to(release, cancelled, progress, &cache_dir()?)
}

fn download_to(
    release: &Release,
    cancelled: &AtomicBool,
    progress: impl FnMut(u8),
    cache: &Path,
) -> Result<super::Installer> {
    ensure!(!cancelled.load(Ordering::Relaxed), "下载已取消");
    let client = client()?;
    let url = release.url()?;
    let checksum = bounded(response(client.get(format!("{url}.sha256")).send())?, 512)?;
    release.compare_checksum(&checksum)?;
    ensure!(!cancelled.load(Ordering::Relaxed), "下载已取消");
    let response = response(client.get(url).timeout(Duration::from_secs(180)).send())?;
    if let Some(length) = response.content_length() {
        ensure!(
            release.size == length,
            "服务器返回的安装包大小不符合发布信息"
        );
    }
    let mut file = super::Installer::create(cache, release)?;
    {
        let mut dest = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&file.path)
            .context("无法创建更新文件")?;
        copy_package(response, &mut dest, release.size, cancelled, progress)?;
        dest.sync_all().context("写入安装包失败")?;
    }
    file.verify(release)?;
    Ok(file)
}

fn copy_package(
    mut reader: impl Read,
    mut output: impl Write,
    size: u64,
    cancelled: &AtomicBool,
    mut progress: impl FnMut(u8),
) -> Result<()> {
    let mut chunk = [0u8; 32 * 1024];
    let mut received = 0;
    let mut reported = 0;
    loop {
        ensure!(!cancelled.load(Ordering::Relaxed), "下载已取消");
        let n = reader.read(&mut chunk).context("读取安装包失败")?;
        if n == 0 {
            break;
        }
        received += n as u64;
        ensure!(received <= size, "安装包超过声明大小，已停止下载");
        output
            .write_all(&chunk[..n])
            .context("写入安装包失败，请检查磁盘空间")?;
        let percent = (received * 100 / size) as u8;
        if percent != reported {
            reported = percent;
            progress(percent);
        }
    }
    ensure!(received == size, "下载中断，安装包长度不足");
    Ok(())
}

pub(super) fn verify_bytes(mut reader: impl Read, release: &Release) -> Result<()> {
    let mut hash = digest::Context::new(&digest::SHA256);
    let mut bytes = [0u8; 32 * 1024];
    let mut total = 0;
    loop {
        let n = reader.read(&mut bytes).context("读取缓存安装包失败")?;
        if n == 0 {
            break;
        }
        total += n as u64;
        ensure!(total <= release.size, "安装包大小异常");
        hash.update(&bytes[..n]);
    }
    ensure!(
        total == release.size && hash.finish().as_ref() == release.digest,
        "安装包 SHA-256 校验未通过，已停止更新"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expiration_only_touches_stale_packages_in_our_cache() -> Result<()> {
        let cache = std::env::temp_dir().join(format!("deskpet-cache-{:032x}", fastrand::u128(..)));
        let dir = cache.join(format!("package-{:032x}", fastrand::u128(..)));
        fs::create_dir_all(&dir)?;
        let old = dir.join("DeskPet-v1.2.3-setup-x64.exe");
        let keep = dir.join("other-file.txt");
        let fresh = dir.join("DeskPet-v1.2.5-setup-x64.exe");
        for path in [&old, &keep] {
            let f = fs::File::create(path)?;
            f.set_modified(std::time::UNIX_EPOCH + Duration::from_secs(1_600_000_000))?;
        }
        fs::write(&fresh, b"new")?;
        expire_packages(&cache);
        assert!(keep.is_file() && fresh.is_file() && !old.exists());
        fs::remove_file(keep)?;
        fs::remove_file(fresh)?;
        fs::remove_dir(dir)?;
        fs::remove_dir(cache)?;
        Ok(())
    }

    /// Read-only smoke test of the public release. Does not install or launch anything.
    #[test]
    #[ignore = "requires public GitHub access and a stable x64 release"]
    fn published_package_can_be_verified_without_launching() -> Result<()> {
        let meta = bounded(
            response(client()?.get(release::metadata_url()?).send())?,
            MAX_INFO,
        )?;
        let Some(remote) = release::parse(&meta, "0.0.0")? else {
            bail!("missing stable release");
        };
        let stage = std::env::temp_dir().join(format!("deskpet-smoke-{:032x}", fastrand::u128(..)));
        let cancel = AtomicBool::new(false);
        let mut seen = 0;
        let package = download_to(&remote, &cancel, |p| seen = p, &stage)?;
        assert_eq!(seen, 100);
        let path = package.path.clone();
        println!("checked v{}, {} bytes", remote.version, remote.size);
        assert_eq!(fs::metadata(&path)?.len(), remote.size);
        assert!(fs::OpenOptions::new().write(true).open(&path).is_err());
        drop(package);
        assert!(!path.exists());
        fs::remove_dir(stage)?;
        Ok(())
    }

    #[test]
    fn damaged_or_truncated_installer_is_not_launchable() {
        let data = b"MZtest installer";
        let mut r = Release {
            version: semver::Version::new(1, 2, 3),
            size: data.len() as u64,
            digest: [0; 32],
        };
        r.digest
            .copy_from_slice(digest::digest(&digest::SHA256, data).as_ref());
        verify_bytes(data.as_slice(), &r).unwrap();
        assert!(verify_bytes(b"MZtest installeR".as_slice(), &r).is_err());
        assert!(verify_bytes(&data[..5], &r).is_err());
    }

    #[test]
    fn transfer_requires_exact_size_and_obeys_cancel_before_writing() {
        let mut dst = Vec::new();
        let bytes = vec![70u8; 84000];
        let stop = AtomicBool::new(false);
        let mut progress = Vec::new();
        copy_package(bytes.as_slice(), &mut dst, 84000, &stop, |p| {
            progress.push(p)
        })
        .unwrap();
        assert_eq!(dst, bytes);
        assert_eq!(progress.last(), Some(&100));
        for size in [83999, 84001] {
            assert!(copy_package(bytes.as_slice(), std::io::sink(), size, &stop, |_| {}).is_err());
        }
        dst.clear();
        assert!(
            copy_package(bytes.as_slice(), &mut dst, 84000, &stop, |_| stop
                .store(true, Ordering::Relaxed))
            .is_err()
        );
        assert!(dst.len() < bytes.len());
    }
}
