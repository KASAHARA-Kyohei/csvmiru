#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ParsedCommand {
    ClearHighlights,
    Search { query: String },
    JumpRow { row_1based: usize },
    SetLeftCol { col_1based: usize },
    SetLeftColLast,
}

pub(crate) fn parse_command(command: &str) -> Result<Option<ParsedCommand>, String> {
    let command = command.trim();
    if command.is_empty() {
        return Ok(None);
    }

    if command == "nohl" {
        return Ok(Some(ParsedCommand::ClearHighlights));
    }

    if let Some(query) = command.strip_prefix('/') {
        return Ok(Some(ParsedCommand::Search {
            query: query.to_string(),
        }));
    }

    if command.chars().all(|c| c.is_ascii_digit()) {
        let row_1based: usize = command
            .parse()
            .map_err(|_| "Invalid row number".to_string())?;

        if row_1based == 0 {
            return Err("Row number must be >= 1".to_string());
        }

        return Ok(Some(ParsedCommand::JumpRow { row_1based }));
    }

    if let Some(rest) = command.strip_prefix('w') {
        let rest = rest.trim();
        if rest == "$" {
            return Ok(Some(ParsedCommand::SetLeftColLast));
        }

        if rest.chars().all(|c| c.is_ascii_digit()) {
            let col_1based: usize = rest
                .parse()
                .map_err(|_| "Invalid column number".to_string())?;
            if col_1based == 0 {
                return Err("Column number must be >= 1".to_string());
            }
            return Ok(Some(ParsedCommand::SetLeftCol { col_1based }));
        }

        return Err("Unknown :w command".to_string());
    }

    Err("Unknown command".to_string())
}

