use seed::{prelude::*, *};

use crate::components::ui::badge::{badge, BadgeVariant};
use crate::components::ui::button::{ui_button, ButtonVariant};
use crate::components::ui::icons::{check_circle_icon, circle_icon, trash_icon};
use crate::features::example::services::example_store::ExampleMsg;
use crate::features::example::types::item::ExampleItem;
use crate::utils::cn::cn;

pub fn view_item_card(item: &ExampleItem) -> Node<ExampleMsg> {
    let item_id = item.id;
    let status_badge = if item.completed {
        badge("Hoàn thành", BadgeVariant::Success, "")
    } else {
        badge("Đang làm", BadgeVariant::Warning, "")
    };

    li![
        C![cn(&[
            "flex items-start justify-between gap-4 rounded-xl border p-4 transition",
            if item.completed {
                "border-emerald-500/20 bg-emerald-950/15"
            } else {
                "border-slate-800 bg-slate-950/60 hover:border-slate-700"
            },
        ])],
        div![
            C!["flex min-w-0 flex-1 items-start gap-3"],
            button![
                attrs! {
                    At::Type => "button",
                    At::AriaLabel => "Đổi trạng thái công việc",
                },
                C!["mt-0.5 cursor-pointer text-slate-400 transition hover:text-emerald-400"],
                ev(Ev::Click, move |_| ExampleMsg::ToggleItem(item_id)),
                if item.completed {
                    check_circle_icon("h-5 w-5 text-emerald-400")
                } else {
                    circle_icon("h-5 w-5")
                }
            ],
            div![
                C!["min-w-0 flex-1 space-y-1"],
                div![
                    C!["flex flex-wrap items-center gap-2"],
                    p![
                        C![cn(&[
                            "text-sm font-medium",
                            if item.completed {
                                "text-slate-400 line-through"
                            } else {
                                "text-slate-100"
                            },
                        ])],
                        &item.title
                    ],
                    status_badge,
                ],
                IF!(!item.note.is_empty() => {
                    p![
                        C!["text-xs leading-relaxed text-slate-400"],
                        &item.note
                    ]
                }),
            ],
        ],
        ui_button(
            ButtonVariant::Danger,
            "px-2.5 py-1.5 text-xs",
            move || ExampleMsg::DeleteItem(item_id),
            vec![trash_icon("h-3.5 w-3.5"), span!["Xóa"]],
        ),
    ]
}
