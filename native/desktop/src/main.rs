//! Iago Academy — native desktop entry point.

use eframe::egui;
use iago_desktop::VERSION;
use iago_desktop::app::IagoApp;

const USAGE: &str = "\
Iago Academy — Reversi, refined.

Usage: iago-academy [OPTION]

Options:
  -h, --help       show this message and exit
  -V, --version    show the version and exit

The game runs offline. It keeps one autosave file in the user data directory
and never opens a network connection.";

fn main() -> eframe::Result {
    let mut arguments = std::env::args().skip(1);
    match arguments.next().as_deref() {
        None => run(),
        Some("-h" | "--help") => {
            println!("{USAGE}");
            Ok(())
        }
        Some("-V" | "--version") => {
            println!("Iago Academy {VERSION}");
            Ok(())
        }
        Some(other) => {
            eprintln!("iago-academy: unknown option {other:?}\n");
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
    }
}

fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(format!("Iago Academy {VERSION}"))
            .with_inner_size([1_020.0, 780.0])
            .with_min_inner_size([520.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Iago Academy",
        options,
        Box::new(|cc| Ok(Box::new(IagoApp::new(cc)))),
    )
}
