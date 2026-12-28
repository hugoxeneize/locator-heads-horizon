// SPDX-License-Identifier: LGPL-3.0-only
//! Locator Heads by Haage, original concept by MCRcortex.
//! The launcher injects the client helper separately from this API entry point.
use mod_api::Hooks;

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {}
