use crate::Value::{self, Bool, List, Num, Text};

pub(super) fn sort(mut rows: Vec<Value>, column: i64) -> Result<Value, String> {
    let index = usize::try_from(column).map_err(|_| "Expected a column index")?;
    let key = |row: &Value| match row {
        List(cells) => match cells.get(index) {
            Some(Num(n)) => Some((0, *n, Vec::new())),
            Some(Bool(b)) => Some((1, i64::from(*b), Vec::new())),
            Some(Text(text)) => Some((2, 0, text.to_lowercase().encode_utf16().collect())),
            _ => None,
        },
        _ => None,
    };
    if rows.iter().any(|row| key(row).is_none()) {
        return Err("Expected scalar cells at the selected column".into());
    }
    rows.sort_by_cached_key(key);
    Ok(List(rows))
}

pub(super) fn filter(rows: Vec<Value>, search: &str) -> Result<Value, String> {
    let term = search.trim().to_lowercase();
    let mut result = Vec::new();
    for row in rows {
        let List(cells) = &row else {
            return Err("Expected a list of rows".into());
        };
        let mut matched = term.is_empty();
        for cell in cells {
            matched |= cell.text()?.to_lowercase().contains(&term);
        }
        if matched {
            result.push(row)
        }
    }
    Ok(List(result))
}

#[test]
fn sort_and_search_cells() {
    let a = List(vec![Text("South".into()), Num(2)]);
    let b = List(vec![Text("North".into()), Num(10)]);
    let rows = vec![b.clone(), a.clone()];
    assert_eq!(sort(rows.clone(), 1).unwrap(), List(vec![a.clone(), b]));
    assert_eq!(filter(rows.clone(), " SOUTH ").unwrap(), List(vec![a]));
    assert!(sort(rows, 2).is_err());
}
