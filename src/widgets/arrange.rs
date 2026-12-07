//! Arrangement widgets for DAWs: a bar/beat [`Ruler`], the multi-lane
//! [`Timeline`] (clips and automation), [`TrackHeader`] and a [`VelocityLane`]
//! that sits under a [`PianoRoll`](crate::PianoRoll).
//!
//! All of them share one [`TimelineView`] (scroll position, zoom and snap), so
//! a ruler, a timeline and anything else drawn against the same view line up.
//! Like the other crug editors they do not own your data: the timeline is
//! handed a description of the clips each frame and reports what the user did
//! as [`TimelineEvent`]s, which the application applies to its own model.

use crate::icons::{paint_icon, Icon};
use crate::paint::{alpha, glow_line, mix, rrect_gradient, shade};
use crate::skin::{HandleLook, Interaction, SurfaceKind, SurfaceLook};
use crate::widgets::keys::Note;
use crate::{Accent, ToggleChip};
use egui::{Align2, Color32, CursorIcon, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, Widget};

// ---------------------------------------------------------------------------
// View
// ---------------------------------------------------------------------------

/// Horizontal mapping between beats and screen space, shared by every widget
/// drawn against the same song timeline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimelineView {
    /// Beat at the left edge.
    pub start: f32,
    /// Zoom: pixels per beat.
    pub px_per_beat: f32,
    pub beats_per_bar: u32,
    /// Snap grid in beats (0 = off).
    pub snap: f32,
}

impl Default for TimelineView {
    fn default() -> Self {
        Self { start: 0.0, px_per_beat: 24.0, beats_per_bar: 4, snap: 1.0 }
    }
}

impl TimelineView {
    pub const MIN_ZOOM: f32 = 2.0;
    pub const MAX_ZOOM: f32 = 400.0;

    /// Screen x of `beat`, for a widget whose content starts at `left`.
    pub fn x_of(&self, left: f32, beat: f32) -> f32 {
        left + (beat - self.start) * self.px_per_beat
    }
    /// Beat under screen x.
    pub fn beat_of(&self, left: f32, x: f32) -> f32 {
        self.start + (x - left) / self.px_per_beat
    }
    /// Round to the snap grid (no-op when snap is off).
    pub fn snap(&self, beat: f32) -> f32 {
        if self.snap > 0.0 {
            (beat / self.snap).round() * self.snap
        } else {
            beat
        }
    }
    /// Snap down to the grid.
    pub fn snap_floor(&self, beat: f32) -> f32 {
        if self.snap > 0.0 {
            (beat / self.snap).floor() * self.snap
        } else {
            beat
        }
    }
    /// Finest grid step (in beats) whose lines are at least `min_px` apart.
    pub fn grid_step(&self, min_px: f32) -> f32 {
        let mut step = 1.0 / 16.0;
        while step * self.px_per_beat < min_px && step < 4096.0 {
            step *= 2.0;
        }
        step
    }
    fn bpb(&self) -> f32 {
        self.beats_per_bar.max(1) as f32
    }
    /// Zoom by `factor` keeping `anchor_x` (screen) fixed.
    pub fn zoom_around(&mut self, left: f32, anchor_x: f32, factor: f32) {
        let b = self.beat_of(left, anchor_x);
        self.px_per_beat = (self.px_per_beat * factor).clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        self.start = (b - (anchor_x - left) / self.px_per_beat).max(0.0);
    }
    /// Scroll so that `beat` is visible inside `width` pixels (keeps a margin).
    pub fn follow(&mut self, beat: f32, width: f32) {
        let visible = width / self.px_per_beat;
        if beat < self.start || beat > self.start + visible * 0.92 {
            self.start = (beat - visible * 0.08).max(0.0);
        }
    }
    /// Ctrl/⌘ + wheel (or pinch) zooms around the pointer; horizontal wheel
    /// (Shift + wheel on a mouse) scrolls.
    fn handle_input(&mut self, ui: &Ui, response: &Response, left: f32) -> bool {
        if !response.hovered() && !response.contains_pointer() {
            return false;
        }
        let (zoom, scroll, pointer) = ui.input(|i| (i.zoom_delta(), i.smooth_scroll_delta, i.pointer.hover_pos()));
        let mut changed = false;
        if (zoom - 1.0).abs() > 1e-4 {
            if let Some(p) = pointer {
                self.zoom_around(left, p.x, zoom);
                changed = true;
            }
        }
        if scroll.x != 0.0 {
            self.start = (self.start - scroll.x / self.px_per_beat).max(0.0);
            changed = true;
        }
        changed
    }
}

/// Paint vertical bar/beat/grid lines.
fn paint_grid(p: &egui::Painter, rect: Rect, view: &TimelineView, pal: &crate::Palette, strong_alpha: f32) {
    let step = view.grid_step(7.0);
    let bpb = view.bpb();
    let first = (view.start / step).floor() * step;
    let last = view.beat_of(rect.left(), rect.right());
    let mut b = first;
    let mut guard = 0;
    while b <= last && guard < 4000 {
        guard += 1;
        let x = view.x_of(rect.left(), b);
        let bar = (b / bpb).fract().abs() < 1e-4;
        let beat = b.fract().abs() < 1e-4;
        let c = if bar {
            alpha(mix(pal.grid, pal.text_dim, 0.35), strong_alpha)
        } else if beat {
            alpha(pal.grid, 0.9 * strong_alpha)
        } else {
            alpha(pal.grid, 0.4 * strong_alpha)
        };
        p.line_segment([Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())], Stroke::new(1.0, c));
        b += step;
    }
}

// ---------------------------------------------------------------------------
// Ruler
// ---------------------------------------------------------------------------

/// What happened on a [`Ruler`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RulerEvent {
    /// The user clicked or scrubbed to this beat.
    Seek(f32),
    /// The loop range was drawn, moved or resized (already written back).
    LoopChanged,
    /// Double-click on the loop strip.
    ToggleLoop,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum LoopDrag {
    New(f32),
    Move { grab: f32, orig: (f32, f32) },
    Start,
    End,
}

/// Bar/beat ruler with a loop strip (top half) and a scrub strip (bottom half).
///
/// * drag in the loop strip to draw a loop; drag its body to move it, its ends to resize
/// * double-click the loop strip to toggle looping
/// * click or drag in the lower half to move the playhead
/// * Ctrl/⌘ + wheel zooms, horizontal wheel scrolls
pub struct Ruler<'a> {
    view: &'a mut TimelineView,
    loop_range: Option<&'a mut (f32, f32)>,
    loop_on: bool,
    playhead: f32,
    height: f32,
    markers: &'a [(f32, &'a str)],
}

impl<'a> Ruler<'a> {
    pub fn new(view: &'a mut TimelineView) -> Self {
        Self { view, loop_range: None, loop_on: false, playhead: 0.0, height: 34.0, markers: &[] }
    }
    pub fn playhead(mut self, beat: f32) -> Self {
        self.playhead = beat;
        self
    }
    /// Editable loop region (beats) and whether looping is on.
    pub fn loop_range(mut self, range: &'a mut (f32, f32), on: bool) -> Self {
        self.loop_range = Some(range);
        self.loop_on = on;
        self
    }
    pub fn height(mut self, h: f32) -> Self {
        self.height = h.max(18.0);
        self
    }
    /// Named markers drawn as flags.
    pub fn markers(mut self, m: &'a [(f32, &'a str)]) -> Self {
        self.markers = m;
        self
    }

    pub fn show(self, ui: &mut Ui) -> (Response, Option<RulerEvent>) {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let w = ui.available_width();
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(w, self.height), Sense::click_and_drag());
        let view = self.view;
        if view.handle_input(ui, &response, rect.left()) {
            response.mark_changed();
        }
        let loop_strip = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + rect.height() * 0.45));
        let mut event = None;
        let drag_id = response.id.with("loop_drag");
        let press = response.interact_pointer_pos();

        if let Some(range) = self.loop_range {
            let lx0 = view.x_of(rect.left(), range.0);
            let lx1 = view.x_of(rect.left(), range.1);
            let hover = response.hover_pos();
            let in_strip = |p: Pos2| p.y <= loop_strip.bottom();
            if let Some(h) = hover.filter(|p| in_strip(*p)) {
                if (h.x - lx0).abs() < 6.0 || (h.x - lx1).abs() < 6.0 {
                    ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
                } else if h.x > lx0 && h.x < lx1 {
                    ui.ctx().set_cursor_icon(CursorIcon::Grab);
                }
            }
            if response.double_clicked() && press.is_some_and(in_strip) {
                event = Some(RulerEvent::ToggleLoop);
            }
            if response.drag_started() {
                // where the button went down, not where the drag was recognised
                let origin = ui.input(|i| i.pointer.press_origin()).or(press);
                let d = origin.filter(|p| in_strip(*p)).map(|p| {
                    if (p.x - lx0).abs() < 6.0 {
                        LoopDrag::Start
                    } else if (p.x - lx1).abs() < 6.0 {
                        LoopDrag::End
                    } else if p.x > lx0 && p.x < lx1 {
                        LoopDrag::Move { grab: view.beat_of(rect.left(), p.x), orig: *range }
                    } else {
                        LoopDrag::New(view.snap(view.beat_of(rect.left(), p.x)).max(0.0))
                    }
                });
                ui.data_mut(|d2| d2.insert_temp(drag_id, d));
            }
            let drag: Option<LoopDrag> = ui.data(|d| d.get_temp(drag_id)).flatten();
            if let (true, Some(d), Some(p)) = (response.dragged(), drag, press) {
                let b = view.beat_of(rect.left(), p.x).max(0.0);
                let min = if view.snap > 0.0 { view.snap } else { 0.25 };
                match d {
                    LoopDrag::New(a) => {
                        let b = view.snap(b);
                        *range = if b >= a { (a, (b).max(a + min)) } else { (b, a) };
                    }
                    LoopDrag::Move { grab, orig } => {
                        let len = orig.1 - orig.0;
                        let s = view.snap(orig.0 + b - grab).max(0.0);
                        *range = (s, s + len);
                    }
                    LoopDrag::Start => range.0 = view.snap(b).min(range.1 - min),
                    LoopDrag::End => range.1 = view.snap(b).max(range.0 + min),
                }
                event = Some(RulerEvent::LoopChanged);
                response.mark_changed();
            } else if drag.is_none() && (response.clicked() || response.dragged()) {
                if let Some(p) = press.filter(|p| !in_strip(*p)) {
                    event = Some(RulerEvent::Seek(view.beat_of(rect.left(), p.x).max(0.0)));
                }
            }
            if response.drag_stopped() {
                ui.data_mut(|d| d.insert_temp::<Option<LoopDrag>>(drag_id, None));
            }

            // paint loop
            if ui.is_rect_visible(rect) {
                let p = ui.painter_at(rect);
                theme.skin.surface(&p, &SurfaceLook { rect, radius: 0.0, kind: SurfaceKind::Well }, pal);
                let lr = Rect::from_min_max(Pos2::new(lx0, loop_strip.top() + 2.0), Pos2::new(lx1, loop_strip.bottom()));
                let lc = if self.loop_on { Accent::ORANGE } else { pal.text_dim };
                p.rect_filled(lr, 3.0, alpha(lc, if self.loop_on { 0.45 } else { 0.18 }));
                p.rect_stroke(lr, 3.0, Stroke::new(1.0, alpha(lc, 0.9)), StrokeKind::Inside);
            }
        } else {
            if response.clicked() || response.dragged() {
                if let Some(p) = press {
                    event = Some(RulerEvent::Seek(view.beat_of(rect.left(), p.x).max(0.0)));
                }
            }
            if ui.is_rect_visible(rect) {
                theme.skin.surface(ui.painter(), &SurfaceLook { rect, radius: 0.0, kind: SurfaceKind::Well }, pal);
            }
        }

        if ui.is_rect_visible(rect) {
            let p = ui.painter_at(rect);
            // ticks + bar numbers
            let bpb = view.bpb();
            let label_every = {
                let mut n = 1.0;
                while n * bpb * view.px_per_beat < 36.0 && n < 1024.0 {
                    n *= 2.0;
                }
                n * bpb
            };
            let step = view.grid_step(6.0);
            let first = (view.start / step).floor() * step;
            let last = view.beat_of(rect.left(), rect.right());
            let mut b = first;
            let mut guard = 0;
            while b <= last && guard < 4000 {
                guard += 1;
                let x = view.x_of(rect.left(), b);
                let bar = (b / bpb).fract().abs() < 1e-4;
                let labelled = (b / label_every).fract().abs() < 1e-4;
                let h = if labelled { rect.height() * 0.55 } else if bar { rect.height() * 0.35 } else if b.fract().abs() < 1e-4 { rect.height() * 0.22 } else { rect.height() * 0.12 };
                let c = if bar { mix(pal.text_dim, pal.text, 0.3) } else { alpha(pal.text_dim, 0.6) };
                p.line_segment([Pos2::new(x, rect.bottom() - h), Pos2::new(x, rect.bottom())], Stroke::new(1.0, c));
                if labelled {
                    p.text(Pos2::new(x + 3.0, rect.bottom() - h), Align2::LEFT_TOP, format!("{}", (b / bpb).round() as i64 + 1), FontId::proportional(theme.typography.label_size * 1.05), pal.text);
                }
                b += step;
            }
            for (beat, name) in self.markers {
                let x = view.x_of(rect.left(), *beat);
                let flag = Rect::from_min_size(Pos2::new(x, rect.top() + 1.0), Vec2::new(8.0 + name.len() as f32 * 6.0, 13.0));
                p.rect_filled(flag, 2.0, alpha(Accent::VIOLET, 0.8));
                p.text(flag.left_center() + Vec2::new(3.0, 0.0), Align2::LEFT_CENTER, *name, FontId::proportional(10.0), Color32::WHITE);
            }
            // playhead
            let x = view.x_of(rect.left(), self.playhead);
            if x >= rect.left() && x <= rect.right() {
                let tri = vec![Pos2::new(x - 6.0, rect.bottom() - 10.0), Pos2::new(x + 6.0, rect.bottom() - 10.0), Pos2::new(x, rect.bottom())];
                p.add(egui::Shape::convex_polygon(tri, mix(pal.accent, Color32::WHITE, 0.4), Stroke::NONE));
            }
        }
        (response, event)
    }
}

// ---------------------------------------------------------------------------
// Timeline
// ---------------------------------------------------------------------------

/// A breakpoint on an automation lane. `value` is normalised 0..=1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoPoint {
    pub beat: f32,
    pub value: f32,
}

/// Linear interpolation of an automation curve (points sorted by beat).
pub fn automation_value(points: &[AutoPoint], beat: f32, default: f32) -> f32 {
    match points.len() {
        0 => default,
        _ if beat <= points[0].beat => points[0].value,
        n if beat >= points[n - 1].beat => points[n - 1].value,
        _ => {
            let i = points.partition_point(|p| p.beat <= beat);
            let (a, b) = (points[i - 1], points[i]);
            let t = if b.beat > a.beat { (beat - a.beat) / (b.beat - a.beat) } else { 1.0 };
            a.value + (b.value - a.value) * t
        }
    }
}

/// What a clip shows inside its body.
#[derive(Clone, Copy, Debug)]
pub enum ClipContent<'a> {
    None,
    /// MIDI notes; `start` is relative to the clip start, in beats.
    Notes(&'a [Note]),
    /// Audio overview: `(min, max)` pairs, one per `beats_per_peak`, starting
    /// at beat `offset` of the source.
    Peaks { peaks: &'a [[f32; 2]], beats_per_peak: f32, offset: f32 },
}

/// One clip as drawn by the [`Timeline`].
#[derive(Clone, Copy, Debug)]
pub struct TimelineClip<'a> {
    pub id: u64,
    /// Index into the timeline's lanes (must be a clip lane).
    pub lane: usize,
    pub start: f32,
    pub len: f32,
    pub name: &'a str,
    pub color: Color32,
    pub muted: bool,
    pub selected: bool,
    pub content: ClipContent<'a>,
}

/// Lane contents.
pub enum LaneKind<'a> {
    /// A track's clip lane.
    Clips { color: Color32 },
    /// Breakpoint automation, edited in place.
    Automation {
        points: &'a mut Vec<AutoPoint>,
        color: Color32,
        label: &'a str,
        /// Value drawn when there are no points.
        default: f32,
        /// Formats a normalised value for the hover readout.
        format: Option<&'a dyn Fn(f32) -> String>,
    },
}

/// One row of the [`Timeline`].
pub struct Lane<'a> {
    pub height: f32,
    pub kind: LaneKind<'a>,
    /// Highlight (selected track).
    pub selected: bool,
}

impl<'a> Lane<'a> {
    pub fn clips(height: f32, color: Color32) -> Self {
        Self { height, kind: LaneKind::Clips { color }, selected: false }
    }
    pub fn automation(height: f32, points: &'a mut Vec<AutoPoint>, label: &'a str, color: Color32, default: f32) -> Self {
        Self { height, kind: LaneKind::Automation { points, color, label, default, format: None }, selected: false }
    }
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
    pub fn format(mut self, f: &'a dyn Fn(f32) -> String) -> Self {
        if let LaneKind::Automation { format, .. } = &mut self.kind {
            *format = Some(f);
        }
        self
    }
    fn is_clips(&self) -> bool {
        matches!(self.kind, LaneKind::Clips { .. })
    }
}

/// Editing tool for the [`Timeline`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimelineTool {
    /// Select, move, resize; double-click to create/open.
    #[default]
    Pointer,
    /// Click an empty lane to draw a clip (drag to set its length).
    Pencil,
    /// Click a clip to split it.
    Scissors,
}

/// Something the user did on a [`Timeline`]. Apply these to your model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TimelineEvent {
    /// Select a clip (`additive` = Shift/⌘ held).
    Select { id: u64, additive: bool },
    /// Click on empty space without modifiers.
    ClearSelection,
    /// A dragged clip's new position (sent every frame of a drag).
    Move { id: u64, start: f32, lane: usize },
    /// Trim/extend. A left-edge trim changes `start` too; shift the clip's
    /// content offset by the same amount.
    Resize { id: u64, start: f32, len: f32 },
    /// Copy the clip in place: the original keeps being dragged.
    Duplicate { id: u64 },
    /// Create a clip (double-click with the pointer, or the pencil).
    Create { lane: usize, start: f32, len: f32 },
    /// Double-click on a clip.
    Open { id: u64 },
    /// Scissors (or Alt-click): split `id` at `beat`.
    Split { id: u64, beat: f32 },
    /// A lane was clicked (select its track).
    LaneClicked { lane: usize },
    /// An automation lane's points changed (already written back).
    Automation { lane: usize },
    /// Right-click: where, for a context menu.
    Context { lane: Option<usize>, clip: Option<u64>, beat: f32 },
    /// A drag (move/resize/automation) finished — a good moment for an undo step.
    DragFinished,
}

#[derive(Clone, Debug, PartialEq)]
enum TlDrag {
    Move { anchor: u64, grab_beat: f32, grab_lane: usize, items: Vec<(u64, f32, usize)> },
    ResizeRight { id: u64, start: f32 },
    ResizeLeft { id: u64, end: f32 },
    Draw { lane: usize, start: f32 },
    Marquee { from: Pos2 },
    Point { lane: usize, idx: usize },
}

/// Multi-lane arrangement: clip lanes and automation lanes under one grid.
///
/// * drag clips to move them (across clip lanes too); Alt/⌥-drag duplicates
/// * drag a clip's edges to trim/extend; Alt-click or the scissors splits
/// * double-click empty space to create a clip, a clip to open it
/// * drag empty space for a marquee selection (Shift adds)
/// * automation: double-click to add/remove points, drag to move
/// * Ctrl/⌘ + wheel zooms, horizontal wheel scrolls
pub struct Timeline<'v, 'l, 'a> {
    view: &'v mut TimelineView,
    lanes: &'l mut [Lane<'a>],
    clips: &'l [TimelineClip<'a>],
    playhead: f32,
    loop_range: Option<(f32, f32)>,
    tool: TimelineTool,
    recording: Option<(usize, f32, f32)>,
    min_len: f32,
    height: Option<f32>,
}

impl<'v, 'l, 'a> Timeline<'v, 'l, 'a> {
    pub fn new(view: &'v mut TimelineView, lanes: &'l mut [Lane<'a>], clips: &'l [TimelineClip<'a>]) -> Self {
        Self { view, lanes, clips, playhead: 0.0, loop_range: None, tool: TimelineTool::Pointer, recording: None, min_len: 0.25, height: None }
    }
    /// Minimum height. By default the timeline fills the available height
    /// (or the lanes' total, whichever is larger).
    pub fn height(mut self, h: f32) -> Self {
        self.height = Some(h);
        self
    }
    pub fn playhead(mut self, beat: f32) -> Self {
        self.playhead = beat;
        self
    }
    /// Shade the loop region.
    pub fn loop_range(mut self, r: Option<(f32, f32)>) -> Self {
        self.loop_range = r;
        self
    }
    pub fn tool(mut self, t: TimelineTool) -> Self {
        self.tool = t;
        self
    }
    /// Draw a growing "recording" clip on `lane` from `start` to `end`.
    pub fn recording(mut self, lane: usize, start: f32, end: f32) -> Self {
        self.recording = Some((lane, start, end));
        self
    }

    pub fn show(self, ui: &mut Ui) -> (Response, Vec<TimelineEvent>) {
        let theme = crate::theme(ui.ctx());
        let pal = theme.palette.clone();
        let total_h: f32 = self.lanes.iter().map(|l| l.height).sum::<f32>().max(40.0);
        let w = ui.available_width();
        let h = total_h.max(self.height.unwrap_or_else(|| ui.available_height()));
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click_and_drag());
        let view = self.view;
        if view.handle_input(ui, &response, rect.left()) {
            response.mark_changed();
        }
        let left = rect.left();
        let mut events = Vec::new();

        // lane geometry
        let heights: Vec<f32> = self.lanes.iter().map(|l| l.height).collect();
        let is_clip: Vec<bool> = self.lanes.iter().map(|l| l.is_clips()).collect();
        let mut tops = Vec::with_capacity(self.lanes.len());
        let mut y = rect.top();
        for l in self.lanes.iter() {
            tops.push(y);
            y += l.height;
        }
        let lane_rect = |i: usize| Rect::from_min_size(Pos2::new(rect.left(), tops[i]), Vec2::new(rect.width(), heights[i]));
        let lane_at = |py: f32| tops.iter().rposition(|t| py >= *t).filter(|i| py < tops[*i] + heights[*i]);
        let clip_lanes: Vec<usize> = (0..heights.len()).filter(|i| is_clip[*i]).collect();
        let nearest_clip_lane = |py: f32| -> Option<usize> {
            clip_lanes.iter().copied().min_by(|a, b| {
                let ca = tops[*a] + heights[*a] * 0.5;
                let cb = tops[*b] + heights[*b] * 0.5;
                (ca - py).abs().total_cmp(&(cb - py).abs())
            })
        };
        let clip_rect = |c: &TimelineClip| {
            let lr = Rect::from_min_size(Pos2::new(rect.left(), tops.get(c.lane).copied().unwrap_or(rect.top())), Vec2::new(rect.width(), heights.get(c.lane).copied().unwrap_or(0.0)));
            Rect::from_min_max(Pos2::new(view.x_of(left, c.start), lr.top() + 1.0), Pos2::new(view.x_of(left, c.start + c.len), lr.bottom() - 1.0))
        };
        let clip_at = |p: Pos2| self.clips.iter().rposition(|c| clip_rect(c).contains(p));
        let edge = 6.0;

        let hover = response.hover_pos();
        let press = response.interact_pointer_pos();
        let mods = ui.input(|i| i.modifiers);
        let drag_id = response.id.with("tl_drag");

        // automation handles under the pointer
        let point_at = |p: Pos2, lanes: &[Lane]| -> Option<(usize, usize)> {
            let li = lane_at(p.y)?;
            if let LaneKind::Automation { points, .. } = &lanes[li].kind {
                let r = lane_rect(li).shrink2(Vec2::new(0.0, 4.0));
                points
                    .iter()
                    .position(|pt| Pos2::new(view.x_of(left, pt.beat), r.bottom() - pt.value * r.height()).distance(p) < 7.0)
                    .map(|i| (li, i))
            } else {
                None
            }
        };

        // cursor feedback
        if let Some(hp) = hover {
            if let Some(ci) = clip_at(hp) {
                let r = clip_rect(&self.clips[ci]);
                ui.ctx().set_cursor_icon(match self.tool {
                    TimelineTool::Scissors => CursorIcon::Crosshair,
                    _ if (hp.x - r.right()).abs() < edge || (hp.x - r.left()).abs() < edge => CursorIcon::ResizeHorizontal,
                    _ => CursorIcon::Grab,
                });
            } else if point_at(hp, self.lanes).is_some() {
                ui.ctx().set_cursor_icon(CursorIcon::Grab);
            } else if self.tool == TimelineTool::Pencil {
                ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
            }
        }

        // ---- clicks
        if response.secondary_clicked() {
            if let Some(p) = press.or(hover) {
                let clip = clip_at(p).map(|i| self.clips[i].id);
                events.push(TimelineEvent::Context { lane: lane_at(p.y), clip, beat: view.beat_of(left, p.x) });
            }
        }
        if response.double_clicked() {
            if let Some(p) = press {
                if let Some((li, pi)) = point_at(p, self.lanes) {
                    if let LaneKind::Automation { points, .. } = &mut self.lanes[li].kind {
                        points.remove(pi);
                        events.push(TimelineEvent::Automation { lane: li });
                        events.push(TimelineEvent::DragFinished);
                    }
                } else if let Some(ci) = clip_at(p) {
                    events.push(TimelineEvent::Open { id: self.clips[ci].id });
                } else if let Some(li) = lane_at(p.y) {
                    let lr = lane_rect(li).shrink2(Vec2::new(0.0, 4.0));
                    let beat = view.beat_of(left, p.x).max(0.0);
                    match &mut self.lanes[li].kind {
                        LaneKind::Clips { .. } => {
                            let bar = view.bpb();
                            let start = (beat / bar).floor() * bar;
                            events.push(TimelineEvent::Create { lane: li, start, len: bar });
                        }
                        LaneKind::Automation { points, .. } => {
                            let v = ((lr.bottom() - p.y) / lr.height()).clamp(0.0, 1.0);
                            let b = view.snap(beat).max(0.0);
                            let at = points.partition_point(|q| q.beat <= b);
                            points.insert(at, AutoPoint { beat: b, value: v });
                            events.push(TimelineEvent::Automation { lane: li });
                            events.push(TimelineEvent::DragFinished);
                        }
                    }
                }
            }
        } else if response.clicked() {
            if let Some(p) = press {
                match clip_at(p) {
                    Some(ci) => {
                        let c = &self.clips[ci];
                        if self.tool == TimelineTool::Scissors || mods.alt {
                            let b = view.snap(view.beat_of(left, p.x));
                            if b > c.start + 1e-3 && b < c.start + c.len - 1e-3 {
                                events.push(TimelineEvent::Split { id: c.id, beat: b });
                            }
                        } else {
                            events.push(TimelineEvent::Select { id: c.id, additive: mods.shift || mods.command });
                        }
                        events.push(TimelineEvent::LaneClicked { lane: c.lane });
                    }
                    None => {
                        if let Some(li) = lane_at(p.y) {
                            events.push(TimelineEvent::LaneClicked { lane: li });
                            if self.tool == TimelineTool::Pencil && is_clip[li] {
                                let start = view.snap_floor(view.beat_of(left, p.x)).max(0.0);
                                let len = if view.snap > 0.0 { view.snap.max(1.0) } else { 1.0 };
                                events.push(TimelineEvent::Create { lane: li, start, len: len.max(view.bpb()) });
                            }
                        }
                        if !(mods.shift || mods.command) {
                            events.push(TimelineEvent::ClearSelection);
                        }
                    }
                }
            }
        }

        // ---- drags
        if response.drag_started() {
            let origin = ui.input(|i| i.pointer.press_origin()).or(press);
            let d = origin.and_then(|p| {
                if let Some((li, pi)) = point_at(p, self.lanes) {
                    return Some(TlDrag::Point { lane: li, idx: pi });
                }
                if let Some(ci) = clip_at(p) {
                    let c = self.clips[ci];
                    if self.tool == TimelineTool::Scissors {
                        return None;
                    }
                    let r = clip_rect(&c);
                    if (p.x - r.right()).abs() < edge {
                        events.push(TimelineEvent::Select { id: c.id, additive: false });
                        return Some(TlDrag::ResizeRight { id: c.id, start: c.start });
                    }
                    if (p.x - r.left()).abs() < edge {
                        events.push(TimelineEvent::Select { id: c.id, additive: false });
                        return Some(TlDrag::ResizeLeft { id: c.id, end: c.start + c.len });
                    }
                    let items: Vec<(u64, f32, usize)> = if c.selected {
                        self.clips.iter().filter(|o| o.selected).map(|o| (o.id, o.start, o.lane)).collect()
                    } else {
                        events.push(TimelineEvent::Select { id: c.id, additive: false });
                        vec![(c.id, c.start, c.lane)]
                    };
                    if mods.alt {
                        for (id, ..) in &items {
                            events.push(TimelineEvent::Duplicate { id: *id });
                        }
                    }
                    return Some(TlDrag::Move { anchor: c.id, grab_beat: view.beat_of(left, p.x), grab_lane: c.lane, items });
                }
                let li = lane_at(p.y)?;
                if self.tool == TimelineTool::Pencil && is_clip[li] {
                    return Some(TlDrag::Draw { lane: li, start: view.snap_floor(view.beat_of(left, p.x)).max(0.0) });
                }
                Some(TlDrag::Marquee { from: p })
            });
            ui.data_mut(|dd| dd.insert_temp(drag_id, d));
        }
        let drag: Option<TlDrag> = ui.data(|dd| dd.get_temp(drag_id)).flatten();
        if let (true, Some(d), Some(p)) = (response.dragged(), drag.clone(), press) {
            let beat = view.beat_of(left, p.x);
            match d {
                TlDrag::Move { anchor, grab_beat, grab_lane, items } => {
                    let orig = items.iter().find(|i| i.0 == anchor).map_or(0.0, |i| i.1);
                    let mut delta = view.snap(orig + beat - grab_beat) - orig;
                    let min_start = items.iter().map(|i| i.1).fold(f32::MAX, f32::min);
                    delta = delta.max(-min_start);
                    // lane delta in clip-lane ordinals
                    let ord = |l: usize| clip_lanes.iter().position(|c| *c == l);
                    let target = nearest_clip_lane(p.y).and_then(ord);
                    let grab = ord(grab_lane);
                    let mut dl = match (target, grab) {
                        (Some(t), Some(g)) => t as i32 - g as i32,
                        _ => 0,
                    };
                    let ords: Vec<i32> = items.iter().filter_map(|i| ord(i.2)).map(|o| o as i32).collect();
                    if let (Some(lo), Some(hi)) = (ords.iter().min(), ords.iter().max()) {
                        dl = dl.clamp(-lo, clip_lanes.len() as i32 - 1 - hi);
                    }
                    for (id, s, l) in items {
                        let lane = ord(l).map_or(l, |o| clip_lanes[(o as i32 + dl) as usize]);
                        events.push(TimelineEvent::Move { id, start: s + delta, lane });
                    }
                    ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                }
                TlDrag::ResizeRight { id, start } => {
                    let end = view.snap(beat).max(start + self.min_len);
                    events.push(TimelineEvent::Resize { id, start, len: end - start });
                }
                TlDrag::ResizeLeft { id, end } => {
                    let s = view.snap(beat).clamp(0.0, end - self.min_len);
                    events.push(TimelineEvent::Resize { id, start: s, len: end - s });
                }
                TlDrag::Point { lane, idx } => {
                    let lr = lane_rect(lane).shrink2(Vec2::new(0.0, 4.0));
                    if let LaneKind::Automation { points, .. } = &mut self.lanes[lane].kind {
                        if idx < points.len() {
                            let lo = if idx > 0 { points[idx - 1].beat } else { 0.0 };
                            let hi = points.get(idx + 1).map_or(f32::MAX, |q| q.beat);
                            points[idx].beat = view.snap(beat).clamp(lo, hi);
                            points[idx].value = ((lr.bottom() - p.y) / lr.height()).clamp(0.0, 1.0);
                            events.push(TimelineEvent::Automation { lane });
                        }
                    }
                }
                TlDrag::Draw { .. } | TlDrag::Marquee { .. } => {}
            }
            response.mark_changed();
        }
        if response.drag_stopped() {
            if let (Some(d), Some(p)) = (drag.clone(), press.or(hover)) {
                match d {
                    TlDrag::Draw { lane, start } => {
                        let end = view.snap(view.beat_of(left, p.x)).max(start + view.snap.max(self.min_len));
                        events.push(TimelineEvent::Create { lane, start, len: end - start });
                    }
                    TlDrag::Marquee { from } => {
                        let r = Rect::from_two_pos(from, p);
                        if !(mods.shift || mods.command) {
                            events.push(TimelineEvent::ClearSelection);
                        }
                        for c in self.clips.iter().filter(|c| clip_rect(c).intersects(r)) {
                            events.push(TimelineEvent::Select { id: c.id, additive: true });
                        }
                    }
                    _ => {}
                }
            }
            events.push(TimelineEvent::DragFinished);
            ui.data_mut(|dd| dd.insert_temp::<Option<TlDrag>>(drag_id, None));
        }

        // ---- paint
        if ui.is_rect_visible(rect) {
            let p = ui.painter_at(rect);
            theme.skin.surface(&p, &SurfaceLook { rect, radius: 0.0, kind: SurfaceKind::Screen }, &pal);
            for (i, lane) in self.lanes.iter().enumerate() {
                let lr = lane_rect(i);
                if !ui.is_rect_visible(lr) {
                    continue;
                }
                match &lane.kind {
                    LaneKind::Clips { color } => {
                        if lane.selected {
                            p.rect_filled(lr, 0.0, alpha(*color, 0.07));
                        }
                    }
                    LaneKind::Automation { .. } => {
                        p.rect_filled(lr, 0.0, alpha(Color32::BLACK, 0.18));
                    }
                }
                p.line_segment([lr.left_bottom(), lr.right_bottom()], Stroke::new(1.0, alpha(pal.grid, 0.8)));
            }
            paint_grid(&p, rect, view, &pal, 1.0);
            if let Some((a, b)) = self.loop_range {
                let lr = Rect::from_min_max(Pos2::new(view.x_of(left, a), rect.top()), Pos2::new(view.x_of(left, b), rect.bottom()));
                p.rect_filled(lr, 0.0, alpha(Accent::ORANGE, 0.05));
                for x in [lr.left(), lr.right()] {
                    p.line_segment([Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())], Stroke::new(1.0, alpha(Accent::ORANGE, 0.35)));
                }
            }

            // automation curves
            for (i, lane) in self.lanes.iter().enumerate() {
                if let LaneKind::Automation { points, color, label, default, format } = &lane.kind {
                    let lr = lane_rect(i);
                    if !ui.is_rect_visible(lr) {
                        continue;
                    }
                    let r = lr.shrink2(Vec2::new(0.0, 4.0));
                    let pc = p.with_clip_rect(lr.intersect(rect));
                    let yv = |v: f32| r.bottom() - v.clamp(0.0, 1.0) * r.height();
                    let mut pts = Vec::with_capacity(points.len() + 2);
                    let first_v = points.first().map_or(*default, |q| q.value);
                    pts.push(Pos2::new(rect.left(), yv(first_v)));
                    for q in points.iter() {
                        pts.push(Pos2::new(view.x_of(left, q.beat), yv(q.value)));
                    }
                    let last_v = points.last().map_or(*default, |q| q.value);
                    pts.push(Pos2::new(rect.right(), yv(last_v)));
                    let mut fill = pts.clone();
                    fill.push(Pos2::new(rect.right(), r.bottom()));
                    fill.push(Pos2::new(rect.left(), r.bottom()));
                    crate::paint::fill_between(&pc, &pts, r.bottom(), |_| alpha(*color, 0.16), 0.0);
                    crate::paint::glow_curve(&pc, pts, 1.6, *color, theme.skin.glow());
                    for (k, q) in points.iter().enumerate() {
                        let c = Pos2::new(view.x_of(left, q.beat), yv(q.value));
                        let hovered = hover.and_then(|h| point_at(h, self.lanes)) == Some((i, k));
                        theme.skin.handle(&pc, &HandleLook { center: c, radius: 4.5, color: *color, selected: hovered, state: Interaction { hovered, ..Interaction::idle() } }, &pal);
                    }
                    pc.text(lr.left_top() + Vec2::new(6.0, 3.0), Align2::LEFT_TOP, *label, FontId::proportional(10.0), alpha(*color, 0.9));
                    if let Some(h) = hover.filter(|h| lr.contains(*h)) {
                        let v = automation_value(points, view.beat_of(left, h.x), *default);
                        let txt = format.map_or_else(|| format!("{:.0}%", v * 100.0), |f| f(v));
                        pc.text(lr.right_top() + Vec2::new(-6.0, 3.0), Align2::RIGHT_TOP, txt, FontId::proportional(10.0), pal.text_dim);
                    }
                }
            }

            // clips
            let glow = theme.skin.glow();
            for c in self.clips.iter() {
                let r = clip_rect(c);
                if !r.intersects(rect) || c.lane >= self.lanes.len() {
                    continue;
                }
                paint_clip(&p, r, c, &pal, glow);
            }
            if let Some((lane, a, b)) = self.recording {
                if lane < self.lanes.len() && b > a {
                    let lr = lane_rect(lane);
                    let r = Rect::from_min_max(Pos2::new(view.x_of(left, a), lr.top() + 1.0), Pos2::new(view.x_of(left, b), lr.bottom() - 1.0));
                    p.rect_filled(r, 4.0, alpha(Accent::RED, 0.28));
                    p.rect_stroke(r, 4.0, Stroke::new(1.0, Accent::RED), StrokeKind::Inside);
                    p.text(r.left_top() + Vec2::new(5.0, 2.0), Align2::LEFT_TOP, "REC", FontId::proportional(10.0), Color32::WHITE);
                }
            }

            // drag previews
            if let (Some(d), Some(pp)) = (drag, press) {
                match d {
                    TlDrag::Marquee { from } => {
                        let r = Rect::from_two_pos(from, pp);
                        p.rect_filled(r, 2.0, alpha(pal.accent, 0.12));
                        p.rect_stroke(r, 2.0, Stroke::new(1.0, alpha(pal.accent, 0.8)), StrokeKind::Inside);
                    }
                    TlDrag::Draw { lane, start } => {
                        let lr = lane_rect(lane);
                        let end = view.snap(view.beat_of(left, pp.x)).max(start + view.snap.max(self.min_len));
                        let r = Rect::from_min_max(Pos2::new(view.x_of(left, start), lr.top() + 1.0), Pos2::new(view.x_of(left, end), lr.bottom() - 1.0));
                        p.rect_stroke(r, 4.0, Stroke::new(1.5, alpha(pal.accent, 0.9)), StrokeKind::Inside);
                    }
                    _ => {}
                }
            }

            // playhead
            let x = view.x_of(left, self.playhead);
            if x >= rect.left() && x <= rect.right() {
                glow_line(&p, Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom()), 1.5, mix(pal.accent, Color32::WHITE, 0.45), glow);
            }
        }
        (response, events)
    }
}

fn paint_clip(p: &egui::Painter, r: Rect, c: &TimelineClip, pal: &crate::Palette, glow: f32) {
    let base = if c.muted { mix(c.color, Color32::from_gray(110), 0.75) } else { c.color };
    let radius = 4.0;
    rrect_gradient(p, r, radius, alpha(shade(base, 0.05), 0.55), alpha(shade(base, -0.25), 0.45));
    let header_h = 14.0f32.min(r.height() * 0.4);
    let hr = Rect::from_min_size(r.min, Vec2::new(r.width(), header_h));
    p.rect_filled(hr, egui::CornerRadius { nw: radius as u8, ne: radius as u8, sw: 0, se: 0 }, alpha(base, 0.85));
    let pc = p.with_clip_rect(r.intersect(p.clip_rect()));
    if r.width() > 18.0 {
        pc.text(hr.left_center() + Vec2::new(4.0, 0.0), Align2::LEFT_CENTER, c.name, FontId::proportional(10.0), if pal.is_light() { Color32::BLACK } else { Color32::from_gray(15) });
    }
    let body = Rect::from_min_max(Pos2::new(r.left() + 1.0, hr.bottom() + 2.0), Pos2::new(r.right() - 1.0, r.bottom() - 2.0));
    let ink = mix(base, Color32::WHITE, 0.55);
    if body.height() > 4.0 {
        match c.content {
            ClipContent::None => {}
            ClipContent::Notes(notes) if !notes.is_empty() => {
                let lo = notes.iter().map(|n| n.key).min().unwrap_or(60) as f32;
                let hi = notes.iter().map(|n| n.key).max().unwrap_or(60) as f32;
                let span = (hi - lo + 1.0).max(8.0);
                let mid = (hi + lo) * 0.5;
                let row = (body.height() / span).clamp(1.5, 6.0);
                let bw = r.width() / c.len.max(1e-3);
                for n in notes {
                    if n.start >= c.len {
                        continue;
                    }
                    let x0 = r.left() + n.start * bw;
                    let x1 = r.left() + (n.start + n.len).min(c.len) * bw;
                    let y = body.center().y - (n.key as f32 - mid) * row;
                    pc.rect_filled(Rect::from_min_max(Pos2::new(x0, y - row * 0.5), Pos2::new(x1.max(x0 + 1.5), y + row * 0.5)), 1.0, alpha(ink, 0.6 + 0.4 * n.velocity));
                }
            }
            ClipContent::Notes(_) => {}
            ClipContent::Peaks { peaks, beats_per_peak, offset } if !peaks.is_empty() && beats_per_peak > 0.0 => {
                let bw = r.width() / c.len.max(1e-3);
                let cy = body.center().y;
                let hh = body.height() * 0.5;
                let x_start = r.left().max(p.clip_rect().left());
                let x_end = r.right().min(p.clip_rect().right());
                let mut x = x_start;
                let mut shape = Vec::new();
                while x < x_end {
                    let b0 = offset + (x - r.left()) / bw;
                    let b1 = offset + (x + 1.0 - r.left()) / bw;
                    let i0 = (b0 / beats_per_peak).floor().max(0.0) as usize;
                    let i1 = ((b1 / beats_per_peak).ceil() as usize).max(i0 + 1).min(peaks.len());
                    if i0 < peaks.len() {
                        let (mut lo, mut hi) = (0.0f32, 0.0f32);
                        for pk in &peaks[i0..i1] {
                            lo = lo.min(pk[0]);
                            hi = hi.max(pk[1]);
                        }
                        shape.push(egui::Shape::line_segment([Pos2::new(x, cy - hi * hh), Pos2::new(x, cy - lo * hh - 0.5)], Stroke::new(1.0, alpha(ink, 0.85))));
                    }
                    x += 1.0;
                }
                pc.extend(shape);
            }
            ClipContent::Peaks { .. } => {}
        }
    }
    if c.selected {
        p.rect_stroke(r, radius, Stroke::new(1.5, Color32::WHITE), StrokeKind::Inside);
        if glow > 0.0 {
            p.rect_stroke(r.expand(1.0), radius + 1.0, Stroke::new(2.0, alpha(Color32::WHITE, 0.15 * glow)), StrokeKind::Outside);
        }
    } else {
        p.rect_stroke(r, radius, Stroke::new(1.0, alpha(shade(base, -0.4), 0.9)), StrokeKind::Inside);
    }
}

// ---------------------------------------------------------------------------
// Track header
// ---------------------------------------------------------------------------

/// What a [`TrackHeader`] reports.
pub struct TrackHeaderResponse {
    /// The header body.
    pub response: Response,
    /// The header (or its name) was clicked: select this track.
    pub clicked: bool,
    /// Any control changed (mute, solo, arm, automation, volume, name).
    pub changed: bool,
    pub context_menu: bool,
}

/// Arrangement track header: colour tab, kind icon, editable name,
/// M / S / R / A latches, an optional volume slider and a level meter.
pub struct TrackHeader<'a> {
    name: &'a mut String,
    color: Color32,
    icon: Icon,
    mute: &'a mut bool,
    solo: &'a mut bool,
    arm: Option<&'a mut bool>,
    automation: Option<&'a mut bool>,
    volume_db: Option<&'a mut f32>,
    level: Option<f32>,
    selected: bool,
    size: Vec2,
}

impl<'a> TrackHeader<'a> {
    pub fn new(name: &'a mut String, mute: &'a mut bool, solo: &'a mut bool) -> Self {
        Self { name, color: Accent::BLUE, icon: Icon::Keys, mute, solo, arm: None, automation: None, volume_db: None, level: None, selected: false, size: Vec2::new(220.0, 56.0) }
    }
    pub fn color(mut self, c: Color32) -> Self {
        self.color = c;
        self
    }
    pub fn icon(mut self, i: Icon) -> Self {
        self.icon = i;
        self
    }
    /// Record-arm latch.
    pub fn arm(mut self, a: &'a mut bool) -> Self {
        self.arm = Some(a);
        self
    }
    /// "Show automation" latch.
    pub fn automation(mut self, a: &'a mut bool) -> Self {
        self.automation = Some(a);
        self
    }
    /// Volume slider in dB (−60…+6), shown when the header is tall enough.
    pub fn volume(mut self, db: &'a mut f32) -> Self {
        self.volume_db = Some(db);
        self
    }
    /// Level 0..=1 for the meter strip.
    pub fn level(mut self, l: f32) -> Self {
        self.level = Some(l);
        self
    }
    pub fn selected(mut self, s: bool) -> Self {
        self.selected = s;
        self
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }

    pub fn show(self, ui: &mut Ui) -> TrackHeaderResponse {
        let theme = crate::theme(ui.ctx());
        let pal = theme.palette.clone();
        let (rect, response) = ui.allocate_exact_size(self.size, Sense::click());
        let mut changed = false;
        let id = response.id;
        let editing_id = id.with("editing");
        let mut editing: bool = ui.data(|d| d.get_temp(editing_id)).unwrap_or(false);

        if ui.is_rect_visible(rect) {
            let p = ui.painter_at(rect);
            let body = rect.shrink2(Vec2::new(0.0, 1.0));
            let top = if self.selected { mix(pal.module, pal.highlight, 0.35) } else { pal.module };
            rrect_gradient(&p, body, 0.0, shade(top, 0.06), shade(top, -0.06));
            if self.selected {
                p.rect_filled(body, 0.0, alpha(self.color, 0.10));
            }
            p.rect_filled(Rect::from_min_size(body.min, Vec2::new(5.0, body.height())), 0.0, self.color);
            p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, alpha(pal.grid, 0.9)));
            let ir = Rect::from_center_size(Pos2::new(body.left() + 20.0, body.top() + 14.0), Vec2::splat(15.0));
            paint_icon(&p, self.icon, ir, mix(self.color, Color32::WHITE, 0.3));
        }
        let meter_w = if self.level.is_some() { 6.0 } else { 0.0 };
        let content = Rect::from_min_max(Pos2::new(rect.left() + 32.0, rect.top() + 4.0), Pos2::new(rect.right() - 6.0 - meter_w - 4.0, rect.bottom() - 4.0));
        let name_rect = Rect::from_min_size(content.min, Vec2::new(content.width(), 20.0));

        // name (double-click to rename)
        let name_resp = ui.interact(name_rect, id.with("name"), Sense::click());
        if name_resp.double_clicked() {
            editing = true;
        }
        if editing {
            let te = ui.put(name_rect, egui::TextEdit::singleline(self.name).font(FontId::proportional(theme.typography.label_size * 1.25)));
            if te.changed() {
                changed = true;
            }
            if !te.has_focus() && !name_resp.double_clicked() {
                te.request_focus();
            }
            if te.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Escape)) {
                editing = false;
            }
        } else if ui.is_rect_visible(name_rect) {
            ui.painter_at(name_rect).text(name_rect.left_center(), Align2::LEFT_CENTER, self.name.as_str(), FontId::proportional(theme.typography.label_size * 1.3), pal.text);
        }
        ui.data_mut(|d| d.insert_temp(editing_id, editing));
        let name_clicked = name_resp.clicked();

        // latches
        let chip = Vec2::new(22.0, 17.0);
        let row_y = name_rect.bottom() + 3.0;
        let mut x = content.left();
        let mut place = |ui: &mut Ui, w: f32, f: &mut dyn FnMut(&mut Ui) -> Response| {
            let r = Rect::from_min_size(Pos2::new(x, row_y), Vec2::new(w, chip.y));
            x += w + 3.0;
            if r.bottom() <= rect.bottom() {
                let resp = ui.scope_builder(UiBuilder::new().max_rect(r), |ui| f(ui)).inner;
                resp.changed()
            } else {
                false
            }
        };
        changed |= place(ui, chip.x, &mut |ui| ui.add(ToggleChip::new(self.mute, "M").accent(Accent::ORANGE).size(chip)));
        changed |= place(ui, chip.x, &mut |ui| ui.add(ToggleChip::new(self.solo, "S").accent(Color32::from_rgb(240, 210, 80)).size(chip)));
        if let Some(a) = self.arm {
            changed |= place(ui, chip.x, &mut |ui| ui.add(ToggleChip::new(a, "R").accent(Accent::RED).size(chip)));
        }
        if let Some(a) = self.automation {
            changed |= place(ui, chip.x, &mut |ui| ui.add(ToggleChip::new(a, "A").accent(Accent::GREEN).size(chip)));
        }
        if let Some(v) = self.volume_db {
            let r = Rect::from_min_max(Pos2::new(x + 2.0, row_y), Pos2::new(content.right(), row_y + chip.y));
            if r.width() > 30.0 && r.bottom() <= rect.bottom() {
                let resp = ui.put(r, crate::Fader::new(v, -60.0..=6.0).horizontal().length(r.width()).thickness(chip.y).default_value(0.0).accent(self.color));
                changed |= resp.changed();
            }
        }
        if let Some(l) = self.level {
            let mr = Rect::from_min_max(Pos2::new(rect.right() - 6.0 - meter_w, rect.top() + 5.0), Pos2::new(rect.right() - 6.0, rect.bottom() - 5.0));
            ui.put(mr, crate::Meter::new(l).size(mr.size()));
        }
        let clicked = response.clicked() || name_clicked;
        let context_menu = response.secondary_clicked() || name_resp.secondary_clicked();
        TrackHeaderResponse { response, clicked, changed, context_menu }
    }
}

// ---------------------------------------------------------------------------
// Velocity lane
// ---------------------------------------------------------------------------

/// Velocity stalks for a [`PianoRoll`](crate::PianoRoll). Give it the same
/// notes, width and `beats` as the roll and it lines up under it.
/// Drag to draw velocities across notes.
pub struct VelocityLane<'a> {
    notes: &'a mut [Note],
    size: Vec2,
    beats: f32,
    accent: Option<Color32>,
    keys_width: f32,
}

impl<'a> VelocityLane<'a> {
    pub fn new(notes: &'a mut [Note]) -> Self {
        Self { notes, size: Vec2::new(720.0, 70.0), beats: 16.0, accent: None, keys_width: 44.0 }
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
    /// Visible length in beats (match the piano roll).
    pub fn beats(mut self, b: f32) -> Self {
        self.beats = b.max(1.0);
        self
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
}

impl Widget for VelocityLane<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let accent = self.accent.unwrap_or(pal.accent);
        let (rect, mut response) = ui.allocate_exact_size(self.size, Sense::click_and_drag());
        let grid = Rect::from_min_max(Pos2::new(rect.left() + self.keys_width, rect.top() + 6.0), Pos2::new(rect.right() - 2.0, rect.bottom() - 4.0));
        let bw = grid.width() / self.beats;
        let x_of = |b: f32| grid.left() + b * bw;
        if let Some(p) = response.interact_pointer_pos().filter(|_| response.is_pointer_button_down_on()) {
            let v = ((grid.bottom() - p.y) / grid.height()).clamp(0.02, 1.0);
            // prev pointer position lets fast drags paint every note in between
            let prev_id = response.id.with("prev");
            let prev: Option<Pos2> = if response.drag_started() || response.clicked() { None } else { ui.data(|d| d.get_temp(prev_id)) };
            let (xa, xb) = prev.map_or((p.x - 3.0, p.x + 3.0), |q| (q.x.min(p.x) - 3.0, q.x.max(p.x) + 3.0));
            for n in self.notes.iter_mut() {
                let x = x_of(n.start);
                if x >= xa && x <= xb {
                    n.velocity = v;
                    response.mark_changed();
                }
            }
            ui.data_mut(|d| d.insert_temp(prev_id, p));
        }
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            theme.skin.surface(p, &SurfaceLook { rect, radius: 6.0, kind: SurfaceKind::Screen }, pal);
            p.text(Pos2::new(rect.left() + 6.0, rect.center().y), Align2::LEFT_CENTER, "VEL", FontId::proportional(10.0), pal.text_dim);
            let pc = p.with_clip_rect(grid.expand(3.0));
            for q in [0.25, 0.5, 0.75] {
                let y = grid.bottom() - grid.height() * q;
                pc.line_segment([Pos2::new(grid.left(), y), Pos2::new(grid.right(), y)], Stroke::new(1.0, alpha(pal.grid, 0.5)));
            }
            for n in self.notes.iter() {
                let x = x_of(n.start);
                let top = grid.bottom() - grid.height() * n.velocity.clamp(0.0, 1.0);
                let c = mix(accent, Color32::WHITE, 0.2 * n.velocity);
                pc.line_segment([Pos2::new(x, grid.bottom()), Pos2::new(x, top)], Stroke::new(2.0, alpha(c, 0.85)));
                pc.circle_filled(Pos2::new(x, top), 3.0, c);
            }
        }
        response
    }
}
