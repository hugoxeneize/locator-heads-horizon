// SPDX-License-Identifier: LGPL-3.0-only
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Border {
    None,
    White,
    Waypoint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderOptions {
    pub enabled: bool,
    pub render_player_heads: bool,
    pub head_size: i32,
    pub distance_scaling: bool,
    pub border: Border,
    pub names: bool,
}

impl RenderOptions {
    pub const DEFAULT: Self = Self {
        enabled: true,
        render_player_heads: true,
        head_size: 9,
        distance_scaling: true,
        border: Border::None,
        names: false,
    };

    pub fn from_values(
        enabled: Option<bool>,
        heads: Option<bool>,
        size: Option<f64>,
        scaling: Option<bool>,
        border: Option<u32>,
        names: Option<bool>,
    ) -> Self {
        Self {
            enabled: enabled.unwrap_or(true),
            render_player_heads: heads.unwrap_or(true),
            head_size: match size {
                Some(n) if n.is_finite() && n.fract() == 0.0 && (3.0..=32.0).contains(&n) => {
                    n as i32
                }
                _ => 9,
            },
            distance_scaling: scaling.unwrap_or(true),
            border: match border {
                Some(1) => Border::White,
                Some(2) => Border::Waypoint,
                _ => Border::None,
            },
            names: names.unwrap_or(false),
        }
    }

    const fn packed(self) -> u32 {
        self.head_size as u32
            | ((self.enabled as u32) << 6)
            | ((self.render_player_heads as u32) << 7)
            | ((self.distance_scaling as u32) << 8)
            | ((self.border as u32) << 9)
            | ((self.names as u32) << 11)
    }
    fn unpack(raw: u32) -> Self {
        Self::from_values(
            Some(raw & 64 != 0),
            Some(raw & 128 != 0),
            Some((raw & 63) as f64),
            Some(raw & 256 != 0),
            Some((raw >> 9) & 3),
            Some(raw & 2048 != 0),
        )
    }
}

static SETTINGS: AtomicU32 = AtomicU32::new(RenderOptions::DEFAULT.packed());

// One coherent snapshot per locator draw. No lock, allocation, host call or I/O.
pub fn render_settings() -> RenderOptions {
    RenderOptions::unpack(SETTINGS.load(Ordering::Relaxed))
}
pub(crate) fn refresh(options: RenderOptions) {
    SETTINGS.store(options.packed(), Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_invalid_values() {
        assert_eq!(
            RenderOptions::from_values(None, None, None, None, None, None),
            RenderOptions::DEFAULT
        );
        for v in [f64::NAN, f64::INFINITY, 2.0, 33.0, 6.5] {
            assert_eq!(
                RenderOptions::from_values(None, None, Some(v), None, Some(99), None),
                RenderOptions::DEFAULT
            );
        }
        refresh(RenderOptions::DEFAULT);
        assert_eq!(render_settings(), RenderOptions::DEFAULT);
    }
    #[test]
    fn snapshot_roundtrip() {
        for size in [3.0, 9.0, 32.0] {
            let p = RenderOptions::from_values(
                Some(false),
                Some(false),
                Some(size),
                Some(false),
                Some(2),
                Some(true),
            );
            assert_eq!(RenderOptions::unpack(p.packed()), p);
        }
    }
}
