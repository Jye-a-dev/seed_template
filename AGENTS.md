# Quy chuẩn phát triển `seed_template`

## 1. Tech Stack & Kiến trúc Elm-like (Seed + Rust Wasm)

- **Framework**: Seed (Rust WebAssembly) theo mô hình Elm (`init` -> `Model`, `update(msg, model, orders)`, `view(model) -> Node<Msg>`).
- **Bundler & Styling**: Trunk biên dịch `wasm32-unknown-unknown`; Tailwind CSS v4 (`@import "tailwindcss";` trong `src/styles/global.css`, KHÔNG tạo `tailwind.config.js`).
- **Validation & Serialization**: `validator` (`#[derive(Validate)]`) cho form/payload, `serde` + `serde_json` cho dữ liệu.

## 2. Cấu trúc Thin Entry + Feature-Based Hybrid (`crate::*`)

- `src/lib.rs` giữ thật mỏng: chỉ khai báo modules và khởi chạy `App::start("app", init, update, view)`.
- Mọi logic nghiệp vụ PHẢI đặt trong `src/features/<ten_feature>/` với 5 phân lớp chuẩn:
  - `types/`: Định nghĩa kiểu dữ liệu, enum trạng thái, filter.
  - `schemas/`: Struct input gắn `#[derive(Validate)]` để kiểm tra dữ liệu.
  - `services/`: State store, hàm xử lý nghiệp vụ thuần (pure Rust).
  - `api/`: Tầng gọi/giả lập API và ánh xạ DTO.
  - `components/`: Các view function Seed dùng macro `div!`, `button!`, `input!`, `C!`, `attrs!`, `ev`.
- UI dùng chung đặt tại `src/components/ui/` (`button.rs`, `card.rs`, `badge.rs`, `icons.rs`).
- Tiện ích dùng chung đặt tại `src/utils/` (dùng `crate::utils::cn::cn` để gộp class Tailwind).
- Cấu hình runtime/env đặt tại `src/config/env.rs`.

## 3. Quy tắc Code Quality & Environment

- Luôn dùng import tuyệt đối `crate::*` trong nội bộ crate.
- Không để warning từ `cargo clippy --target wasm32-unknown-unknown -- -D warnings`.
- Không hardcode `PORT` trong `Trunk.toml` hay `package.json`; cấu hình qua `.env` (mặc định `5000`, ưu tiên `process.env.PORT`).
- Không tạo thêm file tài liệu `.md`/`.log`/`.txt` thừa ngoài 4 file chuẩn của repo.

## 4. Quy ước Commit & Kiểm thử trước khi đẩy code

- Tuân thủ **Conventional Commits**: `feat:`, `fix:`, `refactor:`, `style:`, `docs:`, `chore:`.
- Bắt buộc pass 3 lệnh trước khi mở PR:
  1. `npm run type-check`
  2. `npm run lint`
  3. `npm run build`
