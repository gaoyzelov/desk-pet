use anyhow::{Context, Result, bail, ensure};
use semver::Version;
use serde::Deserialize;

pub const RUNNING: &str = env!("CARGO_PKG_VERSION");
const INSTALLER_MAX: u64 = 128 * 1024 * 1024;

/// Use the repository from the executable itself; never follow browser URLs
/// from release metadata, arbitrary release notes or user-editable settings.
fn repository() -> Result<&'static str> {
    let repo = env!("CARGO_PKG_REPOSITORY")
        .strip_prefix("https://github.com/")
        .context("项目仓库必须位于 GitHub")?;
    ensure!(
        repo.split('/').count() == 2
            && repo.split('/').all(|part| {
                !part.is_empty()
                    && !matches!(part, "." | "..")
                    && part
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
            }),
        "项目仓库地址无效"
    );
    Ok(repo)
}

pub fn metadata_url() -> Result<String> {
    Ok(format!(
        "https://api.github.com/repos/{}/releases/latest",
        repository()?
    ))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    pub size: u64,
    pub digest: [u8; 32],
}

impl Release {
    pub fn filename(&self) -> String {
        format!("DeskPet-v{}-setup-x64.exe", self.version)
    }

    pub fn url(&self) -> Result<String> {
        Ok(format!(
            "https://github.com/{}/releases/download/v{}/{}",
            repository()?,
            self.version,
            self.filename()
        ))
    }

    pub fn compare_checksum(&self, bytes: &[u8]) -> Result<()> {
        let line = std::str::from_utf8(bytes)
            .context("校验文件编码不正确")?
            .trim();
        let (hash, name) = line.split_once("  ").context("校验文件格式错误")?;
        ensure!(
            name == self.filename() && parse_digest(hash)? == self.digest,
            "安装包校验信息不一致，已停止更新"
        );
        Ok(())
    }
}

fn parse_digest(hash: &str) -> Result<[u8; 32]> {
    ensure!(
        hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit()),
        "无效的 SHA-256 校验值"
    );
    let mut bytes = [0; 32];
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hash[i * 2..i * 2 + 2], 16).context("校验码格式错误")?;
    }
    Ok(bytes)
}

#[derive(Deserialize)]
struct Metadata {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    state: String,
    size: u64,
    digest: Option<String>,
}

pub fn parse(bytes: &[u8], running: &str) -> Result<Option<Release>> {
    let info: Metadata = serde_json::from_slice(bytes).context("无法读取 GitHub 的版本信息")?;
    let tag = info
        .tag_name
        .strip_prefix('v')
        .context("版本标签缺少 v 前缀")?;
    let version = Version::parse(tag).context("无法识别版本号")?;
    let current = Version::parse(running).context("本地版本号无效")?;
    if info.draft
        || info.prerelease
        || !version.pre.is_empty()
        || !version.cmp_precedence(&current).is_gt()
    {
        return Ok(None);
    }
    ensure!(version.build.is_empty(), "不支持带构建标识的发布标签");
    let filename = format!("DeskPet-v{version}-setup-x64.exe");
    let asset = |name: &str| -> Result<&Asset> {
        let mut matching = info.assets.iter().filter(|a| a.name == name);
        let file = matching
            .next()
            .context("新版安装包或校验文件尚未发布完整，请稍后再试")?;
        ensure!(
            matching.next().is_none() && file.state == "uploaded",
            "发布文件不完整或重复"
        );
        Ok(file)
    };
    let installer = asset(&filename)?;
    let checksum = asset(&format!("{filename}.sha256"))?;
    ensure!(
        (1..=INSTALLER_MAX).contains(&installer.size) && (1..=512).contains(&checksum.size),
        "发布文件大小异常"
    );
    let Some(hash) = installer
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
    else {
        bail!("GitHub 未提供安装包 SHA-256，已停止更新");
    };
    Ok(Some(Release {
        version,
        size: installer.size,
        digest: parse_digest(hash)?,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn sample() -> serde_json::Value {
        serde_json::json!({
            "tag_name":"v0.1.10", "draft":false, "prerelease":false,
            "assets":[
                {"name":"DeskPet-v0.1.10-setup-x64.exe","state":"uploaded","size":1024,"digest":format!("sha256:{}", "ae".repeat(32)), "browser_download_url":"https://other.example/bad.exe"},
                {"name":"DeskPet-v0.1.10-setup-x64.exe.sha256","state":"uploaded","size":99}
            ]
        })
    }

    #[test]
    fn stable_versions_are_compared_numerically_and_only_move_forward() {
        let data = sample().to_string();
        let new = parse(data.as_bytes(), "0.1.9").unwrap().unwrap();
        assert_eq!(new.version.to_string(), "0.1.10");
        assert!(new.url().unwrap().starts_with(env!("CARGO_PKG_REPOSITORY")));
        assert!(
            new.url()
                .unwrap()
                .ends_with("/releases/download/v0.1.10/DeskPet-v0.1.10-setup-x64.exe")
        );
        for version in ["0.1.10", "0.2.0", "0.1.10+build.5"] {
            assert!(parse(data.as_bytes(), version).unwrap().is_none());
        }
    }

    #[test]
    fn incomplete_and_ineligible_releases_do_not_get_offered() {
        for field in ["prerelease", "draft"] {
            let mut release = sample();
            release[field] = true.into();
            assert!(
                parse(release.to_string().as_bytes(), "0.1.9")
                    .unwrap()
                    .is_none()
            );
        }
        let mut release = sample();
        release["tag_name"] = "v0.1.11-beta.1".into();
        assert!(
            parse(release.to_string().as_bytes(), "0.1.9")
                .unwrap()
                .is_none()
        );
        for tag in ["../other", "v1.0.0/other", "v01.0.0", "v2.0.0+run"] {
            release["tag_name"] = tag.into();
            assert!(parse(release.to_string().as_bytes(), "0.1.9").is_err());
        }
        for (field, value) in [
            ("size", 0.into()),
            ("size", (INSTALLER_MAX + 1).into()),
            ("state", "new".into()),
            ("digest", "bad".into()),
            ("name", "different.exe".into()),
        ] {
            let mut release = sample();
            release["assets"][0][field] = value;
            assert!(parse(release.to_string().as_bytes(), "0.1.9").is_err());
        }
        let mut release = sample();
        release["assets"].as_array_mut().unwrap().pop();
        assert!(parse(release.to_string().as_bytes(), "0.1.9").is_err());
        assert!(parse(b"not JSON", "0.1.9").is_err());
    }

    #[test]
    fn hash_must_identify_the_installer_not_just_any_file() {
        let r = parse(sample().to_string().as_bytes(), "0.1.9")
            .unwrap()
            .unwrap();
        let ok = format!("{}  {}\r\n", "AE".repeat(32), r.filename());
        r.compare_checksum(ok.as_bytes()).unwrap();
        assert!(
            r.compare_checksum(ok.replace("AE", "FF").as_bytes())
                .is_err()
        );
        assert!(
            r.compare_checksum(ok.replace(".exe", ".zip").as_bytes())
                .is_err()
        );
        assert!(r.compare_checksum(format!("{ok}{ok}").as_bytes()).is_err());
    }
}
