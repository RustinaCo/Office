//! Renders the title and a content slide of every illustrated theme: `theme_sheet OUT_DIR`.
use deckcraft_engine::Session;
use serde_json::json;

fn main() {
    let out = std::env::args().nth(1).expect("OUT_DIR");
    for (k, name) in deckcraft_model::theme_art::NAMES.into_iter().enumerate() {
        let mut s = Session::new();
        s.execute("file.new", &json!({"theme": name})).unwrap();
        s.execute("slide.new", &json!({})).unwrap();
        let mut doc = deckcraft_model::Presentation::clone(&s.active().unwrap().doc);
        for (slide, texts) in doc.slides.iter_mut().zip([[name, "گزارش فروش سال ۱۴۰۵"], ["Sales by region", "Tehran leads with 42%\nاصفهان و شیراز رشد خوبی داشتند"]]) {
            let slide = std::sync::Arc::make_mut(slide);
            for (shape, text) in slide.shapes.iter_mut().filter(|s| s.ph.is_some()).zip(texts) {
                shape.text = Some(deckcraft_model::text::TextBody::from_text(text));
            }
        }
        for i in 0..2 {
            std::fs::write(format!("{out}/{k:02}_{i}.png"), deckcraft_engine::cmd::file::render_png(&doc, i, 0.45, false).0).unwrap();
        }
    }
}
