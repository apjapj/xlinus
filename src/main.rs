//! xLinus
//!
//! It is 1994. You are the last sysadmin of a quiet UNIX lab: FreeBSD,
//! Solaris, MINIX, HP-UX/AIX and the odd BeOS box. A horde of miniature,
//! caffeine-powered kernel hackers wants to put Linux on all of it.
//! An arcade game in the tradition of xBill.
//!
//! Copyright (C) 2026 Piotr Adamiak. GPL-2.0-or-later (see LICENSE).

mod achievements;
mod audio;
mod bbs;
mod game;
#[allow(dead_code)] // shared with the score server (server/), which uses the rest
mod handle;
#[allow(dead_code)] // the server checks scores; the game's tests check the limits
mod limits;
mod music;
mod net;
mod render;
mod scores;
mod season;
mod sprites;
mod ui;

use macroquad::prelude::*;

use crate::audio::load_sounds;
use crate::game::{Game, H, Screen, W};
use crate::music::Track;
use crate::render::{draw_achievement_banner, draw_game_over, draw_level_done, draw_menu, draw_world, menu_links, overlay, text_c, BOARD_AREA, BOARD_TOGGLE, PUBLIC_TOGGLE, SHARE_BUTTON};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn camera() -> Camera2D {
    let (sw, sh) = (screen_width(), screen_height());
    let scale = (sw / W).min(sh / H);
    sprites::set_pixel_scale(scale * screen_dpi_scale());
    let (vw, vh) = (sw / scale, sh / scale);
    let mut cam = Camera2D::from_display_rect(Rect::new(-(vw - W) / 2.0, -(vh - H) / 2.0, vw, vh));
    // macroquad 0.4's from_display_rect is y-up; we want y-down like the screen.
    cam.zoom.y = -cam.zoom.y;
    cam
}

fn world_mouse() -> Vec2 {
    camera().screen_to_world(mouse_position().into())
}

fn window_conf() -> Conf {
    Conf {
        window_title: "xLinus".to_owned(),
        window_width: 960,
        window_height: 720,
        high_dpi: true,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    // Seed from the clock to the microsecond, not the second.
    macroquad::rand::srand((miniquad::date::now() * 1e6) as u64);
    season::set_from_clock(miniquad::date::now());
    // Browsers only allow audio after the first click, so sounds load then.
    let mut g = Game::new(None);
    g.screen = Screen::Boot;
    g.scores = scores::Table::load();
    g.touch = ui::touch();
    let pictures = ui::shares_pictures();
    // The world top ten, on the web where a score server answers.
    net::send("top");
    let top = g.scores.entries.first().map(|e| format!("{}, {} points (level {})", e.name, e.score, e.level));
    let mut bbs = bbs::Bbs::new(top.as_deref().unwrap_or("nobody yet"));
    let mut sounds_loaded = false;
    let mut bgm: Option<music::AudioEngine> = None;
    let mut music_on = true;
    // Seconds since the menu came up: its pages start with the dedication.
    let mut menu_t = 0.0f32;
    let mut fullscreen = false;
    let mut t = 0.0f32;
    // The real pointer: a pointer drawn by the game trails the hand by a frame or more.
    show_mouse(true);

    // Frame time, lightly smoothed: the browser's clock ticks in whole
    // milliseconds, so at 120-144 Hz each raw frame time is off by up to 15%.
    let mut dt = 1.0 / 60.0;
    loop {
        let raw = get_frame_time().min(0.05);
        dt = if (raw - dt).abs() > 0.01 { raw } else { dt + (raw - dt) * 0.25 };
        t += dt;
        let mouse = world_mouse();
        let click = is_mouse_button_pressed(MouseButton::Left);
        while let Some(reply) = net::poll().as_deref().and_then(net::parse) {
            g.on_net(reply);
        }
        // The screen keyboard's Enter (or Done) saves the handle.
        let mut kb_enter = false;
        while let Some(ev) = ui::poll() {
            kb_enter |= g.on_ui(ev);
        }

        // Typing a handle: letters go to the name, not to the shortcuts.
        let typing = g.entry.is_some();
        if !typing {
            while let Some(c) = get_char_pressed() {
                if g.screen == Screen::Menu {
                    g.menu_key(c);
                }
            }
            if is_key_pressed(KeyCode::F) {
                fullscreen = !fullscreen;
                set_fullscreen(fullscreen);
            }
            if is_key_pressed(KeyCode::B) {
                g.bell = !g.bell;
            }
            if is_key_pressed(KeyCode::M) {
                music_on = !music_on;
                if let Some(m) = &mut bgm {
                    m.set_muted(!music_on);
                }
            }
        }

        if let Some(m) = &mut bgm {
            m.update(dt);
        }
        if g.screen != Screen::Play {
            g.cursor = mouse;
        }
        match g.screen {
            Screen::Boot => {
                let esc = is_key_pressed(KeyCode::Escape);
                let key = click
                    || get_last_key_pressed().is_some_and(|k| !matches!(k, KeyCode::F | KeyCode::B | KeyCode::M | KeyCode::Escape));
                if (key || esc) && !sounds_loaded {
                    g.sounds = load_sounds().await;
                    bgm = music::AudioEngine::new().await;
                    if let Some(m) = &mut bgm {
                        m.set_muted(!music_on);
                    }
                    sounds_loaded = true;
                }
                for m in bbs.update(dt, key) {
                    match m {
                        bbs::Modem::Dial => g.play(|s| &s.dial),
                        bbs::Modem::Handshake => g.play(|s| &s.modem),
                    }
                }
                if esc || bbs.done {
                    g.screen = Screen::Menu;
                    menu_t = 0.0;
                }
            }
            Screen::Menu => {
                menu_t += dt;
                // The band ticks over under the parade (once audio is allowed).
                if let Some(m) = &mut bgm {
                    m.play(Track::Menu);
                }
                // A link on the menu opens in a new tab (xlinus-ui.js); it doesn't start a game.
                let on_link = menu_links().iter().any(|(r, _)| r.contains(mouse));
                if click && !on_link {
                    if !sounds_loaded {
                        g.sounds = load_sounds().await;
                        bgm = music::AudioEngine::new().await;
                        if let Some(m) = &mut bgm {
                            m.set_muted(!music_on);
                        }
                        sounds_loaded = true;
                    }
                    g.start_game();
                    if g.world.is_some() {
                        net::send("run");
                    }
                    if let Some(m) = &mut bgm {
                        m.play(Track::for_level(g.level));
                    }
                }
            }
            Screen::Play => {
                if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
                    g.screen = Screen::Paused;
                    if let Some(m) = &mut bgm {
                        m.set_paused(true);
                    }
                } else {
                    g.update_play(dt, mouse, click, is_mouse_button_released(MouseButton::Left));
                }
            }
            Screen::Paused => {
                if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) || click {
                    g.screen = Screen::Play;
                    if let Some(m) = &mut bgm {
                        m.set_paused(false);
                    }
                }
            }
            Screen::LevelDone(ref mut lt) => {
                *lt += dt;
                if *lt > 2.0 && click {
                    g.level += 1;
                    g.start_level();
                    if let Some(m) = &mut bgm {
                        m.play(Track::for_level(g.level));
                    }
                }
            }
            Screen::GameOver(ref mut gt) => {
                *gt += dt;
                let gt = *gt;
                // Quiet for the obituary; the next game starts the loop from the top.
                if let Some(m) = &mut bgm {
                    m.stop();
                }
                if let Some(name) = &mut g.entry {
                    // With the screen keyboard up, its text field does the typing.
                    while let Some(c) = get_char_pressed() {
                        if !g.kb_focus && scores::name_char(c) && name.chars().count() < scores::NAME_MAX {
                            name.push(c);
                        }
                    }
                    if is_key_pressed(KeyCode::Backspace) && !g.kb_focus {
                        name.pop();
                    }
                    let online = g.world.is_some();
                    if online && (is_key_pressed(KeyCode::Tab) || (click && PUBLIC_TOGGLE.contains(mouse))) {
                        g.public = !g.public;
                    } else if kb_enter
                        || (!g.kb_focus && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter)))
                        || (click && gt > 1.0 && !(g.touch && BOARD_AREA.contains(mouse)))
                    {
                        if let Some((name, score, level)) = g.save_entry() {
                            net::submit(&name, score, level);
                        }
                        g.scores.save();
                        g.screen = Screen::GameOver(0.5); // a beat before a click can leave
                    }
                } else if click && SHARE_BUTTON.contains(mouse) {
                    // xlinus-ui.js shares or copies the score; the click stays here.
                } else if g.world.is_some() && (is_key_pressed(KeyCode::Tab) || (click && BOARD_TOGGLE.contains(mouse))) {
                    g.board_world = !g.board_world;
                } else if gt > 1.0 && click {
                    g.screen = Screen::Menu;
                    menu_t = 0.0;
                    net::send("top");
                }
            }
        }

        g.tick_banner(dt);
        // Where the page should act on a tap this frame (ui.rs).
        let zones: Vec<ui::Zone> = match g.screen {
            Screen::Menu => menu_links().into_iter().map(|(rect, url)| ui::Zone { rect, act: ui::Act::Open(url) }).collect(),
            Screen::GameOver(_) => match &g.entry {
                Some(name) => vec![ui::Zone { rect: BOARD_AREA, act: ui::Act::Keyboard(name.clone()) }],
                None => vec![ui::Zone { rect: SHARE_BUTTON, act: ui::Act::Share(g.share_text()) }],
            },
            _ => vec![],
        };
        let cam = camera();
        ui::set_zones(&zones, |p| cam.world_to_screen(p));
        if g.ach_new {
            g.ach_new = false;
            g.scores.save();
        }

        clear_background(Color::new(0.02, 0.02, 0.03, 1.0));
        set_camera(&camera());
        match g.screen {
            Screen::Boot => bbs::draw(&bbs, t),
            Screen::Menu => draw_menu(&g, t, menu_t),
            Screen::Play => draw_world(&g, t),
            Screen::Paused => {
                draw_world(&g, t);
                overlay(0.6);
                text_c("Paused", W / 2.0, H / 2.0, 60, WHITE);
                text_c("P or click to continue", W / 2.0, H / 2.0 + 40.0, 24, LIGHTGRAY);
            }
            Screen::LevelDone(lt) => {
                draw_world(&g, t);
                draw_level_done(&g, lt);
            }
            Screen::GameOver(gt) => {
                g.snap_now = pictures && g.snap_ready();
                draw_world(&g, t);
                draw_game_over(&g, gt);
                if g.snap_now {
                    // The playfield, in device pixels, for the share menu.
                    let shot = get_screen_data();
                    let dpi = screen_dpi_scale();
                    let cam = camera();
                    let a = cam.world_to_screen(vec2(0.0, 0.0)) * dpi;
                    let b = cam.world_to_screen(vec2(W, H)) * dpi;
                    let rect = (a.x.max(0.0) as usize, a.y.max(0.0) as usize, (b.x - a.x) as usize, (b.y - a.y) as usize);
                    let (w, h) = (shot.width as usize, shot.height as usize);
                    let rgba = ui::crop_flipped(&shot.bytes, w, h, rect);
                    let cw = rect.2.min(w.saturating_sub(rect.0)) as u32;
                    ui::set_picture(&rgba, cw, (rgba.len() / 4) as u32 / cw.max(1));
                    g.snap_now = false;
                    g.snap_done = true;
                }
            }
        }
        draw_achievement_banner(&g);
        set_default_camera();
        next_frame().await;
    }
}

