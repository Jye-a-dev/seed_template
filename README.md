# Seed Template (`seed_template`)

## 1. Giới thiệu & Tech Stack

`seed_template` là repository template chuẩn production dành cho ứng dụng Frontend viết bằng **Rust WebAssembly** sử dụng framework **Seed** (kiến trúc Elm-like: `Model` → `Msg` → `update` → `view`), đóng gói bởi **Trunk**, định kiểu với **Tailwind CSS v4**, và áp dụng kiến trúc **Thin Entry + Feature-Based Hybrid (`crate::*`)**.

| Thành phần                   | Công nghệ / Thư viện                                   | Phiên bản (`Cargo.toml` / `package.json`) |
| ---------------------------- | ------------------------------------------------------ | ----------------------------------------- |
| Frontend Wasm Framework      | `seed`                                                 | `0.10.0`                                  |
| Wasm Bindings & Web APIs     | `wasm-bindgen` / `web-sys`                             | `0.2.130` / `0.3.107`                     |
| Serialization                | `serde` / `serde_json`                                 | `1.0.229` / `1.0.154`                     |
| Schema Validation            | `validator`                                            | `0.21.0`                                  |
| Wasm RNG Support (`uuid`)    | `uuid` (`features = ["js"]`)                           | `1.29.3`                                  |
| Wasm Bundler & Dev Server    | `trunk`                                                | `0.22.2`                                  |
| CSS Framework                | `tailwindcss` / `@tailwindcss/cli`                     | `^4.3.5`                                  |
| Linter (Rust & Node Scripts) | `clippy` / `eslint` / `@eslint/js`                     | `stable` / `^10.16.0` / `^10.0.1`         |
| Formatter                    | `rustfmt` / `prettier` / `prettier-plugin-tailwindcss` | `stable` / `^3.10.1` / `^0.8.1`           |
| Git Hooks & Commit Lint      | `husky` / `lint-staged` / `@commitlint/cli`            | `^9.1.7` / `^17.6.3` / `^21.3.0`          |

## 2. Yêu cầu hệ thống

- **Rust Toolchain**: `stable` (đã cài target `wasm32-unknown-unknown`, components `rustfmt` & `clippy` theo `rust-toolchain.toml`).
- **Trunk CLI**: `>= 0.22` (`cargo install trunk --locked`).
- **Node.js**: `>= 22` (xem `.nvmrc`) và `npm`.
- **Lưu ý trên Windows PowerShell**: Nếu ExecutionPolicy chặn `npm.ps1` / `npx.ps1`, hãy chạy bằng `npm.cmd` và `npx.cmd`.

## 3. Quick Start

```bash
# 1. Cài đặt dependencies Node (Tailwind CSS v4, ESLint, Prettier, Husky)
npm install

# 2. Tạo file biến môi trường (nếu chưa có)
cp .env.example .env

# 3. Khởi động môi trường phát triển (Tailwind watch + Trunk serve)
npm run dev

# 4. Build bản production (Tailwind minified + Trunk release)
npm run build

# 5. Xem trước bản build production trong thư mục dist/
npm run preview
```

> Ứng dụng mặc định chạy tại `http://localhost:5000`. Bạn có thể ghi đè cổng tạm thời qua biến môi trường `PORT` (ví dụ `PORT=5002 npm run dev`) mà không cần sửa `.env`.

## 4. Biến môi trường (`.env`)

| Biến           | Mặc định (`.env.example`)   | Mô tả                                                                                                                                               |
| -------------- | --------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| `PORT`         | `5000`                      | Cổng chạy dev server (`trunk serve`) và static preview server (`dist/`). Biến môi trường shell `process.env.PORT` luôn được ưu tiên cao hơn `.env`. |
| `APP_URL`      | `http://localhost:5000`     | URL công khai của ứng dụng frontend (đọc tại `src/config/env.rs`).                                                                                  |
| `API_BASE_URL` | `http://localhost:8000/api` | Base URL của backend API (sử dụng trong tầng `features/*/api/`).                                                                                    |

## 5. Sơ đồ cây thư mục & Quy tắc đặt file

```text
seed_template/
├── .github/
│   └── pull_request_template.md   # Mẫu Pull Request chuẩn
├── .husky/                        # Git hooks (pre-commit, commit-msg)
├── .vscode/                       # Cấu hình formatOnSave, rust-analyzer, Tailwind
├── scripts/
│   ├── build.mjs                  # Biên dịch Tailwind v4 (--minify) + trunk build --release
│   ├── dev.mjs                    # Nạp .env, chạy Tailwind --watch song song trunk serve
│   └── preview.mjs                # Static HTTP server phục vụ thư mục dist/
├── src/
│   ├── components/ui/             # UI primitives tái sử dụng (badge, button, card, icons)
│   ├── config/env.rs              # Quản lý cấu hình biến môi trường phía client
│   ├── features/
│   │   └── example/               # Feature mẫu theo chuẩn Feature-Based Hybrid
│   │       ├── api/               # Endpoint & ánh xạ dữ liệu (serde_json)
│   │       ├── components/        # Seed views (example_panel, item_form, item_card)
│   │       ├── schemas/           # Struct input validate bằng crate validator
│   │       ├── services/          # Model, Msg, update_example (Elm-like store)
│   │       └── types/             # Domain models & filter enums
│   ├── styles/global.css          # Entrypoint Tailwind CSS v4 (@import "tailwindcss";)
│   ├── utils/cn.rs                # Helper gộp class Tailwind CSS
│   └── lib.rs                     # Thin entry: đăng ký modules & khởi chạy App::start
├── .env.example                   # Mẫu biến môi trường (được commit)
├── AGENTS.md / CLAUDE.md          # Quy chuẩn kiến trúc dành cho AI coding agents
├── Cargo.toml                     # Khai báo Rust crates & profile release
├── index.html                     # HTML entry với <link data-trunk ... />
├── package.json                   # NPM scripts, Tailwind v4, lint/format/hooks
├── rust-toolchain.toml            # Cố định kênh stable & target wasm32-unknown-unknown
└── Trunk.toml                     # Cấu hình Trunk (không hardcode port)
```

**Quy tắc đặt file**:

- Giữ `src/lib.rs` thật mỏng; toàn bộ state, validation, API và UI nghiệp vụ đặt trong `src/features/<feature>/`.
- Dùng import tuyệt đối `crate::*` thay vì đường dẫn tương đối `super::super::*`.
- Mọi component tái sử dụng xuyên suốt dự án đặt tại `src/components/ui/`.

## 6. NPM Scripts & Quy ước Conventional Commits

| Lệnh                 | Mô tả                                                                                    |
| -------------------- | ---------------------------------------------------------------------------------------- |
| `npm run dev`        | Biên dịch Tailwind CSS v4 (watch) và khởi động `trunk serve` theo `PORT`.                |
| `npm run build`      | Biên dịch Tailwind CSS v4 (`--minify`) và chạy `trunk build --release`.                  |
| `npm run preview`    | Phục vụ thư mục `dist/` qua Node HTTP server trên `0.0.0.0:<PORT>`.                      |
| `npm run type-check` | Kiểm tra kiểu dữ liệu Rust Wasm (`cargo check --target wasm32-unknown-unknown`).         |
| `npm run lint`       | Chạy `cargo clippy --target wasm32-unknown-unknown -- -D warnings` và `eslint scripts/`. |
| `npm run format`     | Định dạng toàn bộ mã nguồn bằng `cargo fmt` và `prettier --write .`.                     |

### Quy ước Conventional Commits (bắt buộc qua `commitlint`)

Định dạng commit message: `<type>(<scope>): <mô tả ngắn gọn>`

- `feat`: Thêm tính năng mới (ví dụ: `feat(example): add item priority filter`)
- `fix`: Sửa lỗi (ví dụ: `fix(form): clear validation errors on input`)
- `refactor`: Tái cấu trúc mã nguồn không thay đổi hành vi
- `style`: Định dạng code, cập nhật class Tailwind CSS
- `docs`: Cập nhật tài liệu (`README.md`, `AGENTS.md`)
- `chore`: Cập nhật cấu hình build, dependencies, tooling
