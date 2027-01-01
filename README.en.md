<p align="center"><img src="docs/logo.svg" width="120" alt="carb"></p>
<p align="center"><a href="README.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/lang/ru-dark.svg"><img src="docs/lang/ru.svg" height="40" alt="Русский"></picture></a> &nbsp; <a href="README.en.md"><picture><img src="docs/lang/en-on.svg" height="40" alt="English"></picture></a></p>

# carb

**An app toolkit that helps you reach your full potential!**

One source in Rust, and out of it Android, the web, Windows and Linux.

<table>
<tr><td width="200"><picture><img src="docs/points/tiny.en.svg" width="200" alt=""></picture></td><td>

**Tiny.** An app starts at 32 KB on the web, 39 KB as an `.apk` and 71 KB as an `.exe`, and from there it grows only by what you add.

</td></tr>
<tr><td width="200"><picture><img src="docs/points/batteries.svg" width="200" alt=""></picture></td><td>

**Batteries included.** From NFC to starting with the computer, from alarm clocks to biometrics, from reading QR codes to the microphone.

</td></tr>
<tr><td width="200"><picture><img src="docs/points/pay.en.svg" width="200" alt=""></picture></td><td>

**Pay only for what you use.** One word in `Cargo.toml`, and an ability is there. No word, and there is not a byte of it. Forgot one? The compiler tells you which.

</td></tr>
<tr><td width="200"><picture><img src="docs/points/flexible.svg" width="200" alt=""></picture></td><td>

**Flexible.** Take the elements that are there, or make your own, with any logic and any look.

</td></tr>
<tr><td width="200"><picture><img src="docs/points/cross.svg" width="200" alt=""></picture></td><td>

**Cross-platform without the pain.** One command builds the app for all the systems at once, with no fuss over Gradle, npm and WebView.

</td></tr>
<tr><td width="200"><picture><img src="docs/points/renderer.svg" width="200" alt=""></picture></td><td>

**A renderer of its own.** Only the part of the screen that has changed is painted again. Nothing has changed, nothing is painted.

</td></tr>
<tr><td width="200"><picture><img src="docs/points/panics.svg" width="200" alt=""></picture></td><td>

**No panics.** If the code can panic, the app is not built, and you are told which function could.

</td></tr>
<tr><td width="200"><picture><img src="docs/points/alone.svg" width="200" alt=""></picture></td><td>

**No dependencies.** carb brings no package of anybody else into your app, so none can be abandoned or broken into.

</td></tr>
</table>

> [!WARNING]
> **1.0 alpha.** carb is young and green. It was made with stability and reliability above all, and yet something may have slipped through. If you find it, open an [issue](https://github.com/smir-ant/carb/issues) or send a pull request.
>
> Not there yet: network, iOS and macOS. For now you need a Windows computer to develop; the finished apps run on all four systems.

## Start

You need git and [Rust](https://rustup.rs) 1.99 or newer.

```sh
git clone https://github.com/smir-ant/carb
cd carb
cargo carb new ../my-app    # a new project
cd ../my-app
cargo run                   # open it
cargo carb all              # build it for every system
```

```text
dist/my-app-arm64.apk    Android
dist/my-app-arm64.aab    Google Play: once you have a key of your own, `cargo carb help android`
dist/my-app.html         the web: wasm and all the rest in one file
dist/my-app.exe          Windows
dist/my-app-linux        Linux
```

## Help

```sh
cargo carb help           # all there is
cargo carb help camera    # how to take the camera
cargo carb help button    # how to put a button
cargo carb help own       # how to write a part of your own
```

It is read out of the code itself, so it is never out of date. All abilities, and the words that switch them on, are in [one list](https://github.com/smir-ant/carb/blob/main/crates/carb/Cargo.toml). See it all at work in [polygon](https://smir-ant.github.io/carb/polygon/), right in your browser; its code is in [`examples/polygon`](https://github.com/smir-ant/carb/tree/main/examples/polygon).

And the shortest example, “Hello, world!” on the screen and nothing more, is [`examples/hello`](https://github.com/smir-ant/carb/tree/main/examples/hello).

Writing together with an AI? Along with the project, `cargo carb new` creates a file `AGENTS.md`, which tells the AI how to work with carb.

## Updates

`git pull` in the folder of carb. Full backward compatibility between versions is not guaranteed.

## Licence

[MPL-2.0](LICENSE), in short:

* **Your app is yours**, and so are the elements and add-ons that you write for carb. You need not open their code, and you may sell them.
* **If you change carb itself** and give that out, open the files you have changed.
* **If you give out an app**, link to this page.

carb is made for creating, and it sets no limits on earning: we are glad when you grow, and when carb does.

If you change the original, stay open, or better still, offer your wish or your change in an [issue](https://github.com/smir-ant/carb/issues) or a pull request. Then it gets better for everybody, and carb grows in one place and safely. Tracking or harm that somebody builds into a copy of their own we condemn, and we do not answer for it.

The font of the examples, Roboto, has a licence of its own, which lies beside it.

## Why carb

<table>
<tr><td width="180"><picture><img src="docs/carbyne.en.svg" width="180" alt="Carbyne, a form of carbon"></picture></td><td>

It is short for **carbyne**: carbon drawn out into a chain one atom thick. By [calculation](https://arxiv.org/abs/1308.2258), it is harder to pull apart than any known material of the same weight.

Light and strong, just like carb.

</td></tr>
</table>

## About AI

This project was made with the help of AI. But that is a tool, and in skilled hands it multiplies what they can do: to check more ideas, to go through every way down to the assembly, to compare logs, to try to break one's own solutions, to dig through piles of documentation and the quirks of each platform. It is about unfolding potential, about bringing things together and thinking them through, and not about "make it pretty and make no mistakes".
