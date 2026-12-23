use gpui::*;

struct VortexPlayer;

impl Render for VortexPlayer {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x101218))
            .text_color(rgb(0xe8eaf0))
            .child(
                div()
                    .px_8()
                    .py_6()
                    .text_2xl()
                    .font_semibold()
                    .child("VORTEX PLAYER"),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .text_lg()
                            .child("Drop a media file here to begin"),
                    ),
            )
            .child(
                div()
                    .px_8()
                    .py_4()
                    .bg(rgb(0x1b202b))
                    .child("No media loaded"),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Centered(Bounds::整(
                    point(px(0.), px(0.)),
                    size(px(1100.), px(700.)),
                ))),
                ..Default::default()
            },
            |_window, cx| cx.new(|_| VortexPlayer),
        )
        .expect("failed to open Vortex Player window");
    });
}
