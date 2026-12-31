// SPDX-License-Identifier: LGPL-3.0-only
//! Locator Heads by Haage, original concept by MCRcortex.
//! The launcher compiles the mod crate and injects its client helper separately.
use mod_api::{
    ClientHost, ClientSetupEvent, Hooks, Registrar, RegistrationContext, SettingChangedEvent,
    SettingSpec,
};

mod render_settings;
pub use render_settings::{Border, RenderOptions, render_settings};

fn refresh(host: &dyn ClientHost) {
    render_settings::refresh(RenderOptions::from_values(
        host.setting_bool("enabled"),
        host.setting_bool("render_player_heads"),
        host.setting_f64("head_size"),
        host.setting_bool("distance_scaling"),
        host.setting_choice("border"),
        host.setting_bool("names"),
    ));
}

#[derive(Default)]
struct Mod;
#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for spec in [
            SettingSpec::toggle("enabled", "locator_heads_horizon.enabled", true),
            SettingSpec::toggle(
                "render_player_heads",
                "locator_heads_horizon.render_player_heads",
                true,
            ),
            SettingSpec::range(
                "head_size",
                "locator_heads_horizon.head_size",
                3.,
                32.,
                1.,
                9.,
            ),
            SettingSpec::toggle(
                "distance_scaling",
                "locator_heads_horizon.distance_scaling",
                true,
            ),
            SettingSpec::choice(
                "border",
                "locator_heads_horizon.border",
                [
                    "locator_heads_horizon.border.none",
                    "locator_heads_horizon.border.white",
                    "locator_heads_horizon.border.waypoint",
                ],
                0,
            ),
            SettingSpec::toggle("names", "locator_heads_horizon.names", false),
        ] {
            let key = spec.key.clone();
            // Specs are fixed and unique. Fail loudly rather than showing broken controls.
            r.register_setting(spec.tooltip(format!("locator_heads_horizon.{key}.tooltip")))
                .expect("valid unique Locator Heads setting");
        }
    }

    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        refresh(host);
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, _: &mut SettingChangedEvent<'_>) {
        refresh(host);
    }
}

// The standalone headless regression harness links this crate with cfg(test).
// Never available in the normal launcher mod build.
#[cfg(test)]
pub fn test_set_render_settings(options: RenderOptions) {
    render_settings::refresh(options);
}
