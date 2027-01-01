// SPDX-License-Identifier: LGPL-3.0-only
// Exercise the exact pinned SDK access_allowed function body with a controlled
// current-phase fixture. The real native dispatch backend is absent headless.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ModPhase {
    Packages,
    Registration,
    Setup,
    Config,
    Reloading,
    World,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadAccess {
    WorldOnly,
    Metadata,
    ClientSetup,
    PublishedResources,
}
use std::cell::Cell;
thread_local! {
    static PHASE: Cell<ModPhase> = const { Cell::new(ModPhase::Packages) };
}
fn current_phase() -> ModPhase {
    PHASE.with(Cell::get)
}
include!(env!("PHASE_SOURCE"));

#[test]
fn supported_raw_read_is_available_during_startup_and_reload() {
    for phase in [ModPhase::Setup, ModPhase::Config, ModPhase::Reloading] {
        PHASE.set(phase);
        assert!(access_allowed("setting", LoadAccess::WorldOnly));
        for typed in ["setting_bool", "setting_f64", "setting_choice"] {
            assert!(!access_allowed(typed, LoadAccess::WorldOnly));
        }
    }
    for phase in [ModPhase::Packages, ModPhase::Registration] {
        PHASE.set(phase);
        assert!(!access_allowed("setting", LoadAccess::WorldOnly));
    }
    PHASE.set(ModPhase::World);
    assert!(access_allowed("setting_f64", LoadAccess::WorldOnly));
}
