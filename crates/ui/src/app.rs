//! Главное приложение Picraft (имитация P-CAD 2006)

use crate::core::Core;
use eframe::egui;
use engine::DocumentType;
use render::{Canvas, Painter, RenderContext};

const MENU_BAR_COLOR: egui::Color32 = egui::Color32::WHITE;
const SCHEMATIC_TOOLBAR_COLOR: egui::Color32 = egui::Color32::from_rgb(245, 245, 245);

pub(crate) fn zoom_window_cursor(
    pos: Option<egui::Pos2>,
    rect: egui::Rect,
) -> Option<egui::CursorIcon> {
    pos.filter(|pos| rect.contains(*pos))
        .map(|_| egui::CursorIcon::None)
}

/// Редакторы Picraft (запускаются как отдельные программы, как в P-CAD 2006)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorKind {
    /// Редактор плат (PCB)
    Pcb,
    /// Редактор схем (Schematic)
    Schematic,
    /// Редактор символов (SymEd)
    SymEd,
}

/// Тип кнопки Placement Toolbar: (имя, команда, подсказка).
/// Команда None — не реализовано (кнопка отображается, но недоступна,
/// как недоступные пункты меню P-CAD)
type ToolboxItem = (&'static str, Option<&'static str>, &'static str);

/// PCB Placement Toolbar (P-CAD PCB UG гл. 3), в порядке списка руководства:
/// Component, Connection, Pad, Via, Line, Arc, Polygon, Point, Copper Pour,
/// Cutout, Keepout, Plane, Room, Text, Attribute, Field, Dimension.
const TOOLBOX_PCB: &[ToolboxItem] = &[
    ("Component", None, "компонент из библиотеки"),
    ("Connection", None, "соединение компонентов"),
    ("Pad", None, "контактная площадка"),
    ("Via", Some("tool.via"), "переходное отверстие"),
    ("Track", Some("tool.line"), "трасса"),
    ("Arc", Some("tool.arc"), "дуга"),
    ("Polygon", None, "полигон"),
    ("Point", None, "точка привязки"),
    ("Copper Pour", None, "область металлизации"),
    ("Cutout", None, "вырез"),
    ("Keepout", None, "запретная область"),
    ("Plane", None, "слой питания"),
    ("Room", None, "область размещения"),
    ("Text", Some("tool.text"), "текст"),
    ("Attribute", None, "атрибут"),
    ("Field", None, "поле"),
    ("Dimension", None, "размер"),
];

/// Schematic Placement Toolbar (P-CAD Schematic UG гл. 3), в порядке руководства.
const TOOLBOX_SCHEMATIC: &[ToolboxItem] = &[
    ("Part", Some("tool.symbol"), "компонент из библиотеки"),
    ("Wire", Some("tool.line"), "провод"),
    ("Bus", Some("tool.bus"), "шина"),
    ("Port", Some("tool.port"), "порт схемы"),
    ("Pin", Some("sch.place.pin"), "вывод символа (только SymEd)"),
    ("Line", Some("sch.place.line"), "линия (графика)"),
    ("Arc", Some("sch.place.arc"), "дуга"),
    ("Polygon", Some("sch.place.polygon"), "полигон"),
    ("Ref Point", Some("sch.place.ref_point"), "точка привязки"),
    ("Text", Some("tool.text"), "текст"),
    ("Attribute", Some("sch.place.attribute"), "атрибут"),
    ("Field", Some("sch.place.field"), "поле"),
    ("IEEE Symbol", Some("sch.place.ieee_symbol"), "символ IEEE"),
];

/// SymEd drawing toolbar.
const TOOLBOX_SYMED: &[ToolboxItem] = &[
    ("Pin", Some("tool.pin"), "вывод символа"),
    ("Line", Some("tool.line"), "линия символа"),
    ("Arc", None, "дуга"),
    ("Polygon", None, "полигон"),
    ("Text", Some("tool.text"), "текст"),
];

/// Набор кнопок Placement Toolbar по типу текущего документа (как отдельные
/// программы P-CAD 2006: Schematic и PCB не пересекаются)
fn toolbox_for(doc: &DocumentType) -> &'static [ToolboxItem] {
    match doc {
        DocumentType::Board(_) => TOOLBOX_PCB,
        DocumentType::Schematic(_) => TOOLBOX_SCHEMATIC,
        DocumentType::Library(_) => TOOLBOX_SYMED,
    }
}

fn tool_label_key(name: &str) -> &'static str {
    match name {
        "Select" => "tool_select",
        "Component" => "tool_component",
        "Part" => "tool_part",
        "Pad" => "tool_pad",
        "Via" => "tool_via",
        "Track" => "tool_track",
        "Wire" => "tool_wire",
        "Bus" => "tool_bus",
        "Port" => "tool_port",
        "Pin" => "tool_pin",
        "Line" => "tool_line",
        "Arc" => "tool_arc",
        "Polygon" => "tool_polygon",
        "Point" => "tool_point",
        "Ref Point" => "tool_ref_point",
        "Text" => "tool_text",
        "Attribute" => "tool_attribute",
        "Field" => "tool_field",
        "Dimension" => "tool_dimension",
        "Connection" => "tool_connection",
        "Copper Pour" => "tool_copper_pour",
        "Cutout" => "tool_cutout",
        "Keepout" => "tool_keepout",
        "Plane" => "tool_plane",
        "Room" => "tool_room",
        "IEEE Symbol" => "tool_ieee_symbol",
        _ => "tool_select",
    }
}

/// Компактная векторная пиктограмма Placement Toolbar.
///
/// Иконки намеренно рисуются через egui Painter: это сохраняет чёткость на
/// любом масштабе и позволяет одинаково отображать активное/disabled-состояние
/// без растеризации SVG при каждом кадре.
fn paint_tool_icon(ui: &egui::Ui, rect: egui::Rect, name: &str, color: egui::Color32) {
    let painter = ui.painter();
    let center = rect.center();
    let stroke = egui::Stroke::new(1.8_f32, color);
    let thin = egui::Stroke::new(1.2_f32, color);
    let inset = rect.shrink(6.0);

    match name {
        "Component" | "Part" => {
            painter.rect_stroke(inset, 2.0, stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [
                    egui::pos2(center.x, inset.top()),
                    egui::pos2(center.x, inset.bottom()),
                ],
                thin,
            );
            painter.line_segment(
                [
                    egui::pos2(inset.left(), center.y),
                    egui::pos2(inset.right(), center.y),
                ],
                thin,
            );
        }
        "Pad" => {
            painter.circle_stroke(center, 7.0, stroke);
            painter.circle_filled(center, 2.0, color);
        }
        "Via" => {
            painter.circle_stroke(center, 7.0, stroke);
            painter.circle_filled(center, 2.5, ui.visuals().panel_fill);
            painter.circle_stroke(center, 2.5, thin);
        }
        "Track" | "Wire" | "Line" => {
            painter.line_segment(
                [
                    egui::pos2(inset.left(), center.y),
                    egui::pos2(inset.right(), center.y),
                ],
                stroke,
            );
            painter.circle_filled(egui::pos2(inset.left(), center.y), 2.5, color);
            painter.circle_filled(egui::pos2(inset.right(), center.y), 2.5, color);
        }
        "Bus" => {
            for offset in [-3.0, 0.0, 3.0] {
                painter.line_segment(
                    [
                        egui::pos2(inset.left(), center.y + offset),
                        egui::pos2(inset.right(), center.y + offset),
                    ],
                    stroke,
                );
            }
        }
        "Arc" => {
            let points: [egui::Pos2; 17] = std::array::from_fn(|step| {
                let angle = 0.35_f32 + step as f32 * (2.45_f32 / 16.0);
                center + egui::vec2(angle.cos() * 8.0, angle.sin() * 8.0)
            });
            painter.line(points.to_vec(), stroke);
        }
        "Polygon" | "Plane" | "Room" => {
            let points = [
                egui::pos2(center.x, inset.top()),
                egui::pos2(inset.right(), center.y - 3.0),
                egui::pos2(center.x + 4.0, inset.bottom()),
                egui::pos2(inset.left(), center.y + 3.0),
            ];
            painter.line(points.to_vec(), stroke);
        }
        "Point" | "Ref Point" => {
            painter.line_segment(
                [
                    egui::pos2(center.x - 8.0, center.y),
                    egui::pos2(center.x + 8.0, center.y),
                ],
                thin,
            );
            painter.line_segment(
                [
                    egui::pos2(center.x, center.y - 8.0),
                    egui::pos2(center.x, center.y + 8.0),
                ],
                thin,
            );
            painter.circle_filled(center, 2.5, color);
        }
        "Copper Pour" => {
            painter.rect_stroke(inset, 2.0, stroke, egui::StrokeKind::Inside);
            for offset in [-5.0, 0.0, 5.0] {
                painter.line_segment(
                    [
                        egui::pos2(inset.left() + offset, inset.bottom()),
                        egui::pos2(inset.right() + offset, inset.top()),
                    ],
                    thin,
                );
            }
        }
        "Cutout" => {
            painter.rect_stroke(inset, 2.0, stroke, egui::StrokeKind::Inside);
            painter.line_segment([inset.left_top(), inset.right_bottom()], stroke);
        }
        "Keepout" => {
            painter.rect_stroke(inset, 2.0, stroke, egui::StrokeKind::Inside);
            painter.line_segment([inset.left_bottom(), inset.right_top()], stroke);
        }
        "Pin" => {
            painter.line_segment(
                [
                    egui::pos2(inset.left(), center.y),
                    egui::pos2(inset.right() - 4.0, center.y),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(inset.right() - 4.0, center.y - 4.0),
                    egui::pos2(inset.right(), center.y),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(inset.right() - 4.0, center.y + 4.0),
                    egui::pos2(inset.right(), center.y),
                ],
                stroke,
            );
        }
        "Text" | "Attribute" | "Field" | "IEEE Symbol" | "Dimension" | "Connection" => {
            let glyph = match name {
                "Dimension" => "↔",
                "Connection" => "⌁",
                "IEEE Symbol" => "∿",
                "Attribute" => "A",
                "Field" => "F",
                _ => "T",
            };
            painter.text(
                center,
                egui::Align2::CENTER_CENTER,
                glyph,
                egui::FontId::proportional(13.0),
                color,
            );
        }
        _ => {
            painter.circle_stroke(center, 7.0, stroke);
        }
    }
}

/// Главное приложение Picraft
pub struct PicraftApp {
    /// Headless-ядро: команды → состояние
    core: Core,
    canvas: Option<Canvas>,
    /// Вписали ли содержимое после последнего открытия документа
    fit_done: bool,
    command_line: String,
    /// История введённых команд
    command_history: Vec<String>,
    /// Текущая позиция в истории (None — ввод «как есть»)
    history_index: Option<usize>,
    /// Значение поля шага сетки в диалоге Grid Settings
    grid_dialog_value: String,
    /// Прямоугольник вьюпорта на экране (для пересчёта координат курсора)
    viewport_rect: Option<egui::Rect>,
    /// Начало рамки выбора (локальные экранные координаты), идёт выбор
    box_drag_start: Option<(f32, f32)>,
    /// Текущая позиция указателя при выбор рамкой
    box_drag_current: Option<(f32, f32)>,
    space_select_armed: bool,
    /// Режим активного drag ЛКМ (решается по нажатию объекта)
    drag_mode: DragMode,
    /// Нажатие ЛКМ началось внутри режима Zoom Window (до отпускания).
    zoom_drag_live: bool,
    /// Значение поля «Net» в Object Inspector
    insp_net_value: String,
    insp_wire_label_value: String,
    /// Тип запущенного редактора (для control-канала `app.info`)
    editor_kind: EditorKind,
    /// Путь открытого документа (`None`, если не открыт)
    last_title: String,
    /// Принимающая часть control-канала (запросы от сервера к UI)
    #[cfg(not(target_arch = "wasm32"))]
    control_rx: Option<std::sync::mpsc::Receiver<crate::control::server::Incoming>>,
    /// Отправляющая часть к воркеру PNG-скриншотов
    #[cfg(not(target_arch = "wasm32"))]
    frames_tx: Option<std::sync::mpsc::Sender<crate::control::server::FrameJob>>,
    /// Скриншот, ожидающий ближайшего отрисованного кадра
    #[cfg(not(target_arch = "wasm32"))]
    pending_screenshot: Option<PendingScreenshot>,
}

/// Скриншот, который надо снять на следующем кадре.
#[cfg(not(target_arch = "wasm32"))]
struct PendingScreenshot {
    id: Option<u64>,
    path: String,
    reply: std::sync::mpsc::Sender<String>,
}

/// Что происходит с зажатой ЛКМ
#[derive(Default, PartialEq)]
enum DragMode {
    #[default]
    None,
    /// Выбор рамкой (drag начат на пустом месте)
    Box,
    /// Перемещение выбранных (drag начат на объекте)
    Move,
}

impl PicraftApp {
    pub fn document_title(&self) -> String {
        let name = self
            .core
            .current_path
            .as_deref()
            .and_then(|path| std::path::Path::new(path).file_name())
            .and_then(|name| name.to_str())
            .unwrap_or(crate::i18n::t(self.core.lang, "doc_untitled"));
        format!(
            "{} — {}",
            crate::i18n::t(self.core.lang, "app_title_schematic"),
            name
        )
    }

    pub fn new(_cc: &eframe::CreationContext) -> Self {
        Self {
            core: Core::new(),
            canvas: None,
            fit_done: false,
            command_line: String::new(),
            command_history: Vec::new(),
            history_index: None,
            grid_dialog_value: String::new(),
            viewport_rect: None,
            box_drag_start: None,
            box_drag_current: None,
            space_select_armed: false,
            drag_mode: DragMode::None,
            zoom_drag_live: false,
            insp_net_value: String::new(),
            insp_wire_label_value: String::new(),
            editor_kind: EditorKind::Pcb,
            last_title: String::new(),
            #[cfg(not(target_arch = "wasm32"))]
            control_rx: None,
            #[cfg(not(target_arch = "wasm32"))]
            frames_tx: None,
            #[cfg(not(target_arch = "wasm32"))]
            pending_screenshot: None,
        }
    }

    /// App для конкретного редактора (как отдельные программы P-CAD 2006):
    /// сразу создаёт документ нужного типа
    pub fn new_editor(_cc: &eframe::CreationContext, kind: EditorKind) -> Self {
        let mut app = Self::new(_cc);
        app.editor_kind = kind;
        app.core
            .apply_editor_defaults(matches!(kind, EditorKind::Schematic | EditorKind::SymEd));
        app.core.design_manager_visible = matches!(kind, EditorKind::Schematic);
        app.core.doctool_toolbar_visible = matches!(kind, EditorKind::Schematic);
        match kind {
            EditorKind::Pcb => app.core.run("file.new_pcb"),
            EditorKind::Schematic => app.core.run("file.new_schematic"),
            EditorKind::SymEd => {
                app.core.execute_typed_command("sym new SYM");
            }
        }
        app
    }

    /// Открыть файл при старте (`picraft-schematic <файл>`): путь уходит в
    /// ту же команду, что и ручной ввод `open …` в командной строке.
    pub fn open_path(&mut self, path: &str) {
        self.core
            .execute_typed_command_noninteractive(&format!("open {path}"));
        self.core.fit_pending = true;
        self.fit_done = false;
    }

    /// Запустить control-канал на порту. Ошибка не фатальна: приложение
    /// продолжает работать без канала (сообщение печатается вызывающим).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn start_control(&mut self, port: u16, ctx: &egui::Context) -> Result<(), String> {
        let channel =
            crate::control::server::start(port, ctx.clone()).map_err(|e| e.to_string())?;
        self.control_rx = Some(channel.incoming_rx);
        self.frames_tx = Some(channel.frames_tx);
        Ok(())
    }

    /// Выполнить команду по идентификатору (UI действует только через команды)
    pub fn run(&mut self, id: &str) {
        self.core.run(id);
    }

    fn render_viewport(&mut self, ui: &mut egui::Ui) {
        let available_size = ui.available_size();
        let (width, height) = (available_size.x as u32, available_size.y as u32);
        let (wf, hf) = (width as f32, height as f32);

        // Синхронизировать размер вьюпорта: размер окна нужен и отрисовке,
        // и подгонке вида (Zoom All после открытия документа)
        self.core.session.viewport.resize(wf, hf);
        if self.drag_mode != DragMode::None || self.space_select_armed {
            ui.ctx().request_repaint();
        }
        if self.core.fit_pending && !self.fit_done {
            self.fit_done = true;
            self.core.session.fit_content();
        }

        // Создать canvas если его нет или размер изменился
        let needs_new_canvas = self
            .canvas
            .as_ref()
            .is_none_or(|c| c.width() != width || c.height() != height);

        if needs_new_canvas && width > 0 && height > 0 {
            self.canvas = Canvas::new(width, height);
            // Пока canvas не было, вписать содержимое было невозможно
            if self.core.fit_pending {
                self.fit_done = false;
                self.core.session.fit_content();
                self.fit_done = true;
            }
        }

        // Холст уже имеет размер (egui отдаёт его с первого кадра) —
        // синхронизируем с ним вид и построим display list
        self.core.session.viewport.resize(wf, hf);
        self.core.build_display_list();

        if let (Some((sx, sy)), Some((cx, cy))) = (self.box_drag_start, self.box_drag_current) {
            for (start, end) in self
                .core
                .screen_dotted_rect_segments((sx, sy), (cx, cy), 3.0, 3.0)
            {
                self.core.display_list.push(render::DrawCommand::Line {
                    start,
                    end,
                    width: units::Length::from_nm(1),
                    color: render::LayerColors::from_rgba8([255, 255, 255, 255]),
                });
            }
        }
        if let Some(canvas) = &mut self.canvas {
            // Очистить canvas (черный фон, как в P-CAD)
            canvas.clear(tiny_skia::Color::BLACK);

            // Отрисовать display list
            let center = self.core.session.viewport.transform.center;
            let scale = self.core.session.viewport.transform.scale;
            let context = RenderContext::new(center, scale, (wf, hf)).hard_pixels(matches!(
                &*self.core.session.read_document(),
                DocumentType::Schematic(_)
            ));
            let mut painter = Painter::new(canvas, context);
            painter.paint(&self.core.display_list);

            // Показать canvas в egui
            let texture = ui.ctx().load_texture(
                "viewport",
                egui::ColorImage::from_rgba_unmultiplied(
                    [width as usize, height as usize],
                    canvas.data(),
                ),
                egui::TextureOptions::NEAREST, // пиксельный, как в P-CAD
            );

            let response = ui.add(egui::Image::new(&texture).sense(egui::Sense::click_and_drag()));
            let rect = response.rect;

            // Отслеживать позицию курсора
            if let Some(pos) = response.hover_pos() {
                let local_xy = (pos.x - rect.left(), pos.y - rect.top());
                self.core.cursor_world = Some(self.core.session.viewport.screen_to_world(local_xy));
            }

            // Зум колесом мыши
            let scroll_y = ui.ctx().input(|i| i.raw_scroll_delta.y);
            if response.hovered() && scroll_y != 0.0 {
                let factor = if scroll_y > 0.0 { 0.85 } else { 1.0 / 0.85 };
                self.core.session.viewport.zoom(factor);
            }

            // Панорама средней кнопкой мыши
            if response.hovered() && ui.ctx().input(|i| i.pointer.middle_down()) {
                let delta = ui.ctx().input(|i| i.pointer.delta());
                self.core.session.viewport.pan(-delta.x, delta.y);
            }

            // Shift расширяет выбор (как в P-CAD)
            let extend_for_click = ui.ctx().input(|i| i.modifiers.shift);

            // Режим Zoom Window перехватывает ввод: левая кнопка задаёт углы
            // drag-ом, правая/отмена завершает. `ui.image` даёт только hover,
            // поэтому нажатия/отпускания читаем из raw-состояния указателя,
            // как это делает выбор рамкой ниже.
            let zoom_active = self.core.zoom_window.is_some();
            let now = ui.ctx().input(|i| i.time);
            if zoom_active {
                // Правый клик — отмена без изменения вида (raw-событие, так как
                // `response.secondary_clicked` на hover-only ответе не срабатывает).
                if ui.ctx().input(|i| i.pointer.secondary_pressed()) && response.contains_pointer()
                {
                    self.core.cancel_zoom_window();
                    self.zoom_drag_live = false;
                }
                // Белая лупа на месте указателя (круг r=6 px, штрих 1 px,
                // ручка 6 px под 45°).
                if let Some(pos) = ui.ctx().input(|i| i.pointer.latest_pos()) {
                    let painter = ui.painter();
                    let stroke = egui::Stroke::new(1.0_f32, egui::Color32::WHITE);
                    painter.circle_stroke(pos, 6.0, stroke);
                    let handle =
                        egui::vec2((45.0_f32).to_radians().cos(), (45.0_f32).to_radians().sin());
                    painter.line_segment([pos + handle * 6.0, pos + handle * 12.0], stroke);
                }
                if let Some(cursor) =
                    zoom_window_cursor(ui.ctx().input(|i| i.pointer.latest_pos()), rect)
                {
                    ui.ctx().output_mut(|o| o.cursor_icon = cursor);
                }
                let local = |pos: egui::Pos2| (pos.x - rect.left(), pos.y - rect.top());
                // Начало: нажатие любой кнопкой внутри холста. `hovered()` ложно
                // во время drag (egui считает указатель «захваченным»), поэтому
                // геометрическую проверку делаем по `rect.contains`, как и выбор
                // рамкой ниже.
                if ui.ctx().input(|i| i.pointer.any_pressed())
                    && let Some(origin) = ui.ctx().input(|i| i.pointer.press_origin())
                    && rect.contains(origin)
                {
                    self.core.zoom_window_press(local(origin));
                    self.zoom_drag_live = true;
                }
                // Перемещение при зажатой ЛКМ — резиновая рамка.
                if ui.ctx().input(|i| i.pointer.primary_down())
                    && let Some(pos) = ui.ctx().input(|i| i.pointer.latest_pos())
                    && rect.contains(pos)
                {
                    self.core.zoom_window_move(local(pos));
                }
                // Конец: отпускание после нажатия внутри режима.
                if self.zoom_drag_live && ui.ctx().input(|i| i.pointer.any_released()) {
                    let pos = ui
                        .ctx()
                        .input(|i| i.pointer.latest_pos())
                        .unwrap_or_else(|| egui::pos2(rect.left(), rect.top()));
                    self.core.zoom_window_release(local(pos), now);
                    self.zoom_drag_live = false;
                }
                self.viewport_rect = Some(rect);
                return;
            }

            // Drag ЛКМ в режиме Select: на объекте — перемещение,
            // на пустом месте — выбор рамкой
            let select_tool = self.core.session.tool.current == engine::Tool::Select;
            let mut suppress_click = false;
            if select_tool {
                if self.drag_mode == DragMode::Box
                    && ui.ctx().input(|i| i.pointer.secondary_pressed())
                    && ui
                        .ctx()
                        .input(|i| i.pointer.latest_pos())
                        .is_some_and(|p| rect.contains(p))
                {
                    self.drag_mode = DragMode::None;
                    self.box_drag_start = None;
                    self.box_drag_current = None;
                    self.core.prompt = self.core.p("select_hint_prompt");
                }
                let primary_down = ui.ctx().input(|i| i.pointer.primary_down());
                let space_box_active = self.space_select_armed;
                if primary_down
                    && let Some(origin) = ui.ctx().input(|i| i.pointer.press_origin())
                    && rect.contains(origin)
                {
                    if self.drag_mode == DragMode::None {
                        let latest = ui.ctx().input(|i| i.pointer.latest_pos());
                        let dragging = latest.is_some_and(|pos| origin.distance(pos) >= 4.0);
                        if dragging {
                            let origin_local = (origin.x - rect.left(), origin.y - rect.top());
                            let press_world =
                                self.core.session.viewport.screen_to_world(origin_local);
                            let shift = extend_for_click;
                            let hit = self.core.session.find_object_at(press_world);
                            let (picked_id, was_selected) = hit.map_or((None, false), |id| {
                                let sel = self.core.session.selection.is_selected(id);
                                (Some(id), sel)
                            });
                            if let Some(id) = picked_id {
                                // Drag на объекте: выбрать его (если не выбран)
                                // и начать перемещение
                                if !was_selected {
                                    self.core.session.selection.clear();
                                    self.core.session.selection.select(id, shift);
                                }
                                self.core.session.begin_move_drag(press_world);
                                self.drag_mode = DragMode::Move;
                            } else {
                                self.drag_mode = DragMode::Box;
                                self.box_drag_start = Some(origin_local);
                                self.core.prompt = self.core.p("select_drag_prompt");
                            }
                        }
                    }
                    if self.drag_mode == DragMode::Box
                        && !self.space_select_armed
                        && let Some(pos) = ui.ctx().input(|i| i.pointer.latest_pos())
                    {
                        self.box_drag_current = Some((pos.x - rect.left(), pos.y - rect.top()));
                    }
                    match self.drag_mode {
                        DragMode::Move => {
                            if let Some(pos) = ui.ctx().input(|i| i.pointer.latest_pos()) {
                                let cur = (pos.x - rect.left(), pos.y - rect.top());
                                let world = self.core.session.viewport.screen_to_world(cur);
                                self.core.session.update_move_drag(world);
                            }
                            suppress_click = true;
                        }
                        DragMode::Box => {
                            if let Some(pos) = ui.ctx().input(|i| i.pointer.latest_pos()) {
                                self.box_drag_current =
                                    Some((pos.x - rect.left(), pos.y - rect.top()));
                            }
                        }
                        DragMode::None => {}
                    }
                } else if space_box_active {
                    if let Some(pos) = ui.ctx().input(|i| i.pointer.latest_pos()) {
                        self.box_drag_current = Some((pos.x - rect.left(), pos.y - rect.top()));
                    }
                } else if self.drag_mode != DragMode::None && !space_box_active {
                    // Кнопка отпущена — завершить действие
                    match self.drag_mode {
                        DragMode::Move => {
                            if let Some(pos) = response.hover_pos() {
                                let cur = (pos.x - rect.left(), pos.y - rect.top());
                                let world = self.core.session.viewport.screen_to_world(cur);
                                self.core.session.end_move_drag(world);
                                suppress_click = true;
                            }
                        }
                        DragMode::Box => {
                            if let (Some((sx, sy)), Some((cx, cy))) =
                                (self.box_drag_start, self.box_drag_current)
                            {
                                let moved = ((cx - sx).powi(2) + (cy - sy).powi(2)).sqrt();
                                if moved > 3.0 {
                                    let min_world =
                                        self.core.session.viewport.screen_to_world((sx, sy));
                                    let max_world =
                                        self.core.session.viewport.screen_to_world((cx, cy));
                                    self.core.select_box(min_world, max_world, extend_for_click);
                                    suppress_click = true;
                                }
                            }
                            self.box_drag_start = None;
                            self.box_drag_current = None;
                            self.core.prompt = self.core.p("select_hint_prompt");
                        }
                        DragMode::None => {}
                    }
                    self.drag_mode = DragMode::None;
                }
                if select_tool
                    && self.core.session.tool.current == engine::Tool::Select
                    && ui.ctx().input(|i| i.key_pressed(egui::Key::Space))
                {
                    if self.drag_mode == DragMode::None {
                        if let Some(pos) = ui
                            .ctx()
                            .input(|i| i.pointer.latest_pos())
                            .filter(|p| rect.contains(*p))
                        {
                            let local = (pos.x - rect.left(), pos.y - rect.top());
                            self.drag_mode = DragMode::Box;
                            self.box_drag_start = Some(local);
                            self.box_drag_current = Some(local);
                            self.space_select_armed = true;
                            self.core.prompt = self.core.p("select_drag_prompt");
                        }
                    } else if self.space_select_armed {
                        if let (Some(start), Some(current)) =
                            (self.box_drag_start, self.box_drag_current)
                        {
                            self.core.select_box(
                                self.core.session.viewport.screen_to_world(start),
                                self.core.session.viewport.screen_to_world(current),
                                extend_for_click,
                            );
                        }
                        suppress_click = true;
                        self.drag_mode = DragMode::None;
                        self.space_select_armed = false;
                        self.box_drag_start = None;
                        self.box_drag_current = None;
                        self.core.prompt = self.core.p("select_hint_prompt");
                    }
                }
            } else {
                self.drag_mode = DragMode::None;
                self.box_drag_start = None;
                self.box_drag_current = None;
            }

            // Клик левой кнопкой — разместить/выбрать; правой — отмена
            // (подавить, если только что завершён drag: рамка или перемещение)
            if !suppress_click
                && let Some(pos) = response
                    .interact_pointer_pos()
                    .filter(|_| response.clicked())
            {
                let local_xy = (pos.x - rect.left(), pos.y - rect.top());
                let world = self.core.session.viewport.screen_to_world(local_xy);
                self.core.handle_click(world, extend_for_click);
            }
            if response.secondary_clicked() && self.drag_mode != DragMode::Box {
                self.core.handle_cancel();
            }
            if self.drag_mode == DragMode::Box && ui.ctx().input(|i| i.pointer.secondary_pressed())
            {
                self.drag_mode = DragMode::None;
                self.space_select_armed = false;
                self.box_drag_start = None;
                self.box_drag_current = None;
                self.core.prompt = self.core.p("select_hint_prompt");
            }

            self.viewport_rect = Some(rect);
        }
    }

    /// Панель Layers (левая панель P-CAD): видимость и активный слой.
    /// Возвращает применяемые изменения (номер слоя, видимость) и новый активный слой.
    fn show_layers_panel(&self, ctx: &egui::Context) -> (Option<(u32, bool)>, Option<u32>) {
        if !self.core.layers_panel_visible {
            return (None, None);
        }

        let mut toggle_visible: Option<(u32, bool)> = None;
        let mut set_active: Option<u32> = None;

        egui::SidePanel::left("layers_panel")
            .min_width(120.0)
            .max_width(200.0)
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.strong(self.core.p("panel_layers"));
                ui.label(
                    self.core
                        .pf("active_layer", &[&self.core.session.tool.active_layer]),
                );
                ui.separator();

                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (number, name) in engine::STANDARD_LAYERS {
                        let layer_id = engine::LayerId::new(*number);
                        let visible = self.core.session.layers.is_visible(&layer_id);
                        let color = render::LayerColors::get_layer_color(*number);
                        let color32 = egui::Color32::from_rgb(color.r, color.g, color.b);
                        let is_active = self.core.session.tool.active_layer == *number;

                        ui.horizontal(|ui| {
                            let mut flag = visible;
                            if ui.checkbox(&mut flag, *name).changed() {
                                toggle_visible = Some((*number, flag));
                            }

                            // Свотч цвета; клик делает слой активным
                            let mut mark = String::from(" ");
                            if is_active {
                                mark = String::from("▶");
                            }
                            let swatch = ui.add(
                                egui::Button::new(mark)
                                    .min_size(egui::vec2(22.0, 14.0))
                                    .fill(color32),
                            );
                            if swatch.clicked() && !is_active {
                                set_active = Some(*number);
                            }
                        });
                    }
                });
            });

        (toggle_visible, set_active)
    }
    fn show_inspector(&mut self, ctx: &egui::Context) {
        if !self.core.inspector_visible {
            return;
        }

        egui::SidePanel::right("object_inspector").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.strong(self.core.p("panel_inspector"));
            ui.separator();

            let sel_count = self.core.session.selection.len();

            if sel_count == 0 {
                ui.label(self.core.p("insp_empty"));
                return;
            }

            ui.label(self.core.pf("insp_count", &[&sel_count]));
            ui.separator();

            self.show_inspector_content(ui);
            self.show_inspector_editor(ui);

            ui.separator();
            if ui.button(self.core.p("deselect_all")).clicked() {
                self.core.session.selection.clear();
                self.core.prompt = String::from("Selection");
            }
        });
    }

    /// Содержимое Object Inspector: свойства выбранных объектов
    fn show_inspector_content(&self, ui: &mut egui::Ui) {
        let doc = self.core.session.read_document();
        if let DocumentType::Board(board) = &*doc {
            let selected: Vec<engine::ObjectId> = self.core.session.selection.iter().collect();
            egui::ScrollArea::vertical().show(ui, |ui| {
                for id in selected {
                    if engine::ObjectKind::Track == id.kind
                        && let Some(track) = board.tracks.get(id.index)
                    {
                        ui.label(format!("Track #{}", id.index));
                        ui.indent(format!("insp_track_{}", id.index), |ui| {
                            ui.label(format!(
                                "Start: {:.1}, {:.1} mil",
                                track.start.x.to_mils(),
                                track.start.y.to_mils()
                            ));
                            ui.label(format!(
                                "End: {:.1}, {:.1} mil",
                                track.end.x.to_mils(),
                                track.end.y.to_mils()
                            ));
                            ui.label(format!("Width: {:.1} mil", track.width.to_mils()));
                            ui.label(format!("Layer: {}", track.layer));
                            let net_label = match track.net {
                                Some(net) => net.0.to_string(),
                                None => String::from("-"),
                            };
                            ui.label(format!("Net: {}", net_label));
                        });
                    }
                }
            });
        }
    }

    /// Редактор свойств первой выбранной трассы (ширина, слой, цепь)
    fn show_inspector_editor(&mut self, ui: &mut egui::Ui) {
        // В схеме: редактор подписи выбранного провода
        if let Some(wire_index) = self.core.session.first_selected_schematic_wire_index() {
            self.show_wire_editor(ui, wire_index);
            return;
        }
        let Some(index) = self.core.session.first_selected_track_index() else {
            return;
        };
        let Some(track) = self.core.session.track_at(index) else {
            return;
        };

        ui.strong(self.core.pf("track_editing", &[&index]));
        ui.separator();

        // Ширина: шаг ±10 mil
        ui.horizontal(|ui| {
            ui.label(self.core.p("label_width"));
            if ui.button("-10 mil").clicked() {
                self.core.change_selected_track_width(-10.0);
            }
            if ui.button("+10 mil").clicked() {
                self.core.change_selected_track_width(10.0);
            }
            ui.label(format!("{:.1} mil", track.width.to_mils()));
        });

        // Слой: циклическое переключение по стандартным слоям
        ui.horizontal(|ui| {
            ui.label(self.core.p("label_layer"));
            let current_pos = engine::STANDARD_LAYERS
                .iter()
                .position(|(n, _)| *n == track.layer)
                .unwrap_or_default();
            if ui.button("◀").clicked() {
                let prev = if current_pos == 0 {
                    engine::STANDARD_LAYERS.len() - 1
                } else {
                    current_pos - 1
                };
                let layer = engine::STANDARD_LAYERS[prev].0;
                self.core.set_selected_track_layer(layer);
            }
            if ui.button("▶").clicked() {
                let next = (current_pos + 1) % engine::STANDARD_LAYERS.len();
                let layer = engine::STANDARD_LAYERS[next].0;
                self.core.set_selected_track_layer(layer);
            }
            ui.label(format!(
                "{} ({})",
                engine::standard_layer_name(track.layer),
                track.layer
            ));
        });

        // Цепь: ввод номера (пусто — нет цепи)
        ui.horizontal(|ui| {
            ui.label(self.core.p("label_net"));
            let net_hint = track.net.map(|n| n.0.to_string()).unwrap_or_default();
            ui.text_edit_singleline(&mut self.insp_net_value)
                .on_hover_text(net_hint);
            if ui.button(self.core.p("insp_assign").as_str()).clicked() {
                let parsed = self.insp_net_value.trim().parse::<u32>().ok();
                self.core.set_selected_track_net(parsed);
            }
            if ui.button(self.core.p("insp_clear").as_str()).clicked() {
                self.insp_net_value.clear();
                self.core.set_selected_track_net(None);
            }
        });
    }

    /// Редактор подписи провода в Object Inspector (схема)
    fn show_wire_editor(&mut self, ui: &mut egui::Ui, index: usize) {
        ui.strong(self.core.pf("insp_wire_editing", &[&index]));
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(self.core.p("label_wire"));
            ui.text_edit_singleline(&mut self.insp_wire_label_value);
            if ui.button(self.core.p("insp_assign").as_str()).clicked() {
                let text = self.insp_wire_label_value.clone();
                self.core.set_selected_wire_label(Some(&text));
            }
            if ui.button(self.core.p("insp_clear").as_str()).clicked() {
                self.insp_wire_label_value.clear();
                self.core.set_selected_wire_label(None);
            }
        });
        if let Some(label) = self.core.selected_wire_label() {
            ui.text_edit_singleline(&mut self.insp_wire_label_value)
                .on_hover_text(label);
        }
    }

    fn show_menu_bar(&mut self, ctx: &egui::Context) {
        use engine::cmd::{Editor, menu_for};
        let editor = match &*self.core.session.read_document() {
            DocumentType::Board(_) => Editor::Pcb,
            DocumentType::Schematic(_) => Editor::Schematic,
            DocumentType::Library(_) => Editor::SymEd,
        };
        egui::TopBottomPanel::top("menu_bar")
            .frame(egui::Frame::new().fill(MENU_BAR_COLOR))
            .show(ctx, |ui| {
                if matches!(
                    &*self.core.session.read_document(),
                    DocumentType::Schematic(_)
                ) {
                    ui.visuals_mut().panel_fill = egui::Color32::WHITE;
                }
                egui::menu::bar(ui, |ui| {
                    for menu in menu_for(editor) {
                        ui.menu_button(self.core.p(menu.title), |ui| {
                            for item in menu.items.iter().filter(|i| i.placement.parent.is_none()) {
                                if item.placement.separator {
                                    ui.separator();
                                }
                                let mut children = menu
                                    .items
                                    .iter()
                                    .filter(|i| i.placement.parent == Some(item.command.id))
                                    .peekable();
                                if children.peek().is_some() {
                                    ui.menu_button(self.core.p(item.placement.label_key), |ui| {
                                        for child in children {
                                            if child.placement.separator {
                                                ui.separator();
                                            }
                                            self.menu_command(ui, child);
                                        }
                                    });
                                } else {
                                    self.menu_command(ui, item);
                                }
                            }
                        });
                    }
                })
            });
    }

    fn menu_command(&mut self, ui: &mut egui::Ui, item: &engine::cmd::MenuItem) {
        let spec = item.command;
        let checked = match spec.id {
            "tool.select" => self.core.session.tool.current == engine::Tool::Select,
            "view.toggle_command_toolbar" => self.core.command_toolbar_visible,
            "sch.view.doctool_toolbar" => self.core.doctool_toolbar_visible,
            "sch.view.design_manager" => self.core.design_manager_visible,
            "view.toggle_placement_toolbar" => self.core.placement_toolbar_visible,
            "view.toggle_route_toolbar" => self.core.route_toolbar_visible,
            "view.toggle_prompt_line" => self.core.prompt_line_visible,
            "view.toggle_status_line" => self.core.status_line_visible,
            "window.layers" => self.core.layers_panel_visible,
            "window.inspector" => self.core.inspector_visible,
            "grid.toggle" => self.core.session.grid.visible,
            _ => false,
        };
        let mut label = self.core.p(item.placement.label_key);
        if spec.id == "options.language" {
            label = self.core.pf(
                item.placement.label_key,
                &[&self.core.lang.opposite().label()],
            );
        }
        if checked {
            label = format!("✓ {label}");
        }
        let enabled = (spec.enabled)(&self.core.session)
            && (spec.id != "sch.file.save" || self.core.current_path.is_some());
        let response = ui.add_enabled(enabled, egui::Button::new(label));
        if matches!(spec.kind, engine::cmd::Kind::Unavailable) {
            response.on_disabled_hover_text(self.core.p("not_available_yet"));
        } else if response.clicked() {
            self.run(spec.id);
            ui.close_menu();
        }
    }

    fn show_toolbar(&mut self, ctx: &egui::Context) {
        if !self.core.command_toolbar_visible {
            return;
        }
        if matches!(
            &*self.core.session.read_document(),
            DocumentType::Schematic(_)
        ) {
            self.show_schematic_toolbars(ctx);
            return;
        }
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                // P-CAD toolbars use small monochrome glyph buttons; fixed
                // button sizing keeps the classic compact toolbar rhythm.
                macro_rules! toolbar_button {
                    ($glyph:expr, $tip:expr, $command:expr) => {{
                        let response = ui
                            .add_sized([26.0, 22.0], egui::Button::new($glyph))
                            .on_hover_text($tip);
                        if response.clicked() {
                            if let Some(command) = $command {
                                self.run(command);
                            }
                        }
                    }};
                }
                // Command Toolbar (P-CAD 2006 UG гл. 3): Select/New/Open/Save/
                // Print, Cut/Copy/Paste, Undo/Redo, затем режимные кнопки и
                // Measure/Zoom Window/Online DRC или Rewire Manual/Record ECOs
                toolbar_button!("↖", "Edit Select", Some("tool.select"));
                ui.separator();
                toolbar_button!("N", "File New", None);
                toolbar_button!("O", "File Open", None);
                toolbar_button!("S", "File Save", None);
                toolbar_button!("Pr", "File Print", None);
                ui.separator();
                toolbar_button!("Cu", "Edit Cut (Ctrl+X)", None);
                toolbar_button!("Co", "Edit Copy (Ctrl+C)", Some("edit.copy"));
                toolbar_button!("Pa", "Edit Paste (Ctrl+V)", Some("edit.paste"));
                ui.separator();
                toolbar_button!("U", "Edit Undo (Ctrl+Z)", Some("edit.undo"));
                toolbar_button!("R", "Edit Redo (Ctrl+Y)", Some("edit.redo"));
                ui.separator();
                let is_pcb = matches!(&*self.core.session.read_document(), DocumentType::Board(_));
                if is_pcb {
                    toolbar_button!("DRC", "Online DRC", None);
                } else if matches!(
                    &*self.core.session.read_document(),
                    DocumentType::Schematic(_) | DocumentType::Library(_)
                ) {
                    toolbar_button!("Rw", "Rewire Manual", None);
                }
                toolbar_button!("M", "Edit Measure", None);
                toolbar_button!("Z", "View Zoom Window", None);
                toolbar_button!("E", "Utils Record ECOs", None);
            });
        });
    }

    fn show_schematic_toolbars(&mut self, ctx: &egui::Context) {
        const COMMANDS: [(&str, &str); 15] = [
            ("Select", "tool.select"),
            ("New", "file.new_schematic"),
            ("Open", "sch.file.open"),
            ("Save", "sch.file.save"),
            ("Print", "sch.file.print"),
            ("Cut", "sch.edit.cut"),
            ("Copy", "edit.copy"),
            ("Paste", "sch.edit.paste"),
            ("Undo", "edit.undo"),
            ("Redo", "edit.redo"),
            ("Move", "sch.edit.move_by_refdes"),
            ("Rename Net", "sch.utils.rename_net"),
            ("Measure", "sch.edit.measure"),
            ("Zoom Window", "sch.view.zoom_window"),
            ("ECOs On/Off", "sch.utils.record_ecos"),
        ];
        const DOC: [(&str, &str); 5] = [
            ("Insert Table", "sch.doctool.place_table"),
            ("Frames", "sch.doctool.titles"),
            ("Notes", "sch.doctool.notes"),
            ("Update", "sch.doctool.update"),
            ("Update All", "sch.doctool.update_all"),
        ];
        fn row(app: &mut PicraftApp, ui: &mut egui::Ui, items: &[(&str, &str)], keys: &[&str]) {
            for (index, (name, command)) in items.iter().enumerate() {
                if [1, 5, 8, 10, 12, 14].contains(&index) {
                    ui.separator();
                }
                let spec = engine::cmd::find(command);
                let enabled = spec.is_some_and(|s| {
                    !matches!(s.kind, engine::cmd::Kind::Unavailable)
                        && (s.enabled)(&app.core.session)
                });
                let (rect, response) =
                    ui.allocate_exact_size(egui::vec2(27.0, 33.0), egui::Sense::click());
                if response.hovered() {
                    ui.painter().rect_filled(rect, 0.0, egui::Color32::WHITE);
                }
                let color = if enabled {
                    egui::Color32::from_gray(80)
                } else {
                    egui::Color32::from_gray(170)
                };
                let icon = egui::Rect::from_center_size(rect.center(), egui::vec2(20.0, 20.0));
                let selected = *command == "tool.select"
                    && app.core.session.tool.current == engine::Tool::Select;
                crate::icons::paint(ui, icon, name, color, selected);
                let tip = app.core.p(keys[index]);
                let response = response.on_hover_text(tip);
                if response.clicked() {
                    app.run(command);
                }
            }
        }
        egui::TopBottomPanel::top("toolbar")
            .frame(egui::Frame::new().fill(SCHEMATIC_TOOLBAR_COLOR))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    row(
                        self,
                        ui,
                        &COMMANDS,
                        &[
                            "tb_select",
                            "tb_new",
                            "tb_open",
                            "tb_save",
                            "tb_print",
                            "tb_cut",
                            "tb_copy",
                            "tb_paste",
                            "tb_undo",
                            "tb_redo",
                            "tb_move",
                            "tb_rename",
                            "tb_measure",
                            "tb_zoom",
                            "tb_ecos",
                        ],
                    );
                });
            });
        if self.core.doctool_toolbar_visible {
            egui::TopBottomPanel::top("doctool_toolbar")
                .frame(egui::Frame::new().fill(SCHEMATIC_TOOLBAR_COLOR))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        row(
                            self,
                            ui,
                            &DOC,
                            &[
                                "tb_table",
                                "tb_frames",
                                "tb_notes",
                                "tb_update",
                                "tb_update_all",
                            ],
                        );
                    });
                });
        }
    }

    /// Placement Toolbar: в схеме — вертикальная полоса 33 px слева от холста
    /// (как в P-CAD 2006 Schematic), в PCB и SymEd — горизонтальная полоса.
    fn show_place_toolbox(&mut self, ctx: &egui::Context) {
        if !self.core.placement_toolbar_visible {
            return;
        }
        let is_schematic = matches!(
            &*self.core.session.read_document(),
            DocumentType::Schematic(_)
        );
        if is_schematic {
            egui::SidePanel::left("schematic_placement_toolbar")
                .exact_width(33.0)
                .resizable(false)
                .frame(egui::Frame::new().fill(SCHEMATIC_TOOLBAR_COLOR))
                .show(ctx, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let w = ui.available_width();
                    let (top_sep, _) =
                        ui.allocate_exact_size(egui::vec2(w, 2.0), egui::Sense::hover());
                    ui.painter().line_segment(
                        [
                            egui::pos2(top_sep.left(), top_sep.top()),
                            egui::pos2(top_sep.right(), top_sep.top()),
                        ],
                        egui::Stroke::new(1.0_f32, egui::Color32::from_gray(166)),
                    );
                    ui.painter().line_segment(
                        [
                            egui::pos2(top_sep.left(), top_sep.top() + 1.0),
                            egui::pos2(top_sep.right(), top_sep.top() + 1.0),
                        ],
                        egui::Stroke::new(1.0_f32, egui::Color32::WHITE),
                    );
                    let current_tool = self.core.session.tool.current;
                    for (name, cmd, _tip) in TOOLBOX_SCHEMATIC {
                        let command = cmd.unwrap_or("");
                        let spec = engine::cmd::find(command);
                        let enabled = spec.is_some_and(|s| {
                            !matches!(s.kind, engine::cmd::Kind::Unavailable)
                                && (s.enabled)(&self.core.session)
                        });
                        let (rect, response) =
                            ui.allocate_exact_size(egui::vec2(33.0, 27.0), egui::Sense::click());
                        if response.hovered() {
                            ui.painter().rect_filled(rect, 0.0, egui::Color32::WHITE);
                        }
                        let color = if enabled {
                            egui::Color32::from_gray(80)
                        } else {
                            egui::Color32::from_gray(140)
                        };
                        let selected = matches!(
                            (command, current_tool),
                            ("tool.symbol", engine::Tool::Symbol)
                                | ("tool.line", engine::Tool::Line)
                                | ("tool.bus", engine::Tool::Bus)
                                | ("tool.port", engine::Tool::Port)
                                | ("tool.text", engine::Tool::Text)
                        );
                        let icon =
                            egui::Rect::from_center_size(rect.center(), egui::vec2(20.0, 20.0));
                        crate::icons::paint(ui, icon, name, color, selected);
                        let tip = self.core.p(tool_label_key(name));
                        let response = response.on_hover_text(tip);
                        if response.clicked() && !command.is_empty() {
                            self.run(command);
                        }
                    }
                    let (bot_sep, _) =
                        ui.allocate_exact_size(egui::vec2(w, 2.0), egui::Sense::hover());
                    ui.painter().line_segment(
                        [
                            egui::pos2(bot_sep.left(), bot_sep.top()),
                            egui::pos2(bot_sep.right(), bot_sep.top()),
                        ],
                        egui::Stroke::new(1.0_f32, egui::Color32::from_gray(166)),
                    );
                    ui.painter().line_segment(
                        [
                            egui::pos2(bot_sep.left(), bot_sep.top() + 1.0),
                            egui::pos2(bot_sep.right(), bot_sep.top() + 1.0),
                        ],
                        egui::Stroke::new(1.0_f32, egui::Color32::WHITE),
                    );
                });
            return;
        }
        egui::TopBottomPanel::top("placement_toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let items = toolbox_for(&self.core.session.read_document());
                for (name, cmd, tip) in items {
                    let tooltip = format!("{} — {tip}", self.core.p(tool_label_key(name)));
                    let enabled = cmd.is_some();
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(28.0, 26.0),
                        if enabled {
                            egui::Sense::click()
                        } else {
                            egui::Sense::hover()
                        },
                    );
                    let visuals = if enabled {
                        ui.style().interact(&response)
                    } else {
                        &ui.visuals().widgets.inactive
                    };
                    if response.hovered() {
                        ui.painter().rect_filled(rect, 3.0, visuals.weak_bg_fill);
                    }
                    let icon_color = if enabled {
                        ui.visuals().text_color()
                    } else {
                        ui.visuals().weak_text_color()
                    };
                    paint_tool_icon(ui, rect.shrink(2.0), name, icon_color);
                    let response = response.on_hover_text(&tooltip);
                    if enabled
                        && response.clicked()
                        && let Some(cmd) = cmd
                    {
                        self.run(cmd);
                    }
                }
            });
        });
    }

    /// PCB Route Toolbar (P-CAD PCB UG, глава 3).
    fn show_route_toolbox(&mut self, ctx: &egui::Context) {
        if !self.core.route_toolbar_visible
            || !matches!(&*self.core.session.read_document(), DocumentType::Board(_))
        {
            return;
        }
        egui::TopBottomPanel::top("route_toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.strong(self.core.p("label_route"));
                for key in [
                    "route_manual",
                    "route_interactive",
                    "route_miter",
                    "route_bus",
                    "route_multitrace",
                    "route_fanout",
                    "route_push_traces",
                    "route_maximize_hugging",
                    "route_minimize_length",
                    "route_visible_area",
                ] {
                    ui.add_enabled(false, egui::Button::new(self.core.p(key)));
                }
            });
        });
    }

    /// Prompt Line (P-CAD: подсказки текущего инструмента, над status line)
    fn show_prompt_line(&mut self, ctx: &egui::Context) {
        if !self.core.prompt_line_visible {
            return;
        }
        egui::TopBottomPanel::bottom("prompt_line").show(ctx, |ui| {
            // Визуальный beep: на короткое время инвертируем цвета строки.
            let beeping = ui.input(|i| i.time) < self.core.beep_until;
            if beeping {
                let mut visuals = ui.visuals().clone();
                let fg = visuals.override_text_color.unwrap_or(visuals.text_color());
                let bg = visuals.panel_fill;
                visuals.override_text_color = Some(bg);
                visuals.panel_fill = fg;
                ui.ctx().set_visuals(visuals);
            }
            ui.label(&self.core.prompt);
        });
    }

    fn show_status_bar(&mut self, ctx: &egui::Context) {
        if !self.core.status_line_visible {
            return;
        }
        // Цвета Win98 для toggle-кнопки Grid (ABS — белая, REL — серая)
        let hover = egui::Color32::WHITE;
        let button = egui::Color32::from_rgb(212, 208, 200);

        // Вспомогательный стиль ячейки (inset / sunken pane) P-CAD Status Line
        let sunken_frame = egui::Frame::NONE
            .stroke(egui::Stroke::new(
                1.0_f32,
                egui::Color32::from_rgb(128, 128, 128),
            ))
            .inner_margin(egui::Margin::symmetric(4, 2));

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                // P-CAD Status Line: X/Y координатные ячейки, Grid toggle/combo,
                // Macro M, Sheet List, Line Width, info area
                let (mut x_val, mut y_val) = self
                    .core
                    .cursor_world
                    .map_or((0.0, 0.0), |p| (p.x.to_mils(), p.y.to_mils()));

                sunken_frame.show(ui, |ui| {
                    ui.label("X:");
                    let response_x = ui.add_sized(
                        [64.0, 18.0],
                        egui::DragValue::new(&mut x_val).speed(1.0).max_decimals(1),
                    );
                    ui.label("Y:");
                    let response_y = ui.add_sized(
                        [64.0, 18.0],
                        egui::DragValue::new(&mut y_val).speed(1.0).max_decimals(1),
                    );
                    if response_x.changed() || response_y.changed() {
                        self.core.cursor_world = Some(geom::Point::new(
                            units::Length::from_mils(x_val).unwrap_or_default(),
                            units::Length::from_mils(y_val).unwrap_or_default(),
                        ));
                    }
                });

                sunken_frame.show(ui, |ui| {
                    let grid_button = if self.core.session.grid.relative {
                        egui::Button::new("REL").fill(button)
                    } else {
                        egui::Button::new("ABS").fill(hover)
                    };
                    if ui.add(grid_button).clicked() {
                        self.run("grid.mode.toggle");
                    }
                    let mut grid_val = if self.core.session.grid.relative {
                        self.core.session.grid.relative_spacing.to_mils()
                    } else {
                        self.core.session.grid.spacing.to_mils()
                    };
                    egui::ComboBox::from_id_salt("grid_combo")
                        .selected_text(format!("{grid_val:.1} mil"))
                        .width(75.0)
                        .show_ui(ui, |ui| {
                            for &preset in engine::STANDARD_GRIDS_MILS {
                                if ui
                                    .selectable_value(
                                        &mut grid_val,
                                        preset,
                                        format!("{preset:.1} mil"),
                                    )
                                    .clicked()
                                {
                                    let value =
                                        units::Length::from_mils(preset).unwrap_or_default();
                                    if self.core.session.grid.relative {
                                        self.core.session.grid.relative_spacing = value;
                                    } else {
                                        self.core.session.grid.spacing = value;
                                    }
                                }
                            }
                        });
                });

                sunken_frame.show(ui, |ui| {
                    if ui
                        .add_sized([20.0, 18.0], egui::Button::new("M"))
                        .on_hover_text("Record Macro")
                        .clicked()
                    {
                        // TODO: Macro Record
                    }
                });

                let active = self.core.session.active_sheet();
                let selected = {
                    let document = self.core.session.read_document();
                    if let DocumentType::Schematic(schematic) = &*document {
                        let mut index = active;
                        sunken_frame.show(ui, |ui| {
                            if let Some(sheet) = schematic.sheets.get(active) {
                                if schematic.sheets.len() > 1 {
                                    egui::ComboBox::from_id_salt("sheet_selector")
                                        .selected_text(&sheet.name)
                                        .show_ui(ui, |ui| {
                                            for (i, sheet) in schematic.sheets.iter().enumerate() {
                                                ui.selectable_value(&mut index, i, &sheet.name);
                                            }
                                        });
                                } else {
                                    ui.label(&sheet.name);
                                }
                            }
                        });
                        index
                    } else {
                        active
                    }
                };
                if selected != active {
                    self.core.session.set_active_sheet(selected);
                }

                // Line Width (P-CAD Line Width combo: выбор толщины линии)
                sunken_frame.show(ui, |ui| {
                    let mut cur_width = self.core.session.tool.line_width.to_mils();
                    egui::ComboBox::from_id_salt("line_width_combo")
                        .selected_text(format!("W {cur_width:.1}"))
                        .width(70.0)
                        .show_ui(ui, |ui| {
                            for &preset in engine::STANDARD_LINE_WIDTHS_MILS {
                                if ui
                                    .selectable_value(
                                        &mut cur_width,
                                        preset,
                                        format!("{preset:.1} mil"),
                                    )
                                    .clicked()
                                    && let Ok(val) = units::Length::from_mils(preset)
                                {
                                    self.core.session.tool.line_width = val;
                                }
                            }
                        });
                });

                // Info area: selection count / net
                sunken_frame.show(ui, |ui| {
                    let count = self.core.session.selection.len();
                    if count > 0 {
                        ui.label(self.core.pf("sel_count_status", &[&count]));
                    }
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    sunken_frame.show(ui, |ui| {
                        let scale_mils = self.core.session.viewport.transform.scale / 25400.0;
                        ui.label(format!("{:.1} mil/pix", scale_mils));
                    });
                    sunken_frame.show(ui, |ui| {
                        ui.label(format!(
                            "Layer: {}",
                            engine::standard_layer_name(self.core.session.tool.active_layer)
                        ));
                    });
                });
            });
        });
    }

    /// Диалог Place Port (P-CAD 2006: Net Name, Pin Count, Pin Length,
    /// Pin Orientation, Increment Port Name, OK/Cancel)
    fn show_port_dialog(&mut self, ctx: &egui::Context) {
        if !self.core.port_dialog_open {
            return;
        }

        egui::Window::new(self.core.p("menu_place_port_title"))
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                egui::Grid::new("place_port_fields")
                    .num_columns(2)
                    .spacing([8.0, 4.0])
                    .show(ui, |ui| {
                        ui.label(self.core.p("dlg_net_name"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.core.port_dialog_net)
                                .desired_width(160.0),
                        );
                        ui.end_row();
                    });

                ui.separator();
                ui.label(self.core.p("dlg_pin_count"));
                let one_pin = self.core.p("dlg_one_pin");
                let two_pin = self.core.p("dlg_two_pin");
                ui.horizontal(|ui| {
                    ui.radio_value(&mut self.core.port_dialog_two_pin, false, one_pin);
                    ui.radio_value(&mut self.core.port_dialog_two_pin, true, two_pin);
                });

                ui.separator();
                ui.label(self.core.p("dlg_pin_length"));
                let short_pin = self.core.p("dlg_short_pin");
                let long_pin = self.core.p("dlg_long_pin");
                ui.horizontal(|ui| {
                    ui.radio_value(&mut self.core.port_dialog_long, false, short_pin);
                    ui.radio_value(&mut self.core.port_dialog_long, true, long_pin);
                });

                ui.separator();
                ui.label(self.core.p("dlg_pin_orientation"));
                let horizontal = self.core.p("dlg_horizontal");
                let vertical = self.core.p("dlg_vertical");
                ui.horizontal(|ui| {
                    ui.radio_value(&mut self.core.port_dialog_vertical, false, horizontal);
                    ui.radio_value(&mut self.core.port_dialog_vertical, true, vertical);
                });

                ui.separator();
                let increment = self.core.p("dlg_increment_port");
                ui.checkbox(&mut self.core.port_dialog_increment, increment);

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button(self.core.p("dialog_ok")).clicked() {
                        self.core.run("tool.port_place");
                        self.core.port_dialog_open = false;
                    }
                    if ui.button(self.core.p("dialog_cancel")).clicked() {
                        self.core.port_dialog_open = false;
                        self.core.prompt = self.core.p("done");
                    }
                });
            });
    }

    /// Диалог Place Text (P-CAD 2006 Place Text Dialog: Text + Height + OK/Cancel)
    fn show_text_dialog(&mut self, ctx: &egui::Context) {
        if !self.core.text_dialog_open {
            return;
        }

        egui::Window::new(self.core.p("menu_place_text_title"))
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                egui::Grid::new("place_text_fields")
                    .num_columns(2)
                    .spacing([8.0, 4.0])
                    .show(ui, |ui| {
                        ui.label(self.core.p("dialog_text"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.core.text_dialog_text)
                                .desired_width(200.0),
                        );
                        ui.end_row();

                        ui.label(self.core.p("dialog_height"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.core.text_dialog_height)
                                .desired_width(60.0),
                        );
                        ui.label("mil");
                        ui.end_row();
                    });

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button(self.core.p("dialog_ok")).clicked() {
                        let text = self.core.text_dialog_text.trim().to_string();
                        let height = self
                            .core
                            .text_dialog_height
                            .trim()
                            .parse::<f64>()
                            .unwrap_or(63.0);
                        self.core.set_place_text(&text);
                        // Высота: текстовый стиль назначается при размещении;
                        // высота диалога используется только как подсказка UI
                        let _ = height;
                        self.core.run("tool.text_place");
                        self.core.text_dialog_open = false;
                    }
                    if ui.button(self.core.p("dialog_cancel")).clicked() {
                        self.core.text_dialog_open = false;
                        self.core.prompt = self.core.p("done");
                    }
                });
            });
    }

    /// Диалог Grid Settings (стиль диалогов P-CAD 2006)
    fn show_grid_dialog(&mut self, ctx: &egui::Context) {
        if !self.core.grid_dialog_open {
            return;
        }

        let mut open = true;
        let mut close = false;
        let mut apply = false;

        egui::Window::new(self.core.p("menu_grid_settings_title"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                if self.grid_dialog_value.is_empty() {
                    self.grid_dialog_value =
                        format!("{:.0}", self.core.session.grid.spacing.to_mils());
                }

                egui::Grid::new("grid_settings_fields")
                    .num_columns(2)
                    .spacing([8.0, 4.0])
                    .show(ui, |ui| {
                        ui.label(self.core.p("dialog_grid_spacing"));
                        ui.text_edit_singleline(&mut self.grid_dialog_value);
                        ui.label("(mils)");
                        ui.end_row();

                        ui.label(self.core.p("dialog_visible"));
                        let mut visible = self.core.session.grid.visible;
                        if ui.checkbox(&mut visible, "").changed() {
                            self.core.session.grid.visible = visible;
                        }
                        ui.end_row();
                    });

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(self.core.p("dialog_ok")).clicked() {
                        apply = true;
                        close = true;
                    }
                    if ui.button(self.core.p("dialog_cancel")).clicked() {
                        close = true;
                    }
                });
            });

        if apply {
            if let Ok(mils) = self.grid_dialog_value.trim().parse::<f64>() {
                if !self.core.apply_grid(mils) {
                    self.core.prompt = self.core.p("grid_bad");
                }
            } else {
                self.core.prompt = self.core.p("grid_hint");
            }
        }
        if close {
            self.grid_dialog_value.clear();
            self.core.grid_dialog_open = false;
        }
        if !open {
            self.core.grid_dialog_open = false;
            self.grid_dialog_value.clear();
        }
    }

    /// Диалог File » Open (встроенное окно). Выбранный путь загружается через
    /// ту же команду `open <path>`, что и ввод в командной строке.
    fn show_file_dialog(&mut self, ctx: &egui::Context) {
        if !self.core.file_dialog_open {
            return;
        }
        let lang = self.core.lang;
        crate::file_dialog::show(ctx, &mut self.core.file_dialog, lang);
        if let Some(path) = self.core.file_dialog.chosen.take() {
            self.core.file_dialog_open = false;
            self.open_path(&path.to_string_lossy());
        } else if self.core.file_dialog.cancelled {
            self.core.file_dialog_open = false;
            self.core.file_dialog.cancelled = false;
            self.core.prompt = self.core.p("done");
        }
        if self.core.pending_open.is_some() {
            let prompt = self.core.p("open_discard_changes_prompt");
            egui::Window::new(prompt)
                .collapsible(false)
                .show(ctx, |ui| {
                    if ui.button(crate::i18n::t(self.core.lang, "yes")).clicked() {
                        self.core.run("sch.file.open_confirm");
                    }
                    if ui.button(crate::i18n::t(self.core.lang, "no")).clicked() {
                        self.core.run("sch.file.open_cancel");
                    }
                });
        }
        if self.core.save_as_dialog_visible {
            egui::Window::new(crate::i18n::t(self.core.lang, "save_as_dialog_title"))
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.text_edit_singleline(&mut self.core.file_dialog.path_field);
                    if ui
                        .button(crate::i18n::t(self.core.lang, "save_as_dialog_save"))
                        .clicked()
                    {
                        let path = self.core.file_dialog.path_field.clone();
                        self.core.save_as_dialog_visible = false;
                        self.core.save_document(Some(&path));
                    }
                    if ui
                        .button(crate::i18n::t(self.core.lang, "open_dialog_cancel"))
                        .clicked()
                    {
                        self.core.save_as_dialog_visible = false;
                    }
                });
        }
    }

    fn show_command_line(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("command_line").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(self.core.p("dialog_command"));
                let response = ui
                    .add(
                        egui::TextEdit::singleline(&mut self.command_line)
                            .desired_width(f32::INFINITY)
                            .hint_text(&self.core.prompt),
                    )
                    .on_hover_text("Enter — run, arrows: ↑/↓ — history");

                let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let up = ui.input(|i| i.key_pressed(egui::Key::ArrowUp));
                let down = ui.input(|i| i.key_pressed(egui::Key::ArrowDown));
                let focused = response.has_focus();

                // ↑/↓ — навигация по истории команд
                if focused && up && !self.command_history.is_empty() {
                    let index = self
                        .history_index
                        .take()
                        .unwrap_or(self.command_history.len());
                    if index > 0 {
                        self.history_index = Some(index - 1);
                        self.command_line = self.command_history[index - 1].clone();
                    } else {
                        self.history_index = Some(0);
                    }
                }
                if focused && down {
                    match self.history_index.take() {
                        Some(index) if index + 1 < self.command_history.len() => {
                            self.history_index = Some(index + 1);
                            self.command_line = self.command_history[index + 1].clone();
                        }
                        _ => {
                            self.command_line.clear();
                        }
                    }
                }

                if enter {
                    let cmd = self.command_line.trim().to_string();
                    if !cmd.is_empty() {
                        self.core.execute_typed_command(&cmd);
                        self.command_history.push(cmd);
                        self.history_index = None;
                    }
                    self.command_line.clear();

                    // Вернуть фокус на поле ввода
                    response.request_focus();
                }
            });
        });
    }
}

impl eframe::App for PicraftApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Control-канал: разобрать очередь запросов и ответить (без блокировок).
        #[cfg(not(target_arch = "wasm32"))]
        self.poll_control(ctx);

        let title = self.document_title();
        if self.last_title != title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }

        // P-CAD стиль: Windows classic (Win98) — серые панели, прямоугольные
        // кнопки без скруглений, чёрный текст
        let mut visuals = egui::Visuals::light();
        let grey = egui::Color32::from_rgb(192, 192, 192);
        let button = egui::Color32::from_rgb(212, 208, 200);
        let hover = egui::Color32::from_rgb(224, 220, 212);
        let active = egui::Color32::from_rgb(160, 160, 160);
        let text = egui::Color32::BLACK;
        visuals.window_fill = grey;
        visuals.panel_fill = grey;
        visuals.override_text_color = Some(text);
        let mut widgets = visuals.widgets.clone();
        for state in [
            &mut widgets.noninteractive,
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
            &mut widgets.open,
        ] {
            state.corner_radius = egui::CornerRadius::ZERO;
            state.fg_stroke = egui::Stroke::new(1.0_f32, text);
            state.bg_stroke = egui::Stroke::new(1.0_f32, text);
        }
        widgets.inactive.bg_fill = button;
        widgets.inactive.weak_bg_fill = button;
        widgets.hovered.bg_fill = hover;
        widgets.hovered.weak_bg_fill = hover;
        widgets.active.bg_fill = active;
        widgets.active.weak_bg_fill = active;
        widgets.open.bg_fill = button;
        widgets.open.weak_bg_fill = button;
        visuals.widgets = widgets;
        ctx.set_visuals(visuals);

        // Escape — отмена текущей команды (как в P-CAD); в режиме Zoom Window
        // выходит из режима без изменения вида.
        if !ctx.wants_keyboard_input() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.core.zoom_window.is_some() {
                self.core.cancel_zoom_window();
                self.zoom_drag_live = false;
            } else {
                self.run("edit.cancel");
            }
        }

        // U / Ctrl+Z — undo; Shift+U / Ctrl+Y — redo (P-CAD Keyboard Reference).
        let (undo_pressed, redo_pressed) = ctx.input(|i| {
            (
                (!i.modifiers.ctrl && !i.modifiers.shift && i.key_pressed(egui::Key::U))
                    || (i.modifiers.ctrl && i.key_pressed(egui::Key::Z)),
                (i.modifiers.shift && i.key_pressed(egui::Key::U))
                    || (i.modifiers.ctrl && i.key_pressed(egui::Key::Y)),
            )
        });
        let keyboard_free = !ctx.wants_keyboard_input();
        if keyboard_free && undo_pressed {
            self.run("edit.undo");
        }
        if keyboard_free && redo_pressed {
            self.run("edit.redo");
        }
        // Z — масштаб по окну (P-CAD Zoom Window); Ctrl+Z остаётся undo выше.
        if keyboard_free
            && ctx.input(|i| {
                !i.modifiers.ctrl
                    && !i.modifiers.alt
                    && !i.modifiers.shift
                    && i.key_pressed(egui::Key::Z)
            })
        {
            self.core.run("sch.view.zoom_window");
        }
        // Delete — удалить выбранное (как в P-CAD, вне полей ввода)
        if keyboard_free && ctx.input(|i| i.key_pressed(egui::Key::Delete)) {
            self.run("edit.delete");
        }

        // A — переключение абсолютной/относительной сетки (P-CAD Status Line).
        if keyboard_free
            && ctx.input(|i| !i.modifiers.ctrl && !i.modifiers.alt && i.key_pressed(egui::Key::A))
        {
            self.run("grid.mode.toggle");
        }

        // G / Shift+G — переключение шага сетки вперед/назад (P-CAD Grid Select).
        let grid_step = ctx.input(|i| {
            if !i.modifiers.ctrl && !i.modifiers.alt {
                if i.modifiers.shift && i.key_pressed(egui::Key::G) {
                    Some(false)
                } else if i.key_pressed(egui::Key::G) {
                    Some(true)
                } else {
                    None
                }
            } else {
                None
            }
        });
        if keyboard_free && let Some(forward) = grid_step {
            self.run(if forward {
                "grid.cycle.next"
            } else {
                "grid.cycle.prev"
            });
        }

        // W / Shift+W — переключение толщины линии (P-CAD Line Width Scroll).
        let width_step = ctx.input(|i| {
            if !i.modifiers.ctrl && !i.modifiers.alt {
                if i.modifiers.shift && i.key_pressed(egui::Key::W) {
                    Some(false)
                } else if i.key_pressed(egui::Key::W) {
                    Some(true)
                } else {
                    None
                }
            } else {
                None
            }
        });
        if keyboard_free && let Some(forward) = width_step {
            self.run(if forward {
                "line_width.cycle.next"
            } else {
                "line_width.cycle.prev"
            });
        }

        // C — центрирование вида относительно курсора (P-CAD View Center).
        if keyboard_free
            && ctx.input(|i| {
                !i.modifiers.ctrl
                    && !i.modifiers.alt
                    && !i.modifiers.shift
                    && i.key_pressed(egui::Key::C)
            })
        {
            self.run("view.center");
        }

        // + / - — приближение / отдаление вида (P-CAD Zoom In / Zoom Out).
        let zoom_step = ctx.input(|i| {
            if !i.modifiers.ctrl && !i.modifiers.alt {
                if i.key_pressed(egui::Key::Plus)
                    || (i.modifiers.shift && i.key_pressed(egui::Key::Equals))
                {
                    Some(true)
                } else if i.key_pressed(egui::Key::Minus) {
                    Some(false)
                } else {
                    None
                }
            } else {
                None
            }
        });
        if keyboard_free && let Some(zoom_in) = zoom_step {
            self.run(if zoom_in {
                "view.zoom_in"
            } else {
                "view.zoom_out"
            });
        }

        // L / Shift+L — пройти по видимым слоям (P-CAD Layer Display).
        let layer_step = ctx.input(|i| {
            if i.modifiers.shift && i.key_pressed(egui::Key::L) {
                Some(false)
            } else if i.key_pressed(egui::Key::L) {
                Some(true)
            } else {
                None
            }
        });
        if keyboard_free && let Some(forward) = layer_step {
            let visible_layers: Vec<u32> = engine::STANDARD_LAYERS
                .iter()
                .map(|(number, _)| *number)
                .filter(|number| {
                    self.core
                        .session
                        .layers
                        .is_visible(&engine::LayerId::new(*number))
                })
                .collect();
            if !visible_layers.is_empty() {
                let current = visible_layers
                    .iter()
                    .position(|number| *number == self.core.session.tool.active_layer);
                let next = match (current, forward) {
                    (Some(index), true) => (index + 1) % visible_layers.len(),
                    (Some(index), false) => {
                        (index + visible_layers.len() - 1) % visible_layers.len()
                    }
                    (None, true) => 0,
                    (None, false) => visible_layers.len() - 1,
                };
                self.core.session.tool.active_layer = visible_layers[next];
            }
        }

        // R — поворот против часовой на 90°, Shift+R — по часовой, F — зеркало
        let (rot_key, shift, flip_key) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::R),
                i.modifiers.shift,
                i.key_pressed(egui::Key::F),
            )
        });
        if keyboard_free && rot_key {
            self.run(if shift {
                "edit.rotate.cw"
            } else {
                "edit.rotate.ccw"
            });
        }
        if keyboard_free && flip_key {
            self.run("edit.flip");
        }

        // N — выбрать всю цепь (в режиме Select)
        let net_key = ctx.input(|i| i.key_pressed(egui::Key::N));
        if keyboard_free && net_key && self.core.session.tool.current == engine::Tool::Select {
            self.run("tools.select_net");
        }

        // Ctrl+C / Ctrl+V (и Ctrl+Ins / Shift+Ins) — копирование и вставка
        let copy_pressed = ctx.input(|i| {
            (i.modifiers.ctrl && i.key_pressed(egui::Key::C))
                || (i.modifiers.ctrl && i.key_pressed(egui::Key::Insert))
        });
        let paste_pressed = ctx.input(|i| {
            (i.modifiers.ctrl && i.key_pressed(egui::Key::V))
                || (i.modifiers.shift && i.key_pressed(egui::Key::Insert))
        });
        if keyboard_free && copy_pressed {
            self.run("edit.copy");
        }
        if keyboard_free && paste_pressed {
            self.run("edit.paste");
        }
        // Стрелки двигают выбранное на шаг, Ctrl+стрелки — на 10 шагов (P-CAD).
        let arrow = if keyboard_free {
            ctx.input(|i| {
                let prefix = if i.modifiers.ctrl {
                    "edit.nudge10."
                } else {
                    "edit.nudge."
                };
                if i.key_pressed(egui::Key::ArrowLeft) {
                    Some(format!("{prefix}left"))
                } else if i.key_pressed(egui::Key::ArrowRight) {
                    Some(format!("{prefix}right"))
                } else if i.key_pressed(egui::Key::ArrowUp) {
                    Some(format!("{prefix}up"))
                } else if i.key_pressed(egui::Key::ArrowDown) {
                    Some(format!("{prefix}down"))
                } else {
                    None
                }
            })
        } else {
            None
        };
        if let Some(cmd) = arrow {
            self.run(&cmd);
        }

        self.show_menu_bar(ctx);
        self.show_toolbar(ctx);
        self.show_route_toolbox(ctx);

        // Панель Layers: применить изменения видимости/активного слоя
        if matches!(
            &*self.core.session.read_document(),
            DocumentType::Schematic(_)
        ) {
            crate::project_explorer::show(ctx, &mut self.core);
        }
        let (toggle_visible, set_active) = self.show_layers_panel(ctx);
        if let Some((number, visible)) = toggle_visible {
            self.core
                .session
                .layers
                .set_visible(engine::LayerId::new(number), visible);
        }
        if let Some(number) = set_active {
            self.core.session.tool.active_layer = number;
        }

        crate::project_explorer::show_top(ctx, &mut self.core);
        self.show_place_toolbox(ctx);
        self.show_inspector(ctx);
        self.show_command_line(ctx);
        self.show_status_bar(ctx);
        // P-CAD order from the work area downward: Prompt Line, then Status
        // Line as the bottom-most strip. Bottom panels are allocated in call
        // order, so Status is registered first.
        self.show_prompt_line(ctx);
        self.show_grid_dialog(ctx);
        self.show_text_dialog(ctx);
        self.show_port_dialog(ctx);
        self.show_file_dialog(ctx);

        egui::CentralPanel::default().show(ctx, |ui| {
            // Viewport
            self.render_viewport(ui);
        });

        // Скриншот: если есть ожидающий запрос, регистрируем paint-callback,
        // который на glow-бэкенде читает кадр из буфера рендера.
        #[cfg(not(target_arch = "wasm32"))]
        self.maybe_register_screenshot(ctx);
    }
}

impl PicraftApp {
    /// Разобрать очередь control-канала: исполнить запросы и отправить ответы.
    #[cfg(not(target_arch = "wasm32"))]
    fn poll_control(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.control_rx else {
            return;
        };
        // Забираем все готовые запросы без блокировки UI-потока.
        loop {
            let incoming = match rx.try_recv() {
                Ok(i) => i,
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => return,
            };
            let req = incoming.request;
            if req.method == "ui.screenshot" {
                // Скриншот снимается на следующем кадре через paint-callback.
                let path = match crate::control::proto::string_param(&req.params, "path") {
                    Some(p) => p.to_string(),
                    None => {
                        let resp = crate::control::Response::err(
                            req.id,
                            "invalid_params",
                            "missing string \"path\"",
                        );
                        let _ = incoming.reply.send(resp.to_json_line());
                        continue;
                    }
                };
                self.pending_screenshot = Some(PendingScreenshot {
                    id: req.id,
                    path,
                    reply: incoming.reply,
                });
                // Будим кадр, чтобы callback зарегистрировался и исполнился.
                ctx.request_repaint();
                continue;
            }

            let info = crate::control::Info {
                editor: self.editor_kind,
                document: self.core.current_path.clone(),
            };
            let mut run = |cmd: crate::control::Cmd| -> crate::control::CmdOutcome {
                match cmd {
                    crate::control::Cmd::Typed(text) => {
                        self.core.execute_typed_command_noninteractive(&text);
                        crate::control::CmdOutcome::Prompt(self.core.prompt.clone())
                    }
                    crate::control::Cmd::Id(id) => crate::control::run_engine(&mut self.core, &id),
                }
            };
            let response = crate::control::execute(&req, &mut run, &info);
            let _ = incoming.reply.send(response.to_json_line());
        }
    }

    /// Зарегистрировать paint-callback скриншота (glow-бэкенд).
    #[cfg(not(target_arch = "wasm32"))]
    fn maybe_register_screenshot(&mut self, ctx: &egui::Context) {
        let Some(pending) = self.pending_screenshot.take() else {
            return;
        };
        let Some(frames_tx) = self.frames_tx.clone() else {
            let resp = crate::control::Response::err(
                pending.id,
                "internal",
                "screenshot worker not running",
            );
            let _ = pending.reply.send(resp.to_json_line());
            return;
        };

        // Кадр читается из буфера рендера в конце кадра (безопасная обёртка
        // egui_glow читает пиксели из framebuffer и переворачивает их);
        // кодирование и запись файла делает воркер-поток сервера.
        //
        // Поля заявки оборачиваются в `Mutex`, потому что paint-callback
        // — `Fn` и может быть вызван повторно; заявку забираем ровно один раз.
        let slot = std::sync::Arc::new(std::sync::Mutex::new(Some(pending)));
        let callback = egui_glow::CallbackFn::new(move |info, painter| {
            let Some(pending) = slot.lock().ok().and_then(|mut guard| guard.take()) else {
                return;
            };
            let [w, h] = info.screen_size_px;
            if w == 0 || h == 0 {
                let resp =
                    crate::control::Response::err(pending.id, "internal", "zero-size framebuffer");
                let _ = pending.reply.send(resp.to_json_line());
                return;
            }
            let image = painter.read_screen_rgba([w, h]);
            // ColorImage уже хранит RGBA сверху вниз; раскладываем в байты.
            let rgba: Vec<u8> = image
                .pixels
                .into_iter()
                .flat_map(|c| [c.r(), c.g(), c.b(), c.a()])
                .collect();
            let job = crate::control::server::FrameJob {
                id: pending.id,
                path: pending.path,
                width: w,
                height: h,
                rgba,
                reply: pending.reply,
            };
            // Воркер закодирует PNG и ответит; сбой отправки — молча.
            let _ = frames_tx.send(job);
        });

        let layer = egui::LayerId::new(egui::Order::Debug, egui::Id::new("picraft_screenshot"));
        ctx.layer_painter(layer)
            .add(egui::Shape::Callback(egui::PaintCallback {
                rect: ctx.screen_rect(),
                callback: std::sync::Arc::new(callback),
            }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_window_cursor_is_hidden_only_inside_canvas() -> Result<(), String> {
        // asserts: inside hides the cursor; outside and missing position preserve the default.
        let rect = egui::Rect::from_min_max(egui::pos2(10.0, 20.0), egui::pos2(110.0, 120.0));
        if zoom_window_cursor(Some(egui::pos2(50.0, 60.0)), rect) != Some(egui::CursorIcon::None) {
            return Err("cursor should be hidden inside canvas".into());
        }
        if zoom_window_cursor(Some(egui::pos2(9.0, 60.0)), rect).is_some()
            || zoom_window_cursor(None, rect).is_some()
        {
            return Err("cursor should remain unchanged outside canvas".into());
        }
        Ok(())
    }

    fn test_app() -> Result<PicraftApp, String> {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        Ok(PicraftApp::new_editor(&cc, EditorKind::Schematic))
    }

    #[test]
    fn document_title_is_untitled_without_path() -> Result<(), String> {
        let app = test_app()?;
        assert!(app.document_title().ends_with("Без имени"));
        Ok(())
    }

    #[test]
    fn document_title_is_the_file_name_with_path() -> Result<(), String> {
        let mut app = test_app()?;
        app.core.current_path = Some("/tmp/project/design.sch".into());
        assert!(app.document_title().ends_with("design.sch"));
        assert!(!app.document_title().contains("/tmp"));
        Ok(())
    }

    #[test]
    fn document_title_changes_only_when_the_name_changes() -> Result<(), String> {
        let mut app = test_app()?;
        let first = app.document_title();
        app.last_title = first.clone();
        app.core.current_path = Some("/tmp/other.sch".into());
        let changed = app.document_title();
        assert_ne!(first, changed);
        app.last_title = changed.clone();
        app.core.current_path = Some("/another/path/other.sch".into());
        assert_eq!(app.document_title(), app.last_title);
        Ok(())
    }

    #[test]
    fn toolbox_sets_do_not_intersect_by_command() {
        let cmds =
            |set: &[ToolboxItem]| set.iter().filter_map(|item| item.1).collect::<Vec<&str>>();
        let pcb: Vec<&str> = cmds(TOOLBOX_PCB);
        let sch: Vec<&str> = cmds(TOOLBOX_SCHEMATIC);
        let sym: Vec<&str> = cmds(TOOLBOX_SYMED);

        // Схемно-специфичные инструменты отсутствуют в PCB-toolbox
        for cmd in ["tool.bus", "tool.bus_entry", "tool.port", "tool.symbol"] {
            assert!(
                !pcb.contains(&cmd),
                "команда {cmd} из схемы не должна быть в PCB-toolbox"
            );
        }

        // PCB-специфичные (via/arc) отсутствуют в схемном и SymEd-toolbox
        for cmd in ["tool.via", "tool.arc"] {
            assert!(!sch.contains(&cmd), "{cmd} не должен быть в схеме");
            assert!(!sym.contains(&cmd), "{cmd} не должен быть в SymEd");
        }

        // SymEd-специфичный pin отсутствует в PCB-toolbox
        assert!(!pcb.contains(&"tool.pin"), "pin не должен быть в PCB");
    }

    #[test]
    fn toolbox_for_picks_mode_set() {
        assert!(
            toolbox_for(&DocumentType::Board(Box::default()))
                .iter()
                .eq(TOOLBOX_PCB.iter())
        );
        assert!(
            toolbox_for(&DocumentType::Schematic(Box::default()))
                .iter()
                .eq(TOOLBOX_SCHEMATIC.iter())
        );
        assert!(
            toolbox_for(&DocumentType::Library(Box::default()))
                .iter()
                .eq(TOOLBOX_SYMED.iter())
        );
    }

    #[test]
    fn schematic_command_toolbar_has_fifteen_buttons_in_pcad_order() -> Result<(), String> {
        let expected = [
            "Select",
            "New",
            "Open",
            "Save",
            "Print",
            "Cut",
            "Copy",
            "Paste",
            "Undo",
            "Redo",
            "Move",
            "Rename Net",
            "Measure",
            "Zoom Window",
            "ECOs On/Off",
        ];
        if crate::icons::COMMAND_BUTTONS == expected {
            Ok(())
        } else {
            Err("command toolbar order differs from P-CAD".into())
        }
    }

    #[test]
    fn schematic_doctool_toolbar_has_five_buttons() -> Result<(), String> {
        if crate::icons::DOCTOOL_BUTTONS
            == ["Insert Table", "Frames", "Notes", "Update", "Update All"]
        {
            Ok(())
        } else {
            Err("DocTool toolbar order differs".into())
        }
    }

    #[test]
    fn schematic_toolbar_rows_are_horizontal() -> Result<(), String> {
        let source = include_str!("app.rs");
        let start = source
            .find("fn show_schematic_toolbars")
            .ok_or("schematic toolbar function is missing")?;
        let end = source[start..]
            .find("    /// Placement Toolbar")
            .map(|offset| start + offset)
            .ok_or("schematic toolbar function boundary is missing")?;
        let toolbar = &source[start..end];
        if toolbar.matches("ui.horizontal(|ui|").count() == 2 {
            Ok(())
        } else {
            Err("schematic command and DocTool rows must be horizontal".into())
        }
    }

    #[test]
    fn schematic_placement_toolbar_has_thirteen_buttons_in_pcad_order() -> Result<(), String> {
        let expected = [
            "Part",
            "Wire",
            "Bus",
            "Port",
            "Pin",
            "Line",
            "Arc",
            "Polygon",
            "Ref Point",
            "Text",
            "Attribute",
            "Field",
            "IEEE Symbol",
        ];
        let actual: Vec<&str> = TOOLBOX_SCHEMATIC.iter().map(|(name, _, _)| *name).collect();
        if actual == expected && crate::icons::PLACEMENT_BUTTONS == expected {
            Ok(())
        } else {
            Err("schematic placement toolbar order differs from P-CAD".into())
        }
    }

    #[test]
    fn no_gray_band_above_schematic_viewport() -> Result<(), String> {
        let source = include_str!("app.rs");
        let start = source
            .find("fn show_place_toolbox")
            .ok_or("placement toolbar function is missing")?;
        let end = source[start..]
            .find("    /// PCB Route Toolbar")
            .map(|offset| start + offset)
            .ok_or("placement toolbar function boundary is missing")?;
        let placement_toolbar = &source[start..end];
        if placement_toolbar.contains("DocumentType::Schematic(_)")
            && crate::project_explorer::WIDTH == 258.0
        {
            Ok(())
        } else {
            Err("schematic viewport must follow the two toolbars and Explorer".into())
        }
    }

    #[test]
    fn schematic_editor_shows_no_layers_panel_by_default() -> Result<(), String> {
        let mut core = crate::Core::new_with_settings_path(None);
        core.apply_editor_defaults(true);
        if !core.layers_panel_visible
            && crate::Core::new_with_settings_path(None).layers_panel_visible
        {
            Ok(())
        } else {
            Err("schematic layers panel default is visible".into())
        }
    }

    #[test]
    fn schematic_editor_shows_no_inspector_by_default() -> Result<(), String> {
        let mut core = crate::Core::new_with_settings_path(None);
        core.apply_editor_defaults(true);
        if !core.inspector_visible && crate::Core::new_with_settings_path(None).inspector_visible {
            Ok(())
        } else {
            Err("schematic inspector default is visible".into())
        }
    }

    #[test]
    fn schematic_editor_shows_project_explorer_by_default() -> Result<(), String> {
        if crate::Core::new_with_settings_path(None).design_manager_visible {
            Ok(())
        } else {
            Err("project explorer default is hidden".into())
        }
    }

    #[test]
    fn toolbar_tooltips_are_translated() -> Result<(), String> {
        for (key, en) in [
            ("tb_select", "Select"),
            ("tb_new", "New"),
            ("tb_open", "Open"),
            ("tb_save", "Save"),
            ("tb_print", "Print"),
            ("tb_cut", "Cut"),
            ("tb_copy", "Copy"),
            ("tb_paste", "Paste"),
            ("tb_undo", "Undo"),
            ("tb_redo", "Redo"),
            ("tb_move", "Move"),
            ("tb_rename", "Rename Net"),
            ("tb_measure", "Measure"),
            ("tb_zoom", "Zoom Window"),
            ("tb_ecos", "ECOs On/Off"),
            ("tb_table", "Insert Table"),
            ("tb_frames", "Frames"),
            ("tb_notes", "Notes"),
            ("tb_update", "Update"),
            ("tb_update_all", "Update All"),
        ] {
            if crate::i18n::t(crate::i18n::Language::En, key) != en {
                return Err(format!("incorrect English tooltip for {key}"));
            }
            if crate::i18n::t(crate::i18n::Language::Ru, key).is_empty() {
                return Err(format!("missing Russian tooltip for {key}"));
            }
        }
        Ok(())
    }

    #[test]
    fn menu_bar_and_toolbar_colours_match_the_reference() -> Result<(), String> {
        if MENU_BAR_COLOR == egui::Color32::WHITE
            && SCHEMATIC_TOOLBAR_COLOR == egui::Color32::from_rgb(245, 245, 245)
        {
            Ok(())
        } else {
            Err("toolbar color mismatch".into())
        }
    }

    fn zoom_core() -> Result<crate::Core, String> {
        let mut core = crate::Core::new_with_settings_path(None);
        core.session
            .set_document(DocumentType::Schematic(Box::default()));
        core.session.viewport.resize(1000.0, 800.0);
        Ok(core)
    }

    fn expected_fit_scale(
        transform: engine::ViewportTransform,
        a: (f32, f32),
        b: (f32, f32),
    ) -> Result<engine::ViewportTransform, String> {
        let wa = transform.screen_to_world(a, (1000.0, 800.0));
        let wb = transform.screen_to_world(b, (1000.0, 800.0));
        let mut vp = engine::Viewport::new(1000.0, 800.0);
        vp.transform = transform;
        vp.fit_rect(geom::Rect::from_corners(wa, wb))
            .map_err(|_| "fit_rect rejected the rect".to_string())?;
        Ok(vp.transform)
    }

    #[test]
    fn zoom_window_z_key_enters_mode_and_escape_leaves() -> Result<(), String> {
        let mut core = zoom_core()?;
        core.run("sch.view.zoom_window");
        if core.zoom_window.is_none() {
            return Err("zoom window did not start".into());
        }
        if core.prompt != crate::i18n::t(core.lang, "done") {
            return Err(format!("unexpected first prompt {:?}", core.prompt));
        }
        core.cancel_zoom_window();
        if core.zoom_window.is_some() {
            return Err("zoom window did not leave on escape".into());
        }
        if core.prompt != crate::i18n::t(core.lang, "done") {
            return Err(format!("unexpected idle prompt {:?}", core.prompt));
        }
        Ok(())
    }

    #[test]
    fn zoom_window_drag_fits_rect_and_ends_mode() -> Result<(), String> {
        let mut core = zoom_core()?;
        let initial = core.session.viewport.transform;
        core.run("sch.view.zoom_window");
        core.zoom_window_press((100.0, 100.0));
        core.zoom_window_move((300.0, 200.0));
        core.zoom_window_release((300.0, 200.0), 0.0);
        if core.zoom_window.is_some() {
            return Err("zoom window did not end after drag".into());
        }
        let expected = expected_fit_scale(initial, (100.0, 100.0), (300.0, 200.0))?;
        if core.session.viewport.transform.scale != expected.scale {
            return Err(format!(
                "scale {} != {}",
                core.session.viewport.transform.scale, expected.scale
            ));
        }
        if core.session.viewport.transform.center != expected.center {
            return Err(format!(
                "centre {:?} != {:?}",
                core.session.viewport.transform.center, expected.center
            ));
        }
        Ok(())
    }

    #[test]
    fn zoom_window_click_without_drag_does_not_zoom() -> Result<(), String> {
        let mut core = zoom_core()?;
        let scale_before = core.session.viewport.transform.scale;
        core.run("sch.view.zoom_window");
        core.zoom_window_press((100.0, 100.0));
        core.zoom_window_release((100.0, 100.0), 0.0);
        if core.session.viewport.transform.scale != scale_before {
            return Err("click without drag changed the scale".into());
        }
        if core.zoom_window.is_some() {
            return Err("zoom window did not end after click".into());
        }
        if core.zoom_beep_count != 1 {
            return Err(format!("expected one beep, got {}", core.zoom_beep_count));
        }
        Ok(())
    }

    #[test]
    fn zoom_window_right_click_cancels() -> Result<(), String> {
        let mut core = zoom_core()?;
        let scale_before = core.session.viewport.transform.scale;
        core.run("sch.view.zoom_window");
        if core.zoom_window.is_none() {
            return Err("zoom window did not start".into());
        }
        core.cancel_zoom_window();
        if core.zoom_window.is_some() {
            return Err("zoom window did not cancel".into());
        }
        if core.session.viewport.transform.scale != scale_before {
            return Err("cancel changed the scale".into());
        }
        Ok(())
    }

    #[test]
    fn zoom_window_rubber_band_is_dotted_rect_in_display_list() -> Result<(), String> {
        let mut core = zoom_core()?;
        core.run("sch.view.zoom_window");
        core.zoom_window_press((100.0, 100.0));
        core.zoom_window_move((300.0, 200.0));
        core.build_display_list();
        let has_white = core.display_list.commands().iter().any(|c| {
            matches!(c, render::DrawCommand::Line { color, .. } if *color == render::LayerColors::TOP_SILK)
        });
        if !has_white {
            return Err("no white rubber-band line during drag".into());
        }
        core.zoom_window_release((300.0, 200.0), 0.0);
        core.build_display_list();
        let still_has = core.display_list.commands().iter().any(|c| {
            matches!(c, render::DrawCommand::Line { color, .. } if *color == render::LayerColors::TOP_SILK)
        });
        if still_has {
            return Err("rubber-band line persisted after release".into());
        }
        Ok(())
    }

    #[test]
    fn ctrl_z_is_still_undo_not_zoom_window() -> Result<(), String> {
        let mut core = zoom_core()?;
        // Ctrl+Z маршрутизируется в edit.undo, а не в режим Zoom Window.
        core.run("edit.undo");
        if core.zoom_window.is_some() {
            return Err("edit.undo entered zoom window mode".into());
        }
        // Привязка Z (без модификаторов) входит в режим: диспетчер Z должен
        // игнорировать Ctrl/Alt/Shift (иначе Ctrl+Z дал бы и undo, и зум).
        let source = include_str!("app.rs");
        let dispatch = source
            .find("self.core.run(\"sch.view.zoom_window\")")
            .ok_or("Z dispatch missing")?;
        let before = &source[dispatch.saturating_sub(400)..dispatch];
        if !before.contains("!i.modifiers.ctrl")
            || !before.contains("!i.modifiers.alt")
            || !before.contains("!i.modifiers.shift")
        {
            return Err("Z dispatch must ignore Ctrl/Alt/Shift".into());
        }
        Ok(())
    }
}
