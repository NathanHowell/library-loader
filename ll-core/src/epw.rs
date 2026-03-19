use {
    crate::error::{Error, Result},
    std::{ffi::OsStr, fs, io::Read, path::PathBuf},
};

pub struct Epw {
    pub id: u32,
}

impl Epw {
    pub fn from_file<S: Into<PathBuf>>(path: S) -> Result<Self> {
        let p = path.into();
        let f_data = fs::read(&p)?;

        match Some(OsStr::new("zip")) == p.as_path().extension() {
            true => Self::from_zip(f_data),
            false => {
                let f_str = String::from_utf8_lossy(&f_data).to_string();
                Self::from_string(f_str)
            }
        }
    }

    fn from_string<S: Into<String>>(d: S) -> Result<Self> {
        let data = d.into();
        let id = data
            .lines()
            .next()
            .ok_or(Error::FileEmpty)?
            .parse::<u32>()?;
        Ok(Self { id })
    }

    fn from_zip(raw_data: Vec<u8>) -> Result<Self> {
        if raw_data.is_empty() {
            return Err(Error::ZipArchiveEmpty);
        }

        // If the last byte is 0x0A, which it always seems to be when
        // downloading from Mouser, pop it and continue.
        let data = match raw_data[raw_data.len() - 1] == 0x0A {
            true => {
                let mut data = raw_data.clone();
                data.pop();
                data
            }
            false => raw_data,
        };

        let reader = std::io::Cursor::new(&data);
        let mut archive = zip::ZipArchive::new(reader)?;

        for i in 0..archive.len() {
            let mut file = archive.by_index(i)?;
            let path = PathBuf::from(file.name());

            if path.as_path().extension() == Some(OsStr::new("epw")) {
                let mut epw_content = String::new();
                file.read_to_string(&mut epw_content)?;

                return Self::from_string(epw_content);
            }
        }

        Err(Error::NoEpwInZipArchive)
    }
}
