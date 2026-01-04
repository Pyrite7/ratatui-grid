pub use ratatui;
pub use grid;


use grid::Grid;
use ratatui::{buffer::Cell, layout::Size, widgets::Widget};





/// A simple widget that visualizes a given Grid.
#[derive(Debug, Clone)]
pub struct GridWidget<'a, T> {
    pub grid: &'a Grid<T>,
    pub cell_size: Size,
    pub draw_cell: fn(&T, &mut Cell),
}



impl<'a, T> Widget for GridWidget<'a, T> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
        where
            Self: Sized {
        for pos in area.positions() {
            let grid_x = (pos.x - area.x) / self.cell_size.width;
            let grid_y = (pos.y - area.y) / self.cell_size.height;
            if let (Some(t), Some(c)) = (self.grid.get(grid_y, grid_x), buf.cell_mut(pos)) {
                (self.draw_cell)(t, c);
            }
        }
    }
}


/// Extension trait which enables creating widgets from grids conveniently with a trait method.
pub trait GridExt<T> {
    /// Create a widget from this grid with a specified cell size.
    fn widget_with_cell_size(&self, cell_size: Size, draw_cell: fn(&T, &mut Cell)) -> GridWidget<T>;
    
    /// Create a widget from this grid. Uses the default cell size, which is two columns wide and one row tall.
    fn widget(&self, draw_cell: fn(&T, &mut Cell)) -> GridWidget<T> {
        self.widget_with_cell_size(Size::new(2, 1), draw_cell)
    }
}

impl<T> GridExt<T> for Grid<T> {
    fn widget_with_cell_size(&self, cell_size: Size, draw_cell: fn(&T, &mut Cell)) -> GridWidget<T> {
        GridWidget { grid: self, cell_size, draw_cell }
    }
}
