use eframe::egui;
use std::path::{Path, PathBuf};

use crate::commands::{parse_command, ParsedCommand};
use crate::csv_data::{format_delimiter, CsvData};
use crate::view::show_table_view;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Normal,
    Command,
}

pub(crate) struct CsvmiruApp {
    csv: Option<CsvData>,
    error_message: Option<String>,
    warning_message: Option<String>,
    row_cursor: usize,
    col_left: usize,
    awaiting_second_g: bool,
    scroll_to_row_cursor: bool,
    mode: Mode,
    command_buffer: String,
    command_error: Option<String>,
    request_command_focus: bool,
    search_query: Option<String>,
    header_match_cols: Vec<usize>,
    matches: Vec<(usize, usize)>,
    match_cols_by_row: Vec<Vec<usize>>,
    match_index: Option<usize>,
}

impl CsvmiruApp {
    pub(crate) fn new(path_arg: Option<PathBuf>, warning_message: Option<String>) -> Self {
        let mut app = Self {
            csv: None,
            error_message: None,
            warning_message,
            row_cursor: 0,
            col_left: 0,
            awaiting_second_g: false,
            scroll_to_row_cursor: false,
            mode: Mode::Normal,
            command_buffer: String::new(),
            command_error: None,
            request_command_focus: false,
            search_query: None,
            header_match_cols: Vec::new(),
            matches: Vec::new(),
            match_cols_by_row: Vec::new(),
            match_index: None,
        };

        if let Some(path) = path_arg {
            app.load_csv(&path);
        }

        app
    }

    fn load_csv(&mut self, path: &Path) {
        match CsvData::load(path) {
            Ok(csv) => {
                self.csv = Some(csv);
                self.error_message = None;
                self.command_error = None;
                self.clear_search();
                self.row_cursor = 0;
                self.col_left = 0;
                self.awaiting_second_g = false;
                self.scroll_to_row_cursor = true;
            }
            Err(err) => {
                self.csv = None;
                let mut message = err;
                if message.to_lowercase().contains("utf-8") {
                    message.push_str("\n\nヒント: csvmiru は現在 UTF-8 のみ対応です。Shift_JIS/CP932 等の場合は UTF-8 に変換して再度開いてください。\n");
                }
                self.error_message = Some(message);
            }
        }
    }

    fn clamp_view_state(&mut self) {
        let Some(csv) = &self.csv else {
            self.row_cursor = 0;
            self.col_left = 0;
            self.awaiting_second_g = false;
            return;
        };

        if csv.row_count == 0 {
            self.row_cursor = 0;
        } else {
            self.row_cursor = self.row_cursor.min(csv.row_count - 1);
        }

        if csv.col_count == 0 {
            self.col_left = 0;
        } else {
            self.col_left = self.col_left.min(csv.col_count - 1);
        }
    }

    fn handle_normal_keys(&mut self, ctx: &egui::Context) {
        if self.mode != Mode::Normal {
            return;
        }
        if ctx.wants_keyboard_input() {
            return;
        }
        let Some(csv) = &self.csv else {
            return;
        };

        let events = ctx.input(|i| i.events.clone());
        for event in events {
            let egui::Event::Text(text) = event else {
                continue;
            };

            let mut chars = text.chars().peekable();
            while let Some(ch) = chars.next() {
                match ch {
                    'j' => {
                        if csv.row_count > 0 {
                            self.row_cursor = (self.row_cursor + 1).min(csv.row_count - 1);
                            self.scroll_to_row_cursor = true;
                        }
                        self.match_index = None;
                        self.awaiting_second_g = false;
                    }
                    'k' => {
                        self.row_cursor = self.row_cursor.saturating_sub(1);
                        self.scroll_to_row_cursor = true;
                        self.match_index = None;
                        self.awaiting_second_g = false;
                    }
                    'h' => {
                        self.col_left = self.col_left.saturating_sub(1);
                        self.match_index = None;
                        self.awaiting_second_g = false;
                    }
                    'l' => {
                        if csv.col_count > 0 {
                            self.col_left = (self.col_left + 1).min(csv.col_count - 1);
                        }
                        self.match_index = None;
                        self.awaiting_second_g = false;
                    }
                    'g' => {
                        if self.awaiting_second_g {
                            self.row_cursor = 0;
                            self.scroll_to_row_cursor = true;
                            self.match_index = None;
                            self.awaiting_second_g = false;
                        } else {
                            self.awaiting_second_g = true;
                        }
                    }
                    'G' => {
                        if csv.row_count > 0 {
                            self.row_cursor = csv.row_count - 1;
                            self.scroll_to_row_cursor = true;
                        }
                        self.match_index = None;
                        self.awaiting_second_g = false;
                    }
                    '0' => {
                        self.col_left = 0;
                        self.match_index = None;
                        self.awaiting_second_g = false;
                    }
                    '$' => {
                        if csv.col_count > 0 {
                            self.col_left = csv.col_count - 1;
                        }
                        self.match_index = None;
                        self.awaiting_second_g = false;
                    }
                    'n' => {
                        self.jump_to_next_match();
                        return;
                    }
                    'N' => {
                        self.jump_to_prev_match();
                        return;
                    }
                    ':' => {
                        self.mode = Mode::Command;
                        self.command_buffer.clear();
                        self.command_error = None;
                        self.request_command_focus = true;
                        self.awaiting_second_g = false;

                        self.command_buffer.extend(chars);
                        return;
                    }
                    _ => {
                        self.awaiting_second_g = false;
                    }
                }
            }
        }

        self.clamp_view_state();
    }

    fn clear_search(&mut self) {
        self.search_query = None;
        self.header_match_cols.clear();
        self.matches.clear();
        self.match_cols_by_row.clear();
        self.match_index = None;
    }

    fn set_search_query(&mut self, query: String) {
        let Some(csv) = &self.csv else {
            self.clear_search();
            return;
        };
        let query = query.trim().to_string();
        if query.is_empty() {
            self.clear_search();
            return;
        }

        let query_lower = query.to_lowercase();

        self.search_query = Some(query);
        self.header_match_cols.clear();
        self.matches.clear();
        self.match_cols_by_row = vec![Vec::new(); csv.row_count];
        self.match_index = None;

        for (col_index, header) in csv.headers.iter().enumerate() {
            if header.to_lowercase().contains(&query_lower) {
                self.header_match_cols.push(col_index);
            }
        }

        for (row_index, row) in csv.rows.iter().enumerate() {
            for (col_index, value) in row.iter().enumerate() {
                if value.to_lowercase().contains(&query_lower) {
                    self.matches.push((row_index, col_index));
                    self.match_cols_by_row[row_index].push(col_index);
                }
            }
        }
    }

    fn current_match(&self) -> Option<(usize, usize)> {
        let index = self.match_index?;
        self.matches.get(index).copied()
    }

    fn jump_to_next_match(&mut self) {
        if self.search_query.is_none() || self.matches.is_empty() {
            return;
        }

        let current_pos = (self.row_cursor, self.col_left);
        let next = self
            .matches
            .iter()
            .enumerate()
            .find(|(_, (r, c))| (*r, *c) > current_pos)
            .map(|(i, _)| i)
            .unwrap_or(0);

        self.match_index = Some(next);
        let (row, col) = self.matches[next];
        self.row_cursor = row;
        self.col_left = col;
        self.scroll_to_row_cursor = true;
        self.awaiting_second_g = false;
        self.clamp_view_state();
    }

    fn jump_to_prev_match(&mut self) {
        if self.search_query.is_none() || self.matches.is_empty() {
            return;
        }

        let current_pos = (self.row_cursor, self.col_left);
        let prev = self
            .matches
            .iter()
            .enumerate()
            .rev()
            .find(|(_, (r, c))| (*r, *c) < current_pos)
            .map(|(i, _)| i)
            .unwrap_or(self.matches.len() - 1);

        self.match_index = Some(prev);
        let (row, col) = self.matches[prev];
        self.row_cursor = row;
        self.col_left = col;
        self.scroll_to_row_cursor = true;
        self.awaiting_second_g = false;
        self.clamp_view_state();
    }

    fn execute_command(&mut self) {
        let Some(csv) = &self.csv else {
            self.command_error = Some("No CSV is loaded".to_string());
            self.request_command_focus = true;
            return;
        };

        let parsed = match parse_command(&self.command_buffer) {
            Ok(v) => v,
            Err(err) => {
                self.command_error = Some(err);
                self.request_command_focus = true;
                return;
            }
        };

        let Some(command) = parsed else {
            self.mode = Mode::Normal;
            return;
        };

        match command {
            ParsedCommand::ClearHighlights => {
                self.clear_search();
            }
            ParsedCommand::Search { query } => {
                self.set_search_query(query);
            }
            ParsedCommand::JumpRow { row_1based } => {
                if csv.row_count == 0 {
                    self.command_error = Some("CSV has no rows".to_string());
                    self.request_command_focus = true;
                    return;
                }
                self.row_cursor = (row_1based - 1).min(csv.row_count - 1);
                self.scroll_to_row_cursor = true;
                self.match_index = None;
            }
            ParsedCommand::SetLeftColLast => {
                if csv.col_count == 0 {
                    self.command_error = Some("CSV has no columns".to_string());
                    self.request_command_focus = true;
                    return;
                }
                self.col_left = csv.col_count - 1;
                self.match_index = None;
            }
            ParsedCommand::SetLeftCol { col_1based } => {
                if csv.col_count == 0 {
                    self.command_error = Some("CSV has no columns".to_string());
                    self.request_command_focus = true;
                    return;
                }
                self.col_left = (col_1based - 1).min(csv.col_count - 1);
                self.match_index = None;
            }
        }

        self.command_error = None;
        self.command_buffer.clear();
        self.mode = Mode::Normal;
        self.clamp_view_state();
    }
}

impl eframe::App for CsvmiruApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.clamp_view_state();
        self.handle_normal_keys(ctx);

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            if self.mode == Mode::Command {
                ui.horizontal(|ui| {
                    ui.label(":");
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut self.command_buffer)
                            .desired_width(f32::INFINITY),
                    );
                    if self.request_command_focus {
                        response.request_focus();
                        self.request_command_focus = false;
                    }

                    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                        self.mode = Mode::Normal;
                        self.command_buffer.clear();
                        self.command_error = None;
                        self.awaiting_second_g = false;
                    }

                    if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        self.execute_command();
                    }
                });

                if let Some(msg) = &self.command_error {
                    ui.colored_label(egui::Color32::RED, msg);
                }

                ui.separator();
            }

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;

                if let Some(csv) = &self.csv {
                    let row = if csv.row_count == 0 {
                        0
                    } else {
                        self.row_cursor + 1
                    };
                    let col = if csv.col_count == 0 { 0 } else { self.col_left + 1 };

                    let mode_label = match self.mode {
                        Mode::Normal => "NORMAL",
                        Mode::Command => "COMMAND",
                    };

                    let match_label = if self.search_query.is_some() {
                        if self.matches.is_empty() {
                            "  match 0/0".to_string()
                        } else {
                            let cur = self.match_index.map(|i| i + 1).unwrap_or(0);
                            format!("  match {cur}/{}", self.matches.len())
                        }
                    } else {
                        String::new()
                    };

                    ui.label(format!(
                        "{mode_label}  row {row}/{}  col {col}/{}{}  sep {}",
                        csv.row_count,
                        csv.col_count,
                        match_label,
                        format_delimiter(csv.delimiter)
                    ));
                } else {
                    ui.label("no file");
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(msg) = &self.warning_message {
                ui.colored_label(egui::Color32::YELLOW, msg);
            }

            ui.horizontal(|ui| {
                if ui.button("Open CSV...").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("CSV", &["csv"])
                        .pick_file()
                    {
                        self.load_csv(&path);
                    }
                }

                if let Some(csv) = &self.csv {
                    ui.label(csv.path.display().to_string());
                } else {
                    ui.label("(no file)");
                }
            });

            if let Some(err) = &self.error_message {
                ui.colored_label(egui::Color32::RED, err);
            }

            if let Some(csv) = &self.csv {
                ui.separator();
                let current_match = self.current_match();
                show_table_view(
                    ui,
                    csv,
                    self.row_cursor,
                    self.col_left,
                    &mut self.scroll_to_row_cursor,
                    self.search_query.as_deref(),
                    &self.header_match_cols,
                    &self.match_cols_by_row,
                    current_match,
                );
            } else {
                ui.label("Open a CSV via CLI arg or the 'Open CSV...' button.");
            }
        });
    }
}

