//! CLI баланс-харнесс: гоняет детерминированного бота через N забегов.
//!
//! ```text
//! cargo run --release --bin balance -- --runs 100 --difficulty normal --seed 1
//! cargo run --release --bin balance -- --runs 50 --character oracle --difficulty nightmare --json
//! ```
//!
//! Только `arena::` — ни окна, ни macroquad.

use arena::balance::{parse_args, render_json, render_table, run_batch, Command, USAGE};
use arena::meta::MetaProgress;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(Command::Help) => println!("{USAGE}"),
        Ok(Command::Run(options)) => {
            // Чистый профиль без постоянных улучшений: измеряем «базовый» баланс.
            let meta = MetaProgress::default();
            let report = run_batch(
                options.runs,
                options.seed,
                options.character,
                options.difficulty,
                &meta,
            );
            let text = if options.json {
                render_json(&report, options.character, options.difficulty, options.seed)
            } else {
                render_table(&report, options.character, options.difficulty, options.seed)
            };
            println!("{text}");
        }
        Err(message) => {
            eprintln!("error: {message}\n\n{USAGE}");
            std::process::exit(2);
        }
    }
}
