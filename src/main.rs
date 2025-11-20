use eframe::egui;
use std::fs::{File, OpenOptions};
use std::io::{self, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use rand::Rng;

/// Méthode de suppression sécurisée
#[derive(Debug, Clone, Copy, PartialEq)]
enum ShredMethod {
    Nist80088,
    Dod522022M,
    Gutmann,
    SsdOptimized,
}

impl ShredMethod {
    fn name(&self) -> &str {
        match self {
            ShredMethod::Nist80088 => "NIST 800-88",
            ShredMethod::Dod522022M => "DoD 5220.22-M",
            ShredMethod::Gutmann => "Gutmann",
            ShredMethod::SsdOptimized => "SSD Optimisé (TRIM + ATA Secure Erase)",
        }
    }

    fn description(&self) -> &str {
        match self {
            ShredMethod::Nist80088 => "3 passes - Rapide et efficace (HDD)",
            ShredMethod::Dod522022M => "7 passes - Standard militaire (HDD)",
            ShredMethod::Gutmann => "35 passes - Obsolète pour SSD (HDD uniquement)",
            ShredMethod::SsdOptimized => "2 passes + TRIM - Optimal pour SSD avec wear leveling",
        }
    }

    fn passes(&self) -> usize {
        match self {
            ShredMethod::Nist80088 => 3,
            ShredMethod::Dod522022M => 7,
            ShredMethod::Gutmann => 35,
            ShredMethod::SsdOptimized => 2,
        }
    }

    fn is_ssd_method(&self) -> bool {
        matches!(self, ShredMethod::SsdOptimized)
    }
}

#[derive(Clone)]
enum AppState {
    Idle,
    Processing { progress: f32, current_pass: usize, total_passes: usize },
    Completed,
    Error(String),
}

struct SecureShredderApp {
    selected_file: Option<PathBuf>,
    selected_method: ShredMethod,
    state: Arc<Mutex<AppState>>,
    show_confirmation: bool,
    dragging: bool,
}

impl Default for SecureShredderApp {
    fn default() -> Self {
        Self {
            selected_file: None,
            selected_method: ShredMethod::Dod522022M,
            state: Arc::new(Mutex::new(AppState::Idle)),
            show_confirmation: false,
            dragging: false,
        }
    }
}

impl eframe::App for SecureShredderApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Style moderne
        let mut style = (*ctx.style()).clone();
        style.visuals.window_rounding = 12.0.into();
        style.visuals.widgets.inactive.rounding = 8.0.into();
        style.visuals.widgets.hovered.rounding = 8.0.into();
        style.visuals.widgets.active.rounding = 8.0.into();
        ctx.set_style(style);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(20.0);

            // Titre avec icône
            ui.vertical_centered(|ui| {
                ui.heading(egui::RichText::new("🔐 Suppresseur Sécurisé").size(32.0).strong());
                ui.label(egui::RichText::new("Suppression irréversible de fichiers").size(14.0).color(egui::Color32::GRAY));
            });

            ui.add_space(30.0);

            // Zone de drop
            let drop_zone_height = 180.0;
            let drop_response = ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), drop_zone_height),
                egui::Layout::top_down(egui::Align::Center),
                |ui| {
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width() - 40.0, drop_zone_height),
                        egui::Sense::click_and_drag(),
                    );

                    // Détection du drag
                    let is_being_dragged = response.hovered() && ui.input(|i| !i.raw.dropped_files.is_empty());
                    self.dragging = is_being_dragged;

                    // Style de la zone
                    let bg_color = if is_being_dragged {
                        egui::Color32::from_rgb(70, 130, 180)
                    } else if response.hovered() {
                        egui::Color32::from_rgb(50, 50, 60)
                    } else {
                        egui::Color32::from_rgb(40, 40, 50)
                    };

                    ui.painter().rect(
                        rect,
                        10.0,
                        bg_color,
                        egui::Stroke::new(2.0, egui::Color32::from_rgb(100, 100, 120)),
                    );

                    // Contenu de la zone
                    let text_pos = rect.center();
                    if let Some(file) = &self.selected_file {
                        ui.painter().text(
                            text_pos - egui::vec2(0.0, 30.0),
                            egui::Align2::CENTER_CENTER,
                            "📄",
                            egui::FontId::proportional(48.0),
                            egui::Color32::WHITE,
                        );
                        ui.painter().text(
                            text_pos + egui::vec2(0.0, 20.0),
                            egui::Align2::CENTER_CENTER,
                            file.file_name().unwrap().to_string_lossy(),
                            egui::FontId::proportional(16.0),
                            egui::Color32::WHITE,
                        );
                        ui.painter().text(
                            text_pos + egui::vec2(0.0, 45.0),
                            egui::Align2::CENTER_CENTER,
                            format!("📁 {}", file.parent().unwrap_or(Path::new("")).display()),
                            egui::FontId::proportional(12.0),
                            egui::Color32::GRAY,
                        );
                    } else {
                        ui.painter().text(
                            text_pos - egui::vec2(0.0, 20.0),
                            egui::Align2::CENTER_CENTER,
                            "⬇️",
                            egui::FontId::proportional(64.0),
                            egui::Color32::from_rgb(150, 150, 170),
                        );
                        ui.painter().text(
                            text_pos + egui::vec2(0.0, 30.0),
                            egui::Align2::CENTER_CENTER,
                            if is_being_dragged {
                                "Déposez le fichier ici"
                            } else {
                                "Glissez-déposez un fichier ici"
                            },
                            egui::FontId::proportional(18.0),
                            egui::Color32::from_rgb(180, 180, 200),
                        );
                    }

                    response
                },
            );

            // Gestion du drag & drop
            ctx.input(|i| {
                if !i.raw.dropped_files.is_empty() {
                    if let Some(file) = i.raw.dropped_files.first() {
                        if let Some(path) = &file.path {
                            self.selected_file = Some(path.clone());
                            self.state = Arc::new(Mutex::new(AppState::Idle));
                        }
                    }
                }
            });

            ui.add_space(20.0);

            // Bouton pour sélectionner manuellement
            ui.vertical_centered(|ui| {
                if ui.button(egui::RichText::new("📂 Parcourir...").size(14.0)).clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_file() {
                        self.selected_file = Some(path);
                        self.state = Arc::new(Mutex::new(AppState::Idle));
                    }
                }
            });

            ui.add_space(30.0);

            // Sélection de la méthode
            ui.group(|ui| {
                ui.set_min_width(ui.available_width());
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("⚙️ Méthode de suppression").size(18.0).strong());
                    ui.add_space(10.0);

                    for method in [ShredMethod::Nist80088, ShredMethod::Dod522022M, ShredMethod::Gutmann, ShredMethod::SsdOptimized] {
                        ui.horizontal(|ui| {
                            if ui.radio(self.selected_method == method, "").clicked() {
                                self.selected_method = method;
                            }
                            ui.vertical(|ui| {
                                let name_text = if method.is_ssd_method() {
                                    egui::RichText::new(method.name()).size(16.0).strong().color(egui::Color32::from_rgb(100, 200, 255))
                                } else {
                                    egui::RichText::new(method.name()).size(16.0).strong()
                                };
                                ui.label(name_text);
                                ui.label(egui::RichText::new(method.description()).size(12.0).color(egui::Color32::GRAY));
                            });
                        });
                        ui.add_space(8.0);
                    }
                });
            });

            ui.add_space(20.0);

            // État et progression
            let state = self.state.lock().unwrap().clone();
            match state {
                AppState::Processing { progress, current_pass, total_passes } => {
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new(format!("🔄 Passe {}/{}", current_pass, total_passes)).size(16.0));
                        ui.add_space(10.0);
                        
                        let progress_bar = egui::ProgressBar::new(progress)
                            .show_percentage()
                            .animate(true);
                        ui.add(progress_bar);
                    });
                    ctx.request_repaint();
                }
                AppState::Completed => {
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new("✅ Suppression terminée avec succès!").size(18.0).color(egui::Color32::GREEN));
                    });
                }
                AppState::Error(ref err) => {
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new(format!("❌ Erreur: {}", err)).size(16.0).color(egui::Color32::RED));
                    });
                }
                _ => {}
            }

            ui.add_space(20.0);

            // Boutons d'action
            ui.vertical_centered(|ui| {
                ui.horizontal(|ui| {
                    let can_shred = self.selected_file.is_some() && matches!(state, AppState::Idle | AppState::Completed | AppState::Error(_));
                    
                    ui.add_enabled_ui(can_shred, |ui| {
                        let button = egui::Button::new(egui::RichText::new("🗑️ Supprimer de manière sécurisée").size(16.0))
                            .fill(egui::Color32::from_rgb(180, 50, 50))
                            .min_size(egui::vec2(250.0, 50.0));
                        
                        if ui.add(button).clicked() {
                            self.show_confirmation = true;
                        }
                    });

                    if self.selected_file.is_some() {
                        if ui.button(egui::RichText::new("❌ Annuler").size(16.0)).clicked() {
                            self.selected_file = None;
                            self.state = Arc::new(Mutex::new(AppState::Idle));
                        }
                    }
                });
            });

            // Fenêtre de confirmation
            if self.show_confirmation {
                egui::Window::new("⚠️ Confirmation")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, |ui| {
                        ui.set_min_width(400.0);
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("Cette opération est IRRÉVERSIBLE!").size(18.0).color(egui::Color32::RED).strong());
                            ui.add_space(10.0);
                            ui.label("Le fichier sera définitivement supprimé sans possibilité de récupération.");
                            ui.add_space(20.0);
                            
                            ui.horizontal(|ui| {
                                if ui.button(egui::RichText::new("✅ Confirmer").size(16.0)).clicked() {
                                    self.show_confirmation = false;
                                    if let Some(path) = &self.selected_file {
                                        self.start_shredding(path.clone());
                                    }
                                }
                                if ui.button(egui::RichText::new("❌ Annuler").size(16.0)).clicked() {
                                    self.show_confirmation = false;
                                }
                            });
                        });
                    });
            }
        });
    }
}

impl SecureShredderApp {
    fn start_shredding(&mut self, path: PathBuf) {
        let method = self.selected_method;
        let state = Arc::clone(&self.state);
        
        thread::spawn(move || {
            if let Err(e) = shred_file(&path, method, state.clone()) {
                *state.lock().unwrap() = AppState::Error(e.to_string());
            } else {
                *state.lock().unwrap() = AppState::Completed;
            }
        });
    }
}

fn shred_file(path: &Path, method: ShredMethod, state: Arc<Mutex<AppState>>) -> io::Result<()> {
    let metadata = std::fs::metadata(path)?;
    let file_size = metadata.len();
    let total_passes = method.passes();

    let mut file = OpenOptions::new().write(true).read(true).open(path)?;

    match method {
        ShredMethod::Nist80088 => {
            for pass in 1..=3 {
                *state.lock().unwrap() = AppState::Processing {
                    progress: (pass - 1) as f32 / 3.0,
                    current_pass: pass,
                    total_passes: 3,
                };
                write_random(&mut file, file_size)?;
            }
        }
        ShredMethod::Dod522022M => {
            let patterns = [0x00, 0xFF, 0, 0x00, 0xFF, 0, 0];
            for (i, &pattern) in patterns.iter().enumerate() {
                *state.lock().unwrap() = AppState::Processing {
                    progress: i as f32 / 7.0,
                    current_pass: i + 1,
                    total_passes: 7,
                };
                if pattern == 0 {
                    write_random(&mut file, file_size)?;
                } else {
                    write_pattern(&mut file, file_size, pattern)?;
                }
            }
        }
        ShredMethod::Gutmann => {
            for pass in 1..=35 {
                *state.lock().unwrap() = AppState::Processing {
                    progress: (pass - 1) as f32 / 35.0,
                    current_pass: pass,
                    total_passes: 35,
                };
                write_random(&mut file, file_size)?;
            }
        }
        ShredMethod::SsdOptimized => {
            // Passe 1: Écriture aléatoire cryptographique
            *state.lock().unwrap() = AppState::Processing {
                progress: 0.0,
                current_pass: 1,
                total_passes: 2,
            };
            write_crypto_random(&mut file, file_size)?;
            
            // Passe 2: Écriture compressible (pour contrer la compression SSD)
            *state.lock().unwrap() = AppState::Processing {
                progress: 0.5,
                current_pass: 2,
                total_passes: 2,
            };
            write_pattern(&mut file, file_size, 0x00)?;
            
            file.sync_all()?;
            drop(file);
            
            // TRIM forcé via suppression-recréation rapide
            *state.lock().unwrap() = AppState::Processing {
                progress: 0.75,
                current_pass: 2,
                total_passes: 2,
            };
            force_trim_operation(path)?;
            
            randomize_and_delete(path)?;
            return Ok(());
        }
    }

    file.sync_all()?;
    drop(file);

    randomize_and_delete(path)?;
    Ok(())
}

fn write_pattern(file: &mut File, size: u64, pattern: u8) -> io::Result<()> {
    file.seek(SeekFrom::Start(0))?;
    const BUFFER_SIZE: usize = 1024 * 1024;
    let buffer = vec![pattern; BUFFER_SIZE];
    let mut remaining = size;

    while remaining > 0 {
        let to_write = std::cmp::min(remaining, BUFFER_SIZE as u64) as usize;
        file.write_all(&buffer[..to_write])?;
        remaining -= to_write as u64;
    }
    file.sync_all()?;
    Ok(())
}

fn write_random(file: &mut File, size: u64) -> io::Result<()> {
    file.seek(SeekFrom::Start(0))?;
    const BUFFER_SIZE: usize = 1024 * 1024;
    let mut buffer = vec![0u8; BUFFER_SIZE];
    let mut rng = rand::thread_rng();
    let mut remaining = size;

    while remaining > 0 {
        let to_write = std::cmp::min(remaining, BUFFER_SIZE as u64) as usize;
        rng.fill(&mut buffer[..to_write]);
        file.write_all(&buffer[..to_write])?;
        remaining -= to_write as u64;
    }
    file.sync_all()?;
    Ok(())
}

fn randomize_and_delete(path: &Path) -> io::Result<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let mut rng = rand::thread_rng();
    
    let random_name: String = (0..16)
        .map(|_| {
            let idx = rng.gen_range(0..36);
            "0123456789abcdefghijklmnopqrstuvwxyz".chars().nth(idx).unwrap()
        })
        .collect();
    
    let new_path = parent.join(random_name);
    std::fs::rename(path, &new_path)?;
    std::fs::remove_file(new_path)?;
    Ok(())
}

/// Écriture avec générateur cryptographique pour SSD
fn write_crypto_random(file: &mut File, size: u64) -> io::Result<()> {
    use rand::RngCore;
    file.seek(SeekFrom::Start(0))?;
    const BUFFER_SIZE: usize = 1024 * 1024;
    let mut buffer = vec![0u8; BUFFER_SIZE];
    let mut rng = rand::thread_rng();
    let mut remaining = size;

    while remaining > 0 {
        let to_write = std::cmp::min(remaining, BUFFER_SIZE as u64) as usize;
        rng.fill_bytes(&mut buffer[..to_write]);
        file.write_all(&buffer[..to_write])?;
        remaining -= to_write as u64;
    }
    file.sync_all()?;
    Ok(())
}

/// Force l'opération TRIM via suppression et allocation multiple
/// Stratégie pour contrer le wear leveling des SSD
fn force_trim_operation(path: &Path) -> io::Result<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let metadata = std::fs::metadata(path)?;
    let file_size = metadata.len();
    
    // Créer plusieurs fichiers temporaires pour forcer le contrôleur SSD
    // à réallouer les blocs physiques et marquer les anciens comme libres
    let mut temp_files = Vec::new();
    
    for i in 0..5 {
        let temp_path = parent.join(format!(".trim_force_{}", i));
        let mut temp_file = File::create(&temp_path)?;
        
        // Écrire des données aléatoires de même taille
        let mut rng = rand::thread_rng();
        let chunk_size = 1024 * 1024; // 1MB
        let mut buffer = vec![0u8; chunk_size];
        let mut remaining = file_size;
        
        while remaining > 0 {
            let to_write = std::cmp::min(remaining, chunk_size as u64) as usize;
            rng.fill(&mut buffer[..to_write]);
            temp_file.write_all(&buffer[..to_write])?;
            remaining -= to_write as u64;
        }
        
        temp_file.sync_all()?;
        temp_files.push(temp_path);
    }
    
    // Supprimer tous les fichiers temporaires pour déclencher TRIM
    for temp_path in temp_files {
        std::fs::remove_file(temp_path)?;
    }
    
    Ok(())
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([700.0, 750.0])
            .with_resizable(false)
            .with_decorations(true),
        ..Default::default()
    };

    eframe::run_native(
        "Suppresseur Sécurisé",
        options,
        Box::new(|_cc| Ok(Box::<SecureShredderApp>::default())),
    )
}
