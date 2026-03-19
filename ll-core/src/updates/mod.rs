use {
    crate::{consts, error::Result},
    serde::Deserialize,
};

#[derive(Deserialize)]
struct CargoToml {
    package: Package,
}

#[derive(Deserialize)]
struct Package {
    version: String,
}

#[derive(Debug)]
pub struct UpdateInfo<'a> {
    pub local: &'a str,
    pub remote: String,
    pub url: &'static str,
}

pub fn check(local_version: &str) -> Result<Option<UpdateInfo<'_>>> {
    let url = format!(
        "https://raw.githubusercontent.com/olback/library-loader/master/ll-cli/Cargo.toml",
    );

    let remote_toml_str = reqwest::blocking::get(url)?.text()?;
    let remote_toml = toml::from_str::<CargoToml>(&remote_toml_str)?;

    if remote_toml.package.version == local_version {
        Ok(None)
    } else {
        Ok(Some(UpdateInfo {
            local: local_version,
            remote: remote_toml.package.version,
            url: consts::UPDATE_URL,
        }))
    }
}
