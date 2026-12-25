//! One page of preferences down an upright phone: every row the full width, its label over its control. craft's own page
//! keeps a list of pages and a search box beside and above the rows, which a phone has no room for.
//! Shared by the apps built on craft, included with `#[path]`.

use craft::ui::choice::Checkbox;
use craft::ui::contract::{Bind, Entry, Props as _, Show as _, ShowCollection as _, ShowContainer as _};
use craft::ui::display::{Shade, Text};
use craft::ui::layout_components::Stack;
use craft::ui::patterns::preferences::{PrefValue, PreferencesModel, RowKind};
use craft::ui::pickers::Select;
use craft::ui::style::TypeRole;
use craft::ui::text::{NumberField, TextField};
use egui::Ui;

/// Draws the page `id` of `host`, handing it each edit.
pub fn show<H: PreferencesModel>(ui: &mut Ui, host: &mut H, id: &str) {
    let mut edits: Vec<(String, PrefValue)> = Vec::new();
    let mut next = 0;
    // The host draws its own rows, so the rows borrowed from it are let go at each of those.
    while let Some(key) = until_custom(ui, host, id, &mut next, &mut edits) {
        // Not the salt of the row's own stack: craft keeps a stack's size by its id.
        Stack::new().id_salt(("custom", key.as_str())).show(ui, |ui, _| {
            let _ = host.custom_row(ui, &key);
        });
    }
    for (key, value) in edits {
        host.set(&key, value);
    }
}

/// Draws the rows from `next` up to one the host draws, whose key it returns; `None` at the end of the page.
fn until_custom<H: PreferencesModel>(
    ui: &mut Ui,
    host: &H,
    id: &str,
    next: &mut usize,
    edits: &mut Vec<(String, PrefValue)>,
) -> Option<String> {
    let pages = host.pages();
    let page = pages.iter().find(|page| page.id == id)?;
    let mut at = 0;
    for group in &page.groups {
        for (place, row) in group.rows.iter().enumerate() {
            at += 1;
            if at <= *next {
                continue;
            }
            *next = at;
            if let (0, Some(title)) = (place, group.title) {
                ui.add_space(10.0);
                Text::new(title.to_owned()).role(TypeRole::Title).show(ui);
            }
            if !row.visible {
                continue;
            }
            let label = row.label.to_owned();
            if !matches!(row.kind, RowKind::Bool(_) | RowKind::CustomRows) {
                Text::new(label.clone()).role(TypeRole::Body).show(ui);
            }
            let mut custom = false;
            let edit = Stack::new().id_salt(row.key).enabled(row.enabled).show(ui, |ui, _| match &row.kind {
                RowKind::Bool(on) => {
                    Checkbox::new(Bind::given(*on)).label(label.clone()).show(ui).events.landed().cloned().map(PrefValue::Bool)
                }
                RowKind::Choice { value, options, .. } => {
                    let options: Vec<Entry<String>> = options
                        .iter()
                        .filter_map(|option| Some(Entry::new((*option.value()?).to_owned(), option.label().clone()).enabled(option.is_enabled())))
                        .collect();
                    let select = Select::new(label.clone(), Bind::given((*value).to_owned()), &options);
                    select.show(ui).events.landed().cloned().map(PrefValue::Choice)
                }
                RowKind::Int { value, range, .. } => {
                    let field = NumberField::new(label.clone(), Bind::given(Some(*value as f64)))
                        .range(*range.start() as f64..=*range.end() as f64)
                        .step(1.0);
                    field.show(ui).edit.events.landed().cloned().flatten().map(|n| PrefValue::Int(n.round() as i64))
                }
                RowKind::Text(value) => {
                    let mut field = TextField::new(label.clone(), Bind::given((*value).to_owned()));
                    if let Some(placeholder) = row.placeholder {
                        field = field.placeholder(placeholder.to_owned());
                    }
                    field.show(ui).events.landed().cloned().map(PrefValue::Text)
                }
                // The apps have no rows of the other kinds, but for those the host draws.
                _ => {
                    custom = true;
                    None
                }
            });
            if let Some(value) = edit.inner.flatten() {
                edits.push((row.key.to_owned(), value));
            }
            if let Some(help) = row.help {
                Text::new(help.to_owned()).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
            }
            if custom {
                return Some(row.key.to_owned());
            }
        }
    }
    if let Some(note) = page.footnote {
        Text::new(note.to_owned()).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
    }
    None
}
