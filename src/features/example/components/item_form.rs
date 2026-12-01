use seed::{prelude::*, *};

use crate::components::ui::button::{button_classes, ButtonVariant};
use crate::components::ui::card::card;
use crate::components::ui::icons::plus_icon;
use crate::features::example::services::example_store::{ExampleModel, ExampleMsg};

pub fn view_item_form(model: &ExampleModel) -> Node<ExampleMsg> {
    card(
        "space-y-4",
        vec![
            div![
                h2![
                    C!["text-base font-semibold text-white"],
                    "Thêm mục công việc mới"
                ],
                p![
                    C!["text-xs text-slate-400"],
                    "Dữ liệu được kiểm tra trực tiếp bằng crate validator trước khi cập nhật Model."
                ],
            ],
            form![
                C!["space-y-3"],
                ev(Ev::Submit, |event| {
                    event.prevent_default();
                    ExampleMsg::SubmitItem
                }),
                div![
                    C!["space-y-1.5"],
                    label![
                        attrs! { At::For => "item-title" },
                        C!["block text-xs font-medium text-slate-300"],
                        "Tiêu đề *"
                    ],
                    input![
                        attrs! {
                            At::Id => "item-title",
                            At::Type => "text",
                            At::Placeholder => "Ví dụ: Viết unit test cho feature auth...",
                            At::Value => model.title_draft,
                        },
                        C!["w-full rounded-lg border border-slate-700 bg-slate-950/80 px-3.5 py-2 text-sm text-slate-100 placeholder:text-slate-500 focus:border-emerald-400 focus:outline-none focus:ring-2 focus:ring-emerald-400/20"],
                        input_ev(Ev::Input, ExampleMsg::TitleChanged),
                    ],
                ],
                div![
                    C!["space-y-1.5"],
                    label![
                        attrs! { At::For => "item-note" },
                        C!["block text-xs font-medium text-slate-300"],
                        "Ghi chú (tùy chọn)"
                    ],
                    input![
                        attrs! {
                            At::Id => "item-note",
                            At::Type => "text",
                            At::Placeholder => "Mô tả ngắn tối đa 200 ký tự...",
                            At::Value => model.note_draft,
                        },
                        C!["w-full rounded-lg border border-slate-700 bg-slate-950/80 px-3.5 py-2 text-sm text-slate-100 placeholder:text-slate-500 focus:border-emerald-400 focus:outline-none focus:ring-2 focus:ring-emerald-400/20"],
                        input_ev(Ev::Input, ExampleMsg::NoteChanged),
                    ],
                ],
                IF!(!model.validation_errors.is_empty() => {
                    ul![
                        C!["space-y-1 rounded-lg border border-rose-500/30 bg-rose-500/10 px-3.5 py-2.5 text-xs text-rose-300"],
                        model.validation_errors.iter().map(|err| li![err.as_str()])
                    ]
                }),
                div![
                    C!["flex justify-end"],
                    button![
                        attrs! { At::Type => "submit" },
                        C![button_classes(ButtonVariant::Primary, "w-full sm:w-auto")],
                        plus_icon("h-4 w-4"),
                        "Thêm công việc"
                    ],
                ],
            ],
        ],
    )
}
