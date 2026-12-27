//! The terminal UI.

mod app;
mod fields;
mod form;
mod help;
mod sheet;
mod text;

#[cfg(test)]
mod test_support;

use crate::db::Db;
use anyhow::Result;
use app::App;
use chrono::NaiveDate;
pub(super) use jluszcz_finance_utils::tui::centered;
use jluszcz_finance_utils::tui::cursor;
use ratatui::style::{Color, Style};
use ratatui::text::Span;

/// A figure below zero, in MisterManager's red.
const NEGATIVE: Color = Color::Rgb(178, 34, 34);

/// `text` in red when the figure it shows is below zero. Nothing is green: a
/// figure on the ordinary side of zero takes no color, as in MisterManager.
fn signed(text: String, negative: bool) -> Span<'static> {
    if negative {
        Span::styled(text, Style::new().fg(NEGATIVE))
    } else {
        Span::raw(text)
    }
}

/// Runs the screens until the user quits, then hands the database back so
/// the quit path can read what this run wrote.
pub fn run(db: Db, today: NaiveDate) -> Result<Db> {
    Ok(jluszcz_finance_utils::tui::app::run(App::new(db, today)?)?.into_db())
}
