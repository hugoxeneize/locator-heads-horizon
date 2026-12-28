// SPDX-License-Identifier: LGPL-3.0-only
// Locator Heads by Haage, original concept by MCRcortex.
// View setup and fallback tint adapted from Horizon 050b304, LGPL-3.0-or-later.
// See README.md for the exact source paths and changes.
fn locator_heads(
    game: &Game<'_>,
    gui_width: i32,
    gui_height: i32,
) -> ::core::ops::ControlFlow<Vec<GuiDraw>> {
    let Some(remote) = &game.remote else {
        return ::core::ops::ControlFlow::Continue(());
    };
    let entries = game.waypoints.entries();
    if remote.skins.is_empty() {
        return ::core::ops::ControlFlow::Continue(());
    }
    if !entries.iter().any(|w| {
        matches!(w.id, horizon_protocol::packets::play::WaypointId::Uuid(id)
            if remote.skins.contains_key(&id) && remote.tab_players.contains_key(&id))
    }) {
        return ::core::ops::ControlFlow::Continue(());
    }

    // Same View as Game::locator_bar_draws. Break below skips the original body.
    let (Some((camera_pos, yaw, pitch, fov)), Some(p)) = (game.locator_camera, &game.player)
    else {
        return ::core::ops::ControlFlow::Continue(());
    };
    let alpha = game.clock.camera_fraction();
    // Camera.getViewRotationProjectionMatrix, through view space: the
    // depth along the look direction and the height on screen.
    let (sy, cy) = (
        f64::from(yaw.to_radians()).sin(),
        f64::from(yaw.to_radians()).cos(),
    );
    let (sp, cp) = (
        f64::from(pitch.to_radians()).sin(),
        f64::from(pitch.to_radians()).cos(),
    );
    let forward = [-sy * cp, -sp, cy * cp];
    let up = [-sy * sp, cp, cy * sp];
    let focal = 1.0 / f64::from((fov / 2.0).to_radians()).tan();
    let project = |o: [f64; 3]| {
        let dot = |a: [f64; 3]| a[0] * o[0] + a[1] * o[1] + a[2] * o[2];
        let depth = dot(forward);
        let y = dot(up) * focal / depth;
        // Points behind the camera land past the far plane (z > 1).
        [0.0, y, if depth < 0.0 { 2.0 } else { 0.5 }]
    };
    let entity = |id: u128| game.waypoint_entity(id, alpha);
    let (camera_uuid, camera_entity_pos) =
        game.locator_camera_identity(alpha, [p.position.x, p.position.y, p.position.z]);
    let view = View {
        gui_width,
        gui_height,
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

    // The pinned draw loop copies explicit tints verbatim, and never uses
    // them in geometry. Tag every entry so even a server tint of zero is safe.
    // Named targets use their name only for tint. Don't clone long strings.
    let mut tagged = ClientWaypoints::default();
    tagged.waypoints.reserve(entries.len());
    for (index, w) in entries.iter().enumerate() {
        tagged.waypoints.push(TrackedWaypoint {
            operation: w.operation,
            id: match w.id {
                horizon_protocol::packets::play::WaypointId::Uuid(_) => w.id.clone(),
                horizon_protocol::packets::play::WaypointId::Name(_) =>
                    horizon_protocol::packets::play::WaypointId::Name(String::new()),
            },
            style: w.style.clone(),
            target: w.target.clone(),
            color: Some(index as i32),
        });
    }
    let draws = tagged.draw(&view);
    drop(tagged);
    let mut out = Vec::with_capacity(draws.len() * 2);
    for mut draw in draws {
        // The pinned primary sprite is 9x9. Arrows are 7x5 and pass through.
        if let GuiDraw::Sprite { sprite, x, y, w: 9, h: 9, color, .. } = &mut draw {
            let original = &entries[*color as usize];
            if let horizon_protocol::packets::play::WaypointId::Uuid(id) = original.id
                && remote.tab_players.contains_key(&id)
                && let Some(key) = remote.skins.get(&id)
            {
                let resolved_skin = game.player_face_skin(id);
                if resolved_skin == *key {
                    // Match tab_list::face's two blits, moving the owned resolver
                    // result into the face layer and cloning it once for the hat.
                    // Reuse the sprite selected by ClientWaypoints::draw; its
                    // style slot is the distance stage, so no distance is redone.
                    let style = game.waypoint_styles.get(&original.style);
                    let mut stage = None;
                    let mut ambiguous = false;
                    if style.sprites.len() == 4 {
                        for (index, candidate) in style.sprites.iter().enumerate() {
                            if candidate.as_str() == sprite.as_ref() {
                                if stage.replace(index).is_some() {
                                    ambiguous = true;
                                    break;
                                }
                            }
                        }
                    }
                    let size = if ambiguous || style.sprites.len() != 4 {
                        9
                    } else {
                        match stage {
                            Some(0) => 9,
                            Some(1) => 8,
                            Some(2) => 6,
                            Some(3) => 5,
                            _ => 9,
                        }
                    };
                    // GuiDraw positions are integer pixels. Odd sizes center
                    // exactly; even sizes use the nearest half-pixel placement.
                    let offset = (9 - size) / 2;
                    let head_x = *x + offset;
                    let head_y = *y + offset;
                    let hat_skin = resolved_skin.clone();
                    out.push(GuiDraw::Blit {
                        texture: std::borrow::Cow::Owned(resolved_skin),
                        blend: horizon_client::hud_layout::Blend::Textured,
                        x: head_x,
                        y: head_y,
                        w: size,
                        h: size,
                        uv: [8.0, 8.0],
                        src: [8, 8],
                        tex: [64, 64],
                        color: u32::MAX,
                    });
                    out.push(GuiDraw::Blit {
                        texture: std::borrow::Cow::Owned(hat_skin),
                        blend: horizon_client::hud_layout::Blend::Textured,
                        x: head_x,
                        y: head_y,
                        w: size,
                        h: size,
                        uv: [40.0, 8.0],
                        src: [8, 8],
                        tex: [64, 64],
                        color: u32::MAX,
                    });
                    continue;
                }
            }
            // Restore exactly ClientWaypoints::draw's explicit or hash tint.
            *color = original.color.map_or_else(
                || {
                    let hash = match &original.id {
                        horizon_protocol::packets::play::WaypointId::Uuid(id) => {
                            let hilo = (id >> 64) as u64 ^ *id as u64;
                            (hilo >> 32) as u32 ^ hilo as u32
                        }
                        horizon_protocol::packets::play::WaypointId::Name(name) => name
                            .encode_utf16()
                            .fold(0u32, |h, c| h.wrapping_mul(31).wrapping_add(u32::from(c))),
                    };
                    horizon_client::locator_bar::set_brightness(0xff00_0000 | hash, 0.9)
                },
                |c| c as u32,
            );
        }
        out.push(draw);
    }
    ::core::ops::ControlFlow::Break(out)
}
