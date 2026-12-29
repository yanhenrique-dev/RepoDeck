//! Tabela virtual da Biblioteca: delegate do DataTable do GPUI Kit e ações
//! emitidas pelas células para o app.

use std::collections::HashMap;

use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, IconName, Sizable as _,
    button::{Button, ButtonVariants as _},
    label::Label,
    table::{Column, TableDelegate, TableState},
    tag::Tag,
};
use gpui_kit::prelude::*;
use gpui_kit::*;
use repodeck_desktop::model::{StatusKind, artifact_label, short_sha, status_detail, status_kind};
use repodeck_desktop::tr;
use repodeck_domain::models::{CheckedItem, ScannedItem};

pub(crate) fn checked_map(items: Vec<CheckedItem>) -> HashMap<String, CheckedItem> {
    items
        .into_iter()
        .map(|item| (item.item.name.clone(), item))
        .collect()
}

#[derive(Clone)]
pub(crate) enum TableAction {
    Update(String),
    Rollback(String),
    Map(String),
    Check,
}

pub(crate) struct LibraryTableDelegate {
    rows: Vec<ScannedItem>,
    checked: HashMap<String, CheckedItem>,
    columns: Vec<Column>,
    actions: tokio::sync::mpsc::UnboundedSender<TableAction>,
}

impl LibraryTableDelegate {
    pub(crate) fn new(actions: tokio::sync::mpsc::UnboundedSender<TableAction>) -> Self {
        Self {
            rows: Vec::new(),
            checked: HashMap::new(),
            columns: vec![
                Column::new("repo", tr("app.table.repo"))
                    .width(260.)
                    .sortable(),
                Column::new("branch", tr("app.table.branch")).width(110.),
                Column::new("artifact", tr("app.table.artifact")).width(110.),
                Column::new("local", tr("app.table.local")).width(85.),
                Column::new("remote", tr("app.table.remote")).width(85.),
                Column::new("status", tr("app.table.status")).width(160.),
                Column::new("actions", tr("app.table.actions")).width(150.),
            ],
            actions,
        }
    }

    pub(crate) fn set_data(
        &mut self,
        rows: Vec<ScannedItem>,
        checked: HashMap<String, CheckedItem>,
    ) {
        self.rows = rows;
        self.checked = checked;
    }
}

impl TableDelegate for LibraryTableDelegate {
    fn columns_count(&self, _: &App) -> usize {
        self.columns.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows.len()
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        self.columns[col_ix].clone()
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let Some(item) = self.rows.get(row_ix).cloned() else {
            return div().into_any_element();
        };
        let checked = self.checked.get(&item.name).cloned();
        let theme = cx.theme();
        match col_ix {
            0 => {
                let sub = match (&item.owner, &item.repo) {
                    (Some(owner), Some(repo)) => format!("{owner}/{repo}"),
                    _ => item
                        .suggested_repo
                        .clone()
                        .unwrap_or_else(|| tr("app.table.unmapped_subtitle")),
                };
                let initials: String = item
                    .name
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric())
                    .take(2)
                    .collect::<String>()
                    .to_uppercase();
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .size(px(24.))
                            .rounded_full()
                            .bg(theme.secondary)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                Label::new(if initials.is_empty() {
                                    "R".to_string()
                                } else {
                                    initials
                                })
                                .text_size(px(10.))
                                .text_color(theme.muted_foreground),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap_1()
                            .min_w_0()
                            .child(Label::new(item.name.clone()).text_size(px(13.)))
                            .child(
                                Label::new(sub)
                                    .text_size(px(11.))
                                    .text_color(theme.muted_foreground),
                            ),
                    )
                    .into_any_element()
            }
            1 => Tag::secondary()
                .small()
                .child(item.branch.clone())
                .into_any_element(),
            2 => Label::new(artifact_label(&item))
                .text_size(px(11.))
                .text_color(theme.muted_foreground)
                .into_any_element(),
            3 => Label::new(short_sha(item.local_sha.as_deref()))
                .text_size(px(11.))
                .text_color(theme.muted_foreground)
                .into_any_element(),
            4 => Label::new(short_sha(
                checked.as_ref().and_then(|c| c.remote_sha.as_deref()),
            ))
            .text_size(px(11.))
            .text_color(theme.muted_foreground)
            .into_any_element(),
            5 => {
                let kind = status_kind(&item, checked.as_ref());
                let detail = status_detail(&item, checked.as_ref());
                let tag = match kind {
                    StatusKind::Error => Tag::danger().small().child(kind.label()),
                    StatusKind::Unmapped => Tag::warning().small().child(kind.label()),
                    StatusKind::Behind => Tag::warning().small().child(kind.label()),
                    StatusKind::Ready => Tag::success().small().child(kind.label()),
                    StatusKind::Pending => Tag::secondary().small().child(kind.label()),
                };
                v_flex()
                    .gap_1()
                    .items_start()
                    .child(tag)
                    .child(
                        Label::new(detail)
                            .text_size(px(11.))
                            .text_color(theme.muted_foreground),
                    )
                    .into_any_element()
            }
            6 => {
                let sender = self.actions.clone();
                let can_rollback = checked
                    .as_ref()
                    .map(|c| c.item.can_rollback)
                    .unwrap_or(item.can_rollback);
                if !item.mapped {
                    let name = item.name.clone();
                    let sender_map = sender.clone();
                    return Button::new(format!("row-map-{}", item.name))
                        .primary()
                        .small()
                        .label(tr("app.actions.map"))
                        .accessibility_id(format!("row-map-{}", item.name))
                        .accessibility_label(format!("{} {}", tr("app.actions.map"), item.name))
                        .on_click(move |_, _, _| {
                            let _ = sender_map.send(TableAction::Map(name.clone()));
                        })
                        .into_any_element();
                }
                let name_update = item.name.clone();
                let name_rollback = item.name.clone();
                let sender_check = sender.clone();
                let sender_update = sender.clone();
                let sender_rollback = sender;
                let behind = checked.as_ref().is_some_and(|c| c.behind == Some(true));
                let mut actions = h_flex().gap_1().items_center();
                actions = actions.child(
                    Button::new(format!("row-check-{}", item.name))
                        .ghost()
                        .small()
                        .icon(IconName::RefreshCw)
                        .tooltip(tr("app.library.check_now"))
                        .accessibility_id(format!("row-check-{}", item.name))
                        .accessibility_label(format!("{} {}", tr("app.actions.check"), item.name))
                        .on_click(move |_, _, _| {
                            let _ = sender_check.send(TableAction::Check);
                        }),
                );
                let update_button = Button::new(format!("row-update-{}", item.name))
                    .small()
                    .icon(IconName::ArrowDown)
                    .tooltip(tr("app.actions.update"))
                    .accessibility_id(format!("row-update-{}", item.name))
                    .accessibility_label(format!("{} {}", tr("app.actions.update"), item.name))
                    .on_click(move |_, _, _| {
                        let _ = sender_update.send(TableAction::Update(name_update.clone()));
                    });
                actions = actions.child(if behind {
                    update_button.primary()
                } else {
                    update_button.ghost()
                });
                actions = actions.child(
                    Button::new(format!("row-rollback-{}", item.name))
                        .ghost()
                        .small()
                        .icon(IconName::Undo2)
                        .disabled(!can_rollback)
                        .tooltip(tr("app.actions.rollback"))
                        .accessibility_id(format!("row-rollback-{}", item.name))
                        .accessibility_label(format!(
                            "{} {}",
                            tr("app.actions.rollback"),
                            item.name
                        ))
                        .on_click(move |_, _, _| {
                            let _ =
                                sender_rollback.send(TableAction::Rollback(name_rollback.clone()));
                        }),
                );
                actions.into_any_element()
            }
            _ => div().into_any_element(),
        }
    }

    fn cell_label(&self, row_ix: usize, col_ix: usize, _: &App) -> Option<SharedString> {
        let item = self.rows.get(row_ix)?;
        let checked = self.checked.get(&item.name);
        let text = match col_ix {
            0 => item.name.clone(),
            1 => item.branch.clone(),
            2 => artifact_label(item),
            3 => short_sha(item.local_sha.as_deref()),
            4 => short_sha(checked.and_then(|c| c.remote_sha.as_deref())),
            5 => status_kind(item, checked).label(),
            _ => String::new(),
        };
        Some(text.into())
    }
}
