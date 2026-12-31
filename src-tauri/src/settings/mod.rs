//! Preferências do usuário, guardadas em `settings.json` na pasta de dados do app.

use std::path::Path;
use std::{fs, io};

use serde::{Deserialize, Serialize};

use crate::engine::EngineOptions;
use crate::play::PlayChoices;
use crate::player::Player;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    Fast,
    #[default]
    Normal,
    Deep,
}

impl Quality {
    /// Posições que o motor examina antes de responder.
    pub fn nodes(self) -> u64 {
        match self {
            Quality::Fast => 300_000,
            Quality::Normal => 1_000_000,
            Quality::Deep => 4_000_000,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "pt-BR")]
    Portuguese,
    #[serde(rename = "en")]
    English,
}

/// `None` em threads e memória significa "o recomendado para este PC".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: Language,
    pub quality: Quality,
    pub threads: Option<u32>,
    pub hash_mb: Option<u32>,
    /// Números e sequências do motor à mostra, para quem já sabe lê-los.
    pub engine_details: bool,
    /// Volume de todos os sons, de 0 (mudo) a `MAX_VOLUME`.
    pub volume: u8,
    /// Os sons além das peças: começo e fim da partida, pouco tempo, acertos e erros.
    pub extra_sounds: bool,
    /// Marcar o próximo lance enquanto o adversário pensa.
    pub premove: bool,
    pub play: PlayChoices,
    /// Se as partidas contra o Stockfish do app entram no resumo dos erros.
    pub count_app_games: bool,
    /// Quem é o usuário nos sites de xadrez. Sempre opcional.
    pub player: Player,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::default(),
            quality: Quality::default(),
            threads: None,
            hash_mb: None,
            engine_details: false,
            volume: MAX_VOLUME,
            extra_sounds: true,
            premove: false,
            play: PlayChoices::default(),
            count_app_games: false,
            player: Player::default(),
        }
    }
}

/// O que este PC tem, para os valores recomendados e os limites da tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Hardware {
    pub recommended_threads: u32,
    pub max_threads: u32,
    pub recommended_hash_mb: u32,
    pub max_hash_mb: u32,
}

pub const MIN_HASH_MB: u32 = 16;
const MAX_VOLUME: u8 = 10;

impl Hardware {
    pub fn detect() -> Self {
        let logical_cores = std::thread::available_parallelism().map_or(1, |n| n.get() as u32);
        // Se o sistema não informar a memória, valem os números de um PC modesto.
        let memory_bytes = sysinfo::System::new().map_or(0, |mut system| {
            system.refresh_memory();
            system.total_memory()
        });
        Self::from_specs(logical_cores, memory_bytes / (1024 * 1024))
    }

    fn from_specs(logical_cores: u32, memory_mb: u64) -> Self {
        let recommended_hash_mb = match memory_mb {
            0..5_000 => 128,
            5_000..7_500 => 256,
            _ => 512,
        };
        // Metade da memória no máximo, para o Windows e o resto continuarem funcionando.
        let max_hash_mb = u32::try_from(memory_mb / 2).unwrap_or(u32::MAX).clamp(recommended_hash_mb, 32_768);
        Self {
            // Dois núcleos livres mantêm o PC e a janela respondendo.
            recommended_threads: logical_cores.saturating_sub(2).max(1),
            max_threads: logical_cores,
            recommended_hash_mb,
            max_hash_mb,
        }
    }
}

impl Settings {
    /// Um arquivo ausente ou estragado volta ao padrão em vez de impedir o app de abrir.
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path).ok().and_then(|text| Self::read(&text)).unwrap_or_default()
    }

    fn read(text: &str) -> Option<Self> {
        let saved: serde_json::Value = serde_json::from_str(text).ok()?;
        // Antes do volume havia só ligado e desligado: quem desligou continua sem som.
        let was_muted = saved.get("volume").is_none() && saved.get("sounds") == Some(&false.into());
        let mut settings: Self = serde_json::from_value(saved).ok()?;
        settings.volume = if was_muted { 0 } else { settings.volume.min(MAX_VOLUME) };
        Some(settings)
    }

    /// Grava num arquivo temporário e troca, para uma queda de energia não deixar meio arquivo.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let temporary = path.with_extension("json.tmp");
        fs::write(&temporary, serde_json::to_string_pretty(self)?)?;
        fs::rename(temporary, path)
    }

    pub fn engine_options(&self, hardware: Hardware) -> EngineOptions {
        EngineOptions {
            threads: self.threads.unwrap_or(hardware.recommended_threads).clamp(1, hardware.max_threads),
            hash_mb: self
                .hash_mb
                .unwrap_or(hardware.recommended_hash_mb)
                .clamp(MIN_HASH_MB, hardware.max_hash_mb),
        }
    }
}

/// Idioma da interface quando a preferência é "automático".
pub fn language_for_locale(locale: Option<&str>) -> Language {
    match locale {
        Some(name) if name.to_lowercase().starts_with("pt") => Language::Portuguese,
        _ => Language::English,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::Clock;

    #[test]
    fn follows_the_system_language() {
        assert_eq!(language_for_locale(Some("pt-BR")), Language::Portuguese);
        assert_eq!(language_for_locale(Some("pt-PT")), Language::Portuguese);
        assert_eq!(language_for_locale(Some("en-US")), Language::English);
        assert_eq!(language_for_locale(Some("es-ES")), Language::English);
        assert_eq!(language_for_locale(None), Language::English);
    }

    #[test]
    fn recommends_values_for_the_hardware() {
        let desktop = Hardware::from_specs(12, 15_800);
        assert_eq!((desktop.recommended_threads, desktop.recommended_hash_mb), (10, 512));
        let weak = Hardware::from_specs(2, 3_900);
        assert_eq!((weak.recommended_threads, weak.recommended_hash_mb), (1, 128));
        assert_eq!(Hardware::from_specs(1, 1_000).recommended_threads, 1);
    }

    #[test]
    fn out_of_range_values_are_limited() {
        let hardware = Hardware::from_specs(4, 8_000);
        let settings = Settings { threads: Some(500), hash_mb: Some(1), ..Default::default() };
        assert_eq!(settings.engine_options(hardware), EngineOptions { threads: 4, hash_mb: MIN_HASH_MB });
    }

    #[test]
    fn saves_and_survives_a_broken_file() {
        let folder = std::env::temp_dir().join(format!("gm72-settings-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("settings.json");
        let settings = Settings {
            language: Language::Portuguese,
            quality: Quality::Deep,
            threads: Some(3),
            hash_mb: None,
            engine_details: true,
            volume: 3,
            extra_sounds: false,
            premove: true,
            play: PlayChoices { clock: Some(Clock { initial: 180, increment: 2 }), ..Default::default() },
            count_app_games: true,
            player: Player { lichess: "Ana".into(), asked: true, ..Default::default() },
        };
        settings.save(&path).unwrap();
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path), settings);
        fs::write(&path, "{ quebrado").unwrap();
        assert_eq!(Settings::load(&path), Settings::default());
        fs::write(&path, "{\"quality\":\"fast\",\"opcao_futura\":1}").unwrap();
        assert_eq!(Settings::load(&path).quality, Quality::Fast);
        for (text, volume) in [("{\"sounds\":false}", 0), ("{\"sounds\":true}", 10), ("{\"volume\":99}", 10)]
        {
            fs::write(&path, text).unwrap();
            let settings = Settings::load(&path);
            assert_eq!((settings.volume, settings.extra_sounds), (volume, true), "{text}");
        }
        fs::remove_dir_all(folder).unwrap();
    }
}
