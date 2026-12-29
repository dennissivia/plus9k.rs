use std::env;
use std::process::ExitCode;

fn message(input: Option<String>, legacy: Option<String>) -> Option<String> {
    input.filter(|value| !value.is_empty()).or(legacy)
}

fn main() -> ExitCode {
    let Ok(path) = env::var("GITHUB_EVENT_PATH") else {
        eprintln!("GITHUB_EVENT_PATH is required");
        return ExitCode::FAILURE;
    };
    let Some(token) = env::var("GITHUB_TOKEN").ok().filter(|s| !s.is_empty()) else {
        eprintln!("GITHUB_TOKEN is required");
        return ExitCode::FAILURE;
    };
    let input = env::args()
        .nth(1)
        .or_else(|| env::var("INPUT_MESSAGE").ok());
    let message = message(input, env::var("MESSAGE").ok());

    match plus9k::run(token, path, message) {
        Some(result) => {
            println!("{result}");
            ExitCode::SUCCESS
        }
        None => ExitCode::FAILURE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_input_takes_priority() {
        let input = "Please use a reaction.\nThanks ❤️";
        assert_eq!(
            message(Some(input.into()), Some("old".into())).as_deref(),
            Some(input)
        );
    }

    #[test]
    fn empty_input_preserves_legacy_message() {
        assert_eq!(
            message(Some(String::new()), Some("old".into())).as_deref(),
            Some("old")
        );
    }
}
