# Plus9k — A Rust GitHub Action in a 4.1 MB Docker image

Plus9k is a working example and a template for Rust actions that call the
GitHub API or another HTTP service. It does one small job. When someone
posts a standalone `+1` comment, it suggests using a 👍 reaction instead.

You're welcome to [use the public action](#use-plus9k) as it is. Its main
purpose is to show how a GitHub event becomes an authenticated HTTP request
and how to ship the whole action as **a single Rust binary**.

## Follow one comment through the code

The [sample event](tests/fixtures/plus-one.json) contains a `+1` comment on
issue 42. Trailing exclamation marks are fine too. A comment like
`+1, here's why` gets no reply.

1. **Pass an input to Rust.** [`action.yml`](action.yml) selects the prebuilt
   image and passes `with.message` as a command-line argument.
   [The entry point](src/bin/plus9k.rs) reads the token and event file path
   from the environment.
2. **Read the event.** In [`src/lib.rs`](src/lib.rs), Serde decodes the
   event JSON into Rust structs. Look at
   `is_plus_one` to see which comments match. You can test that decision
   without a token or a network connection.
3. **Build the request.** `reply_request` uses `reqwest` to create a JSON
   `POST` to `/repos/example/project/issues/42/comments`. The test calls
   `.build()` to inspect the URL, headers, and body without posting anything.
4. **Report the outcome.** For a match, `run` sends the request over HTTPS.
   The [CLI tests](tests/cli.rs) show how the exit code tells GitHub Actions
   whether the step succeeded, even when the binary has no work to do.

## Why the image is small

The [published v1.1.0 image](https://github.com/dennissivia/plus9k.rs/pkgs/container/plus9k)
is **4.1 MB uncompressed** on Linux x86-64.
The [Dockerfile](Dockerfile) builds a statically linked binary with musl.
The [Cargo release profile](Cargo.toml) optimizes for size, enables thin
link-time optimization, and strips symbols. The final stage starts from
`scratch` and copies only the binary and the CA certificates Rustls uses to
verify HTTPS connections. The runner can pull the image and start the
binary without installing Rust or compiling the action.

## Try it locally

From the repository root, run the tests and build the image. Rustup selects
the [pinned toolchain](rust-toolchain.toml).

```sh
cargo test --locked
docker build -t plus9k:local .
```

Run the container offline with a sample event and a dummy token.

```sh
docker run --rm --network none -v "$PWD/tests/fixtures:/data:ro" \
  -e GITHUB_EVENT_PATH=/data/comment.json -e GITHUB_TOKEN=test plus9k:local
```

The last line should read `Comment seems legit.` Now change the filename
to `plus-one.json` and keep `--network none`. This time the comment matches,
so the action tries to reply and exits with status 1. Both runs stay offline.

## Adapt it to your own action

For a first exercise, replace the `+1` rule with a `/help` command that
replies with a link to your project's documentation. Change the matching
test first, then the rule and the reply text. The event format, API endpoint,
and Docker build can stay the same.

For a different task, such as adding a label or notifying a service when
an issue opens, change the workflow trigger, event fixture, Rust structs,
and request together. Give the workflow only the permissions it needs.
For an external service, use a separate credential. Send `GITHUB_TOKEN`
only to the GitHub API.

**When copying the project**, update the action name and image in
[`action.yml`](action.yml). Until you change the image reference, your
action will still run the published Plus9k binary. You can use
`image: Dockerfile` while developing. Before publishing your own image,
also replace the repository guard, registry path, and version checks in
[the CI workflow](.github/workflows/github-ci.yml).

## Use Plus9k

Run the public action on newly created issue and pull request comments.
It replies to each matching comment, so consider whether a reminder will
help your community before enabling it on a busy repository.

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
      - name: Run Plus9k
        uses: dennissivia/plus9k.rs@v1.1.0
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
        with:
          message: "Please use a 👍 reaction instead of a +1 comment."
```

GitHub supplies `GITHUB_EVENT_PATH`. The workflow passes `GITHUB_TOKEN`
with permission to post issue comments. Set `with.message` to customize
the reply. If it is empty or omitted, Plus9k uses the legacy `MESSAGE`
environment variable or the [default message](src/lib.rs).

![Example of a Plus9k reply suggesting a reaction](docs/img/example-comment.png)

## Publishing

Update the Cargo version, lockfile, image tag in `action.yml` and example
above together. Pushing a matching `vX.Y.Z` tag runs the checks and publishes
the tested image to `ghcr.io/dennissivia/plus9k` with the same tag.
The publish job then pulls the tag without credentials and checks that
the image ID matches the tested build.

On the first push, GitHub Container Registry creates a private package by
default. If the anonymous pull fails because the package is private, open
the Plus9k package on GitHub and select **Package settings**. Under
**Danger Zone**, select **Change visibility** and confirm **Public**.
Follow [GitHub's package visibility instructions](https://docs.github.com/en/packages/learn-github-packages/configuring-a-packages-access-control-and-visibility)
and verify the existing tag before announcing the release. From the tagged
checkout, run

```sh
docker --config "$(mktemp -d)" pull "ghcr.io/dennissivia/plus9k:$(git describe --tags --exact-match)"
```

## License

The scripts and documentation in this project are released under the [GPLv3](LICENSE)
