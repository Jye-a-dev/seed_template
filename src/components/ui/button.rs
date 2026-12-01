use seed::{prelude::*, *};

use crate::utils::cn::cn;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub fn button_classes(variant: ButtonVariant, extra_class: &str) -> String {
    let variant_class = match variant {
        ButtonVariant::Primary => {
            "bg-emerald-500 text-slate-950 hover:bg-emerald-400 focus-visible:ring-emerald-400"
        }
        ButtonVariant::Secondary => {
            "bg-slate-800 text-slate-100 border border-slate-700 hover:bg-slate-700 focus-visible:ring-slate-500"
        }
        ButtonVariant::Ghost => {
            "bg-transparent text-slate-300 hover:bg-slate-800/80 hover:text-white focus-visible:ring-slate-500"
        }
        ButtonVariant::Danger => {
            "bg-rose-500/15 text-rose-300 border border-rose-500/30 hover:bg-rose-500/25 focus-visible:ring-rose-400"
        }
    };

    cn(&[
        "inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg px-3.5 py-2 text-sm font-medium transition focus-visible:outline-none focus-visible:ring-2 disabled:cursor-not-allowed disabled:opacity-50",
        variant_class,
        extra_class,
    ])
}

pub fn ui_button<Ms: 'static>(
    variant: ButtonVariant,
    extra_class: &str,
    on_click: impl FnOnce() -> Ms + 'static + Clone,
    children: Vec<Node<Ms>>,
) -> Node<Ms> {
    button![
        attrs! { At::Type => "button" },
        C![button_classes(variant, extra_class)],
        ev(Ev::Click, move |_| on_click()),
        children
    ]
}
