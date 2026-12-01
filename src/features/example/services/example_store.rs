use seed::prelude::*;

use crate::features::example::api::example_api::load_initial_items;
use crate::features::example::schemas::item_schema::{validate_create_item, CreateItemInput};
use crate::features::example::types::item::{ExampleItem, ExampleStats, ItemFilter};

#[derive(Debug, Clone)]
pub struct ExampleModel {
    pub items: Vec<ExampleItem>,
    pub title_draft: String,
    pub note_draft: String,
    pub filter: ItemFilter,
    pub validation_errors: Vec<String>,
    pub counter: i32,
    pub status_message: String,
    next_id: u64,
}

#[derive(Debug, Clone)]
pub enum ExampleMsg {
    TitleChanged(String),
    NoteChanged(String),
    SubmitItem,
    ToggleItem(u64),
    DeleteItem(u64),
    SetFilter(ItemFilter),
    ClearCompleted,
    IncrementCounter,
    DecrementCounter,
    ResetCounter,
}

impl ExampleModel {
    pub fn init(_url: Url, _orders: &mut impl Orders<ExampleMsg>) -> Self {
        let items = load_initial_items();
        let next_id = items.iter().map(|item| item.id).max().unwrap_or(0) + 1;

        Self {
            items,
            title_draft: String::new(),
            note_draft: String::new(),
            filter: ItemFilter::All,
            validation_errors: Vec::new(),
            counter: 0,
            status_message: "Sẵn sàng nhận thao tác từ người dùng.".to_string(),
            next_id,
        }
    }

    pub fn filtered_items(&self) -> Vec<&ExampleItem> {
        self.items
            .iter()
            .filter(|item| match self.filter {
                ItemFilter::All => true,
                ItemFilter::Active => !item.completed,
                ItemFilter::Completed => item.completed,
            })
            .collect()
    }

    pub fn stats(&self) -> ExampleStats {
        let total = self.items.len();
        let completed = self.items.iter().filter(|item| item.completed).count();
        ExampleStats {
            total,
            active: total.saturating_sub(completed),
            completed,
        }
    }
}

pub fn update_example(
    msg: ExampleMsg,
    model: &mut ExampleModel,
    _orders: &mut impl Orders<ExampleMsg>,
) {
    match msg {
        ExampleMsg::TitleChanged(value) => {
            model.title_draft = value;
            if !model.validation_errors.is_empty() {
                model.validation_errors.clear();
            }
        }
        ExampleMsg::NoteChanged(value) => {
            model.note_draft = value;
            if !model.validation_errors.is_empty() {
                model.validation_errors.clear();
            }
        }
        ExampleMsg::SubmitItem => {
            let input = CreateItemInput {
                title: model.title_draft.trim().to_string(),
                note: model.note_draft.trim().to_string(),
            };

            match validate_create_item(&input) {
                Ok(()) => {
                    let id = model.next_id;
                    model.next_id += 1;
                    model.items.insert(
                        0,
                        ExampleItem {
                            id,
                            title: input.title,
                            note: input.note,
                            completed: false,
                        },
                    );
                    model.title_draft.clear();
                    model.note_draft.clear();
                    model.validation_errors.clear();
                    model.status_message = format!("Đã thêm công việc #{id} thành công.");
                }
                Err(errors) => {
                    model.validation_errors = errors;
                    model.status_message = "Vui lòng kiểm tra lại dữ liệu nhập.".to_string();
                }
            }
        }
        ExampleMsg::ToggleItem(id) => {
            if let Some(item) = model.items.iter_mut().find(|item| item.id == id) {
                item.completed = !item.completed;
                model.status_message = if item.completed {
                    format!("Đã đánh dấu hoàn thành: \"{}\".", item.title)
                } else {
                    format!("Đã mở lại công việc: \"{}\".", item.title)
                };
            }
        }
        ExampleMsg::DeleteItem(id) => {
            let before = model.items.len();
            model.items.retain(|item| item.id != id);
            if model.items.len() < before {
                model.status_message = format!("Đã xóa công việc #{id}.");
            }
        }
        ExampleMsg::SetFilter(filter) => {
            model.filter = filter;
            model.status_message = format!("Đang lọc danh sách: {}.", filter.label());
        }
        ExampleMsg::ClearCompleted => {
            let before = model.items.len();
            model.items.retain(|item| !item.completed);
            let removed = before.saturating_sub(model.items.len());
            model.status_message = format!("Đã dọn dẹp {removed} mục đã hoàn thành.");
        }
        ExampleMsg::IncrementCounter => {
            model.counter += 1;
            model.status_message = format!("Bộ đếm tăng lên {}.", model.counter);
        }
        ExampleMsg::DecrementCounter => {
            model.counter -= 1;
            model.status_message = format!("Bộ đếm giảm xuống {}.", model.counter);
        }
        ExampleMsg::ResetCounter => {
            model.counter = 0;
            model.status_message = "Đã đặt lại bộ đếm về 0.".to_string();
        }
    }
}
