// SPDX-License-Identifier: LGPL-3.0-only
//! Locator Heads by Haage, original concept by MCRcortex.
//! The launcher compiles the mod crate and injects its client helper separately.
use mod_api::{
    ClientHost, ClientLevelLoadEvent, ClientSetupEvent, Hooks, Registrar, RegistrationContext,
    SettingChangedEvent, SettingSpec, SettingValue,
};

mod render_settings;
pub use render_settings::{Border, RenderOptions, render_settings};

const MOD_ID: &str = "locator_heads_horizon";

fn setting_specs() -> [SettingSpec; 6] {
    [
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
        SettingSpec::toggle("names", "locator_heads_horizon.names", true),
    ]
}

fn read_render_settings(mut read: impl FnMut(&str) -> Option<String>) -> RenderOptions {
    let values = setting_specs().map(|spec| {
        let kept = read(&spec.key);
        spec.read(kept.as_deref())
    });
    let [
        SettingValue::Toggle(enabled),
        SettingValue::Toggle(heads),
        SettingValue::Range(size),
        SettingValue::Toggle(scaling),
        SettingValue::Choice(border),
        SettingValue::Toggle(names),
    ] = values
    else {
        return RenderOptions::DEFAULT;
    };
    RenderOptions::from_values(
        Some(enabled),
        Some(heads),
        Some(size),
        Some(scaling),
        Some(border as u32),
        Some(names),
    )
}

fn refresh(host: &dyn ClientHost) {
    // The typed setting_* reads are WorldOnly in this SDK. The raw "setting"
    // operation is explicitly permitted during Setup, Config and Reloading too.
    // Reuse the registered SettingSpec's own parser/defaults on each callback.
    render_settings::refresh(read_render_settings(|key| host.setting(MOD_ID, key)));
}

#[derive(Default)]
struct Mod;
#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for spec in setting_specs() {
            let key = spec.key.clone();
            // Specs are fixed and unique. Fail loudly rather than showing broken controls.
            r.register_setting(spec.tooltip(format!("locator_heads_horizon.{key}.tooltip")))
                .expect("valid unique Locator Heads setting");
        }
    }

    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        refresh(host);
    }

    fn client_level_load(&self, host: &mut dyn ClientHost, _: &mut ClientLevelLoadEvent<'_>) {
        // Also read after a world is selected, when its client state is ready.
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

#[cfg(test)]
mod lifecycle_tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn engine_kept_set_values_restore_after_fresh_snapshot() {
        // Use the same SDK SettingSpec::store strings the menu writes, and
        // the same production parser used by setup, level load and setting change.
        let specs = setting_specs();
        let mut persisted = BTreeMap::<String, String>::new();
        let values = [
            SettingValue::Toggle(false),
            SettingValue::Toggle(true),
            SettingValue::Range(27.0),
            SettingValue::Toggle(false),
            SettingValue::Choice(2),
            SettingValue::Toggle(false),
        ];
        for (spec, value) in specs.iter().zip(values) {
            persisted.insert(spec.key.clone(), spec.store(value).unwrap());
        }
        let load = || read_render_settings(|key| persisted.get(key).cloned());
        let expected = RenderOptions {
            enabled: false,
            render_player_heads: true,
            head_size: 27,
            distance_scaling: false,
            border: Border::Waypoint,
            names: false,
        };
        render_settings::refresh(load());
        assert_eq!(render_settings(), expected);
        render_settings::refresh(RenderOptions::DEFAULT); // model a fresh process
        assert_eq!(render_settings(), RenderOptions::DEFAULT);
        render_settings::refresh(load());
        assert_eq!(render_settings(), expected);
        render_settings::refresh(RenderOptions::DEFAULT);
    }

    #[test]
    fn every_slider_menu_value_reads_exactly_and_bad_values_default() {
        let specs = setting_specs();
        let spec = specs.iter().find(|s| s.key == "head_size").unwrap();
        for size in 3..=32 {
            let kept = spec.store(SettingValue::Range(f64::from(size))).unwrap();
            let actual = read_render_settings(|key| (key == "head_size").then(|| kept.clone()));
            assert_eq!(actual.head_size, size);
        }
        for bad in ["NaN", "inf", "2", "33", "bad"] {
            let actual = read_render_settings(|key| (key == "head_size").then(|| bad.into()));
            assert_eq!(actual.head_size, 9);
        }
        assert_eq!(
            read_render_settings(|key| (key == "head_size").then(|| "12.4".into())).head_size,
            12
        );
        assert_eq!(read_render_settings(|_| None), RenderOptions::DEFAULT);
    }
}
