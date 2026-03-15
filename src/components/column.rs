pub struct Column {
    pub header: String,
    pub initial_width: f32,
}

impl Column {
    pub fn new(header: impl Into<String>, initial_width: f32) -> Self {
        Self { header: header.into(), initial_width }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct SortState {
    pub column: usize,
    pub ascending: bool,
}
