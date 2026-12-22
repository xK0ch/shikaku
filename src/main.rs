mod game;
mod generator;
mod i18n;
mod solver;
mod ui;

use leptos::prelude::*;

use crate::game::{Coord, Puzzle};
use crate::generator::{AreaLimits, generate};
use crate::i18n::{Lang, Message};
use crate::ui::Board;

const SIZE_OPTIONS: &[usize] = &[5, 10, 20, 30, 40];
const DEFAULT_SIZE: usize = 5;
const ZOOM_LEVELS: &[u32] = &[100, 125, 150];

fn generator_params(size: usize) -> (AreaLimits, usize) {
    match size {
        0..=5 => (AreaLimits { min: 2, max: 8 }, 10000),
        6..=10 => (AreaLimits { min: 3, max: 15 }, 20000),
        11..=20 => (AreaLimits { min: 5, max: 18 }, 30000),
        21..=30 => (AreaLimits { min: 7, max: 20 }, 40000),
        _ => (AreaLimits { min: 9, max: 24 }, 50000),
    }
}

fn try_fresh_puzzle(size: usize) -> Option<Puzzle> {
    let (limits, attempts) = generator_params(size);
    generate(size, size, limits, attempts, &mut rand::rng())
}

fn fresh_puzzle(size: usize) -> Puzzle {
    try_fresh_puzzle(size).unwrap_or_else(Puzzle::fallback)
}

#[component]
fn App() -> impl IntoView {
    let lang = RwSignal::new(Lang::De);

    let current_size = RwSignal::new(DEFAULT_SIZE);
    let puzzle = RwSignal::new(fresh_puzzle(DEFAULT_SIZE));
    let placed = RwSignal::new(puzzle.with_untracked(Puzzle::single_cell_pieces));
    let drag_start = RwSignal::<Option<Coord>>::new(None);
    let drag_end = RwSignal::<Option<Coord>>::new(None);
    let message = RwSignal::<Option<Message>>::new(None);

    let zoom = RwSignal::new(ZOOM_LEVELS[0]);

    let solved = move || {
        puzzle.with(|p| {
            placed.with(|ps| {
                !p.clues.is_empty()
                    && ps.len() == p.clues.len()
                    && ps.iter().all(|rect| p.validate_placement(rect).is_ok())
            })
        })
    };

    let solved_dialog = NodeRef::<leptos::html::Dialog>::new();
    Effect::new(move |was_solved: Option<bool>| {
        let is_solved = solved();
        if let Some(dialog) = solved_dialog.get() {
            if is_solved && was_solved == Some(false) {
                let _ = dialog.show_modal();
            } else if !is_solved {
                dialog.close();
            }
        }
        is_solved
    });

    let reset_state = move || {
        placed.set(puzzle.with_untracked(Puzzle::single_cell_pieces));
        drag_start.set(None);
        drag_end.set(None);
        message.set(None);
    };

    let load_puzzle = move |size: usize| {
        match try_fresh_puzzle(size) {
            Some(p) => {
                puzzle.set(p);
                reset_state();
            }
            None => message.set(Some(Message::CannotGenerate(size))),
        }
    };

    let new_puzzle = move |_| {
        load_puzzle(current_size.get());
    };

    let reset = move |_| {
        reset_state();
    };

    let on_size_change = move |ev| {
        let Ok(size) = event_target_value(&ev).parse::<usize>() else { return };
        if size == current_size.get() {
            return;
        }
        current_size.set(size);
        load_puzzle(size);
    };

    let t = move || lang.get().texts();

    view! {
        <main
            lang=move || lang.get().code()
            style=move || format!("--zoom: {}", f64::from(zoom.get()) / 100.0)
        >
            <header class="topbar">
                <div class="brand">
                    <h1>"Shikaku"</h1>
                    <p class="tagline">{move || t().tagline}</p>
                </div>
                <div class="segmented" role="group" aria-label="Language">
                    {[Lang::De, Lang::En].into_iter().map(|l| {
                        view! {
                            <button
                                type="button"
                                class:active=move || lang.get() == l
                                aria-pressed=move || (lang.get() == l).to_string()
                                on:click=move |_| lang.set(l)
                            >
                                {l.code().to_uppercase()}
                            </button>
                        }
                    }).collect_view()}
                </div>
            </header>

            <div class="play">
                <div class="toolbar">
                    <label class="size-picker">
                        <span>{move || t().size_label}</span>
                        <select on:change=on_size_change>
                            {SIZE_OPTIONS.iter().map(|&s| {
                                view! {
                                    <option
                                        value=s.to_string()
                                        selected=move || current_size.get() == s
                                    >
                                        {format!("{s} \u{00d7} {s}")}
                                    </option>
                                }
                            }).collect_view()}
                        </select>
                    </label>
                    <div class="actions">
                        <button type="button" class="btn btn-primary" on:click=new_puzzle>
                            {move || t().new_puzzle}
                        </button>
                        <button type="button" class="btn" on:click=reset>{move || t().reset}</button>
                    </div>
                </div>

                <div class="board-stage">
                    <Board
                        puzzle=puzzle
                        placed=placed
                        drag_start=drag_start
                        drag_end=drag_end
                        message=message
                    />
                    <div class="segmented zoom-picker" role="group" aria-label="Zoom">
                        {ZOOM_LEVELS.iter().map(|&level| {
                            view! {
                                <button
                                    type="button"
                                    class:active=move || zoom.get() == level
                                    aria-pressed=move || (zoom.get() == level).to_string()
                                    on:click=move |_| zoom.set(level)
                                >
                                    {format!("{level}%")}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>

                <div class="status" role="status">
                    {move || {
                        if solved() {
                            Some(view! { <p class="success">{t().solved}</p> }.into_any())
                        } else {
                            message.get().map(|m| {
                                view! { <p class="error">{lang.get().message(m)}</p> }.into_any()
                            })
                        }
                    }}
                </div>

                <section class="rules">
                    <h2>{move || t().rules_heading}</h2>
                    <ol>
                        {move || t().rules.map(|rule| view! { <li>{rule}</li> }).into_iter().collect_view()}
                    </ol>
                </section>
            </div>

            <dialog class="solved-dialog" node_ref=solved_dialog aria-labelledby="solved-heading">
                <h2 id="solved-heading">{move || t().solved_heading}</h2>
                <p>{move || t().solved_body}</p>
                <form method="dialog" class="actions">
                    <button class="btn btn-primary" on:click=new_puzzle>{move || t().new_puzzle}</button>
                    <button class="btn">{move || t().close}</button>
                </form>
            </dialog>
        </main>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
