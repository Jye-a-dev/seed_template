## Mô tả thay đổi

<!-- Tóm tắt ngắn gọn mục tiêu và phạm vi thay đổi của Pull Request này -->

## Loại thay đổi

- [ ] `feat`: Tính năng mới
- [ ] `fix`: Sửa lỗi
- [ ] `refactor`: Tái cấu trúc mã nguồn (không đổi hành vi)
- [ ] `style`: Định dạng code / UI styling
- [ ] `docs`: Cập nhật tài liệu
- [ ] `chore`: Cập nhật cấu hình, build, dependencies

## Checklist kiểm thử

- [ ] `npm run type-check` (`cargo check --target wasm32-unknown-unknown`) pass không lỗi
- [ ] `npm run lint` (`cargo clippy -- -D warnings` & `eslint`) pass sạch
- [ ] `npm run build` (`tailwindcss` + `trunk build --release`) thành công
- [ ] Đã kiểm tra giao diện thực tế trên trình duyệt
- [ ] Không commit file `.env` hay secret nhạy cảm
