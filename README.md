# Verso

English | [Português](README.pt-BR.md)

Free app for macOS, Windows and Linux that shows synced lyrics for the song playing on Spotify (or YouTube Music, on Windows and Linux), floating over any window.

Website and downloads: https://luizfbalves.github.io/verso/en/ (Português: https://luizfbalves.github.io/verso/)

## Development

Requires Node 22 and stable Rust. On Linux, also the WebKitGTK and AppIndicator development packages (Debian/Ubuntu):

```sh
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev
```

```sh
npm ci
npm run tauri dev     # runs the app in dev mode
npm run tauri build   # builds the installers in src-tauri/target/release/bundle
```

Releases are produced by the [release.yml](.github/workflows/release.yml) workflow when a `v*` tag is pushed.

## Linux

- Verso reads what is playing through MPRIS (D-Bus), which Spotify and browsers playing YouTube Music publish.
- The menu lives in the system tray, which needs AppIndicator support. On GNOME that is the "AppIndicator and KStatusNotifierItem Support" extension (Ubuntu ships it enabled).
- In Wayland sessions Verso runs through XWayland, because Wayland does not let a window choose its position or stay on top. The global shortcuts depend on X11 and may not work there (editing the position is also in the tray menu).

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).

Only the Windows installers (`.exe` and `.msi`) attached to [GitHub Releases](https://github.com/luizfbalves/verso/releases) are signed. They are built from this repository by GitHub Actions and signed only after manual approval of each release.

Team roles:

- Committers and reviewers: [@luizfbalves](https://github.com/luizfbalves)
- Approvers: [@luizfbalves](https://github.com/luizfbalves)

## Privacy policy

Full version: https://luizfbalves.github.io/verso/en/privacy.html (Português: https://luizfbalves.github.io/verso/privacidade.html)

This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

To do its job, Verso sends the following requests:

- **LRCLIB** (https://lrclib.net): the title, artist, album and duration of the track playing in Spotify or YouTube Music, to fetch synced lyrics.
- **Verso translation server** ([proxy/](proxy/), a Cloudflare Worker): only if the user turns on translation. The lyric lines are forwarded to Microsoft Azure Translator and the result is kept in a shared cache with no user identifiers. The client IP is used only for rate limiting, hashed, in counters that expire within two days.

No analytics or telemetry is collected.

## License

[MIT](LICENSE)
