use seed::{prelude::*, *};

use crate::utils::cn::cn;

fn icon_svg<Ms>(class: &str, children: Vec<Node<Ms>>) -> Node<Ms> {
    svg![
        C![cn(&["shrink-0", class])],
        attrs! {
            At::ViewBox => "0 0 24 24",
            At::Fill => "none",
            At::Stroke => "currentColor",
            At::from("stroke-width") => "2",
            At::from("stroke-linecap") => "round",
            At::from("stroke-linejoin") => "round",
            At::from("aria-hidden") => "true",
        },
        children
    ]
}

pub fn plus_icon<Ms>(class: &str) -> Node<Ms> {
    icon_svg(
        class,
        vec![
            path![attrs! { At::D => "M5 12h14" }],
            path![attrs! { At::D => "M12 5v14" }],
        ],
    )
}

pub fn check_circle_icon<Ms>(class: &str) -> Node<Ms> {
    icon_svg(
        class,
        vec![
            path![attrs! { At::D => "M22 11.08V12a10 10 0 1 1-5.93-9.14" }],
            path![attrs! { At::D => "m9 11 3 3L22 4" }],
        ],
    )
}

pub fn circle_icon<Ms>(class: &str) -> Node<Ms> {
    icon_svg(
        class,
        vec![circle![attrs! {
            At::Cx => "12",
            At::Cy => "12",
            At::R => "10",
        }]],
    )
}

pub fn trash_icon<Ms>(class: &str) -> Node<Ms> {
    icon_svg(
        class,
        vec![
            path![attrs! { At::D => "M3 6h18" }],
            path![attrs! { At::D => "M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6" }],
            path![attrs! { At::D => "M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2" }],
        ],
    )
}

pub fn sparkles_icon<Ms>(class: &str) -> Node<Ms> {
    icon_svg(
        class,
        vec![
            path![
                attrs! { At::D => "m12 3-1.912 5.813a2 2 0 0 1-1.275 1.275L3 12l5.813 1.912a2 2 0 0 1 1.275 1.275L12 21l1.912-5.813a2 2 0 0 1 1.275-1.275L21 12l-5.813-1.912a2 2 0 0 1-1.275-1.275L12 3Z" }
            ],
            path![attrs! { At::D => "M5 3v4" }],
            path![attrs! { At::D => "M19 17v4" }],
            path![attrs! { At::D => "M3 5h4" }],
            path![attrs! { At::D => "M17 19h4" }],
        ],
    )
}

pub fn filter_icon<Ms>(class: &str) -> Node<Ms> {
    icon_svg(
        class,
        vec![path![
            attrs! { At::D => "M22 3H2l8 9.46V19l4 2v-8.54L22 3z" }
        ]],
    )
}
