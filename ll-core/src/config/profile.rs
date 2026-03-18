use crate::error::{Error, Result};

const NETRC_HOST: &str = "componentsearchengine.com";

#[derive(Clone, Debug, Default)]
pub struct Profile {
    pub username: String,
    pub password: String,
}

impl Profile {
    pub fn from_netrc() -> Result<Self> {
        let netrc_path = dirs::home_dir()
            .ok_or_else(|| Error::Other("Could not find home directory".into()))?
            .join(".netrc");
        let content = std::fs::read_to_string(&netrc_path)?;
        let netrc = netrc_rs::Netrc::parse(&content, false)
            .map_err(|_| Error::Other("Failed to parse ~/.netrc".into()))?;
        let machine = netrc
            .machines
            .iter()
            .find(|m| m.name.as_deref() == Some(NETRC_HOST))
            .ok_or_else(|| {
                Error::Other(format!("No entry for {NETRC_HOST} in ~/.netrc"))
            })?;
        Ok(Self {
            username: machine.login.clone().unwrap_or_default(),
            password: machine.password.clone().unwrap_or_default(),
        })
    }

    pub fn token(&self) -> String {
        data_encoding::BASE64.encode(format!("{}:{}", self.username, self.password).as_bytes())
    }

    pub fn is_empty(&self) -> bool {
        self.username.is_empty() || self.password.is_empty()
    }
}
