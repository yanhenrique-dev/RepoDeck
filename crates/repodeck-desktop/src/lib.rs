//! Lógica pura (view-model), i18n e preferências do frontend GPUI Kit.
//! Separada da renderização para ser testada sem GPU/display.
#![forbid(unsafe_code)]

pub mod model;
pub mod prefs;
pub mod progress;
pub mod window;

rust_i18n::i18n!("locales", fallback = "en");

/// Tradução da aplicação (pt-BR por padrão no app; fallback en).
pub fn tr(key: &str) -> String {
    rust_i18n::t!(key).to_string()
}

#[cfg(test)]
mod i18n_tests {
    use super::*;

    #[test]
    fn traduz_pt_br_e_fallback_en() {
        rust_i18n::set_locale("pt-BR");
        assert_eq!(tr("app.nav.library"), "Biblioteca");
        assert_eq!(tr("app.actions.scan"), "Escanear");
        assert_eq!(tr("app.settings.title"), "Preferências");
        assert_eq!(
            rust_i18n::t!("app.nav.library", locale = "en").to_string(),
            "Library"
        );
    }

    #[test]
    fn chaves_novas_pt_br_e_en() {
        assert_eq!(
            rust_i18n::t!("app.common.of", locale = "pt-BR").to_string(),
            "de"
        );
        assert_eq!(
            rust_i18n::t!("app.common.of", locale = "en").to_string(),
            "of"
        );
        assert_eq!(
            rust_i18n::t!("app.table.unmapped_subtitle", locale = "pt-BR").to_string(),
            "sem vínculo"
        );
        assert_eq!(
            rust_i18n::t!("app.table.unmapped_subtitle", locale = "en").to_string(),
            "unmapped"
        );
        assert_eq!(
            rust_i18n::t!("app.token.requests_unit", locale = "pt-BR").to_string(),
            "requisições"
        );
        assert_eq!(
            rust_i18n::t!("app.token.requests_unit", locale = "en").to_string(),
            "requests"
        );
        assert_eq!(
            rust_i18n::t!("app.unit.repos", locale = "pt-BR").to_string(),
            "repo(s)"
        );
        assert_eq!(
            rust_i18n::t!("app.unit.items", locale = "en").to_string(),
            "item(s)."
        );
    }

    #[test]
    fn ui_yml_tem_pt_br_e_en_em_todos_os_pares() {
        let yml = include_str!("../locales/ui.yml");
        let pt = yml
            .lines()
            .filter(|line| line.trim_start().starts_with("pt-BR:"))
            .count();
        let en = yml
            .lines()
            .filter(|line| line.trim_start().starts_with("en:"))
            .count();
        assert_eq!(pt, en);
        assert!(pt >= 178, "esperava pelo menos os 178 pares originais");
    }
}
