use std::path::PathBuf;

use gpui::{
    App, Application, Bounds, Context, IntoElement, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};
use heta_core::{
    ExecutionProfile, HetaState, PiRpcSpec, ProjectSummary, RunMode, discover_projects,
};

struct HetaWindow {
    state: HetaState,
    projects: Vec<ProjectSummary>,
    rpc_status: String,
}

impl HetaWindow {
    fn mode_button(&self, mode: RunMode, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.state.mode == mode;
        let label = mode.label();

        div()
            .id(label)
            .px_3()
            .py_1()
            .rounded_md()
            .cursor_pointer()
            .bg(if selected {
                rgb(0x2f6feb)
            } else {
                rgb(0x20242b)
            })
            .text_color(if selected {
                rgb(0xffffff)
            } else {
                rgb(0xaeb6c2)
            })
            .child(label)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.state.mode = mode;
                cx.notify();
            }))
    }

    fn worker_button(
        &self,
        id: &'static str,
        label: &'static str,
        delta: isize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(id)
            .w(px(28.0))
            .h(px(28.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded_md()
            .cursor_pointer()
            .bg(rgb(0x20242b))
            .text_color(rgb(0xd7dde5))
            .child(label)
            .on_click(cx.listener(move |this, _, _, cx| {
                if delta.is_negative() {
                    this.state.max_subagents = this.state.max_subagents.saturating_sub(1).max(1);
                } else {
                    this.state.max_subagents = this.state.max_subagents.saturating_add(1).min(128);
                }
                cx.notify();
            }))
    }
}

impl Render for HetaWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let projects_root = self.state.projects_root.display().to_string();
        let mode_label = self.state.mode.label();
        let execution_label = self.state.execution_profile.label();

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x0d1117))
            .text_color(rgb(0xd7dde5))
            .child(
                div()
                    .h(px(48.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_4()
                    .border_b_1()
                    .border_color(rgb(0x252b34))
                    .bg(rgb(0x11161d))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(div().text_xl().child("ͱ"))
                            .child(div().child("Heta"))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(0x7d8998))
                                    .child("native agent workstation"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .px_2()
                                    .py_1()
                                    .rounded_md()
                                    .bg(rgb(0x2a2114))
                                    .text_color(rgb(0xe3b341))
                                    .child(execution_label),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(0x7d8998))
                                    .child(format!("Mode: {mode_label}")),
                            ),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .min_h_0()
                    .child(
                        div()
                            .w(px(250.0))
                            .flex()
                            .flex_col()
                            .border_r_1()
                            .border_color(rgb(0x252b34))
                            .bg(rgb(0x0f141a))
                            .child(
                                div()
                                    .p_3()
                                    .border_b_1()
                                    .border_color(rgb(0x252b34))
                                    .child(div().child("Projects"))
                                    .child(
                                        div()
                                            .mt_1()
                                            .text_sm()
                                            .text_color(rgb(0x687483))
                                            .child(projects_root),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .overflow_hidden()
                                    .p_2()
                                    .children(self.projects.iter().map(|project| {
                                        let name = project.name.clone();
                                        let path = project.path.display().to_string();
                                        div()
                                            .mb_1()
                                            .p_2()
                                            .rounded_md()
                                            .bg(rgb(0x161b22))
                                            .child(name)
                                            .child(
                                                div()
                                                    .mt_1()
                                                    .text_sm()
                                                    .text_color(rgb(0x687483))
                                                    .child(path),
                                            )
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .child(
                                div()
                                    .h(px(44.0))
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .px_3()
                                    .border_b_1()
                                    .border_color(rgb(0x252b34))
                                    .child(self.mode_button(RunMode::Ask, cx))
                                    .child(self.mode_button(RunMode::Work, cx))
                                    .child(self.mode_button(RunMode::Squad, cx)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .p_4()
                                    .gap_3()
                                    .child(
                                        div()
                                            .flex_1()
                                            .rounded_md()
                                            .border_1()
                                            .border_color(rgb(0x252b34))
                                            .bg(rgb(0x0b0f14))
                                            .p_4()
                                            .child(
                                                div()
                                                    .text_color(rgb(0x7d8998))
                                                    .child("Editor / diff / browser surface"),
                                            )
                                            .child(
                                                div()
                                                    .mt_3()
                                                    .child("GPUI shell is active. LSP, terminal, browser and Git surfaces attach here."),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .h(px(132.0))
                                            .rounded_md()
                                            .border_1()
                                            .border_color(rgb(0x252b34))
                                            .bg(rgb(0x11161d))
                                            .p_3()
                                            .child(
                                                div()
                                                    .text_color(rgb(0x7d8998))
                                                    .child("Agent input"),
                                            )
                                            .child(
                                                div()
                                                    .mt_2()
                                                    .p_3()
                                                    .rounded_md()
                                                    .bg(rgb(0x0b0f14))
                                                    .text_color(rgb(0x687483))
                                                    .child("Describe a goal. Heta will observe, act, verify, and continue until done."),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .w(px(285.0))
                            .flex()
                            .flex_col()
                            .border_l_1()
                            .border_color(rgb(0x252b34))
                            .bg(rgb(0x0f141a))
                            .p_3()
                            .gap_3()
                            .child(
                                div()
                                    .child("Runtime")
                                    .child(
                                        div()
                                            .mt_2()
                                            .p_2()
                                            .rounded_md()
                                            .bg(rgb(0x161b22))
                                            .text_sm()
                                            .child(self.rpc_status.clone()),
                                    ),
                            )
                            .child(
                                div()
                                    .child("Squad")
                                    .child(
                                        div()
                                            .mt_2()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .child("Max subagents")
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .child(self.worker_button(
                                                        "workers-minus",
                                                        "−",
                                                        -1,
                                                        cx,
                                                    ))
                                                    .child(format!("{}", self.state.max_subagents))
                                                    .child(self.worker_button(
                                                        "workers-plus",
                                                        "+",
                                                        1,
                                                        cx,
                                                    )),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .child("Execution")
                                    .child(
                                        div()
                                            .mt_2()
                                            .p_2()
                                            .rounded_md()
                                            .bg(rgb(0x161b22))
                                            .text_sm()
                                            .child("Action journal and capability controls will live here."),
                                    ),
                            ),
                    ),
            );
    }
}

fn initial_state() -> (HetaState, Vec<ProjectSummary>, String) {
    let state = match HetaState::from_environment() {
        Ok(state) => state,
        Err(error) => {
            eprintln!("failed to resolve Heta project root: {error}");
            HetaState {
                mode: RunMode::Work,
                execution_profile: ExecutionProfile::FullAccess,
                projects_root: PathBuf::from("."),
                max_subagents: 8,
            }
        }
    };

    let projects = match discover_projects(&state.projects_root) {
        Ok(projects) => projects,
        Err(error) => {
            eprintln!("failed to discover projects: {error}");
            Vec::new()
        }
    };

    let repo_root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let rpc = PiRpcSpec::new(repo_root, state.projects_root.clone());
    let rpc_status = match rpc.validate() {
        Ok(()) => "Pi RPC ready (tsx + coding-agent source detected)".to_string(),
        Err(error) => format!("Pi RPC not ready: {error}"),
    };

    (state, projects, rpc_status)
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1440.0), px(900.0)), cx);
        let (state, projects, rpc_status) = initial_state();

        let result = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| HetaWindow {
                    state,
                    projects,
                    rpc_status,
                })
            },
        );

        if let Err(error) = result {
            eprintln!("failed to open Heta window: {error}");
            cx.quit();
            return;
        }

        cx.activate(true);
    });
}
