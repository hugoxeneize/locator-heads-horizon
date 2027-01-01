// SPDX-License-Identifier: LGPL-3.0-only
// Locator Heads by Haage, original concept by MCRcortex.
// View setup and fallback tint adapted from Horizon 050b304, LGPL-3.0-or-later.
// See README.md for the exact source paths and changes.
fn locator_heads(
    game: &Game<'_>,
    gui_width: i32,
    gui_height: i32,
) -> ::core::ops::ControlFlow<Vec<GuiDraw>> {
    fn locator_waypoint_color(original: &TrackedWaypoint) -> u32 {
        original.color.map_or_else(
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
        )
    }

    let options = mod_locator_heads_horizon::render_settings();
    if !options.enabled || !options.render_player_heads {
        return ::core::ops::ControlFlow::Continue(());
    }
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
    let (Some((camera_pos, yaw, pitch, fov)), Some(p)) = (game.locator_camera, &game.player) else {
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
                horizon_protocol::packets::play::WaypointId::Name(_) => {
                    horizon_protocol::packets::play::WaypointId::Name(String::new())
                }
            },
            style: w.style.clone(),
            target: w.target.clone(),
            color: Some(index as i32),
        });
    }
    let draws = tagged.draw(&view);
    drop(tagged);
    // Match Horizon's own player-list input and playing-screen gate. This
    // honors a remapped list key, avoids stale previous-frame state and
    // does not expose labels for hidden/unresolved waypoints.
    let show_names = options.names
        && game.screen == crate::game::Screen::Playing
        && game.keys.held(horizon_client::actions::Action::Playerlist);
    let per_head =
        2 + if options.border != mod_locator_heads_horizon::Border::None {
            4
        } else {
            0
        } + usize::from(show_names);
    let mut out = Vec::with_capacity(draws.len() * per_head);
    let mut labels = Vec::new();
    for mut draw in draws {
        // The pinned primary sprite is 9x9. Arrows are 7x5 and pass through.
        if let GuiDraw::Sprite {
            sprite,
            x,
            y,
            w: 9,
            h: 9,
            color,
            ..
        } = &mut draw
        {
            let original = &entries[*color as usize];
            if let horizon_protocol::packets::play::WaypointId::Uuid(id) = original.id
                && let Some(player) = remote.tab_players.get(&id)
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
                    let stage_size = if ambiguous || style.sprites.len() != 4 {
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
                    let size = if options.distance_scaling {
                        ((options.head_size * stage_size + 4) / 9).max(1)
                    } else {
                        options.head_size
                    };
                    let offset = (9 - size) / 2;
                    let head_x = *x + offset;
                    let head_y = *y + offset;
                    // Four nonoverlapping one-pixel strips preserve transparent face pixels.
                    // The tagged color is an index, never the original waypoint color.
                    let border = match options.border {
                        mod_locator_heads_horizon::Border::None => None,
                        mod_locator_heads_horizon::Border::White => Some(u32::MAX),
                        mod_locator_heads_horizon::Border::Waypoint => {
                            Some(locator_waypoint_color(original))
                        }
                    };
                    if let Some(color) = border {
                        let l = head_x - 1;
                        let r = head_x + size + 1;
                        let top = head_y - 1;
                        let bottom = head_y + size + 1;
                        for (x0, y0, x1, y1) in [
                            (l, top, r, top + 1),
                            (l, bottom - 1, r, bottom),
                            (l, top + 1, l + 1, bottom - 1),
                            (r - 1, top + 1, r, bottom - 1),
                        ] {
                            out.push(GuiDraw::Fill {
                                x0,
                                y0,
                                x1,
                                y1,
                                color,
                            });
                        }
                    }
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
                    if show_names {
                        // Use the existing tab profile's name, never an untrusted
                        // formatted tab-list display component or a named-target identifier.
                        let name = &player.name;
                        if !name.is_empty()
                            && name.len() <= 16
                            && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                        {
                            let text = horizon_client::text::Text::literal(name.clone());
                            let width = game.gui.atlas.font.width_text(&text).ceil() as i32;
                            // Clear upward arrows and the tallest possible configured head
                            // on the shared locator row, not just this distant head.
                            let top = (*y + (9 - options.head_size) / 2
                                - i32::from(border.is_some())
                                - 10)
                                .min(*y - 16);
                            if width > 0 && width < gui_width && top >= 0 {
                                let x =
                                    (head_x + (size - width) / 2).clamp(0, gui_width - width - 1);
                                labels.push((
                                    x,
                                    x + width + 1,
                                    GuiDraw::Text {
                                        text,
                                        x,
                                        y: top,
                                        color: u32::MAX,
                                        shadow: true,
                                    },
                                ));
                            }
                        }
                    }
                    continue;
                }
            }
            // Restore exactly ClientWaypoints::draw's explicit or hash tint.
            *color = locator_waypoint_color(original);
        }
        out.push(draw);
    }
    // Vanilla draws far-to-near. Give nearer labels first claim to the row;
    // skip collisions rather than place unreadable labels over one another.
    // Number of accepted spans is bounded by the screen width and name width.
    let mut accepted = Vec::<(i32, i32)>::new();
    for (left, right, label) in labels.into_iter().rev() {
        if !accepted.iter().any(|&(l, r)| left < r && l < right) {
            accepted.push((left, right));
            out.push(label);
        }
    }
    ::core::ops::ControlFlow::Break(out)
}
