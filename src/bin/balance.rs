//! CLI баланс-харнесс: гоняет детерминированного бота через N забегов.
//!
//! ```text
//! cargo run --release --bin balance -- --runs 100 --difficulty normal --seed 1
//! cargo run --release --bin balance -- --runs 50 --character oracle --difficulty nightmare --json
//! ```
//!
//! Только `arena::` — ни окна, ни macroquad.

use arena::balance::{
    parse_args, render_json_with_policy, render_table_with_policy, run_batch_with_policy, Command,
    USAGE,
};
use arena::meta::MetaProgress;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(Command::Help) => println!("{USAGE}"),
        Ok(Command::Run(options)) => {
            // Чистый профиль без постоянных улучшений: измеряем «базовый» баланс.
            let meta = MetaProgress::default();
            let report = run_batch_with_policy(
                options.runs,
                options.seed,
                options.character,
                options.difficulty,
                &meta,
                options.policy,
            );
            let text = if options.json {
                render_json_with_policy(
                    &report,
                    options.character,
                    options.difficulty,
                    options.seed,
                    options.policy,
                )
            } else {
                render_table_with_policy(
                    &report,
                    options.character,
                    options.difficulty,
                    options.seed,
                    options.policy,
                )
            };
            println!("{text}");
        }
        Err(message) => {
            eprintln!("error: {message}\n\n{USAGE}");
            std::process::exit(2);
        }
    }
}
