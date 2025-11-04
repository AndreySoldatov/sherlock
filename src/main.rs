use std::io::{prelude::*};

use rayon::prelude::*;

use eframe::egui;
use egui::{Grid, Image, Sense, TextureHandle, Ui};
use image::{DynamicImage, EncodableLayout, ImageBuffer, Rgb};

fn main() {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native("My egui App", native_options, Box::new(|cc| {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        Ok(Box::new(MyEguiApp::new(cc)))
    })).ok();
}

struct MyEguiApp {
    textures: Vec<TextureHandle>,
    image_size: f32,

    image_selected: Option<usize>,

    archive_name: String,
}

impl MyEguiApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut file_buffers = Vec::new();

        let archive_path = std::env::args().nth(1).unwrap();
        if !archive_path.ends_with(".zip") {
            panic!("File must be a zip!");
        }
        let file = std::fs::File::open(&archive_path).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();

        for i in 0..archive.len() {
            let mut file = archive.by_index(i).unwrap();
            
            let extensions: Vec<&str> = image::ImageFormat::all().map(|f| f.extensions_str().to_vec()).flatten().collect();

            if extensions.contains(&file.name().rsplit('.').next().unwrap()) {
                let mut buffer = Vec::new();
                file.read_to_end(&mut buffer).expect("Cannot read archive file to buffer");

                file_buffers.push((file.name().to_string(), buffer));
            }
        }

        let images: Vec<(String, ImageBuffer<Rgb<u8>, std::vec::Vec<u8>>)> = file_buffers.par_iter()
            .map(|(name, buf)| {
                let orig_image = image::load_from_memory(buf).expect("Cannot parse jpeg image");

                let resized_image = if orig_image.width() > 1500 || orig_image.height() > 1500 {
                    orig_image.resize(1500, 1500, image::imageops::FilterType::Lanczos3)
                } else {
                    orig_image
                };

                let image = match resized_image {
                    DynamicImage::ImageRgb8(image) => image,
                    other => other.to_rgb8(),
                };

                (name.clone(), image)
            }).collect();

        Self {
            textures: images.iter().map(|(name, image)| {
                cc.egui_ctx.load_texture(name, egui::ColorImage::from_rgb([image.width() as usize, image.height() as usize], image.as_bytes()), Default::default())
            }).collect(),
            image_size: 400.0,
            image_selected: None,
            archive_name: std::path::Path::new(&archive_path).file_name().unwrap().to_string_lossy().to_string()
        }
    }

    fn draw_grid(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        let spacing = ui.spacing().item_spacing.x;
        let cols = (width / (self.image_size + spacing)) as usize;

        ui.horizontal(|ui| {
            if ui.button("+").clicked() {
                self.image_size += 50.0;
                self.image_size = self.image_size.min(1500.0)
            }
            if ui.button("-").clicked() {
                self.image_size -= 50.0;
                self.image_size = self.image_size.max(100.0)
            }

            ui.label(&self.archive_name)
        });

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                Grid::new("image_grid")
                    .num_columns(cols)
                    .striped(false)
                    .show(ui, |ui| {
                        for (i, tex) in self.textures.iter().enumerate() {
                            let image = ui.add(egui::Image::new(tex).sense(Sense::click()).fit_to_exact_size([self.image_size, self.image_size].into())).on_hover_text(tex.name());
                            
                            if image.clicked() {
                                self.image_selected = Some(i)
                            }
                            
                            if (i + 1) % cols == 0 {
                                ui.end_row();
                            }
                        }
                    })
            });
    }

    fn draw_image(&mut self, ui: &mut Ui) {
        let i = self.image_selected.unwrap();
        let image = ui.add(Image::new(&self.textures[i]).sense(Sense::click()).fit_to_exact_size(ui.available_size()));

        if image.clicked() {
            self.image_selected = None;
        }
    }
}

impl eframe::App for MyEguiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            match self.image_selected {
                Some(_) => self.draw_image(ui),
                None => self.draw_grid(ui)
            }
        });
    }
}
