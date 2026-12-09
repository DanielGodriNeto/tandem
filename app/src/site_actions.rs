//! The page actions menu in the core: what the user chose for the site of the active tab
//! (remembered zoom, images off, scripts off) and what the UI is told about it.

use crate::engine::EngineKind;
use crate::model::Model;
use crate::site_prefs::{self, key_of};
use crate::state::SiteView;

const NO_SITE: &str = "Esta página não tem ações por site.";
const SCRIPTS_CHROMIUM_ONLY: &str = "Desligar scripts do site só funciona em abas Chromium. Troque o motor da aba.";

/// Whether turning scripts off is possible: only Chromium can run a page without them.
pub fn can_switch_scripts(engine: Option<EngineKind>) -> bool {
    engine == Some(EngineKind::Chromium)
}

impl Model {
    /// The user zoomed the active tab: the site remembers it (100% forgets it).
    pub fn remember_zoom(&mut self, page: Option<(String, f64)>) {
        let Some((url, level)) = page else { return };
        let Some(key) = key_of(&url) else { return };
        if self.sites.borrow_mut().set_zoom(&key, level) {
            site_prefs::save(&self.sites.borrow());
        }
    }

    /// Applies the choice to the site of the active tab: `images` and `scripts` say whether
    /// the site may load them, `reset` forgets everything about the site (zoom included).
    /// The page reloads when it has to, so the choice shows. Returns a toast, if any.
    pub fn site_pref(&mut self, images: Option<bool>, scripts: Option<bool>, reset: bool) -> Option<String> {
        let key = self.tabs.active_url().and_then(key_of);
        let Some(key) = key else { return Some(NO_SITE.into()) };
        if scripts == Some(false) && !can_switch_scripts(self.tabs.active_engine()) {
            return Some(SCRIPTS_CHROMIUM_ONLY.into());
        }
        let reload = images.is_some() || scripts.is_some() || reset;
        {
            let mut sites = self.sites.borrow_mut();
            if reset {
                sites.reset(&key);
            }
            let kept = sites.update(&key, |pref| {
                if let Some(allow) = images {
                    pref.no_images = !allow;
                }
                if let Some(allow) = scripts {
                    pref.no_scripts = !allow;
                }
            });
            if !kept {
                return Some("Limite de sites com ações próprias atingido. Redefina algum site.".into());
            }
        }
        site_prefs::save(&self.sites.borrow());
        if reset {
            self.tabs.set_zoom(1.0);
        }
        if reload {
            self.tabs.with_active(|engine| engine.reload());
        }
        None
    }

    /// What the page actions menu shows for the active tab; `None` for pages without a site.
    pub fn site_view(&self) -> Option<SiteView> {
        let host = self.tabs.active_url().and_then(key_of)?;
        let pref = self.sites.borrow().get(&host);
        Some(SiteView {
            host,
            zoom: pref.zoom,
            images: !pref.no_images,
            scripts: !pref.no_scripts,
            scripts_supported: can_switch_scripts(self.tabs.active_engine()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_chromium_can_switch_scripts() {
        assert!(can_switch_scripts(Some(EngineKind::Chromium)));
        assert!(!can_switch_scripts(Some(EngineKind::Servo)));
        assert!(!can_switch_scripts(None));
    }
}
