//! Small screens: an iPhone, or an iPad in a narrow Split View or Stage Manager window.
//! The layout goes by the window's width, not by the device, so every iPhone (home
//! button, notch or Dynamic Island), the iPad and models still to come fit the same way:
//!
//! - [`Form::Phone`], under 600 points: tabs along the bottom instead of the sidebar, and
//!   a mini player over them that grows into now playing's controls as it opens.
//! - [`Form::Tablet`], under 1000: the sidebar as its icon rail, the usual player bar.
//! - [`Form::Full`]: the desktop layout.
//!
//! Only on iOS (or with the `YTM_PHONE` dev hook): a desktop window never gets this narrow
//! (`MIN_SIZE`), and the mini player's strip has its own layout.

use egui::{Align2, Color32, Rect, Sense, Ui, Vec2, pos2, vec2};

use super::widgets::{self, icon_at, named, paint_cover};
use super::{Action, App, LibTab, NpTab, Page, Repeat};
use crate::theme::{self, icon};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Form {
    #[default]
    Full,
    Tablet,
    Phone,
}

/// Below this width, points: the phone layout.
const PHONE_BELOW: f32 = 600.0;
/// Below this width: the tablet layout.
const TABLET_BELOW: f32 = 1000.0;
/// How far past a line a window goes back over it, so a width near one doesn't flip.
const HYSTERESIS: f32 = 24.0;
/// The tab bar's height, over the safe area's bottom.
pub const TAB_H: f32 = 52.0;
/// The mini player's height (its card and the gaps round it).
const MINI_H: f32 = 68.0;
/// Now playing's controls at the bottom: the seek line, the transport and a row of buttons.
const CONTROLS_H: f32 = 176.0;

/// Whether the narrow layouts are on at all.
pub fn enabled() -> bool {
    cfg!(target_os = "ios") || super::dev_var("YTM_PHONE").is_some()
}

/// The layout for a window whose safe area is `screen`, kept across frames.
pub fn form(ctx: &egui::Context, screen: Rect) -> Form {
    if !enabled() {
        return Form::Full;
    }
    let id = egui::Id::unique("phone-form");
    let was: Form = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
    let w = screen.width();
    let under = |line: f32, inside: bool| if inside { w < line + HYSTERESIS } else { w < line };
    let form = if under(PHONE_BELOW, was == Form::Phone) {
        Form::Phone
    } else if under(TABLET_BELOW, was != Form::Full) {
        Form::Tablet
    } else {
        Form::Full
    };
    ctx.data_mut(|d| d.insert_temp(id, form));
    form
}

/// This frame's layout, as [`form`] last worked it out.
pub fn current(ctx: &egui::Context) -> Form {
    ctx.data(|d| d.get_temp(egui::Id::unique("phone-form"))).unwrap_or_default()
}

/// Dev hook: `YTM_SAFE=top,bottom,left,right` stands in for a phone's safe area insets,
/// in points, for trying the phone layout in a desktop window (with `YTM_PHONE`).
pub fn fake_insets(raw: &mut egui::RawInput) {
    let Some(v) = super::dev_var("YTM_SAFE") else { return };
    let n: Vec<f32> = v.split(',').filter_map(|s| s.trim().parse().ok()).collect();
    if let [top, bottom, left, right] = n[..] {
        raw.safe_area_insets = Some(egui::SafeAreaInsets(egui::epaint::MarginF32 { left, right, top, bottom }));
    }
}

/// A painter on `ui`'s layer for `rect`, past the clip of the panel it's in: for a fill
/// that runs on under the home indicator, outside the safe area.
fn edge_painter(ui: &Ui, rect: Rect) -> egui::Painter {
    egui::Painter::new(ui.ctx().clone(), ui.layer_id(), rect)
}

/// The player's height at the bottom, `np` of the way to now playing being up: the mini
/// player, growing into now playing's controls. Nothing while there's no song.
pub fn bar_height(app: &App, np: f32) -> f32 {
    if app.current().is_none() { 0.0 } else { egui::lerp(MINI_H..=CONTROLS_H, np) }
}

/// The tabs along the bottom, in `ui`'s rect; their colour runs on down to `bottom`, the
/// screen's edge under the home indicator.
pub fn tab_bar(app: &mut App, ui: &mut Ui, bottom: f32) {
    let r = ui.max_rect();
    let fill = super::shell::bar_fill(app.look(), 1.0);
    // Past the panel's own clip, down to the edge.
    let to_edge = Rect::from_min_max(r.min, pos2(r.right(), bottom.max(r.bottom())));
    edge_painter(ui, to_edge).rect_filled(to_edge, 0.0, fill);
    ui.painter().hline(r.x_range(), r.top() + 0.5, egui::Stroke::new(1.0, theme::glass(0.08)));
    // While now playing comes up the bar goes down under it: what's left fades.
    let shown = (r.height() / TAB_H).clamp(0.0, 1.0);
    if shown < 0.05 {
        return;
    }
    ui.multiply_opacity(shown);
    let p = app.page.clone();
    let jam = match app.jam.member_count() {
        n if app.jam.active() && n > 0 => crate::tr!("jam-listening-count", count = n),
        _ => crate::tr!("nav-listen-together").to_owned(),
    };
    let tabs = [
        (icon::HOUSE, crate::tr!("settings-home").to_owned(), Page::Home, p == Page::Home),
        (icon::COMPASS, crate::tr!("nav-explore").to_owned(), Page::Explore, matches!(p, Page::Explore | Page::Mood(_))),
        (icon::LIBRARY, crate::tr!("nav-library").to_owned(), Page::Library(LibTab::Playlists), matches!(p, Page::Library(_))),
        (icon::USERS, jam, Page::Jam, p == Page::Jam),
        (icon::SETTINGS, crate::tr!("settings-title").to_owned(), Page::Settings, p == Page::Settings),
    ];
    let accent = app.accent_color();
    let w = r.width() / tabs.len() as f32;
    for (i, (glyph, label, page, selected)) in tabs.into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(r.left() + w * i as f32, r.top()), vec2(w, TAB_H));
        let resp = named(ui.interact(cell, ui.scope_id().with(("tab", i)), Sense::click()), &label);
        let fg = if selected { accent } else { theme::text_dim() };
        icon_at(ui, pos2(cell.center().x, cell.top() + 17.0), glyph, 21.0, fg);
        // The whole label where it fits, else its first word, as on the rail.
        let font = theme::regular(10.5);
        let fits = ui.painter().layout_no_wrap(label.clone(), font.clone(), fg).size().x <= w - 6.0;
        let text = if fits { label.as_str() } else { label.split_whitespace().next().unwrap_or(&label) };
        ui.painter().with_clip_rect(cell).text(pos2(cell.center().x, cell.top() + 38.0), Align2::CENTER_CENTER, text, font, fg);
        // The tab you're on reloads it, as the sidebar's does.
        if resp.clicked() {
            app.actions.push(Action::Go(page));
        }
    }
}

/// The player at the bottom, `np` of the way to now playing being up: the mini player
/// (the song, play and next) fading into now playing's controls as it grows.
pub fn bar(app: &mut App, ui: &mut Ui, now: f64, np: f32, bottom: f32) {
    let full = ui.max_rect();
    let Some(track) = app.current().cloned() else { return };
    // The dock's colour under the mini player, gone by the time now playing is up: its
    // controls then sit on now playing's own backdrop. Down to the screen's edge, should
    // the bar be the lowest thing there (now playing up, the tabs gone).
    let dock = (1.0 - np).clamp(0.0, 1.0);
    if dock > 0.0 {
        let fill = theme::with_alpha(super::shell::bar_fill(app.look(), 1.0), dock);
        let to_edge = Rect::from_min_max(full.min, pos2(full.right(), bottom.max(full.bottom())));
        edge_painter(ui, to_edge).rect_filled(to_edge, 0.0, fill);
    }
    // A finger swiping up the mini player opens now playing, down its controls closes it.
    super::bar_swipe::swipe(app, ui.ctx(), full, "bar", None);
    let mini = (1.0 - 2.0 * np).clamp(0.0, 1.0);
    let controls = (2.0 * np - 1.0).clamp(0.0, 1.0);
    if mini > 0.0 {
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(full));
        ui.multiply_opacity(mini);
        mini_player(app, &mut ui, &track, now, mini >= 0.5);
    }
    if controls > 0.0 {
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(full));
        ui.multiply_opacity(controls);
        np_controls(app, &mut ui, &track, now, controls >= 0.5);
    }
}

/// Where the song is and how long it is, seconds (a seek being dragged counts).
fn position(app: &App, track: &crate::model::Track) -> (f32, f32) {
    let status = &app.audio.status;
    let total = status.duration().map(|d| d.as_secs_f32()).or(track.duration.map(|d| d as f32)).unwrap_or(0.0);
    let pos = app.seek_drag.unwrap_or(status.position_smooth().as_secs_f32()).min(total.max(0.0));
    (pos, total)
}

/// Play or pause, round, at `c` with radius `r`: `disc` filled, or the glyph alone.
fn play_button(app: &mut App, ui: &mut Ui, c: egui::Pos2, r: f32, disc: bool, live: bool, now: f64) {
    let playing = app.playing();
    let hit = Rect::from_center_size(c, Vec2::splat(r * 2.0 + 8.0));
    let resp = named(ui.interact(hit, ui.scope_id().with("play"), if live { Sense::click() } else { Sense::hover() }), if playing { crate::tr!("ui-pause") } else { crate::tr!("ui-play") });
    let scale = if resp.is_pointer_button_down_on() { 0.92 } else { 1.0 };
    let glyph = if disc {
        ui.painter().circle_filled(c, r * scale, theme::text());
        theme::on_text()
    } else {
        theme::text()
    };
    let g = r * scale * if disc { 0.36 } else { 0.5 };
    if app.buffering {
        let a = now as f32 * 6.0;
        let points = (0..20).map(|i| c + vec2((a + i as f32 * 0.22).cos(), (a + i as f32 * 0.22).sin()) * g).collect();
        ui.painter().add(egui::Shape::Path(egui::epaint::PathShape::line(points, egui::epaint::PathStroke::new(2.5, glyph))));
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    } else if playing {
        widgets::pause_bars(ui, c, g, glyph);
    } else {
        widgets::play_triangle(ui, c + vec2(g * 0.18, 0.0), g, glyph);
    }
    if resp.clicked() {
        app.toggle();
    }
}

/// A plain icon button centred at `c`, lit with the accent when `on`; `live`: it takes clicks.
fn glyph_button(ui: &mut Ui, c: egui::Pos2, glyph: char, size: f32, name: &str, on: bool, live: bool, accent: Color32) -> egui::Response {
    let hit = Rect::from_center_size(c, Vec2::splat(size + 22.0));
    let resp = named(ui.interact(hit, ui.scope_id().with(("btn", name)), if live { Sense::click() } else { Sense::hover() }), name);
    if resp.is_pointer_button_down_on() {
        ui.painter().circle_filled(c, size * 0.5 + 10.0, theme::glass(0.12));
    }
    icon_at(ui, c, glyph, size, if on { accent } else { theme::text() });
    if on {
        ui.painter().circle_filled(pos2(c.x, c.y + size * 0.5 + 8.0), 2.0, accent);
    }
    resp
}

/// The mini player: a card with the cover, title, artists, play and next, and a thin line
/// for how far the song has got. A tap anywhere else on it opens now playing.
fn mini_player(app: &mut App, ui: &mut Ui, track: &crate::model::Track, now: f64, live: bool) {
    let full = ui.max_rect();
    let card = Rect::from_min_size(full.min + vec2(8.0, 6.0), vec2(full.width() - 16.0, 56.0));
    // First, so the buttons on it keep their own clicks.
    let open = ui.interact(card, ui.scope_id().with("mini-open"), if live { Sense::click() } else { Sense::hover() });
    let open = named(open, crate::tr!("ui-open-now-playing"));
    if open.clicked() {
        app.actions.push(Action::OpenNowPlaying(true));
    }
    ui.painter().rect_filled(card, 12.0, theme::glass(0.08));
    let art = Rect::from_min_size(card.min + vec2(8.0, 8.0), Vec2::splat(40.0));
    paint_cover(ui, art, &track.thumbs, 6.0, 1.0);
    let x = art.right() + 10.0;
    let text_w = (card.right() - 96.0 - x).max(20.0);
    widgets::title_at_elided(ui, pos2(x, card.top() + 10.0), &track.title, track.explicit, theme::semibold(14.0), theme::text(), text_w);
    widgets::text_at_elided(ui, pos2(x, card.top() + 30.0), &track.artist_line(), theme::regular(12.5), theme::text_dim(), text_w);
    play_button(app, ui, pos2(card.right() - 64.0, card.center().y), 15.0, false, live, now);
    if glyph_button(ui, pos2(card.right() - 24.0, card.center().y), icon::SKIP_FORWARD, 20.0, crate::tr!("ui-next"), false, live, Color32::WHITE).clicked() {
        app.next();
    }
    let (pos, total) = position(app, track);
    if total > 0.0 {
        let line = Rect::from_min_max(pos2(card.left() + 10.0, card.bottom() - 3.0), pos2(card.right() - 10.0, card.bottom() - 1.0));
        ui.painter().rect_filled(line, 1.0, theme::glass(0.15));
        ui.painter().rect_filled(Rect::from_min_size(line.min, vec2(line.width() * pos / total, line.height())), 1.0, theme::text());
    }
}

/// Now playing's controls along its bottom: the seek line with its times, the transport,
/// and a row with like, the lyrics, Up next, where it plays and the song's menu.
fn np_controls(app: &mut App, ui: &mut Ui, track: &crate::model::Track, now: f64, live: bool) {
    let full = ui.max_rect();
    let accent = app.accent_color();
    let (pos, total) = position(app, track);
    // The seek line.
    let line = Rect::from_min_max(pos2(full.left() + 24.0, full.top() + 16.0), pos2(full.right() - 24.0, full.top() + 20.0));
    let hit = line.expand2(vec2(8.0, 14.0));
    let resp = ui.interact(hit, ui.scope_id().with("seek"), if live && total > 0.0 { Sense::click_and_drag() } else { Sense::hover() });
    resp.widget_info(|| egui::WidgetInfo::slider(total > 0.0, pos as f64, crate::tr!("ui-seek")));
    let held = resp.dragged() || resp.is_pointer_button_down_on();
    let thick = if held { 8.0 } else { 4.0 };
    let line = Rect::from_center_size(line.center(), vec2(line.width(), thick));
    ui.painter().rect_filled(line, thick / 2.0, theme::glass(0.2));
    let frac = if total > 0.0 { pos / total } else { 0.0 };
    ui.painter().rect_filled(Rect::from_min_size(line.min, vec2(line.width() * frac, thick)), thick / 2.0, theme::text());
    if total > 0.0
        && let Some(p) = resp.interact_pointer_pos()
    {
        let t = ((p.x - line.left()) / line.width()).clamp(0.0, 1.0) * total;
        if resp.dragged() {
            app.seek_drag = Some(t);
        }
        if resp.drag_stopped() || resp.clicked() {
            app.seek_drag = None;
            app.actions.push(Action::Seek(t));
        }
    }
    let time_font = theme::regular(11.5);
    let time_y = line.center().y + 16.0;
    ui.painter().text(pos2(line.left(), time_y), Align2::LEFT_CENTER, super::fmt_time(pos as u32), time_font.clone(), theme::text_dim());
    ui.painter().text(pos2(line.right(), time_y), Align2::RIGHT_CENTER, super::fmt_end(pos, total, app.time_left), time_font, theme::text_dim());

    // The transport.
    let cy = full.top() + 80.0;
    let cx = full.center().x;
    let gap = (full.width() / 5.4).min(84.0);
    if glyph_button(ui, pos2(cx - 2.0 * gap, cy), icon::SHUFFLE, 20.0, crate::tr!("ui-shuffle"), app.queue.shuffled(), live, accent).clicked() {
        app.toggle_shuffle();
    }
    if glyph_button(ui, pos2(cx - gap, cy), icon::SKIP_BACK, 28.0, crate::tr!("ui-previous"), false, live, accent).clicked() {
        app.prev();
    }
    play_button(app, ui, pos2(cx, cy), 32.0, true, live, now);
    if glyph_button(ui, pos2(cx + gap, cy), icon::SKIP_FORWARD, 28.0, crate::tr!("ui-next"), false, live, accent).clicked() {
        app.next();
    }
    let (rep_icon, rep_on) = match app.queue.repeat {
        Repeat::Off => (icon::REPEAT, false),
        Repeat::All => (icon::REPEAT, true),
        Repeat::One => (icon::REPEAT_1, true),
    };
    if glyph_button(ui, pos2(cx + 2.0 * gap, cy), rep_icon, 20.0, crate::tr!("ui-repeat"), rep_on, live, accent).clicked() {
        app.queue.repeat = app.queue.repeat.next();
    }

    // Like, the lyrics, Up next, the output and the song's menu, evenly across.
    let by = full.top() + 140.0;
    let step = (full.width() - 48.0) / 5.0;
    let at = |i: usize| pos2(full.left() + 24.0 + step * (i as f32 + 0.5), by);
    let heard = app.playing_track().cloned().unwrap_or_else(|| track.clone());
    let liked = app.heard_liked();
    let lr = Rect::from_center_size(at(0), Vec2::splat(40.0));
    let lresp = ui.interact(lr, ui.scope_id().with(("like", &heard.id, app.generation)), if live { Sense::click() } else { Sense::hover() });
    let lresp = named(lresp, if liked { crate::tr!("ui-unlike") } else { crate::tr!("ui-like") });
    let gesture = super::ratings::like_gesture(ui, &lresp, (), liked, None);
    let pop = theme::anim_bool(ui.ctx(), ("liked", &heard.id), liked, 0.3);
    let outline = theme::lerp_color(theme::text(), theme::RED, pop);
    super::ratings::unlike_heart(ui, at(0), 21.0 * (1.0 + 0.25 * (pop * std::f32::consts::PI).sin()), pop, outline, theme::RED, gesture.progress);
    if gesture.hint {
        super::ratings::unlike_hint(ui, &lresp);
    }
    if gesture.activate
        && let Some(action) = app.heard_like_action(!liked)
    {
        app.actions.push(action);
    }
    let lyrics_on = app.np_tab == NpTab::Lyrics && !app.no_lyrics();
    if glyph_button(ui, at(1), icon::MIC_VOCAL, 20.0, crate::tr!("settings-lyrics"), lyrics_on, live, accent).clicked() {
        app.np_tab = if lyrics_on { NpTab::Art } else { NpTab::Lyrics };
    }
    if glyph_button(ui, at(2), icon::LIST_MUSIC, 20.0, crate::tr!("ui-queue"), app.np_tab == NpTab::UpNext, live, accent).clicked() {
        app.np_tab = if app.np_tab == NpTab::UpNext { NpTab::Lyrics } else { NpTab::UpNext };
    }
    let on_airplay = app.output_device.as_ref().is_some_and(|(id, _)| id.starts_with(crate::airplay::PREFIX));
    let out = glyph_button(ui, at(3), icon::MONITOR_SPEAKER, 20.0, crate::tr!("settings-output-device"), on_airplay, live, accent);
    let popup = widgets::menu_popup(&out).align(egui::RectAlign::TOP_END).align_alternatives(&[egui::RectAlign::TOP_START]);
    super::pages::output_device_menu(app, &out, popup, (full.width() - 32.0).min(300.0), &crate::airplay::speakers());
    let mr = Rect::from_center_size(at(4), Vec2::splat(36.0));
    let more = widgets::more_button(ui, mr, ui.scope_id().with("song-more"), crate::tr!("ui-song-options"));
    widgets::menu_popup(&more).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).align(egui::RectAlign::TOP_END).show(|ui| widgets::song_menu(ui, &heard, liked, None, &mut app.actions));
}

