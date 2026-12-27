use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Calculadora Rust",
        options,
        Box::new(|_cc| Ok(Box::new(Calculadora::default()))),
    )
}

#[derive(Default)]
struct Calculadora {
    numero_a: String,
    numero_b: String,
    resultado: String,
}

impl eframe::App for Calculadora {
    fn update(
        &mut self,
        ctx: &egui::Context,
        _frame: &mut eframe::Frame,
    ) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Calculadora Rust");

            ui.separator();

            ui.label("Primer numero:");
            ui.text_edit_singleline(&mut self.numero_a);

            ui.label("Segundo numero:");
            ui.text_edit_singleline(&mut self.numero_b);

            ui.separator();

            if ui.button("Sumar").clicked() {
                let a = self.numero_a.parse::<f64>();
                let b = self.numero_b.parse::<f64>();

                match (a, b) {
                    (Ok(a), Ok(b)) => {
                        self.resultado = format!("{}", a + b);
                    }
                    _ => {
                        self.resultado = "Entrada invalida".to_string();
                    }
                }
            }

            if ui.button("Restar").clicked() {
                let a = self.numero_a.parse::<f64>();
                let b = self.numero_b.parse::<f64>();

                match (a, b) {
                    (Ok(a), Ok(b)) => {
                        self.resultado = format!("{}", a - b);
                    }
                    _ => {
                        self.resultado = "Entrada invalida".to_string();
                    }
                }
            }

            ui.separator();

            ui.label(format!("Resultado: {}", self.resultado));
        });
    }
}
