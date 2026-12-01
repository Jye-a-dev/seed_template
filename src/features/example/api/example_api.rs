use crate::config::env::APP_ENV;
use crate::features::example::types::item::ExampleItem;

const INITIAL_ITEMS_JSON: &str = r#"[
  {
    "id": 1,
    "title": "Khởi tạo kiến trúc Seed Elm-like",
    "note": "Tách biệt Model, Msg, update và view theo mô hình Feature-Based Hybrid.",
    "completed": true
  },
  {
    "id": 2,
    "title": "Tích hợp Tailwind CSS v4 với Trunk",
    "note": "Biên dịch CSS bằng @tailwindcss/cli không cần tailwind.config.js.",
    "completed": true
  },
  {
    "id": 3,
    "title": "Kiểm thử validation với crate validator",
    "note": "Thử nhập tiêu đề ngắn hơn 3 ký tự để xem thông báo lỗi tức thì.",
    "completed": false
  }
]"#;

pub fn items_endpoint() -> String {
    format!("{}/items", APP_ENV.api_base_url.trim_end_matches('/'))
}

pub fn load_initial_items() -> Vec<ExampleItem> {
    serde_json::from_str(INITIAL_ITEMS_JSON).unwrap_or_default()
}
