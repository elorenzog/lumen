use super::*;

struct DisplayNumber(usize);
impl Render for DisplayNumber {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(BLUE))
            .text_color(rgb(WHITE))
            .font_weight(FontWeight::BOLD)
            .text_size(px(44.))
            .child(format!("Pantalla {}", self.0))
    }
}

impl Desk {
    pub(super) fn identify(&mut self, cx: &mut Context<Self>) {
        if self.screen.is_some() {
            self.status = "Detén la proyección con F8 antes de identificar las pantallas.".into();
            return;
        }
        self.status.clear();
        for (i, screen) in cx.displays().iter().enumerate() {
            let id = screen.id();
            let bounds = Bounds::centered(Some(id), size(px(350.), px(150.)), cx);
            let result = cx.open_window(
                WindowOptions {
                    display_id: Some(id),
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: None,
                    focus: false,
                    ..Default::default()
                },
                move |_, cx| cx.new(|_| DisplayNumber(i + 1)),
            );
            cx.spawn(async move |this, cx| {
                if let Ok(handle) = result.await {
                    cx.background_executor().timer(Duration::from_secs(3)).await;
                    let _ = handle.update(cx, |_, w, _| w.remove_window());
                } else {
                    let _ = this.update(cx, |d, cx| {
                        d.status = "No se pudo identificar una de las pantallas.".into();
                        cx.notify()
                    });
                }
            })
            .detach();
        }
    }
    pub(super) fn help(&self, cx: &Context<Self>) -> Div {
        let steps = [
            (
                "Configura la salida",
                "Conecta el proyector en modo extendido. En Configuración → Proyección pulsa Identificar pantallas y selecciona el número del proyector. Revisa la bienvenida en miniatura antes de emitirla.",
                "Configurar proyección",
                6,
            ),
            (
                "Prepara un versículo",
                "Pulsa Ctrl + L y escribe Juan 3:16. Haz clic en el resultado. Para ampliar el pasaje, mantén Mayús y pulsa otro versículo del capítulo. Ctrl + E abre el editor. Guardar conserva el diseño y Guardar y proyectar también lo emite.",
                "Ir a Biblia",
                0,
            ),
            (
                "Elige la pista",
                "Busca el número de un himno. Revisa si la pista seleccionada es Cantado o Instrumental. Marca la estrella o usa Ctrl + D para añadirlo a Favoritos.",
                "Ir al himnario",
                1,
            ),
            (
                "Ordena el programa",
                "Ctrl + Intro añade el contenido preparado. Usa Subir y Bajar para ordenar el culto. Guarda el programa para recuperarlo después. Si quitas un elemento por error, pulsa Ctrl + Z.",
                "Abrir programa",
                2,
            ),
            (
                "Controla la proyección",
                "F5 proyecta la selección. F6 alterna la bienvenida y F7 la pantalla negra. F8 cierra la salida. El modo automático proyecta con un clic. Para usar el teléfono, escanea el QR en la misma red privada.",
                "Ver control remoto",
                5,
            ),
        ];
        let count = steps.len();
        let (title, info, label, target) = steps[self.guide];
        let mut nav = row().flex_wrap();
        for i in 0..count {
            nav = nav.child(btn(
                cx,
                format!("{}", i + 1),
                i == self.guide,
                move |d, _| d.guide = i,
            ));
        }
        col().flex_1().min_w_0().p_5().h_full().child(
            col().id("guide").overflow_y_scroll().child(
                card()
                    .max_w(px(810.))
                    .flex_none()
                    .gap_4()
                    .child(caption(format!(
                        "GUÍA INTERACTIVA   ·   PASO {} DE {}",
                        self.guide + 1,
                        count
                    )))
                    .child(nav)
                    .child(heading(title))
                    .child(div().text_base().line_height(rems(1.65)).child(info))
                    .child(
                        btn(cx, label, false, move |d, _| {
                            d.status.clear();
                            d.section = target;
                            if target == 6 {
                                d.settings_tab = 3
                            } else if target <= 1 {
                                d.section = 0;
                                d.music = target == 1;
                                d.choose(d.pick())
                            }
                        })
                        .self_start(),
                    )
                    .child(
                        row()
                            .when(self.guide > 0, |s| {
                                s.child(btn(cx, "Anterior", false, |d, _| {
                                    d.guide = d.guide.saturating_sub(1)
                                }))
                            })
                            .child(div().flex_1())
                            .child(primary(btn(
                                cx,
                                if self.guide + 1 == count {
                                    "Volver al inicio"
                                } else {
                                    "Siguiente"
                                },
                                true,
                                move |d, _| d.guide = (d.guide + 1) % count,
                            ))),
                    ),
            ),
        )
    }
}
