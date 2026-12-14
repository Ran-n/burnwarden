/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/14 19:24:04.062686
+ Revised: 	2026/12/14 19:24:04.062686
*/

//! The window's asset source: the icon library's default set, plus the few icons claudemeter uses
//! beyond it, embedded one by one so the rest of the catalogue stays out of the program.

use std::borrow::Cow;

use gpui_kit::assets::icon_assets;
use gpui_kit::{AssetSource, Result, SharedString};

icon_assets!(ExtraIcons, [Pin, PinOff]);

/// The icons beyond the default set, then the default set.
pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(bytes) = ExtraIcons.load(path)? {
            return Ok(Some(bytes));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = gpui_kit::assets::Assets.list(path)?;
        paths.extend(ExtraIcons.list(path)?);
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::assets::IconName;

    use super::*;

    #[test]
    fn the_pin_icons_load_beside_the_default_set() {
        for icon in [IconName::Pin, IconName::PinOff, IconName::Settings] {
            let bytes = AppAssets.load(&IconName::path(icon)).unwrap().expect("icon embedded");
            assert!(bytes.starts_with(b"<svg"), "not an SVG");
        }
    }
}
