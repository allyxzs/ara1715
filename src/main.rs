use ara1715::grafico::grafico_svg;
use ara1715::nucleo::{build, clock, demo_input, parse_input, Report, ROUND_REST};
use ara1715::web::serve;
use std::process::ExitCode;

fn print_report(r: &Report) {
    for (i, s) in r.stations.iter().enumerate() {
        println!("station {} {:<16} {:<7} work {}s rest {}s", i + 1, s.exercise, s.pattern, s.work, s.rest);
    }
    println!("{} rounds | total {} | work {} | work:rest {:.1}:1 | density {:.0}% | est. {:.0} kcal",
        r.rounds, clock(r.total_sec), clock(r.work_total), r.ratio, r.density * 100.0, r.kcal);
    println!("round rest {}s | balance {:.0}/100 | patterns {}/5 | recommendation: {}",
        ROUND_REST, r.balance, r.patterns_covered, r.recommendation);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => { println!("ara1715 1.0.0"); ExitCode::SUCCESS }
        Some("demo") => { print_report(&build(demo_input())); ExitCode::SUCCESS }
        Some("build") => {
            let Some(path) = args.get(1) else { eprintln!("usage: ara1715 build <file.json>"); return ExitCode::FAILURE; };
            match std::fs::read_to_string(path) {
                Ok(text) => { print_report(&build(parse_input(&text))); ExitCode::SUCCESS }
                Err(e) => { eprintln!("cannot read {}: {}", path, e); ExitCode::FAILURE }
            }
        }
        Some("grafico") => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(path) => match std::fs::write(path, &svg) {
                    Ok(()) => { println!("wrote {}", path); ExitCode::SUCCESS }
                    Err(e) => { eprintln!("{}", e); ExitCode::FAILURE }
                },
                None => { print!("{}", svg); ExitCode::SUCCESS }
            }
        }
        Some("serve") => match serve() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{}", e); ExitCode::FAILURE } },
        _ => { eprintln!("usage: ara1715 <demo|build <file.json>|grafico [out.svg]|serve|--version>"); ExitCode::FAILURE }
    }
}
