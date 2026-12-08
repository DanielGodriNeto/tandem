//! Tiling: two to four tabs shown side by side inside the content area.
//! Pure layout and bookkeeping; `tabs.rs` decides which engine views to show.

use crate::engine::Bounds;

pub const MIN_TILES: usize = 2;
pub const MAX_TILES: usize = 4;
/// Space between two tiles, in logical pixels.
const GAP: f64 = 4.0;

/// Where each of `count` tiles goes: 2 and 3 are columns, 4 is a 2x2 grid.
/// Any other count returns the whole area once.
pub fn layout(area: Bounds, count: usize) -> Vec<Bounds> {
    let (cols, rows) = match count {
        2 => (2, 1),
        3 => (3, 1),
        4 => (2, 2),
        _ => return vec![area],
    };
    let width = (area.width - GAP * (cols - 1) as f64) / cols as f64;
    let height = (area.height - GAP * (rows - 1) as f64) / rows as f64;
    (0..count)
        .map(|i| Bounds {
            x: area.x + (i % cols) as f64 * (width + GAP),
            y: area.y + (i / cols) as f64 * (height + GAP),
            width: width.max(1.0),
            height: height.max(0.0),
        })
        .collect()
}

/// The tab ids tiled together, in screen order (left to right, top to bottom).
#[derive(Default)]
pub struct Tile(Vec<u32>);

impl Tile {
    /// Replaces the set. False (and no change) unless 2 to 4 distinct ids.
    pub fn set(&mut self, ids: &[u32]) -> bool {
        let distinct = ids.iter().enumerate().all(|(i, id)| !ids[..i].contains(id));
        if !(MIN_TILES..=MAX_TILES).contains(&ids.len()) || !distinct {
            return false;
        }
        self.0 = ids.to_vec();
        true
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn contains(&self, id: u32) -> bool {
        self.0.contains(&id)
    }

    /// Drops `id`; a set left with fewer than two tabs is dissolved.
    pub fn remove(&mut self, id: u32) {
        self.0.retain(|x| *x != id);
        if self.0.len() < MIN_TILES {
            self.0.clear();
        }
    }

    pub fn ids(&self) -> &[u32] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Bounds = Bounds { x: 10.0, y: 20.0, width: 204.0, height: 104.0 };

    #[test]
    fn two_tiles_are_columns_with_a_gap() {
        let l = layout(AREA, 2);
        assert_eq!(l.len(), 2);
        assert_eq!((l[0].x, l[0].width, l[0].height), (10.0, 100.0, 104.0));
        assert_eq!((l[1].x, l[1].width), (114.0, 100.0));
        assert_eq!(l[1].x + l[1].width, AREA.x + AREA.width);
    }

    #[test]
    fn four_tiles_make_a_grid_that_fills_the_area() {
        let l = layout(AREA, 4);
        assert_eq!((l[0].x, l[0].y), (10.0, 20.0));
        assert_eq!((l[1].x, l[1].y), (114.0, 20.0));
        assert_eq!((l[2].x, l[2].y), (10.0, 124.0 - 50.0));
        assert_eq!(l[3].y + l[3].height, AREA.y + AREA.height);
        assert_eq!(l[3].x + l[3].width, AREA.x + AREA.width);
    }

    #[test]
    fn three_tiles_are_equal_columns() {
        let l = layout(AREA, 3);
        assert!(l.iter().all(|b| (b.width - (204.0 - 8.0) / 3.0).abs() < 1e-9));
    }

    #[test]
    fn other_counts_give_the_whole_area() {
        assert_eq!(layout(AREA, 1), vec![AREA]);
        assert_eq!(layout(AREA, 5), vec![AREA]);
    }

    #[test]
    fn a_held_layout_keeps_zero_height() {
        let held = Bounds { height: 0.0, ..AREA };
        assert!(layout(held, 4).iter().all(|b| b.height == 0.0));
    }

    #[test]
    fn a_set_needs_two_to_four_distinct_tabs() {
        let mut t = Tile::default();
        assert!(!t.set(&[1]));
        assert!(!t.set(&[1, 1]));
        assert!(!t.set(&[1, 2, 3, 4, 5]));
        assert!(t.ids().is_empty());
        assert!(t.set(&[3, 1]));
        assert_eq!(t.ids(), &[3, 1]);
        assert!(t.contains(1) && !t.contains(2));
    }

    #[test]
    fn losing_a_tab_below_two_dissolves_the_set() {
        let mut t = Tile::default();
        t.set(&[1, 2, 3]);
        t.remove(2);
        assert_eq!(t.ids(), &[1, 3]);
        t.remove(1);
        assert!(t.ids().is_empty());
    }
}
