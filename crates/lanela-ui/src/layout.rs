//! Layout helpers: boxes and flex-like arrangement.

use lanela_math::{Vec2, Rect};

/// How children are laid out inside a container.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LayoutDirection {
    #[default]
    LeftToRight,
    TopToBottom,
}

/// Distribution of extra space along the main axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Justify {
    #[default]
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
}

/// Alignment along the cross axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
    Stretch,
}

/// Layout hints for a widget.
#[derive(Clone, Copy, Debug, Default)]
pub struct Layout {
    pub direction: LayoutDirection,
    pub justify: Justify,
    pub align: Align,
    /// Spacing between children along the main axis.
    pub gap: f32,
    /// Padding inside the container.
    pub padding: f32,
    /// Preferred size; `None` means "fit to content" or "fill available".
    pub preferred_width: Option<f32>,
    pub preferred_height: Option<f32>,
}

impl Layout {
    pub fn horizontal() -> Self {
        Self { direction: LayoutDirection::LeftToRight, ..Default::default() }
    }

    pub fn vertical() -> Self {
        Self { direction: LayoutDirection::TopToBottom, ..Default::default() }
    }

    pub fn with_gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn with_padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }
}

/// Computes child rects inside a container rect using a simple box layout.
pub fn layout_children(
    container: Rect,
    children: &[(Rect, Layout)],
) -> Vec<Rect> {
    let mut out = Vec::with_capacity(children.len());
    let mut cursor = container.min;
    let mut max_cross: f32 = 0.0;

    for (child, layout) in children {
        let size = match layout.direction {
            LayoutDirection::LeftToRight => {
                let w = child.width().max(layout.preferred_width.unwrap_or(child.width()));
                let h = container.height() - 2.0 * layout.padding;
                let h = h.max(child.height());
                Vec2::new(w, h)
            }
            LayoutDirection::TopToBottom => {
                let w = container.width() - 2.0 * layout.padding;
                let h = child.height().max(layout.preferred_height.unwrap_or(child.height()));
                Vec2::new(w, h)
            }
        };

        let pos = match layout.direction {
            LayoutDirection::LeftToRight => {
                let p = cursor;
                cursor.x += size.x + layout.gap;
                p
            }
            LayoutDirection::TopToBottom => {
                let p = cursor;
                cursor.y += size.y + layout.gap;
                p
            }
        };

        max_cross = max_cross.max(pos.y + size.y);
        out.push(Rect::from_pos_size(pos, size));
    }

    // Second pass: justify / align
    let _ = max_cross;
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use lanela_math::Vec2;

    #[test]
    fn horizontal_layout_spaces_children() {
        let container = Rect::from_x_y_w_h(0.0, 0.0, 100.0, 40.0);
        let children = vec![
            (Rect::from_x_y_w_h(0.0, 0.0, 20.0, 20.0), Layout::horizontal()),
            (Rect::from_x_y_w_h(0.0, 0.0, 30.0, 20.0), Layout::horizontal()),
        ];
        let rects = layout_children(container, &children);
        assert_eq!(rects.len(), 2);
        assert!(rects[0].min.x < rects[1].min.x);
    }
}
