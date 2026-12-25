/// Returns the shared font catalogue.
pub fn catalog() -> &'static std::sync::Arc<craft::font_catalog::Catalog> {
    craft::font_catalog::Catalog::global()
}

/// Opens the host's picker for a font file; set by a host whose fonts the user cannot install otherwise.
pub static ADD_FONT: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();

/// Returns the presentation theme font rows.
pub fn theme_font_rows(app: &crate::SlideApp) -> Vec<craft::font_manager::picker::HostFontRow> {
    use craft::font_manager::picker::HostFontRow;

    let Some(master) = app.session.active().and_then(|state| state.doc.masters.first()) else { return Vec::new() };
    // The key is the family the engine accepts; the role belongs only to its display label.
    [(&master.theme.fonts.major.latin, "Headings"), (&master.theme.fonts.minor.latin, "Body")]
        .into_iter()
        .map(|(family, role)| HostFontRow::face(family.clone(), format!("{family} ({role})"), None))
        .collect()
}
