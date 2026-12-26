/// A language the harbour speaks.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Tongue {
    #[default]
    English,
    Chinese,
    Japanese,
}

impl Tongue {
    pub const ALL: [Self; 3] = [Self::Chinese, Self::English, Self::Japanese];

    pub fn id(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Chinese => "zh-Hans",
            Self::Japanese => "ja",
        }
    }

    /// From a locale as a system names it (`zh-CN`, `ja_JP.UTF-8`).
    pub fn from_id(id: &str) -> Option<Self> {
        match id.get(..2)?.to_ascii_lowercase().as_str() {
            "zh" => Some(Self::Chinese),
            "ja" => Some(Self::Japanese),
            "en" => Some(Self::English),
            _ => None,
        }
    }

    /// Its own name for itself.
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Chinese => "简体中文",
            Self::Japanese => "日本語",
        }
    }
}

/// The same words in each language.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Words {
    pub zh: &'static str,
    pub en: &'static str,
    pub ja: &'static str,
}

impl Words {
    pub const fn new(zh: &'static str, en: &'static str, ja: &'static str) -> Self {
        Self { zh, en, ja }
    }

    /// Reads `中文 / English / 日本語`.
    pub fn read(line: &'static str) -> Result<Self, String> {
        let parts: Vec<_> = line.split(" / ").map(str::trim).collect();
        match parts[..] {
            [zh, en, ja] if parts.iter().all(|part| !part.is_empty()) => Ok(Self { zh, en, ja }),
            _ => Err(format!("wants `中文 / English / 日本語`: {line}")),
        }
    }

    pub fn of(&self, tongue: Tongue) -> &'static str {
        match tongue {
            Tongue::English => self.en,
            Tongue::Chinese => self.zh,
            Tongue::Japanese => self.ja,
        }
    }
}
