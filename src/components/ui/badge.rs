use seed::{prelude::*, *};

use crate::utils::cn::cn;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeVariant {
    Neutral,
    Success,
    Warning,
    Accent,
}

pub fn badge<Ms>(label: &str, variant: BadgeVariant, extra_class: &str) -> Node<Ms> {
    let variant_class = match variant {
        BadgeVariant::Neutral => "bg-slate-800 text-slate-300 border-slate-700",
        BadgeVariant::Success => "bg-emerald-500/15 text-emerald-300 border-emerald-500/30",
        BadgeVariant::Warning => "bg-amber-500/15 text-amber-300 border-amber-500/30",
        BadgeVariant::Accent => "bg-cyan-500/15 text-cyan-300 border-cyan-500/30",
    };

    span![
        C![cn(&[
            "inline-flex items-center gap-1 rounded-full border px-2.5 py-0.5 text-xs font-medium",
            variant_class,
            extra_class,
        ])],
        label
    ]
}
