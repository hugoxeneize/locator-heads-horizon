// SPDX-License-Identifier: LGPL-3.0-only
// The real SDK handles projection, style selection, sorting and blits.
// Only the game session, camera inputs and skin residency are fixtures.
extern crate horizon_mod_host;
use horizon_client_lib as horizon_client;
use horizon_client::{hud_layout::GuiDraw, locator_bar::{ClientWaypoints, View, WaypointStyles}};
use horizon_assets::resource_source::{Resource, ResourceSource};
use horizon_protocol::packets::play::{TrackedWaypoint, WaypointId, WaypointTarget};
use std::{cell::RefCell, collections::{BTreeMap, HashMap}, ops::ControlFlow};

#[derive(Default)]
struct Remote {
    tab_players: HashMap<u128, ()>,
    skins: HashMap<u128, String>,
}
#[derive(Default)]
struct Clock;
impl Clock { fn camera_fraction(&self) -> f64 { 0.5 } }
#[derive(Default)]
struct Position { x: f64, y: f64, z: f64 }
#[derive(Default)]
struct Player { position: Position }
#[derive(Default)]
struct Game<'a> {
    remote: Option<Remote>,
    player: Option<Player>,
    clock: Clock,
    locator_camera: Option<([f64; 3], f32, f32, f32)>,
    waypoint_styles: WaypointStyles,
    waypoints: ClientWaypoints,
    residents: HashMap<u128, &'a str>,
    requests: RefCell<Vec<u128>>,
}
impl Game<'_> {
    fn waypoint_entity(&self, _: u128, _: f64) -> Option<([i32; 3], [f64; 3])> { None }
    fn locator_camera_identity(&self, _: f64, pos: [f64; 3]) -> (u128, [f64; 3]) { (99, pos) }
    fn visual_ticks(&self) -> u64 { 42 }
    fn player_face_skin(&self, id: u128) -> String {
        self.requests.borrow_mut().push(id);
        self.residents.get(&id).copied().unwrap_or("default").into()
    }
}
include!(env!("VANILLA_SOURCE"));

include!("../src/mixins/locator_heads.rs");

fn scene() -> Game<'static> {
    Game {
        locator_camera: Some(([0.5, 1.62, 0.5], 0., 0., 70.)),
        player: Some(Player::default()),
        waypoint_styles: waypoint_styles(false),
        remote: Some(Remote {
            tab_players: [1, 2, 3, 4, 5, 99].map(|id| (id, ())).into(),
            skins: [1, 2, 3, 4, 6, 99].map(|id| (id, format!("skins/{id}"))).into(),
        }),
        residents: [(1, "skins/1"), (2, "skins/2"), (4, "skins/4")].into(),
        ..Game::default()
    }
}
fn track(g: &mut Game, id: WaypointId, target: WaypointTarget, color: Option<i32>) {
    track_style(g, id, target, color, "minecraft:default");
}
fn track_style(g: &mut Game, id: WaypointId, target: WaypointTarget, color: Option<i32>, style: &str) {
    g.waypoints.apply(&TrackedWaypoint {
        operation: 0, id, target, color,
        style: horizon_core::identifier::Identifier::parse(style).unwrap(),
    });
}
fn waypoint_styles(with_duplicate_custom: bool) -> WaypointStyles {
    let mut files = BTreeMap::from([(
        "assets/minecraft/waypoint_style/default.json".to_owned(),
        Resource::bytes(br#"{"near_distance":128,"far_distance":332,"sprites":["minecraft:default_0","minecraft:default_1","minecraft:default_2","minecraft:default_3"]}"#.to_vec()),
    )]);
    if with_duplicate_custom {
        files.insert(
            "assets/example/waypoint_style/duplicate.json".to_owned(),
            Resource::bytes(br#"{"near_distance":128,"far_distance":332,"sprites":["example:near","example:shared","example:shared","example:far"]}"#.to_vec()),
        );
    }
    WaypointStyles::load(&ResourceSource::indexed(files))
}
fn player_waypoint_at(distance: i32, style: &str) -> Game<'static> {
    let mut g = scene();
    g.player = Some(Player { position: Position { x: 0.5, y: 1.5, z: 0.5 } });
    track_style(&mut g, WaypointId::Uuid(1), WaypointTarget::Block([0, 1, distance]), None, style);
    g
}
fn only_head_size(draws: &[GuiDraw]) -> (i32, i32, i32, i32) {
    let [GuiDraw::Blit { x, y, w: face_w, h: face_h, uv: [8., 8.], .. },
         GuiDraw::Blit { x: hat_x, y: hat_y, w: hat_w, h: hat_h, uv: [40., 8.], .. }] = draws else {
        panic!("expected aligned face and hat blits: {draws:?}");
    };
    assert_eq!((x, y, face_w, face_h), (hat_x, hat_y, hat_w, hat_h));
    (*x, *y, *face_w, *face_h)
}
fn run(g: &Game) -> Vec<GuiDraw> {
    match locator_heads(g, 427, 240) {
        ControlFlow::Continue(()) => g.locator_bar_draws(427, 240),
        ControlFlow::Break(out) => out,
    }
}

#[test]
fn overlap_order_clipping_and_arrows() {
    let mut g = scene();
    // Packet order deliberately differs from depth order. Same X, same tint.
    for (id, y, z) in [(1, 2, 10), (2, 90, 30), (99, 2, 50), (4, 2, -10)] {
        track(&mut g, WaypointId::Uuid(id), WaypointTarget::Block([0, y, z]), Some(0));
    }
    let before = g.waypoints.entries().to_vec();
    let stock = g.locator_bar_draws(427, 240);
    assert_eq!(stock.len(), 3);
    let mut expected = Vec::new();
    for (i, skin) in [(0, "skins/2"), (2, "skins/1")] {
        let GuiDraw::Sprite { x, y, .. } = stock[i] else { panic!() };
        horizon_client::tab_list::face(&mut expected, skin, x, y, 9, true, false, u32::MAX);
        if i == 0 { expected.push(stock[1].clone()); }
    }
    assert_eq!(run(&g), expected);
    assert_eq!(*g.requests.borrow(), [2, 1]);
    assert_eq!(g.waypoints.entries(), before);
}

#[test]
fn missing_and_nonplayers_keep_exact_draws() {
    let mut g = scene();
    for (id, tint) in [(3,None), (5,Some(0)), (6,Some(1)), (7,Some(-1)), (u128::MAX-7,None)] {
        track(&mut g, WaypointId::Uuid(id), WaypointTarget::Block([0, -25, 10]), tint);
    }
    track(&mut g, WaypointId::Name("λ🚩".into()), WaypointTarget::Azimuth(0.), None);
    track(&mut g, WaypointId::Name("tag".into()), WaypointTarget::Chunk([0, 4]), Some(2));
    assert_eq!(run(&g), g.locator_bar_draws(427, 240));
    assert_eq!(*g.requests.borrow(), [3]); // known, skin not resident
}

#[test]
fn camera_and_session_guards() {
    let mut g = scene();
    track(&mut g, WaypointId::Uuid(1), WaypointTarget::Azimuth(0.), None);
    g.locator_camera = None;
    assert!(run(&g).is_empty());
    g.remote = None;
    assert!(locator_heads(&g, 427, 240).is_continue());
}

#[test]
fn camera_sweep_and_stable_ties() {
    let mut g = scene();
    for id in [2, 1] {
        track(&mut g, WaypointId::Uuid(id), WaypointTarget::Block([0, 0, 12]), Some(-1));
    }
    for yaw in [-180., -61., -60., -59., 0., 59., 60., 61., 180.] {
        for pitch in [-70., 0., 70.] {
            g.locator_camera = Some(([0.5, 1.62, 0.5], yaw, pitch, 70.));
            let mut expected = Vec::new();
            let mut keys = ["skins/2", "skins/1"].into_iter();
            for draw in g.locator_bar_draws(427, 240) {
                match draw {
                    GuiDraw::Sprite { x, y, w: 9, h: 9, .. } =>
                        horizon_client::tab_list::face(&mut expected, keys.next().unwrap(),
                                                      x, y, 9, true, false, u32::MAX),
                    other => expected.push(other),
                }
            }
            assert_eq!(run(&g), expected, "yaw {yaw}, pitch {pitch}");
        }
    }
}

#[test]
fn resolved_skin_appears_and_leaves_without_cached_state() {
    let mut g = scene();
    track(&mut g, WaypointId::Uuid(3), WaypointTarget::Azimuth(0.), None);
    let stock = g.locator_bar_draws(427, 240);
    assert_eq!(run(&g), stock);
    g.residents.insert(3, "skins/3");
    assert!(matches!(run(&g).as_slice(), [GuiDraw::Blit { uv: [8., 8.], .. },
                                         GuiDraw::Blit { uv: [40., 8.], .. }]));
    g.remote.as_mut().unwrap().tab_players.remove(&3);
    assert_eq!(run(&g), stock);
    assert_eq!(*g.requests.borrow(), [3, 3]);
}

#[test]
fn default_style_uses_all_four_sprite_stages_and_exact_thresholds() {
    for (distance, expected_stage, expected_size) in [
        (127, "default_0", 9),
        (128, "default_1", 8),
        (229, "default_1", 8),
        (230, "default_2", 6),
        (331, "default_2", 6),
        (332, "default_3", 5),
    ] {
        let g = player_waypoint_at(distance, "minecraft:default");
        let stock = g.locator_bar_draws(427, 240);
        assert!(matches!(&stock[0], GuiDraw::Sprite { sprite, .. }
            if sprite.ends_with(expected_stage)));
        let (_, _, width, height) = only_head_size(&run(&g));
        assert_eq!((width, height), (expected_size, expected_size), "distance {distance}");
    }
}

#[test]
fn resized_heads_keep_the_marker_center_and_align_both_layers() {
    for (distance, size) in [(127, 9), (128, 8), (230, 6), (332, 5)] {
        let g = player_waypoint_at(distance, "minecraft:default");
        let stock = g.locator_bar_draws(427, 240);
        let GuiDraw::Sprite { x: marker_x, y: marker_y, w: 9, h: 9, .. } = stock[0] else {
            panic!("expected vanilla 9x9 marker");
        };
        let (x, y, width, height) = only_head_size(&run(&g));
        assert_eq!((width, height), (size, size));
        let offset = (9 - size) / 2;
        assert_eq!((x, y), (marker_x + offset, marker_y + offset));
        // GuiDraw uses integer coordinates, so even sizes can be centered only
        // to the nearest half-pixel; odd sizes retain the exact 9x9 center.
        assert!((2 * x + size - (2 * marker_x + 9)).abs() <= 1);
        assert!((2 * y + size - (2 * marker_y + 9)).abs() <= 1);
    }
}

#[test]
fn duplicate_custom_sprite_stage_falls_back_to_nine_pixels() {
    let mut g = player_waypoint_at(160, "example:duplicate");
    g.waypoint_styles = waypoint_styles(true);
    assert_eq!(only_head_size(&run(&g)).2, 9);
}

#[test]
fn missing_style_falls_back_and_nonplayer_and_pitch_draws_stay_vanilla() {
    let missing_style = player_waypoint_at(400, "example:missing");
    assert_eq!(only_head_size(&run(&missing_style)).2, 9);

    let mut g = player_waypoint_at(400, "minecraft:default");
    track(&mut g, WaypointId::Uuid(2), WaypointTarget::Block([0, 1, 260]), None);
    g.remote.as_mut().unwrap().tab_players.remove(&2);
    g.remote.as_mut().unwrap().skins.remove(&2);
    let stock = g.locator_bar_draws(427, 240);
    let draws = run(&g);
    assert!(matches!(draws[0], GuiDraw::Blit { w: 5, h: 5, .. }));
    assert_eq!(draws[2], stock[1]); // nonplayer's sprite and tint remain exact

    let mut arrow = player_waypoint_at(400, "minecraft:default");
    arrow.waypoints = ClientWaypoints::default();
    track(&mut arrow, WaypointId::Uuid(1), WaypointTarget::Block([0, 1000, 400]), None);
    let stock = arrow.locator_bar_draws(427, 240);
    let draws = run(&arrow);
    assert!(matches!(draws.as_slice(), [
        GuiDraw::Blit { w: 5, h: 5, .. },
        GuiDraw::Blit { w: 5, h: 5, .. },
        GuiDraw::Sprite { w: 7, h: 5, .. },
    ]), "draws={draws:?}, stock={stock:?}");
    assert_eq!(draws[2], stock[1]);
}

