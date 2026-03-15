use crate::components::SortState;
use super::custom_column::CustomColumn;

#[derive(Default)]
pub struct TableSection {
    pub sort:         Option<SortState>,
    pub filters:      Vec<String>,
    pub custom_columns: Vec<CustomColumn>,
    pub adding_col:   bool,
    pub new_col_name: String,
}

impl TableSection {
    /// Sorted and filtered row indices.
    /// `row_values(i)` returns fixed-column string values for row i.
    /// `sort_fixed(col, a, b)` returns Ordering for fixed columns.
    pub fn visible_indices<V, S>(
        &self,
        n: usize,
        n_fixed: usize,
        row_values: V,
        sort_fixed: S,
    ) -> Vec<usize>
    where
        V: Fn(usize) -> Vec<String>,
        S: Fn(usize, usize, usize) -> std::cmp::Ordering,
    {
        let mut idx: Vec<usize> = (0..n).collect();
        if let Some(s) = self.sort {
            idx.sort_by(|&a, &b| {
                let ord = if s.column < n_fixed {
                    sort_fixed(s.column, a, b)
                } else {
                    let ci = s.column - n_fixed;
                    let va = self.custom_columns.get(ci).and_then(|c| c.values.get(a)).map(String::as_str).unwrap_or("");
                    let vb = self.custom_columns.get(ci).and_then(|c| c.values.get(b)).map(String::as_str).unwrap_or("");
                    va.cmp(vb)
                };
                if s.ascending { ord } else { ord.reverse() }
            });
        }
        idx.into_iter().filter(|&i| {
            let mut vals = row_values(i);
            for col in &self.custom_columns {
                vals.push(col.values.get(i).cloned().unwrap_or_default());
            }
            self.filters.iter().enumerate().all(|(fi, f)| {
                f.is_empty() || vals.get(fi).map(String::as_str).unwrap_or("")
                    .to_lowercase().contains(&f.to_lowercase())
            })
        }).collect()
    }

    pub fn toggle_sort(&mut self, col: usize) {
        self.sort = Some(match self.sort {
            Some(s) if s.column == col => SortState { column: col, ascending: !s.ascending },
            _ => SortState { column: col, ascending: true },
        });
    }
}
