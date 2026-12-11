# ansi-strip

A small Rust CLI that removes ANSI escape sequences from log files and reports how many sequences it removed. It handles CSI colour codes, OSC links, charset designators, and other common terminal escapes.

```sh
cargo run -- path/to/log.txt
```

The cleaned text goes to stdout. A per-kind count is written to stderr, for example:

```text
stripped 4 sequence(s)
  csi: 2
  osc: 1
  string: 1
```
