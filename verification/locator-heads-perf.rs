// SPDX-License-Identifier: LGPL-3.0-only
// Headless synthetic benchmark: includes the production replacement function.
extern crate horizon_mod_host;

use horizon_client_lib as horizon_client;
use horizon_assets::resource_source::{Resource, ResourceSource};
use horizon_client::{
    hud_layout::GuiDraw,
    locator_bar::{ClientWaypoints, View, WaypointStyles},
};
use horizon_protocol::packets::play::{TrackedWaypoint, WaypointId, WaypointTarget};
use std::{
    cell::Cell,
    collections::{BTreeMap, HashMap},
    hint::black_box,
    ops::ControlFlow,
    marker::PhantomData,
    time::Instant,
};

#[derive(Default)]
struct Profile { name: String }
#[derive(Default)]
struct Gui { atlas: Atlas }
#[derive(Default)]
struct Atlas { font: Font }
#[derive(Default)]
struct Font;
impl Font {
    fn width_text(&self, t: &horizon_client::text::Text) -> f32 { t.plain().len() as f32 * 6. }
}
#[derive(Default)]
struct Remote {
    tab_players: HashMap<u128, Profile>,
    skins: HashMap<u128, String>,
}
#[derive(Default)]
struct Clock;
impl Clock {
    fn camera_fraction(&self) -> f64 { 0.5 }
}
#[derive(Default)]
struct Position { x: f64, y: f64, z: f64 }
#[derive(Default)]
struct Player { position: Position }
mod game {
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub enum Screen { #[default] Playing, Menu }
}
#[derive(Default)]
struct Game<'a> {
    screen: game::Screen,
    keys: horizon_client::held::HeldKeys,
    gui: Gui,
    remote: Option<Remote>,
    player: Option<Player>,
    clock: Clock,
    locator_camera: Option<([f64; 3], f32, f32, f32)>,
    waypoint_styles: WaypointStyles,
    waypoints: ClientWaypoints,
    residents: HashMap<u128, String>,
    skin_resolves: Cell<u64>,
    _borrow: PhantomData<&'a ()>,
}
impl Game<'_> {
    fn waypoint_entity(&self, _: u128, _: f64) -> Option<([i32; 3], [f64; 3])> { None }
    fn locator_camera_identity(&self, _: f64, pos: [f64; 3]) -> (u128, [f64; 3]) { (99, pos) }
    fn visual_ticks(&self) -> u64 { 42 }
    fn player_face_skin(&self, id: u128) -> String {
        self.skin_resolves.set(self.skin_resolves.get() + 1);
        let profile = self.remote.as_ref().filter(|r| r.tab_players.contains_key(&id))
            .expect("must never resolve an unrelated UUID");
        let lookup = profile.skins.get(&id);
        match (lookup, self.residents.get(&id)) {
            (Some(selected), Some(resident)) if selected == resident => resident.clone(),
            _ => horizon_client::tab_list::default_skin(id).to_owned(),
        }
    }
}

// This is the production implementation, included verbatim at compile time.
include!("../src/mixins/locator_heads.rs");

fn scene(total: usize, players: usize, ghost_skin: bool) -> Game<'static> {
    let mut game = Game {
        locator_camera: Some(([0.5, 2.5, 0.5], 0., 0., 70.)),
        player: Some(Player { position: Position { x: 0.5, y: 2.5, z: 0.5 } }),
        remote: Some(Remote::default()),
        waypoint_styles: default_styles(),
        ..Game::default()
    };
    let first_player = total.saturating_sub(players);
    for index in 0..total {
        let id = index as u128 + 1;
        let is_player = index >= first_player;
        let waypoint_id = if is_player {
            let skin = format!("skins/{id:032x}");
            let remote = game.remote.as_mut().unwrap();
            remote.tab_players.insert(id, Profile::default());
            remote.skins.insert(id, skin.clone());
            game.residents.insert(id, skin);
            WaypointId::Uuid(id)
        } else if ghost_skin {
            WaypointId::Uuid(id)
        } else {
            WaypointId::Name(format!("tag-{index}"))
        };
        game.waypoints.apply(&TrackedWaypoint {
            operation: 0,
            id: waypoint_id,
            target: WaypointTarget::Block([0, 2, [8, 150, 260, 400][index % 4]]),
            color: None,
            style: horizon_core::identifier::Identifier::parse("minecraft:default").unwrap(),
        });
    }
    if ghost_skin {
        let remote = game.remote.as_mut().unwrap();
        remote.tab_players.insert(10_000, Profile::default());
        remote.skins.insert(10_000, "skins/ghost".to_owned());
    }
    game
}

fn default_styles() -> WaypointStyles {
    let files = BTreeMap::from([(
        "assets/minecraft/waypoint_style/default.json".to_owned(),
        Resource::bytes(br#"{"near_distance":128,"far_distance":332,"sprites":["minecraft:default_0","minecraft:default_1","minecraft:default_2","minecraft:default_3"]}"#.to_vec()),
    )]);
    WaypointStyles::load(&ResourceSource::indexed(files))
}

fn stock_draw(game: &Game) -> Vec<GuiDraw> {
    let (camera_pos, yaw, pitch, fov) = game.locator_camera.unwrap();
    let player = game.player.as_ref().unwrap();
    let (sy, cy) = (f64::from(yaw.to_radians()).sin(), f64::from(yaw.to_radians()).cos());
    let (sp, cp) = (f64::from(pitch.to_radians()).sin(), f64::from(pitch.to_radians()).cos());
    let forward = [-sy * cp, -sp, cy * cp];
    let up = [-sy * sp, cp, cy * sp];
    let focal = 1.0 / f64::from((fov / 2.0).to_radians()).tan();
    let project = |o: [f64; 3]| {
        let dot = |a: [f64; 3]| a[0] * o[0] + a[1] * o[1] + a[2] * o[2];
        let depth = dot(forward);
        let y = dot(up) * focal / depth;
        [0.0, y, if depth < 0.0 { 2.0 } else { 0.5 }]
    };
    let entity = |id: u128| game.waypoint_entity(id, game.clock.camera_fraction());
    let pos = [player.position.x, player.position.y, player.position.z];
    let (camera_uuid, camera_entity_pos) = game.locator_camera_identity(game.clock.camera_fraction(), pos);
    let view = View {
        gui_width: 427,
        gui_height: 240,
        camera_uuid,
        camera_entity_pos,
        camera_pos,
        yaw,
        pitch,
        fov,
        project: &project,
        entity: &entity,
        styles: &game.waypoint_styles,
        tick: game.visual_ticks(),
    };
    game.waypoints.draw(&view)
}

fn replacement(game: &Game) -> (usize, usize) {
    match locator_heads(game, 427, 240) {
        ControlFlow::Continue(()) => (0, 0),
        ControlFlow::Break(draws) => {
            let result = (draws.len(), draws.capacity());
            black_box(draws);
            result
        }
    }
}

fn bench_stock(game: &Game, iterations: u64) -> f64 {
    for _ in 0..2_000 { black_box(stock_draw(game)); }
    let start = Instant::now();
    for _ in 0..iterations { black_box(stock_draw(game)); }
    start.elapsed().as_nanos() as f64 / iterations as f64
}

fn bench_replacement(game: &Game, iterations: u64) -> f64 {
    for _ in 0..2_000 { black_box(replacement(game)); }
    let start = Instant::now();
    for _ in 0..iterations { black_box(replacement(game)); }
    start.elapsed().as_nanos() as f64 / iterations as f64
}

fn main() {
    let iterations = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(10_000);
    println!("case,waypoints,verified_players,stock_draw_ns_per_call,hook_ns_per_call,draw_len,draw_capacity,skin_resolves_per_call");
    for (case, total, players, ghost) in [
        ("empty", 0, 0, false),
        ("all_players", 1, 1, false),
        ("all_players", 8, 8, false),
        ("all_players", 16, 16, false),
        ("all_players", 32, 32, false),
        ("one_player", 8, 1, false),
        ("one_player", 16, 1, false),
        ("one_player", 32, 1, false),
        ("no_match_scan", 1, 0, true),
        ("no_match_scan", 8, 0, true),
        ("no_match_scan", 16, 0, true),
        ("no_match_scan", 32, 0, true),
    ] {
        let game = scene(total, players, ghost);
        let stock_ns = bench_stock(&game, iterations);
        let replacement_ns = bench_replacement(&game, iterations);
        game.skin_resolves.set(0);
        let (draw_len, draw_capacity) = replacement(&game);
        let resolves = game.skin_resolves.get();
        println!("synthetic_{case},{total},{players},{stock_ns:.1},{replacement_ns:.1},{draw_len},{draw_capacity},{resolves}");
    }
}
