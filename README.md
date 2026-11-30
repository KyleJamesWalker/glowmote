# glowmote

One remote for all your LED lights. A Rust replacement for the pile of vendor apps that
each control one brand of LED strip, targeting Windows, macOS, Linux and Android.

Supported today: iDeal LED / Winkison BLE controllers (`ISP-*`, `IDL-*`): power, solid color,
brightness, the two-color scene effect, and DIY per-LED color and fill. See [docs/devices.md](docs/devices.md) for what's planned.

## Usage

Close the vendor app first; these controllers accept one connection at a time.

```sh
cargo run -p glowmote -- scan
cargo run -p glowmote -- on
cargo run -p glowmote -- color ff0000 --brightness 50
cargo run -p glowmote -- --device ISP-50542B off
```

Each command above opens its own connection, and the lights blink 3 times on every connection.
`shell` connects once and reads commands from stdin, one per line, typed or piped:

```sh
cargo run -p glowmote -- shell
printf 'on\ncolor 00ff00\nquit\n' | cargo run -p glowmote -- shell
```

DIY commands mirror the vendor app's DIY page: enter DIY mode, then paint.

```sh
printf 'diy\nfill 00ff00\npixel 0 ff0000\npixel 179 ff0000 -b 80\nquit\n' | cargo run -p glowmote -- shell
```

`scene ff3b30 34c759 --speed 60` plays the two-color effect. `pixel` and `fill` default to 50% brightness and a 180-LED strip (`--leds`).

`music 2 ramp` streams a fixed level pattern (`quiet`, `loud`, `ramp`, `beat`) to music effect 2 for
6 seconds (`--secs`), to see how an effect reacts without a microphone. `music-stop` restores the
previous mode.

On macOS the first run asks for Bluetooth permission for your terminal.

## Desktop app

A [Tauri 2](https://v2.tauri.app/) app with scan, connect, power, color and effects, moods (Candle,
Flicker), multi-color scenes, DIY painting with saved designs, music mode, timers and white
balance. Effects predicted from the firmware but not yet captured are marked in the UI. It holds
one connection while open.

```sh
cargo run -p glowmote-app
```

For a bundled app, install the CLI (`cargo install tauri-cli --version "^2" --locked`) and run
`cargo tauri build` in `crates/glowmote-app`.

## HTTP proxy

`glowmote-proxy` holds one connection and shares it over HTTP: open the desktop app's UI in any
browser, or script the lights with `curl`.

```sh
cargo run -p glowmote-proxy -- --device ISP-50542B   # then browse to http://127.0.0.1:8484
curl -H 'content-type: application/json' -d '{"rgb":"ff0000","brightness":50}' http://127.0.0.1:8484/api/color
```

`--device` connects on start to the light whose name starts with it; without it, scan and
connect from the UI or the API. `--scan-secs` sets the scan time (default 5).

**`--listen 0.0.0.0:8484` lets anyone on your network control the lights. There is no
authentication.** The default, `127.0.0.1:8484`, accepts this machine only.

Every `POST` takes a JSON body (`{}` when there are no arguments) and needs
`Content-Type: application/json`. Responses are `{"ok": value}`, or `{"error": "..."}` with a 4xx
or 5xx status: 400 bad argument, 404 unknown light or command, 409 not connected, 502 the light
failed or did not acknowledge.

| Endpoint | Body | `ok` |
|---|---|---|
| `GET` or `POST /api/status` | (`{}` for `POST`) | connected light's name, or `null` |
| `POST /api/scan_lights` | `{}` | light names |
| `POST /api/connect` | `{"name"}` | `null` |
| `POST /api/disconnect` | `{}` | `null` |
| `POST /api/info` | `{}` | `{"name", "model", "firmware": [v0, v1]}` (`model` is `null` where it cannot be read) |
| `POST /api/power` | `{"on"}` | acknowledged tag |
| `POST /api/color` | `{"rgb", "brightness"}` | acknowledged tag |
| `POST /api/scene` | `{"first", "second", "speed", "brightness", "reverse"}` | `null` |
| `POST /api/diy` | `{"on", "keep"}` (`keep` optional: leave the drawing showing) | `null` |
| `POST /api/diy_pixel` | `{"index", "leds", "rgb", "brightness"}` | acknowledged tag |
| `POST /api/diy_fill` | `{"leds", "rgb", "brightness"}` | acknowledged tag |
| `POST /api/diy_upload` | `{"pixels"}`: one color per LED from LED 0 | `null` |
| `POST /api/diy_animate` | `{"pixels", "mode", "speeds"}`: mode 0 flash, 1 breathe, 2 static; a speed (1-100) per LED | `null` |
| `POST /api/effect` | `{"mode", "first", "second", "speed", "brightness", "reverse"}`: color effect 0-9 | acknowledged tag |
| `POST /api/scene_effect` | `{"effect", "colors", "speed", "brightness", "reverse"}`: effect 0-11, 1-7 colors | `null` |
| `POST /api/timers` | `{"now": {"weekday", "hour", "minute", "second"}, "on", "off"}`: each timer `{"hour", "minute", "days"}` or `null`; `days` bit 0 is Monday | acknowledged tag |
| `POST /api/music` | `{"on", "effect", "sensitivity"}`: the light's own microphone | `null` |
| `POST /api/music_level` | `{"effect", "level"}`: one level, 1-100; send about every 120 ms | `null` |
| `POST /api/music_stop` | `{}` | `null` |

Colors are `RRGGBB` hex, with or without `#`; brightness and speed are 0-100. In a browser, music
from the microphone works only on `localhost` or over HTTPS. Commands from all
clients run one at a time in arrival order, so send DIY pixels sequentially to keep their order.


### Actions

`--actions file.json` loads named sequences that anything able to send an HTTP request can
trigger: a motion sensor, a button, a script. See `crates/glowmote-proxy/actions.example.json`.

```sh
cargo run -p glowmote-proxy -- --device ISP-50542B --actions crates/glowmote-proxy/actions.example.json
curl -H 'content-type: application/json' -d '{}' http://127.0.0.1:8484/api/action/scare
```

Steps are `power`, `color` (`rgb`, `brightness`), `scene` (`first`, `second`, `speed`,
`brightness`, `reverse`), `wait_ms` and `repeat` (`times`, `steps`); the file is checked at
startup. An action runs in the background; triggering another stops it, and
`POST /api/action_stop` stops it outright. `GET /api/actions` lists the names.

## Android

The app builds for Android 8.0 (API 26) and later, with Bluetooth through
[blec](https://github.com/MnlPhlp/tauri-plugin-blec) instead of btleplug. It has the desktop
app's commands. Light info shows firmware versions but no model string: the model is a GATT
descriptor, and blec cannot read descriptors on Android. Music listens with the phone's
microphone through the web view, after an Android permission prompt. The app is fixed to portrait.

The first scan asks for the Nearby devices permission (`BLUETOOTH_SCAN`, `BLUETOOTH_CONNECT`). If
it was denied before, scanning opens the app's settings page instead; allow Nearby devices there.

```sh
source tools/android-env.sh   # Android SDK and NDK in ~/Library/Android/sdk, JDK 17
cd crates/glowmote-app && cargo tauri android build --debug --apk --target aarch64
adb install -r gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
```

## Layout

| Path | Contents |
|---|---|
| `crates/glowmote-core` | Protocol encoders, pure bytes, no I/O. Tests use captured packets. |
| `crates/glowmote-ble` | BLE transport via [btleplug](https://github.com/deviceplug/btleplug), or blec on Android: scanning and a connection that stays open across commands. |
| `crates/glowmote-control` | `Controller`: the shared light connection and the command set the app and proxy expose. The default `ble` feature supplies the btleplug/blec radio. Build with `default-features = false` and implement `Radio` and `Link` to use another stack, such as NimBLE on an ESP32. |
| `crates/glowmote-app` | Tauri 2 desktop app; the UI is plain HTML/JS in `ui/`, no npm. |
| `crates/glowmote-audio` | Microphone loudness via [cpal](https://github.com/RustAudio/cpal), for music mode on desktop. |
| `crates/glowmote-proxy` | `glowmote-proxy` binary: the commands over HTTP, plus the app's UI for browsers. |
| `crates/glowmote-cli` | `glowmote` binary: one-shot commands, `shell` and `probe`. |
| `docs/protocols/` | One file per protocol: GATT layout, encryption, confirmed commands. |
| `docs/captures/` | Decoded vendor-app captures backing the confirmed commands. |
| `tools/capture.sh` | Pulls the phone's snoop log over adb and decodes it into `docs/captures/`. |
| `tools/summarize_capture.py` | Lists a decoded capture's commands by tag: confirmed, predicted from firmware, or new. |
| `tools/parse_snoop.py` | Decodes an Android `btsnoop_hci.log` into ATT writes and notifications. |
| `tools/ufw_tool.py` | Lists and decrypts JieLi `.ufw` firmware update images. |

## Safety

Some controllers can be bricked by unexpected bytes. The encoders only emit byte patterns
captured from the vendor apps; each protocol doc lists what is confirmed and what is not.
