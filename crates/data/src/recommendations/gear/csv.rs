pub(super) fn csv_records(csv: &str) -> Result<Vec<Vec<String>>, String> {
    let mut chars = csv.trim_start_matches('\u{feff}').chars().peekable();
    let mut records = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    #[derive(PartialEq)]
    enum Field {
        Plain,
        Quoted,
        Closed,
    }
    let mut state = Field::Plain;
    while let Some(c) = chars.next() {
        if state == Field::Quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    state = Field::Closed;
                }
            } else {
                field.push(c);
            }
            continue;
        }
        if state == Field::Closed && !matches!(c, ',' | '\r' | '\n') {
            return Err("unexpected text after quoted CSV field".into());
        }
        match c {
            '"' if field.is_empty() => state = Field::Quoted,
            '"' => return Err("quote inside unquoted CSV field".into()),
            ',' => {
                row.push(std::mem::take(&mut field));
                state = Field::Plain;
            }
            '\r' | '\n' => {
                if c == '\r' && chars.next() != Some('\n') {
                    return Err("CSV row CR must be followed by LF".into());
                }
                row.push(std::mem::take(&mut field));
                records.push(std::mem::take(&mut row));
                state = Field::Plain;
            }
            _ => field.push(c),
        }
    }
    if state == Field::Quoted {
        return Err("unterminated quoted CSV field".into());
    }
    if !row.is_empty() || !field.is_empty() || state == Field::Closed {
        row.push(field);
        records.push(row);
    }
    Ok(records)
}
