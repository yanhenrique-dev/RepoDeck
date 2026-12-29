//! Paleta de cores e tokens visuais do desktop (docs/STYLEGUIDE.md) sobre o
//! tema do GPUI Kit, mais enums de tonalidade e metadados dos cards de estatística.

use gpui_kit::component as gpui_component;
use gpui_kit::*;
use repodeck_desktop::model::Filter;

/// Paleta v1 (docs/STYLEGUIDE.md) aplicada sobre o tema do GPUI Kit.
#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub(crate) background: Hsla,
    pub(crate) sunken: Hsla,
    pub(crate) surface1: Hsla,
    pub(crate) surface2: Hsla,
    pub(crate) surface3: Hsla,
    pub(crate) text1: Hsla,
    pub(crate) text2: Hsla,
    pub(crate) text3: Hsla,
    pub(crate) border: Hsla,
    pub(crate) border_subtle: Hsla,
    pub(crate) border_strong: Hsla,
    pub(crate) accent: Hsla,
    pub(crate) accent_text: Hsla,
    pub(crate) focus: Hsla,
    pub(crate) success_bg: Hsla,
    pub(crate) success_fg: Hsla,
    pub(crate) success_border: Hsla,
    pub(crate) warning_bg: Hsla,
    pub(crate) warning_fg: Hsla,
    pub(crate) warning_border: Hsla,
    pub(crate) danger_bg: Hsla,
    pub(crate) danger_fg: Hsla,
    pub(crate) info_bg: Hsla,
    pub(crate) info_fg: Hsla,
    pub(crate) info_border: Hsla,
    pub(crate) hover: Hsla,
    pub(crate) scrollbar_thumb: Hsla,
    pub(crate) scrollbar_thumb_hover: Hsla,
}

fn color(hex: u32) -> Hsla {
    rgb(hex).into()
}

fn color_alpha(hex: u32) -> Hsla {
    rgba(hex).into()
}

impl Palette {
    pub(crate) fn new(dark: bool) -> Self {
        if dark {
            Self {
                background: color(0x161616),
                sunken: color(0x080808),
                surface1: color(0x242424),
                surface2: color(0x2e2e2e),
                surface3: color(0x3a3a3a),
                text1: color(0xfafafa),
                text2: color(0xaeaeae),
                text3: color(0x999999),
                border: color_alpha(0xffffff1a),
                border_subtle: color_alpha(0xffffff14),
                border_strong: color_alpha(0xffffff33),
                accent: color(0x3b5cf6),
                accent_text: color(0xa2bcff),
                focus: color(0xc3d4fd),
                success_bg: color(0x14361d),
                success_fg: color(0x6bd586),
                success_border: color_alpha(0x6bd58647),
                warning_bg: color(0x4b4025),
                warning_fg: color(0xf2cf76),
                warning_border: color_alpha(0xf2cf7647),
                danger_bg: color(0x461516),
                danger_fg: color(0xf17471),
                info_bg: color(0x1b2852),
                info_fg: color(0x7698fd),
                info_border: color_alpha(0x7698fd47),
                hover: color_alpha(0xffffff0f),
                scrollbar_thumb: color_alpha(0xffffff33),
                scrollbar_thumb_hover: color_alpha(0xffffff55),
            }
        } else {
            Self {
                background: color(0xffffff),
                sunken: color(0xfafafa),
                surface1: color(0xfafafa),
                surface2: color(0xf2f2f2),
                surface3: color(0xeeeeee),
                text1: color(0x161616),
                text2: color(0x5c5c5c),
                text3: color(0x6b6b6b),
                border: color_alpha(0x0000001a),
                border_subtle: color_alpha(0x00000014),
                border_strong: color_alpha(0x00000033),
                accent: color(0x3b5cf6),
                accent_text: color(0x3b5cf6),
                focus: color(0x3250df),
                success_bg: color(0xe7f9ea),
                success_fg: color(0x1d783c),
                success_border: color_alpha(0x1d783c3d),
                warning_bg: color(0xfefaec),
                warning_fg: color(0x68552b),
                warning_border: color_alpha(0x68552b3d),
                danger_bg: color(0xfceceb),
                danger_fg: color(0xb82d35),
                info_bg: color(0xecf1fe),
                info_fg: color(0x2c47c8),
                info_border: color_alpha(0x2c47c83d),
                hover: color_alpha(0x0000000a),
                scrollbar_thumb: color_alpha(0x00000033),
                scrollbar_thumb_hover: color_alpha(0x00000055),
            }
        }
    }

    pub(crate) fn apply(self, cx: &mut App) {
        gpui_component::Theme::update(cx, |theme| {
            theme.colors.background = self.background;
            theme.colors.foreground = self.text1;
            theme.colors.muted_foreground = self.text2;
            theme.colors.border = self.border;
            theme.colors.group_box = self.surface1;
            theme.colors.group_box_foreground = self.text1;
            theme.colors.muted = self.surface2;
            theme.colors.secondary = self.surface2;
            theme.colors.secondary_hover = self.surface3;
            theme.colors.secondary_active = self.surface3;
            theme.colors.secondary_foreground = self.text1;
            theme.colors.accent = self.hover;
            theme.colors.accent_foreground = self.text1;
            theme.colors.primary = self.accent;
            theme.colors.primary_foreground = color(0xffffff);
            theme.colors.primary_hover = color(0x3250df);
            theme.colors.primary_active = color(0x2f4ed1);
            theme.colors.ring = self.focus;
            theme.colors.danger = self.danger_bg;
            theme.colors.danger_foreground = self.danger_fg;
            theme.colors.success = self.success_bg;
            theme.colors.success_foreground = self.success_fg;
            theme.colors.warning = self.warning_bg;
            theme.colors.warning_foreground = self.warning_fg;
            theme.colors.info = self.info_bg;
            theme.colors.info_foreground = self.info_fg;
            theme.colors.table = self.surface1;
            theme.colors.table_head = self.surface1;
            theme.colors.table_head_foreground = self.text2;
            theme.colors.table_row_border = self.border_subtle;
            theme.colors.table_hover = self.surface2;
            theme.colors.table_even = self.surface1;
            theme.colors.scrollbar = color_alpha(0x00000000);
            theme.colors.scrollbar_thumb = self.scrollbar_thumb;
            theme.colors.scrollbar_thumb_hover = self.scrollbar_thumb_hover;
            theme.colors.switch = self.surface3;
            theme.radius = px(6.);
            theme.radius_lg = px(12.);
        });
    }

    pub(crate) fn tone_colors(self, tone: NoticeTone) -> (Hsla, Hsla) {
        match tone {
            NoticeTone::Neutral => (self.text2, self.surface1),
            NoticeTone::Info => (self.info_fg, self.info_bg),
            NoticeTone::Success => (self.success_fg, self.success_bg),
            NoticeTone::Warning => (self.warning_fg, self.warning_bg),
            NoticeTone::Danger => (self.danger_fg, self.danger_bg),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum NoticeTone {
    Neutral,
    Info,
    Success,
    Warning,
    Danger,
}

#[derive(Clone, Copy)]
pub(crate) enum StatTarget {
    Filter(Filter),
    Review,
}

pub(crate) struct StatSpec {
    pub(crate) id: &'static str,
    pub(crate) label: String,
    pub(crate) value: usize,
    pub(crate) hint: String,
    pub(crate) value_fg: Hsla,
    pub(crate) border: Hsla,
    pub(crate) active: bool,
    pub(crate) target: StatTarget,
}

pub(crate) const WHITE: Hsla = Hsla {
    h: 0.,
    s: 0.,
    l: 1.,
    a: 1.,
};
