use eframe::egui;

use crate::csv_data::CsvData;

pub(crate) fn show_table_view(
    ui: &mut egui::Ui,
    csv: &CsvData,
    row_cursor: usize,
    col_left: usize,
    scroll_to_row_cursor: &mut bool,
    search_query: Option<&str>,
    header_match_cols: &[usize],
    match_cols_by_row: &[Vec<usize>],
    current_match: Option<(usize, usize)>,
) {
    const ROW_NO_WIDTH: f32 = 64.0;
    const CELL_WIDTH: f32 = 160.0;

    let row_height = ui.text_style_height(&egui::TextStyle::Body) + ui.spacing().item_spacing.y;
    let total_rows = csv.rows.len();

    let item_spacing = ui.spacing().item_spacing;
    ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);

    let usable_width = (ui.available_width() - ROW_NO_WIDTH).max(CELL_WIDTH);
    let visible_cols = (usable_width / CELL_WIDTH).floor().max(1.0) as usize;
    let col_end = (col_left + visible_cols).min(csv.col_count);

    ui.horizontal(|ui| {
        ui.add_sized(
            [ROW_NO_WIDTH, row_height],
            egui::Label::new(egui::RichText::new("#").strong()).truncate(),
        );

        for col_index in col_left..col_end {
            let header = csv.headers.get(col_index).map(String::as_str).unwrap_or("");
            let is_match = search_query.is_some() && header_match_cols.contains(&col_index);
            let fill = if is_match {
                egui::Color32::from_rgb(255, 236, 153)
            } else {
                egui::Color32::TRANSPARENT
            };

            let text = if header.is_empty() {
                format!("col{}", col_index + 1)
            } else {
                header.to_string()
            };
            egui::Frame::none()
                .fill(fill)
                .inner_margin(egui::Margin::same(0.0))
                .show(ui, |ui| {
                    ui.add_sized(
                        [CELL_WIDTH, row_height],
                        egui::Label::new(egui::RichText::new(text).strong()).truncate(),
                    );
                });
        }
    });

    ui.separator();

    let mut vscroll = egui::ScrollArea::vertical().id_salt("table_v").auto_shrink([false; 2]);
    if *scroll_to_row_cursor {
        vscroll = vscroll.vertical_scroll_offset(row_cursor as f32 * row_height);
        *scroll_to_row_cursor = false;
    }

    vscroll.show_rows(ui, row_height, total_rows, |ui, row_range| {
        for row_index in row_range {
            let row = &csv.rows[row_index];
            let fill = if row_index == row_cursor {
                ui.visuals().selection.bg_fill
            } else {
                egui::Color32::TRANSPARENT
            };

            egui::Frame::none()
                .fill(fill)
                .inner_margin(egui::Margin::same(0.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [ROW_NO_WIDTH, row_height],
                            egui::Label::new((row_index + 1).to_string()).truncate(),
                        );

                        let match_cols = match_cols_by_row
                            .get(row_index)
                            .map(Vec::as_slice)
                            .unwrap_or(&[]);
                        let mut match_col_pos = match_cols.partition_point(|&c| c < col_left);
                        for col_index in col_left..col_end {
                            let is_match = match_cols
                                .get(match_col_pos)
                                .is_some_and(|m| *m == col_index);
                            if is_match {
                                match_col_pos += 1;
                            }

                            let value = row.get(col_index).map(String::as_str).unwrap_or("");
                            let fill = if is_match {
                                if current_match.is_some_and(|m| m == (row_index, col_index)) {
                                    egui::Color32::from_rgb(255, 201, 71)
                                } else {
                                    egui::Color32::from_rgb(255, 236, 153)
                                }
                            } else {
                                egui::Color32::TRANSPARENT
                            };

                            egui::Frame::none()
                                .fill(fill)
                                .inner_margin(egui::Margin::same(0.0))
                                .show(ui, |ui| {
                                    ui.add_sized(
                                        [CELL_WIDTH, row_height],
                                        egui::Label::new(value).truncate(),
                                    );
                                });
                        }
                    });
                });
        }
    });

    ui.spacing_mut().item_spacing = item_spacing;
}

