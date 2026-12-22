#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    De,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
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
                solved_heading: "Rätsel gelöst",
                solved_body: "Alle Rechtecke sitzen richtig.",
                close: "Schließen",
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
                solved_heading: "Puzzle solved",
                solved_body: "Every rectangle is in place.",
                close: "Close",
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
        match (self, message) {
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
    pub solved_heading: &'static str,
    pub solved_body: &'static str,
    pub close: &'static str,
    pub rules_heading: &'static str,
    pub rules: [&'static str; 3],
}
