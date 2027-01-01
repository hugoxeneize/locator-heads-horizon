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
impl Clock { fn camera_fraction(&self) -> f64 { 0.5 } }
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
    residents: HashMap<u128, &'a str>,
    requests: RefCell<Vec<u128>>,
}
impl Game<'_> {
    fn waypoint_entity(&self, _: u128, _: f64) -> Option<([i32; 3], [f64; 3])> { None }
    fn locator_camera_identity(&self, _: f64, pos: [f64; 3]) -> (u128, [f64; 3]) { (99, pos) }
    fn visual_ticks(&self) -> u64 { 42 }
    fn player_face_skin(&self, id: u128) -> String {
        self.requests.borrow_mut().push(id);
        let profile = self.remote.as_ref().filter(|r| r.tab_players.contains_key(&id))
            .expect("must never resolve an unrelated UUID");
        let selected = profile.skins.get(&id).map(String::as_str);
        match (selected, self.residents.get(&id).copied()) {
            (Some(selected), Some(resident)) if selected == resident => resident.to_owned(),
            _ => horizon_client::tab_list::default_skin(id).to_owned(),
        }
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
            tab_players: [1, 2, 3, 4, 5, 99].map(|id| (id, Profile { name: format!("Player{id}") })).into(),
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
fn known_missing_skin_uses_canonical_default_unknown_waypoints_remain_exact() {
    let mut g = scene();
    // Two known profiles lack a resident custom skin; three unrelated UUIDs
    // and nonplayer named targets must never enter the face resolver.
    for (id, tint) in [(3,Some(0x12345678)), (5,Some(0)), (6,Some(1)), (7,Some(-1)), (u128::MAX-7,None)] {
        track(&mut g, WaypointId::Uuid(id), WaypointTarget::Block([0, -25, 10]), tint);
    }
    track(&mut g, WaypointId::Name("λ🚩".into()), WaypointTarget::Azimuth(0.), None);
    track(&mut g, WaypointId::Name("tag".into()), WaypointTarget::Chunk([0, 4]), Some(2));
    let stock = g.locator_bar_draws(427,240);
    let out = run(&g);
    let heads: Vec<_> = out.iter().filter_map(|v| match v {
        GuiDraw::Blit{texture,uv:[8.,8.],..} => Some(texture.as_ref()),
        _=>None
    }).collect();
    assert_eq!(heads,[horizon_client::tab_list::default_skin(3),horizon_client::tab_list::default_skin(5)]);
    // The known profiles' unique explicit primary tints identify their stock
    // markers. Everything else (including all arrows) must be byte-exact.
    let mut expected=Vec::new();
    for v in stock {
        match v {
            GuiDraw::Sprite{x,y,w:9,h:9,color:0x12345678,..} =>
                horizon_client::tab_list::face(&mut expected,horizon_client::tab_list::default_skin(3),x,y,9,true,false,u32::MAX),
            GuiDraw::Sprite{x,y,w:9,h:9,color:0,..} =>
                horizon_client::tab_list::face(&mut expected,horizon_client::tab_list::default_skin(5),x,y,9,true,false,u32::MAX),
            other => expected.push(other),
        }
    }
    assert_eq!(out,expected);
    let mut only_unknown = scene();
    for (id,tint) in [(6,Some(1)),(7,Some(-1)),(u128::MAX-7,None)] {
        track(&mut only_unknown,WaypointId::Uuid(id),WaypointTarget::Block([0,-25,10]),tint);
    }
    track(&mut only_unknown,WaypointId::Name("λ🚩".into()),WaypointTarget::Azimuth(0.),None);
    track(&mut only_unknown,WaypointId::Name("tag".into()),WaypointTarget::Chunk([0,4]),Some(2));
    assert_eq!(run(&only_unknown),only_unknown.locator_bar_draws(427,240));
    assert!(only_unknown.requests.borrow().is_empty());
    assert_eq!(*g.requests.borrow(),[3,5]);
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

fn face_texture(draws: &[GuiDraw]) -> &str {
    let [GuiDraw::Blit{texture,uv:[8.,8.],..},GuiDraw::Blit{texture:hat,uv:[40.,8.],..}]=draws else { panic!("expected face+hat: {draws:?}") };
    assert_eq!(texture,hat);
    texture.as_ref()
}

#[test]
fn resolved_skin_updates_default_custom_evicted_then_missing_profile() {
    let mut g = scene();
    track(&mut g, WaypointId::Uuid(3), WaypointTarget::Azimuth(0.), None);
    let stock = g.locator_bar_draws(427, 240);
    assert_eq!(face_texture(&run(&g)),horizon_client::tab_list::default_skin(3));
    g.residents.insert(3, "skins/3");
    assert_eq!(face_texture(&run(&g)),"skins/3");
    g.residents.remove(&3);
    assert_eq!(face_texture(&run(&g)),horizon_client::tab_list::default_skin(3));
    g.remote.as_mut().unwrap().tab_players.remove(&3);
    assert_eq!(run(&g), stock);
    assert_eq!(*g.requests.borrow(), [3,3,3]);
}

#[test]
fn offline_players_with_empty_custom_skin_map_use_existing_profile_default() {
    let mut g = player_waypoint_at(40,"minecraft:default");
    g.remote.as_mut().unwrap().skins.clear();
    g.residents.clear();
    let draws = run(&g);
    assert_eq!(face_texture(&draws),horizon_client::tab_list::default_skin(1));
    assert_eq!(*g.requests.borrow(),[1]);
    // An offline/nonpremium profile can later acquire a game-resolved skin.
    g.remote.as_mut().unwrap().skins.insert(1,"skins/of-offline".into());
    g.residents.insert(1,"skins/of-offline");
    assert_eq!(face_texture(&run(&g)),"skins/of-offline");
    assert_eq!(*g.requests.borrow(),[1,1]);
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


fn with_snapshot<T>(options: mod_locator_heads_horizon::RenderOptions, f: impl FnOnce() -> T) -> T {
    use mod_locator_heads_horizon::{render_settings, test_set_render_settings, RenderOptions};
    struct Restore(RenderOptions);
    impl Drop for Restore { fn drop(&mut self) { test_set_render_settings(self.0); } }
    let _restore = Restore(render_settings());
    test_set_render_settings(options);
    f()
}

fn with_options(g: &Game, options: mod_locator_heads_horizon::RenderOptions) -> Vec<GuiDraw> {
    with_snapshot(options, || run(g))
}

#[test]
fn switches_return_vanilla_before_resolving_skin() {
    use mod_locator_heads_horizon::RenderOptions;
    let g = player_waypoint_at(30, "minecraft:default");
    for opts in [
        RenderOptions { enabled: false, ..RenderOptions::DEFAULT },
        RenderOptions { render_player_heads: false, ..RenderOptions::DEFAULT },
    ] {
        assert!(matches!(with_snapshot(opts, || locator_heads(&g, 427, 240)), ControlFlow::Continue(())));
    }
    assert!(g.requests.borrow().is_empty());
}

#[test]
fn configured_size_and_scaling() {
    use mod_locator_heads_horizon::RenderOptions;
    let g = player_waypoint_at(500, "minecraft:default");
    assert_eq!(only_head_size(&with_options(&g, RenderOptions {
        head_size: 18, ..RenderOptions::DEFAULT
    })).2, 10);
    assert_eq!(only_head_size(&with_options(&g, RenderOptions {
        head_size: 18, distance_scaling: false, ..RenderOptions::DEFAULT
    })).2, 18);
}

#[test]
fn border_preserves_explicit_alpha_and_does_not_cover_head() {
    use mod_locator_heads_horizon::{RenderOptions, Border};
    let mut g = scene();
    let tint = 0x8040_a0ffu32;
    track(&mut g, WaypointId::Uuid(1), WaypointTarget::Block([0, 1, 20]), Some(tint as i32));
    let vanilla = run(&g);
    let (x,y,w,h) = only_head_size(&vanilla);
    let out = with_options(&g, RenderOptions { border: Border::Waypoint, ..RenderOptions::DEFAULT });
    assert_eq!(&out[4..], &vanilla[..]);
    assert_eq!(&out[..4], &[
        GuiDraw::Fill{x0:x-1,y0:y-1,x1:x+w+1,y1:y,color:tint},
        GuiDraw::Fill{x0:x-1,y0:y+h,x1:x+w+1,y1:y+h+1,color:tint},
        GuiDraw::Fill{x0:x-1,y0:y,x1:x,y1:y+h,color:tint},
        GuiDraw::Fill{x0:x+w,y0:y,x1:x+w+1,y1:y+h,color:tint},
    ]);
    let white = with_options(&g, RenderOptions { border: Border::White, ..RenderOptions::DEFAULT });
    assert!(matches!(&white[0], GuiDraw::Fill { color, .. } if *color == u32::MAX));
}

#[test]
fn names_only_for_eligible_visible_profile_and_centered() {
    use mod_locator_heads_horizon::RenderOptions;
    let opts = RenderOptions { names: true, ..RenderOptions::DEFAULT };
    let mut g = player_waypoint_at(40, "minecraft:default");
    let stock = run(&g);
    let (x,y,w,_) = only_head_size(&stock);
    g.keys.press(horizon_client::actions::Action::Playerlist.key().unwrap(), horizon_client::held::Source::Keyboard);
    let draws = with_options(&g, opts);
    assert_eq!(&draws[..2], &stock[..]);
    let GuiDraw::Text{text,x:tx,y:ty,shadow,..} = &draws[2] else { panic!("expected label"); };
    assert_eq!(text.plain(), "Player1");
    assert_eq!(*tx, x + (w-42)/2);
    assert!(*ty <= y-10 && *shadow);
    // Missing resident custom skin still shows the same known profile's canonical default and name.
    g.residents.clear();
    let fallback=with_options(&g,opts);
    assert!(matches!(&fallback[0],GuiDraw::Blit{texture,..} if texture.as_ref()==horizon_client::tab_list::default_skin(1)));
    assert!(matches!(&fallback[2],GuiDraw::Text{text,..} if text.plain()=="Player1"));
    let saved_profile=g.remote.as_mut().unwrap().tab_players.remove(&1).unwrap();
    assert_eq!(with_options(&g,opts),g.locator_bar_draws(427,240));
    g.remote.as_mut().unwrap().tab_players.insert(1,saved_profile);
    // A server-supplied formatting or multiline profile string is not a normal username.
    g.residents.insert(1,"skins/1");
    g.remote.as_mut().unwrap().tab_players.get_mut(&1).unwrap().name="bad\nlabel".into();
    assert_eq!(with_options(&g, opts), stock);
}

#[test]
fn name_collisions_favor_nearby_marker_without_reordering_dots() {
    use mod_locator_heads_horizon::RenderOptions;
    let mut g = scene();
    track(&mut g, WaypointId::Uuid(1), WaypointTarget::Block([0, 1, 40]), None);
    track(&mut g, WaypointId::Uuid(2), WaypointTarget::Block([0, 1, 20]), None);
    let stock = run(&g);
    g.keys.press(horizon_client::actions::Action::Playerlist.key().unwrap(), horizon_client::held::Source::Keyboard);
    let out = with_options(&g, RenderOptions { names:true, ..RenderOptions::DEFAULT });
    assert_eq!(&out[..stock.len()], &stock[..]);
    let [GuiDraw::Text{text,..}] = &out[stock.len()..] else { panic!("one label should fit"); };
    assert_eq!(text.plain(), "Player2");
}

#[test]
fn every_integer_slider_value_changes_near_size_and_scales_distant_head() {
    use mod_locator_heads_horizon::RenderOptions;
    let near = player_waypoint_at(20, "minecraft:default");
    let far = player_waypoint_at(500, "minecraft:default");
    for size in 3..=32 {
        let opts = RenderOptions { head_size: size, ..RenderOptions::DEFAULT };
        assert_eq!(only_head_size(&with_options(&near, opts)).2, size, "near slider {size}");
        assert_eq!(only_head_size(&with_options(&far, opts)).2, (size*5+4)/9, "far slider {size}");
        assert_eq!(only_head_size(&with_options(&far, RenderOptions {
            distance_scaling: false, ..opts
        })).2, size, "far fixed size {size}");
    }
}

#[test]
fn names_match_held_playerlist_key_and_current_playing_screen() {
    use mod_locator_heads_horizon::RenderOptions;
    let mut g = player_waypoint_at(20, "minecraft:default");
    let opts = RenderOptions::DEFAULT;
    let heads = with_options(&g,opts);
    assert!(opts.names, "new defaults enable Tab-only names");
    assert_eq!(heads.len(),2);
    g.keys.press(horizon_client::actions::Action::Playerlist.key().unwrap(), horizon_client::held::Source::Keyboard);
    assert!(matches!(with_options(&g,opts).last(),Some(GuiDraw::Text{..})));
    assert_eq!(with_options(&g,RenderOptions{names:false,..opts}),heads);
    g.screen = game::Screen::Menu;
    assert_eq!(with_options(&g,opts),heads);
    g.screen = game::Screen::Playing;
    g.keys.release(&horizon_client::actions::Action::Playerlist.key().unwrap(), horizon_client::held::Source::Keyboard);
    assert_eq!(with_options(&g,opts),heads);
}

#[test]
fn hidden_and_camera_offline_profiles_never_resolved_or_labeled() {
    let mut g=scene();
    g.remote.as_mut().unwrap().skins.clear();
    g.residents.clear();
    g.keys.press(horizon_client::actions::Action::Playerlist.key().unwrap(), horizon_client::held::Source::Keyboard);
    // Camera's own UUID and another player behind the camera remain invisible.
    track(&mut g,WaypointId::Uuid(99),WaypointTarget::Block([0,1,40]),None);
    track(&mut g,WaypointId::Uuid(5),WaypointTarget::Block([0,1,-40]),None);
    assert!(run(&g).is_empty());
    assert!(g.requests.borrow().is_empty());
}
