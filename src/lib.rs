use reqwest::blocking::{Client, RequestBuilder};
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, USER_AGENT};
use serde::{Deserialize, Serialize};

const DEFAULT_MESSAGE: &str = r#"
Thanks for supporting this discussion by sharing your opinion. ❤️
Did you know? Dedicated +1-comments can make it hard to follow the discussion.
Sharing your support via emoji reactions on comments avoids that problem and helps us get a complete picture of everybody's opinion.
Make sure to use a reaction next time to upvote an idea."#;

#[derive(Serialize, Deserialize, Debug)]
struct Comment {
    body: String,
    id: usize,
}

#[derive(Serialize, Deserialize, Debug)]
struct Issue {
    id: usize,
    number: usize,
}

#[derive(Serialize, Deserialize, Debug)]
struct Repository {
    full_name: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct Payload {
    action: String,
    issue: Issue,
    repository: Repository,
    comment: Comment,
}

fn default_message() -> String {
    String::from(DEFAULT_MESSAGE)
}

/// struct representing the payload for creating comments
/// See https://developer.github.com/v3/issues/comments/#create-a-comment
#[derive(Serialize, Deserialize, Debug)]
struct CreateComment {
    body: String,
}

fn get_message(maybe_message: Option<String>) -> String {
    maybe_message
        .filter(|message| !message.is_empty())
        .unwrap_or_else(default_message)
}

fn read_payload(path: String) -> std::io::Result<String> {
    println!("opening event payload file: {}", path);
    std::fs::read_to_string(path)
}

fn is_plus_one(comment: &str) -> bool {
    comment.trim_end_matches('!') == "+1"
}

// TODO make API request to get recent comments and check for bot comments to de-noise
// Not a V1 feature
fn already_responded(_issue_number: usize) -> bool {
    false
}

fn should_reply(payload: &Payload) -> bool {
    is_plus_one(&payload.comment.body) || already_responded(payload.issue.id)
}

fn reply_request(token: &str, payload: &Payload, message: String) -> RequestBuilder {
    let url = format!(
        "https://api.github.com/repos/{}/issues/{}/comments",
        payload.repository.full_name, payload.issue.number
    );
    Client::new()
        .post(url)
        .header(USER_AGENT, "Plus9k GitHub Action")
        .header(CONTENT_TYPE, "application/vnd.github.antiope-preview+json")
        .header(AUTHORIZATION, format!("token {token}"))
        .json(&CreateComment { body: message })
}

pub fn run(token: String, path: String, maybe_message: Option<String>) -> Option<String> {
    let message = get_message(maybe_message);

    let contents = read_payload(path)
        .inspect_err(|err| eprintln!("Cannot read GitHub event: {err}"))
        .ok()?;
    let payload: Payload = serde_json::from_str(&contents)
        .inspect_err(|err| eprintln!("Invalid GitHub event: {err}"))
        .ok()?;

    if should_reply(&payload) {
        match reply_request(&token, &payload, message)
            .send()
            .and_then(|res| res.error_for_status())
        {
            Ok(_) => Some(String::from("Success")),
            Err(err) => {
                eprintln!("Request failed: {err}");
                None
            }
        }
    } else {
        Some(String::from("Comment seems legit."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn comment_event() -> Payload {
        serde_json::from_str(include_str!("../tests/fixtures/comment.json")).unwrap()
    }

    #[test]
    fn plus_one_is_detected() {
        assert!(is_plus_one("+1"));
    }

    #[test]
    fn plus_one_exclam_is_detected() {
        assert!(is_plus_one("+1!!"));
    }

    #[test]
    fn normal_comments_are_fine() {
        assert!(!is_plus_one("This is a great idea. I like it. Sweet!"));
    }

    #[test]
    fn only_exclamations_may_follow_plus_one() {
        for body in ["+10", "+1 more", "+1! ", "+1\n", " +1"] {
            assert!(!is_plus_one(body), "{body:?}");
        }
    }

    #[test]
    fn ordinary_event_skips_reply() {
        assert!(!should_reply(&comment_event()));
    }

    #[test]
    fn plus_one_builds_authenticated_comment() {
        let mut payload = comment_event();
        payload.comment.body = "+1".into();
        assert!(should_reply(&payload));
        let message = "Use a \"reaction\" instead ❤️";
        let request = reply_request("test-token", &payload, get_message(Some(message.into())))
            .build()
            .unwrap();

        assert_eq!(request.method(), reqwest::Method::POST);
        assert_eq!(
            request.url().as_str(),
            "https://api.github.com/repos/example/project/issues/42/comments"
        );
        assert_eq!(request.headers()[AUTHORIZATION], "token test-token");
        assert_eq!(request.headers()[USER_AGENT], "Plus9k GitHub Action");
        let body = request.body().unwrap().as_bytes().unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(body).unwrap(),
            serde_json::json!({"body": message})
        );
    }

    #[test]
    fn default_message_for_none() {
        assert_eq!(get_message(None), default_message());
    }

    #[test]
    fn default_message_for_empty_string() {
        assert_eq!(get_message(Some("".to_string())), default_message());
    }
}
