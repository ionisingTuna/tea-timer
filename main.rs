use std::{
    env,
    io::{self, Write},
    process::ExitCode,
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, PartialEq, Eq)]
struct Tea {
    name: &'static str,
    seconds: u64,
}

const TEAS: [Tea; 5] = [
    Tea {
        name: "black",
        seconds: 300,
    },
    Tea {
        name: "green",
        seconds: 120,
    },
    Tea {
        name: "white",
        seconds: 180,
    },
    Tea {
        name: "oolong",
        seconds: 180,
    },
    Tea {
        name: "herbal",
        seconds: 300,
    },
];
const MAX_SECONDS: u64 = 86_400;
const HELP: &str = "Tea Timer\n\nUsage: tea-timer <tea> [--seconds N]\n       tea-timer --list\n\nAdd hot water to the tea, then start the timer.\nUse --seconds N to override the preset (1 to 86400 seconds).\nPress Ctrl+C to stop.";

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Help,
    List,
    Start { tea: &'static Tea, seconds: u64 },
}

fn parse(args: &[String]) -> Result<Command, &'static str> {
    match args {
        [] => Ok(Command::Help),
        [arg] if arg == "--help" || arg == "-h" => Ok(Command::Help),
        [arg] if arg == "--list" => Ok(Command::List),
        [name, rest @ ..] => {
            let tea = TEAS
                .iter()
                .find(|tea| tea.name.eq_ignore_ascii_case(name))
                .ok_or("Unknown tea. Use --list to see the presets.")?;
            let seconds = match rest {
                [] => tea.seconds,
                [flag, value] if flag == "--seconds" => value
                    .parse::<u64>()
                    .ok()
                    .filter(|n| (1..=MAX_SECONDS).contains(n))
                    .ok_or("--seconds must be a whole number from 1 to 86400.")?,
                _ => return Err("Expected <tea> [--seconds N]. Use --help for usage."),
            };
            Ok(Command::Start { tea, seconds })
        }
    }
}

fn clock(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

fn countdown(mut out: impl Write, tea: &Tea, seconds: u64) -> io::Result<()> {
    writeln!(out, "Steeping {} tea for {}.", tea.name, clock(seconds))?;
    let deadline = Instant::now() + Duration::from_secs(seconds);
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        let displayed = remaining.as_secs() + u64::from(remaining.subsec_nanos() != 0);
        write!(out, "\r{} remaining", clock(displayed))?;
        out.flush()?;
        if remaining.is_zero() {
            return writeln!(out, "\nTea is ready! Remove the leaves or tea bag.\x07");
        }
        let next_tick = remaining.subsec_nanos();
        thread::sleep(if next_tick == 0 {
            Duration::from_secs(1)
        } else {
            Duration::from_nanos(u64::from(next_tick))
        });
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let result = match parse(&args) {
        Ok(Command::Help) => writeln!(io::stdout(), "{HELP}"),
        Ok(Command::List) => {
            let mut out = io::stdout().lock();
            TEAS.iter()
                .try_for_each(|tea| writeln!(out, "{:<7} {}", tea.name, clock(tea.seconds)))
        }
        Ok(Command::Start { tea, seconds }) => countdown(io::stdout().lock(), tea, seconds),
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("tea-timer: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(args: &[&str]) -> Result<Command, &'static str> {
        parse(&args.iter().map(|arg| arg.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn lists_presets_and_shows_help() {
        assert_eq!(command(&[]), Ok(Command::Help));
        assert_eq!(command(&["-h"]), Ok(Command::Help));
        assert_eq!(command(&["--list"]), Ok(Command::List));
        for tea in &TEAS {
            assert_eq!(
                command(&[tea.name]),
                Ok(Command::Start {
                    tea,
                    seconds: tea.seconds
                })
            );
        }
    }

    #[test]
    fn accepts_case_insensitive_name_and_override() {
        assert_eq!(
            command(&["GREEN", "--seconds", "45"]),
            Ok(Command::Start {
                tea: &TEAS[1],
                seconds: 45
            })
        );
    }

    #[test]
    fn rejects_unknown_and_invalid_input() {
        for args in [
            &["earl-grey"][..],
            &["green", "--seconds"],
            &["green", "--other"],
            &["green", "--seconds", "0"],
            &["green", "--seconds", "-2"],
            &["green", "--seconds", "86401"],
            &["green", "--seconds", "1.5"],
        ] {
            assert!(command(args).is_err(), "accepted {args:?}");
        }
    }

    #[test]
    fn outputs_the_countdown_and_completion() {
        let mut output = Vec::new();
        let start = Instant::now();
        countdown(&mut output, &TEAS[1], 1).unwrap();
        assert!(start.elapsed() >= Duration::from_secs(1));
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("00:01 remaining"));
        assert!(output.contains("00:00 remaining\nTea is ready!"));
    }
}
