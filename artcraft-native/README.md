# ArtCraft Native

ArtCraft's desktop app in pure Rust: an [egui](https://github.com/emilk/egui) UI over the same
ArtCraft API client crates the Tauri app uses. There is no Tauri and no JavaScript; the only
webview is the Midjourney sign-in window, which exists to capture Midjourney's login cookies.

The look follows the brutalist webapp (`artcraft-services/frontend/apps/artcraft-webapp`). That
means near-black surfaces with white/15 hairlines and 3 px corners on controls. Type is Archivo for
display, Inter for body text and Geist Mono for labels. The brand blue marks the primary actions.

Create Image, Create Video and Create Audio are fully built. The other tools show a "coming soon"
page that links to the same tool in the web app.

## Running

```bash
cargo run -p artcraft_native --release
```

The workspace's default member is the Tauri app, so pass `-p artcraft_native`.

- **Sign-in.** On first launch the app reuses an existing ArtCraft login. It reads the session
  cookie from the Tauri app's jar (`<cache dir>/ai.artcraft.app/.cookies`) and keeps its own copy in
  `~/Artcraft/credentials/native_session.json`. Otherwise use "Sign in with browser" (device code)
  or a username and password.
- **API host.** `~/Artcraft/settings/env_configs.json` selects it, exactly as for the Tauri app.

## Embedding on OpenHarmony

The `artcraft_native` library and `artcraft-native` desktop binary share the same app. No separate
OpenHarmony application is needed in this repository. A host such as `visrune-ability` can use:

```toml
artcraft_native = { git = "https://github.com/harmony-contrib/artcraft.git", branch = "feat-openharmony", default-features = false }
```

Pin `rev` to a tested commit for production. The consuming workspace must retain the root
`[patch.crates-io]` entries for egui 0.37 (`richerfu/egui` at
`19a7f5cdc23ee37454baa4a8656a153d30fe7866`) and winit (`richerfu/winit` at
`3b4a92749d0a167665c1805f0db9138b177e4ba8`): Cargo ignores patches declared by dependencies.
SVG rendering uses resvg 0.47.

Construct the app in the host's eframe creation callback:

```rust,ignore
use artcraft_native::{ArtcraftApp, Branding};

let app = ArtcraftApp::with_branding(cc, Branding {
  name: "Visrune",
  icon_png: include_bytes!("path/to/visrune.png"),
  attribution: "Visrune is an independent adaptation of ArtCraft. See bundled notices.",
}, ability_data_directory);
// Return Box::new(app) as the host's eframe::App.
```

The directory must be writable by the ability; session credentials, API configuration and
provider state live beneath it. The host supplies `cc.storage` for UI preferences (and forwards
`eframe::App::save` when wrapping the app), and sets its own window title/icon. Hosts managing
their own egui pass can call `app.show(ctx)` instead of the eframe logic/UI methods and must
handle egui platform output, including URL opening and clipboard text.

`upstream-branding` is enabled by default for the desktop binary and `ArtcraftApp::new`.
Disabling it removes the upstream application icon/default identity; the host's name, PNG and
attribution appear in the title bar, Home and About UI. Service names and API URLs still identify
ArtCraft. OpenHarmony loads HarmonyOS Sans SC, TC and Sans from `/system/fonts` as fallbacks for
all UI font families. On desktop, the default feature also enables native file dialogs and
clipboard image reads.

On OpenHarmony generation uses the ArtCraft API. Direct Midjourney/fal accounts are unavailable:
the shared desktop router also depends on wreq/BoringSSL via Kinovi and WorldLabs. The desktop
router remains unchanged. Audio/video playback is handed to the host's URL handler; desktop
audio devices, FFmpeg playback, image clipboard reads and native open/save dialogs are excluded.
References can still be selected from the library. File picking/saving needs a future host
integration; the OpenHarmony build does not provide those native dialogs.

With the OHOS Rust target and NDK compiler environment installed:

```bash
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_OHOS_RUSTFLAGS="-C target-feature=+fp16 -C link-arg=--target=aarch64-linux-ohos -C link-arg=--sysroot=$OHOS_NDK_HOME/native/sysroot" \
  cargo check --target aarch64-unknown-linux-ohos -p artcraft_native --lib --no-default-features
```

## Architecture

| Module             | What it does                                                                   |
|--------------------|--------------------------------------------------------------------------------|
| `backend`          | Tokio runtime and every API call; results come back to the UI as `Event`s      |
| `backend::wire`    | Lenient response shapes; new server enum values can't break decoding           |
| `backend::session` | Credentials: own file, Tauri cookie import, env config                         |
| `backend::media_cache` | Thumbnails and previews: downloaded and decoded off-thread, evicted when unused |
| `backend::audio`   | One clip at a time: reference previews, feed tracks (pause, seek, volume), waveforms |
| `backend::providers` | Midjourney and fal: accounts, submitting, and a worker that finishes jobs into the library |
| `models`           | Model catalog from OmniGen listings, plus names, families and limits           |
| `prompt_box`       | The shared prompt box: editor, reference deck, keyframes, pickers, model selector |
| `pages`            | Create Image, Video and Audio, Home, Library, and the shared page shell        |
| `feed`             | Generation feed: running, failed and finished jobs, library paging, grid and list |
| `overlays`         | Lightbox, library picker, sign-in, settings, provider setup and the Midjourney sign-in window |
| `shell`            | Custom title bar, sidebar flush to the window edge, content panel header       |
| `theme`, `ui`      | Tokens, Lucide-style icons, widgets, toasts, window chrome (drag, resize, caption buttons) |

How the backend works:

- **Generation.** It goes through OmniGen: `/v1/omni_gen/{models,cost,generate}/{image,video,audio}`.
  Model capabilities come from the server, so new models and options appear without an app update.
- **Typed client functions.** Model lists, uploads, credits, login and deletes use
  `artcraft_client`.
- **Lenient decoding.** Generate and cost requests are JSON maps, as in the Tauri app. Job polling
  (`/v1/jobs/session`), the audio model list, the library list, batches and prompts are decoded
  with lenient structs.
- **Identity headers.** Every request sends the desktop identity headers: `Origin` and
  `User-Agent`.
- **Other providers.** Images can also run on Midjourney (your own account) or fal (your own API
  key), through `artcraft_router` like the Tauri app. The accounts live in the same files
  (`~/Artcraft/credentials`), so connecting in either app works in both. Those jobs are tracked in
  `~/Artcraft/state/native_provider_jobs.json` and their results uploaded into your library, resuming
  after a restart.

## Prompt box parity

| Feature                                                         | Status                                  |
|-----------------------------------------------------------------|-----------------------------------------|
| Auto-growing prompt (~4 lines), expand/collapse, resize grip    | Done                                    |
| Focus mode (fullscreen editor with deck and toolbar)            | Done                                    |
| Length counter, red over the model's limit                      | Done                                    |
| Enter to generate (setting; Shift+Enter for a new line)         | Done                                    |
| `@Image1` / `@Video1` / `@Audio1` highlight and autocomplete    | Done                                    |
| Reference deck: fan, +N badge, hover-expand, reorder, clear all | Done                                    |
| Keyframe slots: first/last frame, tilt, swap                    | Done                                    |
| Upload, pick from library, drag & drop, paste image             | Done (video uploads must be MP4)        |
| Model selector with families, logos, capability badges          | Done                                    |
| Aspect ratio, resolution, quality, count                        | Done                                    |
| Bitrate, output format, duration slider, sound, input mode      | Done                                    |
| Live credit cost on the generate button                         | Done                                    |
| Validation: starting frame, text-only banner, limits, uploads   | Done                                    |
| Clear all (confirms when references are attached)               | Done                                    |
| `@Character` mentions and the Characters modal (create/edit/delete) | Done                                |
| Provider choice (Midjourney direct, fal), "Select Provider"     | Done (images; video runs on ArtCraft)   |
| In-app video playback                                           | Done with FFmpeg on the PATH; otherwise opens in the system player |
| Audio reference playback (click to play/stop)                   | Done                                    |
| Animated video previews in the feed (with a stills toggle)      | Done                                    |
| Audio: style, instrumental, keep lyrics, loop                   | Done                                    |
| Audio: Beat & Key (BPM, musical key) and Tuning (sample rate, speed, volume, pitch) | Done                |
| Audio references (play, 600 s cap) or one image, never both     | Done                                    |

Feed and lightbox:

- **Feed.** Pending cards show progress, time left and a batch banner. Failed cards show the reason
  and can be dismissed. The grid is masonry, with a list view alongside. Hover actions are Recreate,
  Make Video, Share and Download. Select mode does batch downloads. The last viewed item is marked.
- **Audio.** Audio cards play in place: a waveform (click to seek), the time and a volume flyout.
  One track plays at a time and stops when you leave the page. Audio offers Share and Download.
- **Lightbox.** Prev/next with the arrow keys, prompt copy and details. Actions are Recreate, Make
  Video, Download, Share and Delete. Audio plays in a panel with the full-size player.

## Diagnostics

Set `ARTCRAFT_SCREENSHOT=<file.png>` to save a screenshot once the window has settled.
`ARTCRAFT_PAGE` (`home`, `create-image`, `create-video`, `create-audio` or `library`) picks the page,
`ARTCRAFT_OPEN` (`settings` or `midjourney-login`) opens a dialog, and `ARTCRAFT_SCREENSHOT_EXIT=1`
closes the app afterwards. The screenshot shows egui only, not the sign-in webview.

## Tests

```bash
cargo test -p artcraft_native
```

There are unit tests for the catalog, feed store, wire decoding and backend helpers. Headless UI
tests (`egui_kittest`) drive the prompt box (generate gating, Enter to generate, the pickers, `@`
mentions, clear-all), the Characters dialog and the audio toolbar (toggles, Beat & Key, Tuning).

## Fonts and brand assets

`assets/fonts` holds Inter, Archivo and Geist Mono, all under the SIL Open Font License; the
licences sit next to the files. The wordmark, app icon and creator logos are the Tauri app's own
(`frontend/apps/artcraft/app/public/resources`, `crates/desktop/artcraft/icons`); see `NOTICE`
for their terms.
