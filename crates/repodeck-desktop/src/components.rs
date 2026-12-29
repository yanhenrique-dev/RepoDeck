//! Helpers puros de layout compartilhados entre as telas (cabeçalho de página,
//! título de seção com ação e linha de preferência).

use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::label::Label;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::theme::Palette;

pub(crate) fn page_header(
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    p: Palette,
) -> Div {
    v_flex()
        .gap_1()
        .pt_1()
        .child(Label::new(title).text_size(px(15.)).text_color(p.text1))
        .child(
            Label::new(description)
                .text_size(px(13.))
                .text_color(p.text2)
                .whitespace_normal(),
        )
}

pub(crate) fn section_heading(
    title: impl Into<SharedString>,
    action: impl IntoElement,
    p: Palette,
) -> Div {
    h_flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(Label::new(title).text_size(px(15.)).text_color(p.text1))
        .child(action)
}

pub(crate) fn setting_row(
    title: impl Into<SharedString>,
    body: impl Into<SharedString>,
    control: impl IntoElement,
    p: Palette,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_6()
        .py_3()
        .border_b(px(1.))
        .border_color(p.border_subtle)
        .child(
            v_flex()
                .flex_1()
                .gap_1()
                .child(Label::new(title).text_size(px(13.)).text_color(p.text1))
                .child(
                    Label::new(body)
                        .text_size(px(12.))
                        .text_color(p.text2)
                        .whitespace_normal(),
                ),
        )
        .child(h_flex().flex_none().items_center().gap_2().child(control))
}
