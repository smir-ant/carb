# {name}

An app on carb: plain Rust, one source for Android, the web, Windows and Linux.

* `cargo carb help` tells all there is, `cargo carb help WORD` all of one word or crate. It reads the sources of the carb this app is built
  from, so it is never out of date: ask it and do not guess, and do not open those sources.
* `cargo test` holds the app to the laws of carb with random fingers; run it after every change.
* `cargo test look -- --ignored` writes pictures of the app into `dist`, by day and by night: look at them, for the laws do not know what is beautiful.
* `cargo run` opens it here; `cargo carb all` makes the files to install or send, in `dist`.
* A program that can panic is not built: `v.get(i)` and not `v[i]`, `checked_div` and not `/`; the build names the function that could.
