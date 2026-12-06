use crate::platform::windows::system::WorkArea;

/// The horizontal walking range and the feet baseline for the pet.
/// A window surface lets the pet walk along the top edge of a foreground window.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Surface {
    pub min_x: f32,
    pub max_x: f32,
    pub ground_y: f32,
    pub window: bool,
}

impl Surface {
    pub fn desktop(work: WorkArea, half_width: f32) -> Self {
        let min = work.left as f32 + half_width;
        let max = work.right as f32 - half_width;
        let (min, max) = if min > max {
            let center = work.center_x();
            (center, center)
        } else {
            (min, max)
        };
        Self {
            min_x: min,
            max_x: max,
            ground_y: work.bottom as f32,
            window: false,
        }
    }

    pub fn window_top(left: i32, right: i32, top: i32, half_width: f32) -> Option<Self> {
        let min = left as f32 + half_width;
        let max = right as f32 - half_width;
        if min > max {
            return None;
        }
        Some(Self {
            min_x: min,
            max_x: max,
            ground_y: top as f32,
            window: true,
        })
    }

    pub fn bounds(self) -> (f32, f32) {
        (self.min_x, self.max_x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn work() -> WorkArea {
        WorkArea {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        }
    }

    #[test]
    fn desktop_surface_insets_by_half_width() {
        let surface = Surface::desktop(work(), 80.0);
        assert_eq!(surface.bounds(), (80.0, 1840.0));
        assert_eq!(surface.ground_y, 1040.0);
        assert!(!surface.window);
    }

    #[test]
    fn narrow_window_has_no_surface() {
        assert!(Surface::window_top(0, 100, 300, 80.0).is_none());
        let surface = Surface::window_top(0, 500, 300, 80.0).unwrap();
        assert_eq!(surface.bounds(), (80.0, 420.0));
        assert_eq!(surface.ground_y, 300.0);
        assert!(surface.window);
    }
}
