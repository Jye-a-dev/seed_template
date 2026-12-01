use seed::{prelude::*, *};

use crate::components::ui::badge::{badge, BadgeVariant};
use crate::components::ui::button::{ui_button, ButtonVariant};
use crate::components::ui::card::card;
use crate::components::ui::icons::{filter_icon, sparkles_icon};
use crate::config::env::APP_ENV;
use crate::features::example::api::example_api::items_endpoint;
use crate::features::example::components::item_card::view_item_card;
use crate::features::example::components::item_form::view_item_form;
use crate::features::example::services::example_store::{ExampleModel, ExampleMsg};
use crate::features::example::types::item::ItemFilter;

pub fn view_example_panel(model: &ExampleModel) -> Node<ExampleMsg> {
    let stats = model.stats();
    let visible_items = model.filtered_items();
    let filters = [ItemFilter::All, ItemFilter::Active, ItemFilter::Completed];

    div![
        C!["min-h-screen bg-slate-950 text-slate-100"],
        div![
            C!["mx-auto flex max-w-4xl flex-col gap-6 px-4 py-10 sm:px-6"],
            header![
                C!["flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between"],
                div![
                    C!["space-y-2"],
                    div![
                        C!["inline-flex items-center gap-2"],
                        sparkles_icon("h-4 w-4 text-emerald-400"),
                        badge("Seed + Rust Wasm + Tailwind CSS v4", BadgeVariant::Accent, ""),
                    ],
                    h1![
                        C!["text-3xl font-bold tracking-tight text-white"],
                        "Seed Template"
                    ],
                    p![
                        C!["max-w-2xl text-sm text-slate-400"],
                        "Kiến trúc Elm-like kết hợp Feature-Based Hybrid, validation với validator và bundler Trunk."
                    ],
                ],
                div![
                    C!["flex flex-wrap gap-2"],
                    badge(
                        &format!("Tổng: {}", stats.total),
                        BadgeVariant::Neutral,
                        ""
                    ),
                    badge(
                        &format!("Đang làm: {}", stats.active),
                        BadgeVariant::Warning,
                        ""
                    ),
                    badge(
                        &format!("Xong: {}", stats.completed),
                        BadgeVariant::Success,
                        ""
                    ),
                ],
            ],
            card(
                "flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between",
                vec![
                    div![
                        C!["space-y-1"],
                        p![
                            C!["text-xs font-medium uppercase tracking-wider text-slate-400"],
                            "Trạng thái Elm Loop & Bộ đếm nhanh"
                        ],
                        p![C!["text-sm text-emerald-300"], &model.status_message],
                    ],
                    div![
                        C!["flex items-center gap-2"],
                        ui_button(
                            ButtonVariant::Secondary,
                            "px-3 py-1.5",
                            || ExampleMsg::DecrementCounter,
                            vec![plain!["-1"]],
                        ),
                        span![
                            C!["min-w-12 rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-center font-mono text-sm font-semibold text-white"],
                            model.counter.to_string()
                        ],
                        ui_button(
                            ButtonVariant::Secondary,
                            "px-3 py-1.5",
                            || ExampleMsg::IncrementCounter,
                            vec![plain!["+1"]],
                        ),
                        ui_button(
                            ButtonVariant::Ghost,
                            "px-3 py-1.5 text-xs",
                            || ExampleMsg::ResetCounter,
                            vec![plain!["Reset"]],
                        ),
                    ],
                ],
            ),
            view_item_form(model),
            card(
                "space-y-4",
                vec![
                    div![
                        C!["flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between"],
                        div![
                            C!["flex items-center gap-2 text-sm font-semibold text-white"],
                            filter_icon("h-4 w-4 text-slate-400"),
                            span!["Danh sách công việc"],
                        ],
                        div![
                            C!["flex flex-wrap items-center gap-2"],
                            filters.into_iter().map(|filter| {
                                let variant = if model.filter == filter {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Secondary
                                };
                                ui_button(
                                    variant,
                                    "px-3 py-1.5 text-xs",
                                    move || ExampleMsg::SetFilter(filter),
                                    vec![plain![filter.label()]],
                                )
                            }),
                            IF!(stats.completed > 0 => {
                                ui_button(
                                    ButtonVariant::Ghost,
                                    "px-3 py-1.5 text-xs text-rose-300 hover:text-rose-200",
                                    || ExampleMsg::ClearCompleted,
                                    vec![plain!["Xóa mục đã xong"]],
                                )
                            }),
                        ],
                    ],
                    if visible_items.is_empty() {
                        div![
                            C!["rounded-xl border border-dashed border-slate-800 px-4 py-8 text-center text-sm text-slate-400"],
                            "Không có công việc nào khớp với bộ lọc hiện tại."
                        ]
                    } else {
                        ul![
                            C!["space-y-3"],
                            visible_items.into_iter().map(view_item_card)
                        ]
                    },
                ],
            ),
            footer![
                C!["flex flex-col gap-1 border-t border-slate-800/80 pt-4 text-xs text-slate-500 sm:flex-row sm:items-center sm:justify-between"],
                span![format!("App URL: {}", APP_ENV.app_url)],
                span![format!("API Endpoint: {}", items_endpoint())],
            ],
        ],
    ]
}
