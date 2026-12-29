# Plus 9k

## What it does

This action automatically replies to `+1` comments to let the user know that a more helpful way is to either react with an emoji to an existing post or to provide more context.

## How it looks like

![Example comment](/docs/img/example-comment.png "Plus9k in action")

## Usage

Run the action on newly created issue and pull request comments:

```yaml
name: Plus9k

on:
  issue_comment:
    types: [created]

permissions:
  issues: write

jobs:
  plus9k:
    runs-on: ubuntu-latest
    steps:
      - name: Run Plus 9k
        uses: dennissivia/plus9k.rs@v1.1.0
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
        with:
          message: "Please use a 👍 reaction instead of a +1 comment."
```

## Input

The action requires `GITHUB_TOKEN` with permission to post issue comments.
GitHub Actions supplies `GITHUB_EVENT_PATH`. Missing or unreadable events
and failed requests cause the step to fail.

### Message

The default message is:
```text
Thanks for supporting this discussion by sharing your opinion. ❤️
Did you know? Dedicated +1-comments can make it hard to follow the discussion.
Sharing your support via emoji reactions on comments avoids that problem and helps us get a complete picture of everybody's opinion.
Make sure to use a reaction next time to upvote an idea.
```

Set `with.message` to customize the reply. If it is empty or omitted,
Plus9k uses the legacy `MESSAGE` environment variable or the default above.

## Building and testing

Rustup selects the pinned Rust toolchain. Run `cargo test --locked` to check
comment matching and the GitHub request without posting a comment.

Build the action with `docker build -t plus9k:local .`. The final x86-64
Linux image uses `scratch` and contains the stripped, statically linked musl
binary and the CA bundle used by Rustls. To check it offline, run

```sh
docker run --rm --network none -v "$PWD/tests/fixtures:/data:ro" \
  -e GITHUB_EVENT_PATH=/data/comment.json -e GITHUB_TOKEN=test plus9k:local
```

## Publishing

Update the Cargo version, lockfile, image tag in `action.yml` and example
above together. Pushing a matching `vX.Y.Z` tag runs the checks and publishes
the tested image to `ghcr.io/dennissivia/plus9k` with the same tag.
Verify that an anonymous pull works before announcing the GitHub release.

## License

The scripts and documentation in this project are released under the [GPLv3](LICENSE)
