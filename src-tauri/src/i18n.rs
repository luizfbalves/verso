//! Idioma da interface: segue o idioma do sistema. Português e espanhol têm tradução própria;
//! qualquer outro idioma cai no inglês.

use crate::config::TargetLang;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum UiLang {
    #[serde(rename = "pt-BR")]
    PtBr,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "es")]
    Es,
}

impl UiLang {
    /// Aceita tags BCP 47 (`pt-BR`, `es-419`) e locales POSIX (`es_MX.UTF-8`).
    pub fn from_locale(tag: &str) -> Self {
        let base = tag.split(['-', '_', '.', '@']).next().unwrap_or("").to_ascii_lowercase();
        match base.as_str() {
            "pt" => UiLang::PtBr,
            "es" => UiLang::Es,
            _ => UiLang::En,
        }
    }

    pub fn system() -> Self {
        sys_locale::get_locale().map_or(UiLang::En, |tag| Self::from_locale(&tag))
    }

    /// Idioma-alvo da tradução numa instalação nova: o mesmo da interface.
    pub fn target_lang(self) -> TargetLang {
        match self {
            UiLang::PtBr => TargetLang::PtBr,
            UiLang::En => TargetLang::EnUs,
            UiLang::Es => TargetLang::Es,
        }
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            UiLang::PtBr => &PT_BR,
            UiLang::En => &EN,
            UiLang::Es => &ES,
        }
    }
}

/// Textos montados no Rust (menu da bandeja e títulos de janela). Os da interface web ficam em
/// `src/shared/i18n.ts`.
pub struct Strings {
    pub nothing_playing: &'static str,
    pub toggle_visible: &'static str,
    pub edit_position: &'static str,
    pub reset_offset: &'static str,
    pub translation: &'static str,
    pub only_original: &'static str,
    pub only_translation: &'static str,
    pub original_and_translation: &'static str,
    pub preferences_menu: &'static str,
    pub preferences_title: &'static str,
    pub quit: &'static str,
}

const PT_BR: Strings = Strings {
    nothing_playing: "Nada tocando",
    toggle_visible: "Mostrar/ocultar letra",
    edit_position: "Editar posição",
    reset_offset: "Resetar offset desta faixa",
    translation: "Tradução",
    only_original: "Só original",
    only_translation: "Só tradução",
    original_and_translation: "Original + tradução",
    preferences_menu: "Preferências…",
    preferences_title: "Preferências",
    quit: "Sair",
};

const EN: Strings = Strings {
    nothing_playing: "Nothing playing",
    toggle_visible: "Show/hide lyrics",
    edit_position: "Edit position",
    reset_offset: "Reset offset for this track",
    translation: "Translation",
    only_original: "Original only",
    only_translation: "Translation only",
    original_and_translation: "Original + translation",
    preferences_menu: "Preferences…",
    preferences_title: "Preferences",
    quit: "Quit",
};

const ES: Strings = Strings {
    nothing_playing: "Nada en reproducción",
    toggle_visible: "Mostrar/ocultar letra",
    edit_position: "Editar posición",
    reset_offset: "Restablecer ajuste de tiempo de esta canción",
    translation: "Traducción",
    only_original: "Solo original",
    only_translation: "Solo traducción",
    original_and_translation: "Original + traducción",
    preferences_menu: "Preferencias…",
    preferences_title: "Preferencias",
    quit: "Salir",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_locale_pelo_prefixo() {
        assert_eq!(UiLang::from_locale("pt-BR"), UiLang::PtBr);
        assert_eq!(UiLang::from_locale("pt-PT"), UiLang::PtBr);
        assert_eq!(UiLang::from_locale("es-MX"), UiLang::Es);
        assert_eq!(UiLang::from_locale("es-419"), UiLang::Es);
        assert_eq!(UiLang::from_locale("es_ES.UTF-8"), UiLang::Es);
        assert_eq!(UiLang::from_locale("ES"), UiLang::Es);
        assert_eq!(UiLang::from_locale("en-US"), UiLang::En);
    }

    #[test]
    fn from_locale_desconhecido_cai_no_ingles() {
        assert_eq!(UiLang::from_locale("ja-JP"), UiLang::En);
        assert_eq!(UiLang::from_locale("C"), UiLang::En);
        assert_eq!(UiLang::from_locale(""), UiLang::En);
    }

    #[test]
    fn alvo_da_traducao_segue_a_interface() {
        assert_eq!(UiLang::PtBr.target_lang(), TargetLang::PtBr);
        assert_eq!(UiLang::En.target_lang(), TargetLang::EnUs);
        assert_eq!(UiLang::Es.target_lang(), TargetLang::Es);
    }

    #[test]
    fn nomes_serializados_batem_com_o_frontend() {
        assert_eq!(serde_json::to_value(UiLang::PtBr).unwrap(), "pt-BR");
        assert_eq!(serde_json::to_value(UiLang::En).unwrap(), "en");
        assert_eq!(serde_json::to_value(UiLang::Es).unwrap(), "es");
    }
}
