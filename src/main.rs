#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Key, Pos2, Rect, Sense, Stroke, Vec2,
};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Hesap Makinesi")
            .with_inner_size([340.0, 520.0])
            .with_min_inner_size([340.0, 520.0])
            .with_maximize_button(false)
            .with_maximized(false)
            .with_fullscreen(false)
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/calculator.png"))
                    .expect("Embedded calculator icon must be valid PNG"),
            )
            .with_resizable(false),
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "Hesap Makinesi",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            configure_fonts(&cc.egui_ctx);
            Ok(Box::<Calculator>::default())
        }),
    )
}

#[derive(Clone)]
struct HistoryItem {
    expression: String,
    result: String,
}

struct Calculator {
    expression: String,
    answer: String,
    history: Vec<HistoryItem>,
    memory: f64,
    degrees: bool,
    scientific: bool,
    light: bool,
    show_history: bool,
    error: Option<String>,
    completed_expression: Option<String>,
}

impl Default for Calculator {
    fn default() -> Self {
        Self {
            expression: String::new(),
            answer: "0".into(),
            history: Vec::new(),
            memory: 0.0,
            degrees: true,
            scientific: false,
            light: false,
            show_history: false,
            error: None,
            completed_expression: None,
        }
    }
}

fn evaluate(input: &str, degrees: bool, previous: f64) -> Result<f64, String> {
    let mut expr = input.replace('×', "*").replace('÷', "/").replace('π', "pi");
    expr = expr.replace('−', "-").replace('√', "sqrt");
    if expr.trim().is_empty() {
        return Err("Bir işlem girin".into());
    }
    let mut ctx = meval::Context::new();
    ctx.var("ans", previous);
    ctx.func("sin", move |x| {
        if degrees {
            x.to_radians().sin()
        } else {
            x.sin()
        }
    });
    ctx.func("cos", move |x| {
        if degrees {
            x.to_radians().cos()
        } else {
            x.cos()
        }
    });
    ctx.func("tan", move |x| {
        if degrees {
            x.to_radians().tan()
        } else {
            x.tan()
        }
    });
    ctx.func("asin", move |x| {
        let r = x.asin();
        if degrees {
            r.to_degrees()
        } else {
            r
        }
    });
    ctx.func("acos", move |x| {
        let r = x.acos();
        if degrees {
            r.to_degrees()
        } else {
            r
        }
    });
    ctx.func("atan", move |x| {
        let r = x.atan();
        if degrees {
            r.to_degrees()
        } else {
            r
        }
    });
    ctx.func("ln", |x| x.ln());
    ctx.func("log", |x| x.log10());
    ctx.func("fact", |x| {
        if x < 0.0 || x.fract() != 0.0 || x > 170.0 {
            return f64::NAN;
        }
        (1..=x as u32).fold(1.0, |acc, n| acc * n as f64)
    });
    let result =
        meval::eval_str_with_context(&expr, ctx).map_err(|_| "Geçersiz ifade".to_string())?;
    if !result.is_finite() {
        return Err("Tanımsız sonuç".into());
    }
    Ok(result)
}

fn format_number(x: f64) -> String {
    if x == 0.0 {
        return "0".to_string();
    }
    if x.abs() >= 1e12 || x.abs() < 1e-7 {
        return format!("{x:.7e}");
    }
    let s = format!("{x:.10}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

impl Calculator {
    fn current_value(&self) -> f64 {
        evaluate(
            &self.expression,
            self.degrees,
            self.answer.parse().unwrap_or(0.0),
        )
        .unwrap_or_else(|_| self.answer.parse().unwrap_or(0.0))
    }

    fn insert(&mut self, value: &str) {
        self.error = None;
        self.completed_expression = None;
        self.expression.push_str(value);
    }

    fn action(&mut self, action: &str) {
        match action {
            "AC" => {
                self.expression.clear();
                self.answer = "0".into();
                self.error = None;
                self.completed_expression = None;
            }
            "⌫" | "DEL" => {
                self.expression.pop();
                self.error = None;
                self.completed_expression = None;
            }
            "=" => {
                match evaluate(
                    &self.expression,
                    self.degrees,
                    self.answer.parse().unwrap_or(0.0),
                ) {
                    Ok(value) => {
                        let result = format_number(value);
                        self.completed_expression = Some(self.expression.clone());
                        self.history.insert(
                            0,
                            HistoryItem {
                                expression: self.expression.clone(),
                                result: result.clone(),
                            },
                        );
                        self.history.truncate(50);
                        self.answer = result.clone();
                        self.expression = result;
                        self.error = None;
                    }
                    Err(message) => self.error = Some(message),
                }
            }
            "x²" => {
                self.completed_expression = None;
                if !self.expression.is_empty() {
                    self.expression = format!("({})^2", self.expression);
                }
            }
            "1/x" => {
                self.completed_expression = None;
                if !self.expression.is_empty() {
                    self.expression = format!("1/({})", self.expression);
                }
            }
            "+/−" => {
                self.completed_expression = None;
                if !self.expression.is_empty() {
                    self.expression = format!("-({})", self.expression);
                } else {
                    self.insert("-");
                }
            }
            "%" => {
                self.completed_expression = None;
                if !self.expression.is_empty() {
                    self.expression = format!("({})/100", self.expression);
                }
            }
            "MC" => self.memory = 0.0,
            "MR" => self.insert(&format_number(self.memory)),
            "M+" => self.memory += self.current_value(),
            "M−" => self.memory -= self.current_value(),
            "MS" => self.memory = self.current_value(),
            "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "sqrt" | "ln" | "log" | "fact" => {
                self.insert(&format!("{action}("))
            }
            _ => self.insert(action),
        }
    }

    fn colors(&self) -> Palette {
        if self.light {
            Palette {
                bg: hex(0xf3f3f3),
                text: hex(0x1b1b1b),
                muted: hex(0x616161),
                number: hex(0xffffff),
                number_hover: hex(0xe7e7e7),
                function: hex(0xf9f9f9),
                function_hover: hex(0xe9e9e9),
                accent: hex(0x0078d4),
                accent_text: Color32::WHITE,
                border: hex(0xd9d9d9),
            }
        } else {
            Palette {
                bg: hex(0x202020),
                text: hex(0xf8f8f8),
                muted: hex(0xa6a6a6),
                number: hex(0x3b3b3b),
                number_hover: hex(0x323232),
                function: hex(0x323232),
                function_hover: hex(0x3b3b3b),
                accent: hex(0x4cc2ff),
                accent_text: hex(0x10222f),
                border: hex(0x4c4c4c),
            }
        }
    }

    fn set_mode(&mut self, ctx: &egui::Context, scientific: bool) {
        if self.scientific != scientific {
            self.scientific = scientific;
            self.show_history = false;
            let size = if scientific {
                [440.0, 560.0]
            } else {
                [340.0, 520.0]
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size.into()));
        }
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        let events = ctx.input(|input| input.events.clone());
        for event in events {
            match event {
                egui::Event::Text(text) => {
                    for ch in text.chars() {
                        match ch {
                            '*' => self.insert("×"),
                            '/' => self.insert("÷"),
                            '=' => self.action("="),
                            ch if ch.is_ascii_digit() || ".+-^()".contains(ch) => {
                                self.insert(&ch.to_string())
                            }
                            _ => {}
                        }
                    }
                }
                egui::Event::Key {
                    key: Key::Enter,
                    pressed: true,
                    ..
                } => self.action("="),
                egui::Event::Key {
                    key: Key::Backspace | Key::Delete,
                    pressed: true,
                    ..
                } => self.action("DEL"),
                egui::Event::Key {
                    key: Key::Escape,
                    pressed: true,
                    ..
                } => self.action("AC"),
                _ => {}
            }
        }
    }

    fn display_value(&self) -> String {
        if let Some(error) = &self.error {
            return error.clone();
        }
        if self.completed_expression.is_some() || self.expression.trim().is_empty() {
            return self.answer.clone();
        }
        let complete_part = self
            .expression
            .trim_end_matches(|c: char| matches!(c, '+' | '-' | '−' | '×' | '÷' | '*' | '/' | '^'));
        evaluate(
            complete_part,
            self.degrees,
            self.answer.parse().unwrap_or(0.0),
        )
        .map(format_number)
        .unwrap_or_else(|_| self.answer.clone())
    }

    fn draw_toolbar(&mut self, ui: &mut egui::Ui, rect: Rect, p: Palette) {
        let tab_height = 32.0;
        let tab_width = 87.0;
        let tab_y = rect.center().y - tab_height / 2.0;
        let standard = Rect::from_min_size(
            Pos2::new(rect.left(), tab_y),
            Vec2::new(tab_width, tab_height),
        );
        let scientific = standard.translate(Vec2::new(tab_width + 4.0, 0.0));
        if draw_tab(ui, standard, "Standart", !self.scientific, p, "standard") {
            self.set_mode(ui.ctx(), false);
        }
        if draw_tab(ui, scientific, "Bilimsel", self.scientific, p, "scientific") {
            self.set_mode(ui.ctx(), true);
        }

        let history_rect =
            Rect::from_min_size(Pos2::new(rect.right() - 32.0, tab_y), Vec2::splat(32.0));
        let theme_rect = history_rect.translate(Vec2::new(-36.0, 0.0));
        if draw_icon(
            ui,
            theme_rect,
            "theme",
            p,
            false,
            if self.light {
                "Koyu tema"
            } else {
                "Açık tema"
            },
        ) {
            self.light = !self.light;
        }
        if draw_icon(ui, history_rect, "history", p, self.show_history, "Geçmiş") {
            self.show_history = !self.show_history;
        }
    }

    fn draw_display(&mut self, ui: &mut egui::Ui, rect: Rect, p: Palette) {
        let painter = ui.painter();
        if self.memory != 0.0 {
            painter.text(
                Pos2::new(rect.left() + 3.0, rect.top() + 12.0),
                Align2::LEFT_TOP,
                format!("M {}", format_number(self.memory)),
                FontId::proportional(12.0),
                p.muted,
            );
        }

        if self.scientific {
            let width = 39.0;
            let top = rect.top() + 2.0;
            let deg = Rect::from_min_size(
                Pos2::new(rect.left() + 3.0, top + 19.0),
                Vec2::new(width, 24.0),
            );
            let rad = deg.translate(Vec2::new(width + 3.0, 0.0));
            if draw_tab(ui, deg, "DEG", self.degrees, p, "degrees") {
                self.degrees = true;
            }
            if draw_tab(ui, rad, "RAD", !self.degrees, p, "radians") {
                self.degrees = false;
            }
        }

        let expression = match &self.completed_expression {
            Some(completed) => format!("{completed} ="),
            None => self.expression.clone(),
        };
        let expression_size = if expression.chars().count() > 34 {
            12.0
        } else {
            15.0
        };
        ui.painter().text(
            Pos2::new(rect.right() - 2.0, rect.bottom() - 82.0),
            Align2::RIGHT_TOP,
            expression,
            FontId::proportional(expression_size),
            p.muted,
        );

        let value = self.display_value();
        let length = value.chars().count();
        let font_size = if self.error.is_some() {
            21.0
        } else if length > 19 {
            23.0
        } else if length > 14 {
            29.0
        } else if length > 11 {
            35.0
        } else {
            42.0
        };
        ui.painter().text(
            Pos2::new(rect.right() - 2.0, rect.bottom() - 4.0),
            Align2::RIGHT_BOTTOM,
            value,
            FontId::new(font_size, FontFamily::Name("calculator-result".into())),
            if self.error.is_some() {
                hex(0xff7777)
            } else {
                p.text
            },
        );
    }

    fn draw_memory(&mut self, ui: &mut egui::Ui, rect: Rect, p: Palette) {
        let keys = ["MC", "MR", "MS", "M+", "M−"];
        let gap = 4.0;
        let width = (rect.width() - gap * 4.0) / 5.0;
        for (i, key) in keys.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(rect.left() + i as f32 * (width + gap), rect.top()),
                Vec2::new(width, rect.height()),
            );
            if draw_key(ui, r, key, p, ("memory", i)) {
                self.action(key);
            }
        }
    }

    fn draw_grid<const ROWS: usize, const COLS: usize>(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        rows: [[&str; COLS]; ROWS],
        p: Palette,
        group: &'static str,
    ) {
        let gap = 4.0;
        let width = (rect.width() - gap * (COLS - 1) as f32) / COLS as f32;
        let height = (rect.height() - gap * (ROWS - 1) as f32) / ROWS as f32;
        for (row, entries) in rows.iter().enumerate() {
            for (col, label) in entries.iter().enumerate() {
                let cell = Rect::from_min_size(
                    Pos2::new(
                        rect.left() + col as f32 * (width + gap),
                        rect.top() + row as f32 * (height + gap),
                    ),
                    Vec2::new(width, height),
                );
                if draw_key(ui, cell, label, p, (group, row, col)) {
                    self.action(if *label == "x^y" { "^" } else { label });
                }
            }
        }
    }

    fn draw_history(&mut self, ctx: &egui::Context, p: Palette) {
        let screen = ctx.screen_rect();
        let overlay_height = if self.scientific { 310.0 } else { 300.0 };
        let overlay_size = Vec2::new(screen.width() - 24.0, overlay_height);
        let overlay_position = Pos2::new(
            screen.left() + 12.0,
            screen.bottom() - overlay_height - 12.0,
        );
        egui::Window::new("Geçmiş")
            .id(egui::Id::new("history-drawer"))
            .title_bar(false)
            .resizable(false)
            .movable(false)
            .collapsible(false)
            .fixed_pos(overlay_position)
            .fixed_size(overlay_size)
            .frame(
                egui::Frame::new()
                    .fill(p.function)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(12)),
            )
            .show(ctx, |ui| {
                ui.set_min_width(overlay_size.x - 24.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Geçmiş")
                            .size(16.0)
                            .strong()
                            .color(p.text),
                    );
                    if ui.small_button("Temizle").clicked() {
                        self.history.clear();
                    }
                    if ui.small_button("Kapat").clicked() {
                        self.show_history = false;
                    }
                });
                ui.separator();
                let mut picked = None;
                egui::ScrollArea::vertical()
                    .max_height(overlay_height - 64.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if self.history.is_empty() {
                            ui.label(
                                egui::RichText::new("Henüz işlem geçmişi yok.").color(p.muted),
                            );
                        }
                        for item in &self.history {
                            ui.add_space(6.0);
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new(&item.expression)
                                            .size(13.0)
                                            .color(p.muted),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                            {
                                picked = Some(item.clone());
                            }
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new(&item.result)
                                            .size(19.0)
                                            .strong()
                                            .color(p.text),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                            {
                                picked = Some(item.clone());
                            }
                            ui.separator();
                        }
                    });
                if let Some(item) = picked {
                    self.expression = item.result.clone();
                    self.answer = item.result;
                    self.completed_expression = Some(item.expression);
                    self.error = None;
                    self.show_history = false;
                }
            });
    }
}

#[derive(Clone, Copy)]
struct Palette {
    bg: Color32,
    text: Color32,
    muted: Color32,
    number: Color32,
    number_hover: Color32,
    function: Color32,
    function_hover: Color32,
    accent: Color32,
    accent_text: Color32,
    border: Color32,
}

fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let try_font = |fonts: &mut egui::FontDefinitions, name: &str, file: &str| -> bool {
        match std::fs::read(file) {
            Ok(bytes) => {
                fonts
                    .font_data
                    .insert(name.to_owned(), egui::FontData::from_owned(bytes).into());
                true
            }
            Err(_) => false,
        }
    };
    let ui_font = try_font(&mut fonts, "win-segoe", r"C:\Windows\Fonts\segoeui.ttf");
    let symbols = try_font(&mut fonts, "win-symbols", r"C:\Windows\Fonts\seguisym.ttf");
    let bold = try_font(
        &mut fonts,
        "win-segoe-bold",
        r"C:\Windows\Fonts\segoeuib.ttf",
    );
    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    if ui_font {
        proportional.insert(0, "win-segoe".into());
    }
    if symbols {
        proportional.insert(if ui_font { 1 } else { 0 }, "win-symbols".into());
    }
    let mut result_fonts = Vec::new();
    if bold {
        result_fonts.push("win-segoe-bold".to_owned());
    }
    result_fonts.extend(proportional.iter().cloned());
    fonts
        .families
        .insert(FontFamily::Name("calculator-result".into()), result_fonts);
    ctx.set_fonts(fonts);
}

fn draw_tab(
    ui: &mut egui::Ui,
    rect: Rect,
    text: &str,
    active: bool,
    p: Palette,
    id: &'static str,
) -> bool {
    let response = ui
        .interact(rect, egui::Id::new(("tab", id)), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let fill = if active {
        p.number
    } else if response.hovered() {
        p.function_hover
    } else {
        p.bg
    };
    ui.painter().rect_filled(rect, CornerRadius::same(6), fill);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(if rect.height() < 28.0 { 12.0 } else { 14.0 }),
        if active { p.text } else { p.muted },
    );
    response.clicked()
}

fn draw_key(
    ui: &mut egui::Ui,
    rect: Rect,
    label: &str,
    p: Palette,
    id: impl std::hash::Hash,
) -> bool {
    let response = ui
        .interact(rect, ui.make_persistent_id(("key", id)), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let number = label.chars().all(|c| c.is_ascii_digit()) || matches!(label, "." | "+/−");
    let equal = label == "=";
    let fill = if equal {
        if response.hovered() {
            p.accent.gamma_multiply(0.88)
        } else {
            p.accent
        }
    } else if number {
        if response.hovered() {
            p.number_hover
        } else {
            p.number
        }
    } else if response.hovered() {
        p.function_hover
    } else {
        p.function
    };
    ui.painter().rect_filled(rect, CornerRadius::same(6), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(0.5_f32, p.border),
        egui::StrokeKind::Inside,
    );
    let font_size = if rect.height() < 34.0 {
        13.0
    } else if rect.height() < 47.0 {
        17.0
    } else {
        19.0
    };
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(if equal { font_size + 2.0 } else { font_size }),
        if equal { p.accent_text } else { p.text },
    );
    response.clicked()
}

fn draw_icon(
    ui: &mut egui::Ui,
    rect: Rect,
    kind: &'static str,
    p: Palette,
    active: bool,
    tooltip: &'static str,
) -> bool {
    let response = ui
        .interact(rect, egui::Id::new(("icon", kind)), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip);
    let bg = if active || response.hovered() {
        p.number
    } else {
        p.bg
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(6), bg);
    let center = rect.center();
    let stroke = Stroke::new(1.6_f32, p.text);
    match kind {
        "history" => {
            painter.circle_stroke(center, 8.0, stroke);
            painter.line_segment([center, center + Vec2::new(0.0, -4.5)], stroke);
            painter.line_segment([center, center + Vec2::new(4.0, 2.5)], stroke);
        }
        "theme" => {
            painter.circle_stroke(center, 5.0, stroke);
            for i in 0..8 {
                let angle = i as f32 * std::f32::consts::TAU / 8.0;
                let direction = Vec2::new(angle.cos(), angle.sin());
                painter.line_segment(
                    [center + direction * 8.0, center + direction * 10.5],
                    stroke,
                );
            }
        }
        _ => {}
    }
    response.clicked()
}

impl eframe::App for Calculator {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_keyboard(ctx);
        let p = self.colors();
        ctx.style_mut(|style| {
            style.visuals.panel_fill = p.bg;
            style.visuals.window_fill = p.function;
            style.visuals.override_text_color = Some(p.text);
            style.visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
        });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg))
            .show(ctx, |ui| {
                let body = ui.max_rect().shrink(12.0);
                let width = body.width();
                let toolbar = Rect::from_min_size(body.min, Vec2::new(width, 34.0));
                self.draw_toolbar(ui, toolbar, p);

                let key_height = if self.scientific { 41.0 } else { 55.0 };
                let main_height = 5.0 * key_height + 4.0 * 4.0;
                let keys = Rect::from_min_size(
                    Pos2::new(body.left(), body.bottom() - main_height),
                    Vec2::new(width, main_height),
                );
                let memory = Rect::from_min_size(
                    Pos2::new(body.left(), keys.top() - 32.0),
                    Vec2::new(width, 26.0),
                );
                let scientific = if self.scientific {
                    let science_height = 4.0 * 28.0 + 3.0 * 4.0;
                    Some(Rect::from_min_size(
                        Pos2::new(body.left(), memory.top() - science_height - 6.0),
                        Vec2::new(width, science_height),
                    ))
                } else {
                    None
                };
                let display_end = scientific.map_or(memory.top() - 6.0, |r| r.top() - 6.0);
                let display = Rect::from_min_max(
                    Pos2::new(body.left(), toolbar.bottom() + 6.0),
                    Pos2::new(body.right(), display_end),
                );
                self.draw_display(ui, display, p);
                self.draw_memory(ui, memory, p);

                if let Some(rect) = scientific {
                    self.draw_grid(
                        ui,
                        rect,
                        [
                            ["sin", "cos", "tan", "(", ")"],
                            ["asin", "acos", "atan", "π", "e"],
                            ["ln", "log", "sqrt", "x²", "x^y"],
                            ["fact", "1/x", "%", "M+", "M−"],
                        ],
                        p,
                        "scientific",
                    );
                }

                self.draw_grid(
                    ui,
                    keys,
                    [
                        ["AC", "DEL", "%", "÷"],
                        ["7", "8", "9", "×"],
                        ["4", "5", "6", "−"],
                        ["1", "2", "3", "+"],
                        ["+/−", "0", ".", "="],
                    ],
                    p,
                    "main",
                );
            });

        if self.show_history {
            self.draw_history(ctx, p);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calculations() {
        assert_eq!(evaluate("2+3×4", true, 0.0).unwrap(), 14.0);
        assert!((evaluate("sin(30)", true, 0.0).unwrap() - 0.5).abs() < 1e-10);
        assert!((evaluate("cos(pi)", false, 0.0).unwrap() + 1.0).abs() < 1e-10);
        assert_eq!(evaluate("fact(5)", true, 0.0).unwrap(), 120.0);
        assert_eq!(evaluate("ans+2", true, 4.0).unwrap(), 6.0);
        assert!(evaluate("1/0", true, 0.0).is_err());
    }
}
