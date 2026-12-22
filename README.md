# Tea Timer

A small Rust command-line timer for steeping tea. Heat the water first, pour it over the tea, then start the countdown.

```sh
cargo run -- --list
cargo run -- green
cargo run -- oolong --seconds 150
```

| Tea | Default steep time |
| --- | ---: |
| Black | 5 minutes |
| Green | 2 minutes |
| White | 3 minutes |
| Oolong | 3 minutes |
| Herbal | 5 minutes |

These are starting points based on the [Harney & Sons steeping guide](https://www.harney.com/pages/steeping-temperatures). Follow the tea packet for its recommended water temperature and steeping time. Use `--seconds` to change the duration. The timer prints a message and sends a terminal bell when it finishes (whether it makes a sound depends on your terminal).

For a quick check, run `cargo run -- green --seconds 2`. Press `Ctrl+C` to stop a running timer. Run `cargo test` to check the parser and countdown. No third-party crates are needed.
