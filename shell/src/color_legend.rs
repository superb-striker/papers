use crate::deps::*;
use crate::simple_color_swatch::SimpleColorSwatch;
use serde::{Deserialize, Serialize};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

const LEGEND_GSETTINGS_KEY: &str = "color-legend";
const LEGEND_METADATA_KEY: &str = "color-legend";

const LEGEND_COLORS: &[(&str, &str, &str)] = &[
    ("yellow", "Yellow", "#f5c211"),
    ("orange", "Orange", "#ff7800"),
    ("red", "Red", "#ed333b"),
    ("purple", "Purple", "#c061cb"),
    ("blue", "Blue", "#3584e4"),
    ("green", "Green", "#33d17a"),
];

pub type LegendMap = BTreeMap<String, String>;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LegendData {
    #[serde(default)]
    pub order: Vec<String>,
    #[serde(default)]
    pub labels: LegendMap,
}

fn color_info(key: &str) -> Option<(&'static str, &'static str)> {
    LEGEND_COLORS
        .iter()
        .find(|(k, _, _)| *k == key)
        .map(|(_, name, hex)| (*name, *hex))
}

fn normalize_order(order: &[String]) -> Vec<String> {
    let mut result = Vec::with_capacity(LEGEND_COLORS.len());
    for key in order {
        if color_info(key).is_some() && !result.iter().any(|k: &String| k == key) {
            result.push(key.clone());
        }
    }
    for (key, _, _) in LEGEND_COLORS {
        if !result.iter().any(|k| k == key) {
            result.push((*key).to_string());
        }
    }
    result
}

fn normalize_data(mut data: LegendData) -> LegendData {
    data.order = normalize_order(&data.order);
    data.labels = data
        .labels
        .into_iter()
        .filter_map(|(k, v)| {
            let trimmed = v.trim();
            if trimmed.is_empty() || color_info(&k).is_none() {
                None
            } else {
                Some((k, trimmed.to_string()))
            }
        })
        .collect();
    data
}

fn parse_legend_json(json: &str) -> LegendData {
    let trimmed = json.trim();
    if trimmed.is_empty() {
        return normalize_data(LegendData::default());
    }

    if let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed)
        && let Some(obj) = value.as_object()
        && (obj.contains_key("order") || obj.contains_key("labels"))
        && let Ok(data) = serde_json::from_value::<LegendData>(value)
    {
        return normalize_data(data);
    }

    // Backwards compatibility with flat {"color": "label"} format.
    let labels = serde_json::from_str::<LegendMap>(trimmed).unwrap_or_default();
    normalize_data(LegendData {
        order: Vec::new(),
        labels,
    })
}

fn serialize_legend(data: &LegendData) -> String {
    let normalized = normalize_data(data.clone());
    serde_json::to_string(&normalized).unwrap_or_else(|_| "{}".to_string())
}

fn load_global_legend(settings: &gio::Settings) -> LegendData {
    let json = settings.string(LEGEND_GSETTINGS_KEY);
    parse_legend_json(&json)
}

fn load_document_legend(
    settings: &gio::Settings,
    metadata: Option<&papers_view::Metadata>,
) -> (LegendData, bool) {
    if let Some(metadata) = metadata
        && let Some(raw) = metadata.string(LEGEND_METADATA_KEY)
        && !raw.trim().is_empty()
    {
        return (parse_legend_json(&raw), true);
    }
    (load_global_legend(settings), false)
}

pub fn get_color_order(
    settings: &gio::Settings,
    metadata: Option<&papers_view::Metadata>,
) -> Vec<String> {
    let (data, _) = load_document_legend(settings, metadata);
    normalize_order(&data.order)
}

fn refresh_row_titles(rows: &[(String, adw::EntryRow)]) {
    for (idx, (key, row)) in rows.iter().enumerate() {
        if let Some((display_name, _)) = color_info(key) {
            row.set_title(&format!("{} ({})", gettext(display_name), idx + 1));
        }
    }
}

fn collect_legend_from_rows(rows: &[(String, adw::EntryRow)]) -> LegendData {
    let mut updated = LegendData::default();
    for (key, row) in rows.iter() {
        updated.order.push(key.clone());
        let text = row.text();
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            updated.labels.insert(key.clone(), trimmed.to_string());
        }
    }
    normalize_data(updated)
}

fn apply_legend_to_list(
    list_box: &gtk::ListBox,
    rows: &Rc<RefCell<Vec<(String, adw::EntryRow)>>>,
    data: &LegendData,
) {
    let normalized = normalize_data(data.clone());
    let mut rows_mut = rows.borrow_mut();

    for (_, row) in rows_mut.iter() {
        list_box.remove(row);
    }

    let mut reordered: Vec<(String, adw::EntryRow)> = Vec::with_capacity(rows_mut.len());
    for key in &normalized.order {
        if let Some(pos) = rows_mut.iter().position(|(k, _)| k == key) {
            let entry = rows_mut.remove(pos);
            entry.1.set_text(
                normalized
                    .labels
                    .get(key)
                    .map(String::as_str)
                    .unwrap_or(""),
            );
            list_box.append(&entry.1);
            reordered.push(entry);
        }
    }
    *rows_mut = reordered;
    refresh_row_titles(&rows_mut);
}

struct LegendEditor {
    container: gtk::Box,
    list_box: gtk::ListBox,
    rows: Rc<RefCell<Vec<(String, adw::EntryRow)>>>,
}

fn build_legend_editor(initial: &LegendData) -> LegendEditor {
    let list_box = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .build();
    list_box.add_css_class("boxed-list");

    let rows: Rc<RefCell<Vec<(String, adw::EntryRow)>>> = Rc::new(RefCell::new(Vec::new()));

    for (i, key) in initial.order.iter().enumerate() {
        let Some((display_name, hex)) = color_info(key) else {
            continue;
        };

        let prefix_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(8)
            .valign(gtk::Align::Center)
            .build();

        let drag_handle = gtk::Image::builder()
            .icon_name("list-drag-handle-symbolic")
            .valign(gtk::Align::Center)
            .margin_start(4)
            .margin_end(2)
            .tooltip_text(gettext("Drag to reorder"))
            .build();
        drag_handle.add_css_class("dim-label");
        prefix_box.append(&drag_handle);

        let swatch = SimpleColorSwatch::new();
        if let Ok(rgba) = gdk::RGBA::parse(hex) {
            swatch.set_color(rgba);
        }
        swatch.set_size_request(18, 18);
        swatch.set_valign(gtk::Align::Center);
        prefix_box.append(&swatch);

        let title = format!("{} ({})", gettext(display_name), i + 1);
        let row = adw::EntryRow::builder()
            .title(&title)
            .text(initial.labels.get(key).map(String::as_str).unwrap_or(""))
            .build();
        row.add_prefix(&prefix_box);

        // Drag source on the handle so text editing/selection in the entry still works normally.
        let drag_source = gtk::DragSource::builder()
            .actions(gdk::DragAction::MOVE)
            .build();
        let drag_key = key.clone();
        drag_source.connect_prepare(move |_, _, _| {
            Some(gdk::ContentProvider::for_value(&drag_key.to_value()))
        });
        drag_source.connect_drag_begin(glib::clone!(
            #[weak]
            row,
            move |source, _| {
                let paintable = gtk::WidgetPaintable::new(Some(&row));
                source.set_icon(Some(&paintable), 0, 0);
            }
        ));
        drag_handle.add_controller(drag_source);

        // Drop target on the row to reorder on drop.
        let drop_target = gtk::DropTarget::new(String::static_type(), gdk::DragAction::MOVE);
        let target_key = key.clone();
        drop_target.connect_drop(glib::clone!(
            #[weak]
            list_box,
            #[strong]
            rows,
            #[upgrade_or]
            false,
            move |_, value, _, _| {
                let Ok(source_key) = value.get::<String>() else {
                    return false;
                };
                if source_key == target_key {
                    return false;
                }

                let mut rows_mut = rows.borrow_mut();
                let Some(src_idx) = rows_mut.iter().position(|(k, _)| k == &source_key) else {
                    return false;
                };
                let Some(dst_idx) = rows_mut.iter().position(|(k, _)| k == &target_key) else {
                    return false;
                };

                let entry = rows_mut.remove(src_idx);
                list_box.remove(&entry.1);
                rows_mut.insert(dst_idx, entry);
                list_box.insert(&rows_mut[dst_idx].1, dst_idx as i32);

                refresh_row_titles(&rows_mut);
                true
            }
        ));
        row.add_controller(drop_target);

        list_box.append(&row);
        rows.borrow_mut().push((key.clone(), row));
    }

    let container = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .build();
    container.append(&list_box);

    LegendEditor {
        container,
        list_box,
        rows,
    }
}

pub fn show_color_legend_dialog(
    parent: &impl IsA<gtk::Widget>,
    settings: &gio::Settings,
    metadata: Option<papers_view::Metadata>,
    _display_name: Option<&str>,
) {
    let initial_global = load_global_legend(settings);
    let (initial_doc, initial_has_override) = load_document_legend(settings, metadata.as_ref());
    let has_doc_override = Rc::new(Cell::new(initial_has_override));

    let dialog = adw::Dialog::builder()
        .title(gettext("Color Legend"))
        .content_width(380)
        .build();

    let header = adw::HeaderBar::builder()
        .show_start_title_buttons(false)
        .show_end_title_buttons(false)
        .build();

    let cancel_button = gtk::Button::with_label(&gettext("Cancel"));
    cancel_button.connect_clicked(glib::clone!(
        #[weak]
        dialog,
        move |_| {
            dialog.close();
        }
    ));
    header.pack_start(&cancel_button);

    let save_button = gtk::Button::with_label(&gettext("Save"));
    save_button.add_css_class("suggested-action");
    header.pack_end(&save_button);

    // Full-width 50/50 toggle bar on its own row below the header bar
    let toggle_group = adw::ToggleGroup::builder()
        .homogeneous(true)
        .hexpand(true)
        .margin_start(16)
        .margin_end(16)
        .margin_top(12)
        .build();

    let stack = adw::ViewStack::new();

    // "Document" tab
    let doc_editor = build_legend_editor(&initial_doc);
    if metadata.is_some() {
        let doc_toggle = adw::Toggle::builder()
            .name("document")
            .label(gettext("Document"))
            .icon_name("document-edit-symbolic")
            .build();
        toggle_group.add(doc_toggle);
        stack.add_named(&doc_editor.container, Some("document"));
    }

    // "Global" tab
    let global_editor = build_legend_editor(&initial_global);
    let global_toggle = adw::Toggle::builder()
        .name("global")
        .label(gettext("Global"))
        .icon_name("preferences-system-symbolic")
        .build();
    toggle_group.add(global_toggle);
    stack.add_named(&global_editor.container, Some("global"));

    // Only show "Reset to Global" button on Document tab when an override exists
    if let Some(meta_for_reset) = metadata.clone() {
        let reset_button = gtk::Button::builder()
            .label(gettext("Reset to Global"))
            .halign(gtk::Align::Center)
            .visible(initial_has_override)
            .build();
        reset_button.add_css_class("destructive-action");

        let doc_list = doc_editor.list_box.clone();
        let doc_rows = doc_editor.rows.clone();
        let global_rows = global_editor.rows.clone();
        let has_override = has_doc_override.clone();
        reset_button.connect_clicked(glib::clone!(
            #[weak]
            reset_button,
            move |_| {
                meta_for_reset.set_string(LEGEND_METADATA_KEY, "");
                has_override.set(false);
                let current_global = collect_legend_from_rows(&global_rows.borrow());
                apply_legend_to_list(&doc_list, &doc_rows, &current_global);
                reset_button.set_visible(false);
            }
        ));
        doc_editor.container.append(&reset_button);
    }

    toggle_group.connect_active_name_notify(glib::clone!(
        #[weak]
        stack,
        move |group| {
            if let Some(name) = group.active_name() {
                stack.set_visible_child_name(&name);
            }
        }
    ));

    if metadata.is_none() {
        toggle_group.set_visible(false);
        toggle_group.set_active_name(Some("global"));
        stack.set_visible_child_name("global");
    } else {
        toggle_group.set_active_name(Some("document"));
        stack.set_visible_child_name("document");
    }

    let hint_label = gtk::Label::builder()
        .label(gettext("Drag handles to reorder keys 1–6."))
        .xalign(0.0)
        .margin_start(16)
        .margin_end(16)
        .build();
    hint_label.add_css_class("dim-label");
    hint_label.add_css_class("caption");

    let stack_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .margin_start(16)
        .margin_end(16)
        .margin_bottom(16)
        .build();
    stack_box.append(&stack);

    let body = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .build();
    body.append(&toggle_group);
    body.append(&hint_label);
    body.append(&stack_box);

    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.add_top_bar(&header);
    toolbar_view.set_content(Some(&body));
    dialog.set_child(Some(&toolbar_view));

    let settings = settings.clone();
    let doc_rows = doc_editor.rows.clone();
    let global_rows = global_editor.rows.clone();
    let has_override = has_doc_override.clone();
    save_button.connect_clicked(glib::clone!(
        #[weak]
        dialog,
        move |_| {
            let updated_global = collect_legend_from_rows(&global_rows.borrow());
            if updated_global != initial_global {
                let _ = settings.set_string(LEGEND_GSETTINGS_KEY, &serialize_legend(&updated_global));
                settings.apply();
            }

            if let Some(ref metadata) = metadata {
                let updated_doc = collect_legend_from_rows(&doc_rows.borrow());
                if updated_doc != initial_doc {
                    let baseline = if has_override.get() {
                        &initial_doc
                    } else {
                        &updated_global
                    };
                    if updated_doc != *baseline {
                        metadata.set_string(LEGEND_METADATA_KEY, &serialize_legend(&updated_doc));
                    }
                }
            }
            dialog.close();
        }
    ));

    dialog.present(Some(parent));
}
