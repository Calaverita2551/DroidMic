//! Ajustes que se recuerdan en %APPDATA%\DroidMic\config.txt

use std::path::PathBuf;

#[derive(Debug, PartialEq)]
pub struct Config {
    pub output_name: String,
    pub auto_start: bool,
    pub code: String,
    /// "es" o "en".
    pub language: String,
    /// 0 = el de Windows, 1 = oscuro, 2 = claro.
    pub theme: u8,
    pub sounds: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            output_name: "CABLE Input".into(),
            auto_start: true,
            code: String::new(),
            language: "es".into(),
            theme: 0,
            sounds: true,
        }
    }
}

impl Config {
    pub fn parse(text: &str) -> Self {
        let mut config = Self::default();
        for line in text.lines() {
            match line.split_once('=') {
                Some(("output", v)) => config.output_name = v.to_string(),
                Some(("auto_start", v)) => config.auto_start = v != "false",
                Some(("code", v)) => config.code = v.to_string(),
                Some(("lang", v)) => config.language = v.to_string(),
                Some(("theme", v)) => config.theme = v.parse().unwrap_or(0),
                Some(("sounds", v)) => config.sounds = v != "false",
                _ => {}
            }
        }
        config
    }

    pub fn serialize(&self) -> String {
        format!(
            "output={}\nauto_start={}\ncode={}\nlang={}\ntheme={}\nsounds={}\n",
            self.output_name, self.auto_start, self.code, self.language, self.theme, self.sounds
        )
    }

    fn path() -> Option<PathBuf> {
        let base = std::env::var_os("APPDATA")?;
        Some(PathBuf::from(base).join("DroidMic").join("config.txt"))
    }

    pub fn load() -> Self {
        Self::path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|text| Self::parse(&text))
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = Self::path() else { return };
        let result = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|_| std::fs::write(&path, self.serialize()));
        if let Err(e) = result {
            eprintln!("No se guardaron los ajustes: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let config = Config {
            output_name: "Altavoces (a=b)".into(),
            auto_start: false,
            code: "ABCD2345".into(),
            language: "en".into(),
            theme: 2,
            sounds: false,
        };
        assert_eq!(Config::parse(&config.serialize()), config);
        assert_eq!(Config::parse(""), Config::default());
    }
}
