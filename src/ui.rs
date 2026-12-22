use leptos::prelude::*;

use crate::game::{Coord, Puzzle, Rect};
use crate::i18n::Message;

const PIECE_TONES: usize = 5;

#[component]
pub fn Board(
    puzzle: RwSignal<Puzzle>,
    placed: RwSignal<Vec<Rect>>,
    drag_start: RwSignal<Option<Coord>>,
    drag_end: RwSignal<Option<Coord>>,
    message: RwSignal<Option<Message>>,
) -> impl IntoView {
    let pending_rect = move || match (drag_start.get(), drag_end.get()) {
        (Some(s), Some(e)) => Some(Rect::new(s.0, s.1, e.0, e.1)),
        _ => None,
    };

    let commit_drag = move || {
        let Some(rect) = pending_rect() else {
            return;
        };
        placed.update(|ps| {
            let clicked_piece = if rect.area() == 1 {
                ps.iter().position(|p| p.contains(rect.center()))
            } else {
                None
            };
            match clicked_piece {
                Some(idx) => {
                    ps.remove(idx);
                }
                None => {
                    ps.retain(|p| !p.overlaps(&rect));
                    ps.push(rect);
                }
            }
        });
        drag_start.set(None);
        drag_end.set(None);
    };

    let cancel_drag = move || {
        drag_start.set(None);
        drag_end.set(None);
    };

    let board_ref = NodeRef::<leptos::html::Div>::new();

    let cell_at = move |client_x: f64, client_y: f64| -> Option<Coord> {
        let board = board_ref.get_untracked()?;
        let (rows, cols) = puzzle.with_untracked(|p| (p.rows, p.cols));
        let inner_width = f64::from(board.client_width());
        let inner_height = f64::from(board.client_height());
        if rows == 0 || cols == 0 || inner_width <= 0.0 || inner_height <= 0.0 {
            return None;
        }
        let bounds = board.get_bounding_client_rect();
        let x = client_x - bounds.left() - f64::from(board.client_left());
        let y = client_y - bounds.top() - f64::from(board.client_top());
        let index_within = |offset: f64, extent: f64, count: usize| {
            let index = (offset / extent * count as f64).floor();
            index.clamp(0.0, (count - 1) as f64) as usize
        };
        Some((index_within(y, inner_height, rows), index_within(x, inner_width, cols)))
    };

    let start_drag = move |coord: Coord| {
        drag_start.set(Some(coord));
        drag_end.set(Some(coord));
        message.set(None);
    };

    let extend_drag = move |coord: Coord| {
        if drag_start.get_untracked().is_some() && drag_end.get_untracked() != Some(coord) {
            drag_end.set(Some(coord));
        }
    };

    let board_style = move || {
        puzzle.with(|p| {
            let cell_size_px = match p.rows.max(p.cols) {
                0..=5 => 72,
                6..=10 => 52,
                11..=20 => 30,
                21..=30 => 22,
                _ => 17,
            };
            format!(
                "--cell-size: min(calc({cell}px * var(--zoom)), calc((100cqi - 16px) / {c})); \
                 grid-template-columns: repeat({c}, var(--cell-size)); \
                 grid-template-rows: repeat({r}, var(--cell-size));",
                cell = cell_size_px,
                c = p.cols,
                r = p.rows,
            )
        })
    };

    view! {
        <div
            class="board"
            style=board_style
            node_ref=board_ref
            on:pointerdown=move |ev: leptos::ev::PointerEvent| {
                if !ev.is_primary() {
                    return;
                }
                let Some(coord) = cell_at(f64::from(ev.client_x()), f64::from(ev.client_y())) else {
                    return;
                };
                ev.prevent_default();
                start_drag(coord);
                if let Some(board) = board_ref.get_untracked() {
                    let _ = board.set_pointer_capture(ev.pointer_id());
                }
            }
            on:pointermove=move |ev: leptos::ev::PointerEvent| {
                if let Some(coord) = cell_at(f64::from(ev.client_x()), f64::from(ev.client_y())) {
                    extend_drag(coord);
                }
            }
            on:pointerup=move |_| commit_drag()
            on:pointercancel=move |_| cancel_drag()
        >
            {move || {
                let p = puzzle.get();
                let rows = p.rows;
                let cols = p.cols;
                let clues = p.clues;

                (0..rows)
                    .flat_map(|r| {
                        let clues = clues.clone();
                        (0..cols).map(move |c| {
                            let coord = (r, c);
                            let value = clues.iter().find(|cl| cl.at == coord).map(|cl| cl.value);

                            let is_placed =
                                move || placed.with(|ps| ps.iter().any(|rect| rect.contains(coord)));
                            let pending = move || pending_rect().filter(|rect| rect.contains(coord));

                            let content = move || match pending() {
                                Some(rect) if rect.center() == coord => {
                                    format!("{}:{}", rect.height(), rect.width())
                                }
                                _ => value.map(|v| v.to_string()).unwrap_or_default(),
                            };

                            view! {
                                <div
                                    class="cell"
                                    style=format!("grid-area: {} / {};", r + 1, c + 1)
                                    class:placed=is_placed
                                    class:pending=move || pending().is_some()
                                    class:pending-center=move || {
                                        pending().is_some_and(|rect| rect.center() == coord)
                                    }
                                >
                                    {content}
                                </div>
                            }
                        })
                    })
                    .collect_view()
            }}
            {move || {
                placed
                    .get()
                    .into_iter()
                    .enumerate()
                    .map(|(idx, rect)| {
                        let area = format!(
                            "grid-area: {} / {} / {} / {};",
                            rect.row_start + 1,
                            rect.col_start + 1,
                            rect.row_end + 2,
                            rect.col_end + 2,
                        );
                        let invalid = puzzle.with(|p| p.validate_placement(&rect).is_err());
                        view! {
                            <div
                                class=format!("piece tone-{}", idx % PIECE_TONES)
                                class:invalid=invalid
                                style=area
                            ></div>
                        }
                    })
                    .collect_view()
            }}
        </div>
    }
}
