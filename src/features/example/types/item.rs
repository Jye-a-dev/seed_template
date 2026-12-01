use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExampleItem {
    pub id: u64,
    pub title: String,
    pub note: String,
    pub completed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemFilter {
    All,
    Active,
    Completed,
}

impl ItemFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Tất cả",
            Self::Active => "Đang làm",
            Self::Completed => "Hoàn thành",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExampleStats {
    pub total: usize,
    pub active: usize,
    pub completed: usize,
}
