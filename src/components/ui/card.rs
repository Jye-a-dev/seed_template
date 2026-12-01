use seed::{prelude::*, *};

use crate::utils::cn::cn;

pub fn card<Ms>(extra_class: &str, children: Vec<Node<Ms>>) -> Node<Ms> {
    div![
        C![cn(&[
            "rounded-2xl border border-slate-800 bg-slate-900/70 p-5 shadow-lg shadow-slate-950/40 backdrop-blur",
            extra_class,
        ])],
        children
    ]
}
