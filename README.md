# Tea Timer

A small Rust command-line timer for steeping tea. Heat the water first, pour it over the tea, then start the countdown.

https://github.com/user-attachments/assets/6cad4ab3-3948-424f-8cc9-6a9cf3cfa2d9

[Watch the 8 second promo](promo/promo.mp4)

![Tea Timer presets](screenshots/presets.png)

![Tea Timer countdown](screenshots/countdown.png)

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

### Architecture

```mermaid
flowchart TD
    A["Terminal arguments"] --> B["main.rs: parse command"]
    B -->|"--list"| C["Print tea presets"]
    B -->|"Tea plus optional duration"| D["Count down in the terminal"]
    D --> E["Print completion and ring terminal bell"]
```

### Local setup

```mermaid
flowchart TD
    A["Rust toolchain with Cargo"] --> B["cargo run -- --list"]
    A --> C["cargo run -- green --seconds 2"]
    A --> D["cargo test"]
```
