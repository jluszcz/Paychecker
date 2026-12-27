//! The Fields screen: every field in `position` order.

use super::cursor::{Cursor, Scroll, Selection, Viewport, viewport_offset};
use crate::db::Field;
use jluszcz_finance_utils::impl_scroll;
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::Span;
use ratatui::widgets::{Row, Table, TableState};

#[derive(Debug, Default)]
pub(super) struct FieldsView {
    pub(super) cursor: Cursor,
    pub(super) rows: Vec<Field>,
}

impl_scroll!(FieldsView, rows);

impl FieldsView {
    pub(super) fn new(rows: Vec<Field>) -> Self {
        Self {
            cursor: Cursor::new(),
            rows,
        }
    }

    pub(super) fn load(&mut self, rows: Vec<Field>) {
        self.rows = rows;
        self.cursor.clamp(self.rows.len());
    }

    pub(super) fn selected(&self) -> Option<&Field> {
        self.rows.get(self.cursor.index())
    }
}

/// Archived fields are dimmed here and nowhere else: this is the one screen
/// whose subject is whether a field is in use.
///
/// Returns the [`Viewport`] it drew, which `App` records on the view.
pub(super) fn render(frame: &mut Frame, area: Rect, view: &FieldsView) -> Viewport {
    let name_w = view
        .rows
        .iter()
        .map(|f| Span::raw(f.name.as_str()).width())
        .max()
        .unwrap_or(0)
        .max("Name".len());
    let rows = view.rows.iter().map(|f| {
        let tag = if f.archived { "archived" } else { "" };
        let row = Row::new([f.name.clone(), f.kind.label().to_string(), tag.to_string()]);
        if f.archived {
            row.style(Style::new().add_modifier(Modifier::DIM))
        } else {
            row
        }
    });
    let table = Table::new(
        rows,
        [
            Constraint::Length(name_w as u16),
            Constraint::Length("Deduction".len() as u16),
            Constraint::Min(0),
        ],
    )
    .column_spacing(3)
    .header(Row::new(["Name", "Kind", ""]).style(Style::new().add_modifier(Modifier::BOLD)))
    .row_highlight_style(Style::new().add_modifier(Modifier::REVERSED));

    let selected = view.selected_index();
    let height = usize::from(area.height).saturating_sub(1);
    let offset = viewport_offset(
        view.cursor.offset(),
        Selection {
            context: view.context_row(),
            selected,
            tail: view.tail_row(),
        },
        view.rows.len(),
        height,
    );
    let mut state = TableState::default().with_offset(offset);
    if !view.rows.is_empty() {
        state.select(Some(selected));
    }
    frame.render_stateful_widget(table, area, &mut state);
    Viewport { height, offset }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::tui::test_support::{buffer_text, draw_buffer};

    fn draw_view(view: &FieldsView, height: u16) -> ratatui::buffer::Buffer {
        draw_buffer(60, height, |f| {
            let area = f.area();
            render(f, area, view);
        })
    }

    #[test]
    fn each_field_shows_its_name_and_kind_under_bold_headings() {
        let view = FieldsView::new(db::open_in_memory().unwrap().fields().unwrap());
        let buffer = draw_view(&view, 12);
        let text = buffer_text(&buffer);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], format!("{:<15}   Kind", "Name"));
        assert_eq!(lines[1], format!("{:<15}   Income", "Salary"));
        assert_eq!(lines[2], format!("{:<15}   Deduction", "Federal Tax"));
        assert!(buffer[(0, 0)].modifier.contains(Modifier::BOLD));
        assert!(!buffer[(0, 1)].modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn a_name_in_double_width_characters_is_not_cut_off() {
        let name = "年".repeat(10);
        let db = db::open_in_memory().unwrap();
        db.insert_field(&name, db::Kind::Income).unwrap();
        let buffer = draw_view(&FieldsView::new(db.fields().unwrap()), 12);
        let shown = (0..60).filter(|&x| buffer[(x, 11)].symbol() == "年");
        assert_eq!(shown.count(), 10);
    }

    #[test]
    fn the_selected_field_is_reversed_across_the_whole_row() {
        let mut view = FieldsView::new(db::open_in_memory().unwrap().fields().unwrap());
        view.cursor.select(1);
        let buffer = draw_view(&view, 12);
        for x in [0, 59] {
            assert!(!buffer[(x, 1)].modifier.contains(Modifier::REVERSED));
            assert!(buffer[(x, 2)].modifier.contains(Modifier::REVERSED));
        }
    }

    #[test]
    fn a_list_taller_than_the_screen_scrolls_to_the_selection_under_its_header() {
        let mut view = FieldsView::new(db::open_in_memory().unwrap().fields().unwrap());
        view.cursor.select(9);
        let text = buffer_text(&draw_view(&view, 5));
        assert!(text.starts_with("Name"), "{text}");
        assert!(text.contains("401K (Roth)"), "{text}");
        assert!(!text.contains("Salary"), "{text}");
    }

    #[test]
    fn archived_fields_are_tagged_and_dimmed_here() {
        let db = db::open_in_memory().unwrap();
        db.set_archived(db.field_id("HSA"), true).unwrap();
        let buffer = draw_view(&FieldsView::new(db.fields().unwrap()), 12);
        let text = buffer_text(&buffer);
        let row = text.lines().position(|l| l.contains("HSA")).unwrap();
        assert!(
            text.lines()
                .nth(row)
                .unwrap()
                .ends_with("Deduction   archived")
        );
        assert!(buffer[(0, row as u16)].modifier.contains(Modifier::DIM));
        assert!(!buffer[(0, 2)].modifier.contains(Modifier::DIM));
    }
}
