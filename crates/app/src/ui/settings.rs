use super::*;

fn panel(title: &'static str, info: impl Into<SharedString>) -> Div {
    card().flex_none().gap_3().rounded_lg().child(
        col()
            .gap_1()
            .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
            .child(caption(info).whitespace_normal()),
    )
}
fn sample(dark: bool) -> Div {
    let (bg, rail, accent, line) = if dark {
        (0x14171c, 0x0f1216, 0x8ba1e6, 0x3e4552)
    } else {
        (0xf7f8fa, 0xeef0f4, 0x3a4d8f, 0xcbd1da)
    };
    row()
        .flex_1()
        .gap_0()
        .h_full()
        .min_w_0()
        .bg(rgb(bg))
        .child(div().h_full().w(relative(0.1)).bg(rgb(rail)))
        .child(
            col()
                .flex_1()
                .gap(px(6.))
                .h_full()
                .p_2()
                .child(
                    div()
                        .h(px(7.))
                        .rounded_full()
                        .w(relative(0.62))
                        .bg(rgb(accent)),
                )
                .child(
                    div()
                        .h(px(6.))
                        .rounded_full()
                        .w(relative(0.88))
                        .bg(rgb(line)),
                ),
        )
}
fn choice(
    cx: &Context<Desk>,
    name: &'static str,
    active: bool,
    action: impl Fn(&mut Desk) + 'static,
) -> Stateful<Div> {
    div()
        .id(name)
        .flex_1()
        .min_w_0()
        .rounded_lg()
        .border_1()
        .overflow_hidden()
        .cursor_pointer()
        .bg(tone(if active { SOFT } else { BUTTON }))
        .border_color(tone(if active { BLUE } else { EDGE }))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(tone(if active { BLUE } else { INK }))
        .hover(|s| s.border_color(tone(BLUE)))
        .on_click(cx.listener(move |d, _, _, cx| {
            action(d);
            d.save();
            cx.notify()
        }))
}
fn zoom_index(value: i32) -> usize {
    match value {
        ..=-1 => 0,
        0..=1 => 1,
        _ => 2,
    }
}

impl Desk {
    fn general(&self, cx: &Context<Self>) -> Div {
        let mut modes = row().gap_2();
        for (i, name) in ["Claro", "Oscuro", "Seguir al sistema"]
            .into_iter()
            .enumerate()
        {
            let preview = if i == 2 {
                row().gap_0().child(sample(false)).child(sample(true))
            } else {
                sample(i == 1)
            };
            modes = modes.child(
                choice(cx, name, self.prefs.dark == i as u8, move |d| {
                    d.prefs.dark = i as u8
                })
                .child(preview.h(px(59.)))
                .child(
                    div()
                        .border_t_1()
                        .border_color(tone(LINE))
                        .p_2()
                        .child(name),
                ),
            );
        }
        let mut sizes = row().gap_2();
        for (i, (label, value)) in [("Normal", -2), ("Grande", 0), ("Muy grande", 2)]
            .into_iter()
            .enumerate()
        {
            sizes = sizes.child(
                choice(cx, label, zoom_index(self.prefs.zoom) == i, move |d| {
                    d.prefs.zoom = value
                })
                .child(
                    row()
                        .px_3()
                        .gap_4()
                        .h(px(42.))
                        .child(div().text_size(px(15. + i as f32 * 3.)).child("Aa"))
                        .child(label),
                ),
            );
        }
        let hymns = self.prefs.open_hymns;
        col().flex_none().gap_3()
            .child(panel("Apariencia","El modo oscuro reduce el brillo de la consola durante el culto.").child(modes))
            .child(panel("Tamaño de la interfaz","Ajusta las letras, los botones y las listas con Ctrl + y Ctrl −. Ctrl 0 vuelve a Grande.").child(sizes))
            .child(card().flex_none().child(div().font_weight(FontWeight::SEMIBOLD).child("Al abrir Lumen"))
                .child(row().id("startup-library").items_start().gap_3().cursor_pointer()
                    .on_click(cx.listener(|d,_,_,cx|{d.prefs.open_hymns^=true;d.save();cx.notify()}))
                    .child(div().flex_none().size(px(18.)).rounded_sm().border_1().border_color(tone(if hymns{BLUE}else{EDGE}))
                        .when(hymns,|s|s.bg(tone(SOFT)).child(icon('\u{e73e}').text_color(tone(BLUE)))))
                    .child(col().gap_1().child(div().font_weight(FontWeight::SEMIBOLD).child("Iniciar en el himnario"))
                        .child(caption("Si desmarcas esta opción, la consola abrirá la Biblia.")))))
    }

    fn updates_panel(&self, cx: &Context<Self>) -> Div {
        let u = &self.updates;
        let automatic = !self.prefs.manual_updates;
        let busy = u.checking || u.installing;
        let info = if automatic {
            "Lumen busca nuevas versiones al abrirse, sin interrumpir."
        } else {
            "Busca nuevas versiones cuando quieras."
        };
        let mut view=card().flex_none()
            .child(row().items_start()
                .child(col().flex_1().min_w_0().gap_1().child(div().font_weight(FontWeight::SEMIBOLD).child("Actualizaciones"))
                    .child(caption(format!("Versión {} · {info}",env!("CARGO_PKG_VERSION"))).whitespace_normal()))
                .child(btn(cx,if u.checking{"Buscando…"}else{"Buscar ahora"},false,Self::check_updates)
                    .when(busy,|s|s.opacity(0.5)).child(icon('\u{e72c}').text_size(px(13.)))))
            .child(row().id("check-on-start").items_start().gap_3().cursor_pointer()
                .on_click(cx.listener(|d,_,_,cx|{
                    d.prefs.manual_updates^=true;
                    d.save();cx.notify()
                }))
                .child(row().flex_none().size(px(18.)).rounded_sm().justify_center().border_1().border_color(tone(if automatic{BLUE}else{EDGE}))
                    .when(automatic,|s|s.bg(rgb(0x394e90)).child(icon('\u{e73e}').text_size(px(12.)).text_color(rgb(WHITE)))))
                .child(col().gap_1().child(div().font_weight(FontWeight::SEMIBOLD).child("Buscar actualizaciones al abrir Lumen"))
                    .child(caption("Consulta la última versión en GitHub sin enviar tu biblioteca ni tus ajustes.").whitespace_normal())));
        if let Some(p) = &u.available {
            let mut detail = col().gap_2().rounded_lg().bg(tone(BUTTON)).p_3().child(
                row().child(icon('\u{e898}').text_color(tone(BLUE))).child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!("Lumen {} está disponible", p.version)),
                ),
            );
            if !p.notes.is_empty() {
                detail = detail.child(
                    caption(p.notes.clone())
                        .whitespace_normal()
                        .max_h(px(150.))
                        .id("release-notes")
                        .overflow_y_scroll(),
                );
            }
            if u.installing {
                detail = detail
                    .child(
                        div().rounded_full().h(px(6.)).bg(tone(EDGE)).child(
                            div()
                                .rounded_full()
                                .h_full()
                                .w(relative(u.progress as f32 / 100.))
                                .bg(tone(BLUE)),
                        ),
                    )
                    .child(caption(if u.progress == 100 {
                        "Verificando el instalador…".into()
                    } else if p.signed {
                        format!(
                            "Descargando {}% · Lumen se reiniciará al terminar.",
                            u.progress
                        )
                    } else {
                        format!("Descargando {}%", u.progress)
                    }));
            } else if u.manual_file.is_some() {
                detail = detail.child(
                    btn(cx, "Mostrar instalador", false, |d, cx| {
                        if let Some(path) = &d.updates.manual_file {
                            cx.reveal_path(path)
                        }
                    })
                    .self_start(),
                );
            } else if p.signed && (self.screen.is_some() || self.player.is_some()) {
                detail = detail.child(
                    caption("Detén la proyección y la reproducción antes de reiniciar.")
                        .text_color(tone(GOLD)),
                );
            } else {
                detail=detail.when(!p.signed,|s|s.child(caption("Esta publicación no incluye firma digital. Solo permite instalación manual.")))
                    .when(p.signed && root().join(".lumen-local").is_dir(),|s|s.child(caption("Se abrirá la versión instalada. Esta copia local y su perfil se conservarán por separado.").whitespace_normal()))
                    .child(primary(btn(cx,if p.signed{"Reiniciar e instalar"}else{"Descargar MSI"},true,Self::install_update)).self_start().child(icon('\u{e896}')).when(busy,|s|s.opacity(0.5)));
            }
            view = view.child(detail);
        }
        if !u.message.is_empty() {
            view = view.child(
                row()
                    .child(
                        icon(if u.error { '\u{e7ba}' } else { '\u{e73e}' })
                            .text_color(tone(if u.error { 0xb64141 } else { BLUE })),
                    )
                    .child(caption(u.message.clone()).flex_1().whitespace_normal()),
            );
        }
        view
    }
    fn diagnostics(&self, cx: &Context<Self>) -> Div {
        panel("Diagnóstico","Lumen registra el inicio y la actividad de las actualizaciones. Si algo falla, puedes consultar el registro.")
            .child(btn(cx,"Mostrar el registro",false,Self::show_log).self_start().child(icon('\u{e8a5}').text_size(px(14.))))
    }
    fn credits(&self, cx: &Context<Self>) -> Div {
        let mut group = panel("Créditos", "Quienes hacen posible Lumen.").gap_2();
        for (initials, name, role, user) in [
            ("EL", "Eliezer Lorenzo", "Desarrollo y diseño", "elorenzog"),
            ("JS", "Johan Sierra Linares", "Diseño", "xlCyanz"),
        ] {
            group = group.child(
                row()
                    .gap_3()
                    .py_2()
                    .when(initials == "JS", |s| {
                        s.border_t_1().border_color(tone(LINE)).pt_3()
                    })
                    .child(
                        row()
                            .size(px(32.))
                            .justify_center()
                            .rounded_full()
                            .bg(rgb(0x394e87))
                            .text_color(rgb(WHITE))
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(initials),
                    )
                    .child(
                        col()
                            .gap_1()
                            .flex_1()
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(name))
                            .child(caption(role)),
                    )
                    .child(
                        btn(cx, format!("@{user}"), false, move |_, cx| {
                            cx.open_url(&format!("https://github.com/{user}"))
                        })
                        .text_xs()
                        .child(icon('\u{e8a7}').text_size(px(13.))),
                    ),
            );
        }
        group
    }
    pub(super) fn settings(&self, width: Pixels, cx: &Context<Self>) -> Div {
        let tab = self.settings_tab;
        let mut tabs = row()
            .flex_wrap()
            .gap_0()
            .flex_none()
            .border_b_1()
            .border_color(tone(LINE));
        for (i, name) in [
            "General",
            "Biblioteca",
            "Versículos",
            "Proyección",
            "Atajos",
            "Acerca de",
        ]
        .into_iter()
        .enumerate()
        {
            let active = tab == i;
            tabs = tabs.child(
                div()
                    .id(("config-tab", i))
                    .px(px(if width < px(820.) { 9. } else { 15. }))
                    .py_3()
                    .cursor_pointer()
                    .whitespace_nowrap()
                    .border_b_2()
                    .border_color(tone(if active { BLUE } else { BG }))
                    .text_color(tone(if active { INK } else { MUTED }))
                    .when(active, |s| s.font_weight(FontWeight::SEMIBOLD))
                    .hover(|s| s.text_color(tone(INK)).bg(tone(HOVER)))
                    .on_click(cx.listener(move |d, _, _, cx| {
                        d.settings_tab = i;
                        d.status.clear();
                        cx.notify()
                    }))
                    .child(name),
            );
        }
        let mut pages = col()
            .gap_3()
            .id(("settings-body", tab))
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .pb_5();
        match tab{
            0=>pages=pages.child(self.general(cx)),
            1=>{
                let mut bibles=row().flex_wrap();
                for b in &self.bibles{bibles=bibles.child(caption(b.abbreviation.clone()).bg(tone(SOFT)).text_color(tone(BLUE)).px_2().py_1().rounded_md());}
                pages=pages.child(panel("Biblias",format!("{} traducciones disponibles. Elige un JSON de Lumen, XML Zefania, archivos USFM/SFM o un ZIP con libros USFM. Por ejemplo, selecciona rv1909.json o una carpeta con 01-GEN.usfm y 02-EXO.usfm.",self.bibles.len()))
                    .child(bibles).child(row().flex_wrap().child(primary(btn(cx,"Importar Biblias",true,|d,cx|d.import_sources(false,cx))))
                    .child(btn(cx,"Importar carpeta",false,|d,cx|d.import_sources(true,cx)))))
                    .child(panel("Himnario Adventista",format!("{} de {} himnos con video vinculado. Usa una carpeta con archivos MKV numerados, por ejemplo 001 Himno de apertura.mkv.",self.linked,self.songs.len()))
                    .child(row().flex_wrap().child(btn(cx,"Carpeta de videos",false,Self::select_folder))
                        .child(btn(cx,"Revisar colección",false,|d,cx|{d.section=8;d.check_songs(cx)}))));
            }
            2=>pages=pages.child(panel("Diseño de versículos","Arrastra el texto, la cita y el separador. Las reglas solo se ven en el editor.")
                .child(primary(btn(cx,"Abrir editor de versículos",true,Self::edit_style)).self_start()))
                .child(panel("Temas guardados",format!("Tienes {} temas. Usa Mis temas en el editor para guardar y recuperar diseños.",self.prefs.themes.len()))),
            3=>pages=pages.child(panel("Pantalla de salida","Elige dónde proyectar. Cambiar de pantalla cierra la salida activa.").child(self.displays(cx)).when(!*SIMULATION,|s|s.child(btn(cx,"Identificar pantallas",false,Self::identify).self_start())))
                .child(panel("Pantalla de bienvenida","Vista previa local. F6 muestra la bienvenida o vuelve al contenido.").child(div().w(px(352.)).h(px(198.)).flex_none().rounded_lg().overflow_hidden().child(self.welcome().frame(px(352.),px(198.))))
                    .child(row().flex_wrap().child(btn(cx,"Imagen completa",self.prefs.base_fit,|d,_|{d.prefs.base_fit=true;d.save()}))
                        .child(btn(cx,"Llenar pantalla",!self.prefs.base_fit,|d,_|{d.prefs.base_fit=false;d.save()})))
                    .child(row().flex_wrap().child(btn(cx,"Cambiar imagen",false,|d,cx|d.choose_image(true,cx)))
                        .child(btn(cx,"Usar original",false,|d,_|{d.prefs.base=None;d.save()}))
                        .child(primary(btn(cx,if self.cover==Some(true) {"Volver al contenido · F6"}else{"Proyectar bienvenida · F6"},true,|d,cx|d.curtain(true,cx)))))),
            4=>{
                for (name,keys) in [("Biblioteca",vec![("Deshacer en el editor o recuperar la última eliminación","Ctrl + Z"),("Buscar","Ctrl + L"),("Favorito","Ctrl + D"),("Añadir al programa","Ctrl + Intro"),("Ampliar pasaje","Mayús + clic"),("Editor de versículos","Ctrl + E")]),
                    ("Proyección",vec![("Proyectar","F5"),("Bienvenida","F6"),("Pantalla negra","F7"),("Detener","F8"),("Pausar o reanudar","Espacio")])]{
                    let mut group=card().flex_none().child(div().font_weight(FontWeight::SEMIBOLD).child(name));
                    for (label,key) in keys{
                        group=group.child(row().justify_between().child(label).child(caption(key).rounded_md().bg(tone(HOVER)).px_2().py_1()));
                    }
                    pages=pages.child(group);
                }
            }
            _=>pages=pages.child(self.updates_panel(cx)).child(self.diagnostics(cx)).child(self.credits(cx)).child(
                col().flex_none().gap_2().items_center().py_3()
                    .child(row().child(img(root().join("src-tauri/icons/128x128.png")).size(px(58.)))
                         .child(div().font_weight(FontWeight::BOLD).text_size(px(42.)).line_height(px(54.)).child("Lumen")))
                    .child(caption(concat!("Versión ",env!("CARGO_PKG_VERSION")," · La Palabra que ilumina, la alabanza que inspira.")))
            )
        }
        let inset = if width < px(840.) { 24. } else { 54. };
        col().h_full().flex_1().min_w_0().items_center().child(
            col()
                .w((width - px(inset * 2.)).min(px(940.)))
                .h_full()
                .pt_3()
                .gap_4()
                .child(tabs)
                .child(pages),
        )
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn zoom_settings_cover_keyboard_steps() {
        assert_eq!(
            (-2..=3).map(super::zoom_index).collect::<Vec<_>>(),
            [0, 0, 1, 1, 2, 2]
        );
    }
}
