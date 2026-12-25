use super::Dialog;

/// Help ▸ About GridCraft: the app, its contributors and the AI models that helped. The credits
/// are compiled in (`crate::credits`, docs/contributors.md).
pub(super) fn about(ui: &mut egui::Ui, d: &mut Dialog) {
    ui.horizontal(|ui| {
        for tab in ["About", "Contributors", "Models"] {
            if ui.selectable_label(d.tab == tab, tab).clicked() {
                d.tab = tab.to_string();
            }
        }
    });
    ui.separator();
    match d.tab.as_str() {
        "Contributors" => crate::credits::contributors_ui(ui),
        "Models" => crate::credits::models_ui(ui),
        _ => {
            if cfg!(target_os = "android") {
                ui.heading("Rustina Tables");
                ui.label("Version 1.4.0 — 100% Offline Android Spreadsheet");
                ui.add_space(4.0);
                ui.label("Fast, open-source, zero-permission spreadsheet powered by Rust and the GridCraft engine.");
                ui.hyperlink_to("github.com/RustinaCo/Office", "https://github.com/RustinaCo/Office");
            } else {
                ui.heading(crate::channel::name());
                ui.label(format!("Version {}", crate::channel::version()));
                if let Some(commit) = crate::channel::commit() {
                    ui.label(egui::RichText::new(format!("Built from {commit}")).small());
                }
                ui.add_space(4.0);
                ui.label("A clean-room, open-source, Rust-native spreadsheet. Part of ArtCraft.");
                ui.hyperlink_to("getartcraft.com/apps/gridcraft", "https://getartcraft.com/apps/gridcraft");
                ui.hyperlink_to("Join the ArtCraft Discord", "https://discord.gg/artcraft");
            }
        }
    }
}
