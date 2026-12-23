use crate::news::Article;

pub fn article_card(ui: &mut egui::Ui, article: Article) {
    ui.group(|ui| {
        // if let Some(url) = &article.url_to_image {
        //     ui.add(
        //         egui::Image::new(url.as_str())
        //             .max_width(ui.available_width())
        //             .max_height(200.0)
        //             .corner_radius(10),
        //     );
        // }

        ui.heading(&article.title);

        ui.horizontal(|ui| {
            ui.label("Author: ");
            ui.label(article.author.as_deref().unwrap_or(""));
            ui.separator();
            ui.label("Published At: ");
            ui.label(article.published_at.clone());
            ui.separator();
        });
        ui.separator();

        ui.label(article.description.as_deref().unwrap_or(""));

        ui.add_space(10.0);

        ui.hyperlink_to("Read more", &article.url);
    });
}
