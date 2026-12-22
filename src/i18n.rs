use crate::game::PlacementError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    De,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    Overlap,
    Placement(PlacementError),
    CannotGenerate(usize),
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::De => "de",
            Lang::En => "en",
        }
    }

    pub fn texts(self) -> Texts {
        match self {
            Lang::De => Texts {
                tagline: "Japanisches Logikrätsel, gebaut mit Rust und WebAssembly.",
                size_label: "Größe",
                new_puzzle: "Neues Puzzle",
                reset: "Reset",
                solved: "Gelöst",
                rules_heading: "Regeln",
                rules: [
                    "Jedes Rechteck enthält genau eine Zahl.",
                    "Die Fläche des Rechtecks entspricht dieser Zahl.",
                    "Rechtecke überlappen nicht und decken das ganze Brett ab.",
                ],
            },
            Lang::En => Texts {
                tagline: "Japanese logic puzzle, built with Rust and WebAssembly.",
                size_label: "Size",
                new_puzzle: "New puzzle",
                reset: "Reset",
                solved: "Solved",
                rules_heading: "Rules",
                rules: [
                    "Each rectangle contains exactly one number.",
                    "The area of the rectangle equals that number.",
                    "Rectangles do not overlap and cover the entire board.",
                ],
            },
        }
    }

    pub fn message(self, message: Message) -> String {
        use PlacementError::*;
        match (self, message) {
            (Lang::De, Message::Overlap) => "Überlappt mit einem bereits platzierten Rechteck.".into(),
            (Lang::En, Message::Overlap) => "Overlaps an existing rectangle.".into(),
            (Lang::De, Message::Placement(OutOfBounds)) => "Rechteck verlässt das Spielfeld.".into(),
            (Lang::En, Message::Placement(OutOfBounds)) => "Rectangle leaves the board.".into(),
            (Lang::De, Message::Placement(NoClue)) => "Rechteck enthält keine Zahl.".into(),
            (Lang::En, Message::Placement(NoClue)) => "Rectangle contains no number.".into(),
            (Lang::De, Message::Placement(MultipleClues)) => "Rechteck enthält mehr als eine Zahl.".into(),
            (Lang::En, Message::Placement(MultipleClues)) => "Rectangle contains more than one number.".into(),
            (Lang::De, Message::Placement(AreaMismatch { .. })) => "Falsche Größe.".into(),
            (Lang::En, Message::Placement(AreaMismatch { .. })) => "Wrong size.".into(),
            (Lang::De, Message::CannotGenerate(size)) => format!(
                "Konnte kein {size}\u{00d7}{size}-Puzzle generieren. Bitte erneut versuchen oder eine andere Größe wählen."
            ),
            (Lang::En, Message::CannotGenerate(size)) => format!(
                "Could not generate a {size}\u{00d7}{size} puzzle. Please try again or pick a different size."
            ),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Texts {
    pub tagline: &'static str,
    pub size_label: &'static str,
    pub new_puzzle: &'static str,
    pub reset: &'static str,
    pub solved: &'static str,
    pub rules_heading: &'static str,
    pub rules: [&'static str; 3],
}
