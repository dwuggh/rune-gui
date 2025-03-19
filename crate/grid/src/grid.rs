use std::ops::Range;

use skrifa::MetadataProvider;
use thiserror::Error;

use super::glyph::{Glyph, GlyphInfo};
use face::face::{FaceId, FaceMap, RealizedFace};
use face::font::FontSystem;
use super::cursor::Cursor;
const LINE_HEIGHT_SCALE: f32 = 1.2;

/// the glyph grid, correspond to `glyph_matrix`
#[derive(Debug, Default)]
pub struct Grid {
    pub lines: Vec<Line>,
    // resources: Resources,
    pub width: f32,
    pub height: f32,
    pub left: f32,
    pub top: f32,

    pos_max: u64,
    /// line number of cursor postion. line index can be calculated
    /// as `cursor_line + cursor_pos - line.start_pos`
    pub cursor_line_pos: Position,
    pub cursor_pos: u64,

    cursor: Option<Cursor>,

    pub dirty: bool,
    pub id: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Ord, Eq, Default)]
pub struct Position {
    pub line_index: usize,
    pub line_pos: usize,
}

impl Position {
    fn new(line_index: usize, line_pos: usize) -> Self {
        Self {
            line_index,
            line_pos,
        }
    }
}

impl Grid {
    pub fn new(width: f32, height: f32, left: f32, top: f32) -> Self {
        Self {
            width,
            height,
            left,
            top,
            ..Default::default()
        }
    }

    pub fn set_transform(&mut self, left: f32, top: f32) {
        self.left = left;
        self.top = top;
    }

    pub fn insert_at(
        &mut self,
        content: impl Iterator<Item = char>,
        content_len: u64,
        pos: u64,
    ) -> anyhow::Result<()> {
        self.dirty = true;
        // log::debug!("{:?}", self.lines);
        // first, determine which line is pos at
        let Position {
            mut line_index,
            line_pos,
        } = self
            .locate(pos)
            // .and_then(|p|self.next(p))
            .ok_or(anyhow::anyhow!("pos out of range"))?;
        log::debug!("position for insert: {line_index}:{line_pos}");
        let start_line_index = line_index;

        // let line = &mut self.lines[line_index];
        let reserved_content = self.lines[line_index].content.split_off(line_pos);
        // append text to line
        // TODO optimization: use the scroll method
        for ch in content {
            let line = &mut self.lines[line_index];
            line.add_char(ch);
            if ch == '\n' {
                line_index += 1;
                self.lines.insert(line_index, Line::new());
            }
        }
        let line = &mut self.lines[line_index];
        line.content.extend(reserved_content);

        // re-calculate starting position of each line
        let mut p = {
            let l = &self.lines[start_line_index];
            l.start_pos
        };
        for line in &mut self.lines[start_line_index..] {
            line.start_pos = p;
            for i in 0..line.content.len() {
                let glyph = &mut line.content[i];
                glyph.charpos = p + i as u64;
            }
            p += line.content.len() as u64;
        }

        if self.cursor_pos > pos {
            self.cursor_pos += content_len;

            self.cursor_line_pos = self.locate(self.cursor_pos).unwrap();
            log::trace!("cursor pos: {:?}", self.cursor_line_pos);
        }

        Ok(())
    }

    /// determine which line the pos is at using binary search, return the line index
    /// return position is just after pos
    /// return value is (line_index, line_pos)
    pub fn locate(&self, pos: u64) -> Option<Position> {
        if self.lines.is_empty() {
            return None;
        }

        let mut low = 0;
        let mut high = self.lines.len();

        while low < high {
            let mid = low + (high - low) / 2;
            let line = &self.lines[mid];
            let line_start = line.start_pos;
            let line_end = line.start_pos + line.content.len() as u64;

            // special case: an empty line
            if line_start == line_end && pos == line_start {
                return Some(Position::new(mid, 0));
            }

            if pos == line_end && !line.content.last().unwrap().is_linebreak() {
                return Some(Position::new(mid, pos as usize));
            } 

            if pos < line_start {
                high = mid;
            } else if pos >= line_end {
                low = mid + 1;
            } else {
                let line_pos = pos - line_start;
                return Some(Position::new(mid, line_pos as usize));
            }
        }
        // not in search region
        None
    }

    pub fn locate_after(&self, pos: u64) -> Option<Position> {
        let mut low = 0;
        let mut high = self.lines.len();

        while low < high {
            let mid = low + (high - low) / 2;
            let line = &self.lines[mid];
            let line_start = line.start_pos;
            let line_end = line.start_pos + line.content.len() as u64;

            // note that we want to find the location just after `pos`,
            // which is equivalent to the place before `pos + 1`
            if pos + 1 < line_start {
                high = mid;
            } else if pos + 1 >= line_end {
                low = mid + 1;
            } else {
                let line_pos = pos + 1 - line_start;
                return Some(Position::new(mid, line_pos as usize));
            }
        }

        // not in search region
        None
    }

    pub fn set_cursor_pos(&mut self, pos: u64) {
        let Some(p) = self.locate(pos) else {
            return;
        };
        self.cursor_line_pos = p;
        self.cursor_pos = pos;
    }

    pub fn next(&self, pos: Position) -> Option<Position> {
        let Some(line) = self.lines.get(pos.line_index) else {
            return None;
        };
        let p = pos.line_pos;
        let l = pos.line_index;
        if p + 1 < line.content.len() {
            return Some(Position::new(l, p + 1));
        } else {
            if l + 1 < self.lines.len() {
                return Some(Position::new(l + 1, 0));
            } else {
                None
            }
        }
    }

    pub fn render(
        &self,
        scene: &mut vello::Scene,
        facemap: &FaceMap,
        font_system: &mut FontSystem,
        transform: kurbo::Affine,
    ) -> anyhow::Result<()> {
        if self.dirty {
            log::warn!("rendering a dirty grid!");
        }

        let transform = transform * kurbo::Affine::translate((self.left as f64, self.top as f64));

        for l in 0..self.lines.len() {
            let line = &self.lines[l];
            let mut start = 0;
            let mut end = 0;
            let mut current_face_id = facemap.default_face_id();

            for i in 0..line.content.len() {
                let glyph = line.content[i];
                match glyph.info {
                    GlyphInfo::Char(_char_glyph) => {
                        if glyph.face_id != current_face_id {
                            let face = facemap.get_realized(current_face_id, font_system)?;
                            let different_bg = face.bg != facemap.default_face().bg;
                            self.render_texts(
                                &face,
                                scene,
                                &line.content[start..end],
                                transform,
                                different_bg,
                                line.height,
                                line.y,
                            )?;

                            start = i;
                            end = i + 1;
                            current_face_id = glyph.face_id;
                        } else {
                            end += 1;
                        }
                    }
                    GlyphInfo::Image => {}
                    _ => {}
                }
            }

            if start < end {
                let face = facemap.get_realized(current_face_id, font_system)?;
                let different_bg = face.bg != facemap.default_face().bg;
                self.render_texts(
                    &face,
                    scene,
                    &line.content[start..end],
                    transform,
                    different_bg,
                    line.height,
                    line.y,
                )?;
            }
        }

        if let Some(cursor) = self.cursor {
            cursor.render(scene, transform)?;
            if let Some(g) = self.get_glyph_at(self.cursor_line_pos) {
                let line_y = self.lines[self.cursor_line_pos.line_index].y;
                let cursor_face = facemap.cursor_face();
                let mut face = facemap.get_realized(g.face_id, font_system)?.clone();
                face.fg = cursor_face.fg;

                self.render_texts(&face, scene, &[g], transform, false, 0., line_y)?;
            }
        }
        Ok(())
    }

    fn render_texts(
        &self,
        face: &RealizedFace,
        scene: &mut vello::Scene,
        content: &[Glyph],
        transform: kurbo::Affine,
        need_draw_bg: bool,
        line_height: f32,
        line_y: f32,
    ) -> anyhow::Result<()> {
        let font = face.font()?;

        // log::trace!("rendering texts at {} {}", self.left, self.top);
        if need_draw_bg {
            // if true {
            let bg = face.bg;
            // let height =
            let g1 = content.first().unwrap();
            let g2 = content.last().unwrap();
            let y0 = line_y;
            let y1 = y0 + line_height;
            let rect = kurbo::Rect::new(
                g1.data.x as f64,
                y0 as f64,
                g2.data.x as f64 + g2.data.w as f64,
                y1 as f64,
            );
            scene.fill(peniko::Fill::EvenOdd, transform, bg, None, &rect);
            scene.stroke(
                &kurbo::Stroke::default(),
                transform,
                peniko::Color::BLACK,
                None,
                &rect,
            );
        }
        scene
            .draw_glyphs(&font.data)
            .brush(face.fg)
            .font_size(face.font_size)
            .transform(transform)
            .hint(true)
            .draw(
                peniko::Fill::NonZero,
                content.iter().map(|glyph| {
                    let cg = glyph.info.as_char().unwrap();
                    vello::Glyph {
                        id: cg.gid.to_u32(),
                        x: glyph.data.x,
                        y: glyph.data.y + line_y,
                    }
                }),
            );
        Ok(())
    }

    pub fn prepare(
        &mut self,
        font_system: &mut FontSystem,
        face_map: &mut FaceMap,
    ) -> anyhow::Result<()> {
        if self.dirty {
            self.force_shape(font_system, face_map)?;
            self.dirty = false;
        }
        Ok(())
    }

    // TODO
    pub fn force_shape(
        &mut self,
        font_system: &mut FontSystem,
        facemap: &mut FaceMap,
    ) -> anyhow::Result<()> {
        // log::trace!("shaping contents in grid");
        self.cursor = None;

        // this is NOT the baseline coordinate, is the bottom of the grid line
        let mut cy = 0.;
        for line in &mut self.lines {
            let mut start = 0;
            let mut end = 0;
            let mut current_face_id = facemap.default_face_id();
            let mut line_height = 0.;
            let mut cx = 0.;

            for i in 0..line.content.len() {
                let glyph = line.content[i];
                match glyph.info {
                    // process char glyphs, the most common one
                    GlyphInfo::Char(_char_glyph) => {
                        if glyph.face_id != current_face_id {
                            // produce cached glyphs
                            let face = facemap.get_realized(current_face_id, font_system)?;

                            Grid::shape_texts(
                                &face,
                                &mut line.content[start..end],
                                &mut cx,
                                &mut line_height,
                            )?;

                            start = i;
                            end = i + 1;
                            current_face_id = glyph.face_id;
                        } else {
                            end += 1;
                        }
                    }
                    GlyphInfo::Image => {}
                    _ => {}
                }
            }

            if start < end {
                let face = facemap.get_realized(current_face_id, font_system)?;
                Grid::shape_texts(
                    &face,
                    &mut line.content[start..end],
                    &mut cx,
                    &mut line_height,
                )?;
            }
            // calculate line's y coordinate
            if line.height < line_height {
                line.height = line_height;
            }

            for g in line.content.iter_mut() {
                g.data.y += line.height;
            }
            line.y = cy;
            cy = cy + line.height;
        }

        // set cursor's face
        // log::debug!("setting cursor face at {:?}", self.cursor_line_pos);
        let default_cursor_width = facemap.default_width;
        self.cursor = self.get_cursor(facemap.cursor_face(), default_cursor_width);

        Ok(())
    }

    fn shape_texts(
        face: &RealizedFace,
        content: &mut [Glyph],
        cx: &mut f32,
        line_height: &mut f32,
    ) -> anyhow::Result<()> {
        // let font = face.font_ref()?;
        let font_ref = face.font()?.to_ref();
        let font_size = face.font_size;
        let settings: Vec<(&str, f32)> = Vec::new();
        let var_loc = font_ref.axes().location(settings.iter().copied());
        let glyph_metric = font_ref.glyph_metrics(skrifa::instance::Size::new(font_size), &var_loc);
        let charmap = font_ref.charmap();
        let font_metric = font_ref.metrics(skrifa::instance::Size::new(font_size), &var_loc);
        // calculate baseline offset
        let ascent = font_metric.ascent;
        let descent = font_metric.descent; // this value is negative
        let font_height = ascent - descent + font_metric.leading;

        if *line_height < font_height {
            *line_height = font_height;
        }
        for g in content.iter_mut() {
            let mut cg = *g.info.as_char().unwrap();
            let gid = charmap.map(cg.ch).unwrap_or_default();
            cg.gid = gid;
            g.info = GlyphInfo::Char(cg);
            g.data.x = *cx;
            g.data.y = descent;
            let advance = glyph_metric.advance_width(gid).unwrap_or_default();
            *cx += advance;
            g.data.w = advance;
            // log::trace!("{} {} x: {}, y: {}", cg.ch, cg.gid, g.data.x, g.data.y);
            if let Some(bound) = glyph_metric.bounds(gid) {
                g.data.x_min = bound.x_min;
                g.data.x_max = bound.x_max;
                g.data.y_min = bound.y_min;
                g.data.y_max = bound.y_max;
            }
        }
        Ok(())
    }

    fn get_glyph_at(&self, pos: Position) -> Option<Glyph> {
        let line = self.lines.get(pos.line_index)?;
        line.content.get(pos.line_pos).copied()
    }

    /// x, y, width, height
    fn get_cursor(&self, cursor_face: &RealizedFace, default_cursor_width: f32) -> Option<Cursor> {
        let pos = self.cursor_line_pos;
        let line = self.lines.get(pos.line_index)?;
        let mut x = line.x;
        let y = line.y;
        let mut w = default_cursor_width;
        let h = line.height;
        if let Some(g) = line.content.get(pos.line_pos) {
            x = g.data.x;
        } else {
            if let Some(g) = line.content.last() {
                x = g.data.x + g.data.w;
                w = g.data.w;
            }
        }

        let shape = kurbo::Rect::new(0., 0., w as f64, h as f64);
        Some(Cursor::new_normal(
            x as f64,
            y as f64,
            cursor_face.bg,
            shape,
        ))
    }
}

#[derive(Debug, Default)]
pub struct Line {
    /// whether the line is wrapped
    wrapped: bool,
    // /// logical line height
    // height: usize,
    // /// logical line width
    // width: usize,
    /// visual line height
    height: f32,
    /// maximum line width
    max_width: f32,
    ascent: usize,

    /// logical position of first glyph in this line
    start_pos: u64,

    x: f32,
    /// bottom physical postion of this line
    y: f32,

    /// the visible area of this line, useful for smooth rendering?
    visible_portion: f32,
    pub content: Vec<Glyph>,
    /// a simple face map, to be replaced later on
    pub layout: Vec<(Range<usize>, FaceId)>,
}

impl Line {
    pub fn new() -> Self {
        Line {
            ..Default::default()
        }
    }

    pub fn set_pos(&mut self, x: f32, y: f32) {
        self.x = x as f32;
        self.y = y as f32;
    }

    pub fn set_size(&mut self, w: f32) {
        self.max_width = w;
    }

    fn add_char(&mut self, ch: char) {
        self.content.push(Glyph::from_char(ch));
    }
}

#[derive(Debug, Error)]
pub enum GridError {
    #[error("Grid not found")]
    GridNotFound,
    #[error("Invalid grid")]
    InvalidGrid,
}
#[cfg(test)]
mod tests {
    use super::*;

    fn make_grid() -> Grid {
        let mut grid = Grid::new(100., 100., 0., 0.);
        grid.lines = vec![Line::new(), Line::new(), Line::new()];
        grid.lines[0].content = "Hello\n".chars().map(|ch| Glyph::from_char(ch)).collect();
        grid.lines[1].content = "World\n".chars().map(|ch| Glyph::from_char(ch)).collect();
        grid.lines[2].content = Vec::new();
        grid.lines[1].start_pos = 6;
        grid.lines[2].start_pos = 12;
        grid
    }
    #[test]
    fn test_locate_out_of_range() {
        let grid = make_grid();
        assert!(grid.locate(100).is_none());
    }

    #[test]
    fn test_locate_start_of_line() {
        let grid = make_grid();
        assert_eq!(grid.locate(0), Some(Position::new(0, 0)));
        assert_eq!(grid.locate(6), Some(Position::new(1, 0)));
        assert_eq!(grid.locate(12), Some(Position::new(2, 0)));
    }

    #[test]
    fn test_locate_middle_of_line() {
        let grid = make_grid();
        assert_eq!(grid.locate(3), Some(Position::new(0, 3)));
        assert_eq!(grid.locate(9), Some(Position::new(1, 3)));
    }

    #[test]
    fn test_locate_end_of_line() {
        let grid = make_grid();
        assert_eq!(grid.locate(5), Some(Position::new(0, 5)));
        assert_eq!(grid.locate(10), Some(Position::new(1, 4)));
    }
}
