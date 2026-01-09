use std::path::{Path, PathBuf};

pub(crate) struct CsvData {
    pub(crate) path: PathBuf,
    pub(crate) delimiter: u8,
    pub(crate) headers: Vec<String>,
    pub(crate) rows: Vec<Vec<String>>,
    pub(crate) row_count: usize,
    pub(crate) col_count: usize,
}

impl CsvData {
    pub(crate) fn load(path: &Path) -> Result<Self, String> {
        let delimiter = b',';
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(true)
            .delimiter(delimiter)
            .from_path(path)
            .map_err(|e| format!("Failed to open CSV: {e}"))?;

        let headers_record = reader
            .headers()
            .map_err(|e| format!("Failed to read headers: {e}"))?
            .clone();
        let headers: Vec<String> = headers_record.iter().map(|s| s.to_string()).collect();

        let mut rows: Vec<Vec<String>> = Vec::new();
        let mut col_count = headers.len();

        for result in reader.records() {
            let record = result.map_err(|e| format!("Failed to read record: {e}"))?;
            let row: Vec<String> = record.iter().map(|s| s.to_string()).collect();
            col_count = col_count.max(row.len());
            rows.push(row);
        }

        Ok(Self {
            path: path.to_path_buf(),
            delimiter,
            row_count: rows.len(),
            col_count,
            headers,
            rows,
        })
    }
}

pub(crate) fn format_delimiter(delimiter: u8) -> String {
    match delimiter {
        b'\t' => "\\t".to_string(),
        b' ' => "(space)".to_string(),
        d if d.is_ascii_graphic() => (d as char).to_string(),
        d => format!("0x{d:02x}"),
    }
}

