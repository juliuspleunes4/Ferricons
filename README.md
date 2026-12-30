<div align="center">

<img src="docs/logo.svg" alt="Ferricons" width="72" height="72">

# Ferricons

**Three hundred tiny icons for egui. Sharp at every size, light enough to forget about.**
Stroke icons painted by egui itself. No images, no fonts, no textures, no parsing at runtime.

<br>

![Crates.io](https://img.shields.io/crates/v/ferricons?style=flat-square&logo=rust&logoColor=white&labelColor=20232a&color=F74C00)
![docs.rs](https://img.shields.io/docsrs/ferricons?style=flat-square&logo=docsdotrs&logoColor=white&labelColor=20232a)
![egui](https://img.shields.io/badge/egui-0.38-8fd4ff?style=flat-square&labelColor=20232a)
![Icons](https://img.shields.io/badge/icons-303-F74C00?style=flat-square&labelColor=20232a)
![Per icon](https://img.shields.io/badge/per%20icon-68%20bytes-0cce6b?style=flat-square&labelColor=20232a)
![Dependencies](https://img.shields.io/badge/dependencies-egui%20only-8fd4ff?style=flat-square&labelColor=20232a)
![License](https://img.shields.io/badge/license-MIT-lightgrey?style=flat-square&labelColor=20232a)

[What it is](#-what-it-is) &nbsp;·&nbsp; [Quick start](#-quick-start) &nbsp;·&nbsp; [The API](#-the-api) &nbsp;·&nbsp; [Design](#-design-principles) &nbsp;·&nbsp; [What it costs](#-what-it-costs) &nbsp;·&nbsp; [Catalogue](#-the-catalogue) &nbsp;·&nbsp; [Add an icon](#-add-an-icon)

<br>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.png">
  <img src="docs/hero-light.png" alt="All 303 Ferricons in one grid" width="100%">
</picture>

</div>

<br>

## ✨ What it is

Ferricons is an icon set built for [egui](https://github.com/emilk/egui) and nothing else. Every icon is a handful of path segments stored as a `const`. When you draw one, egui's own tessellator strokes it, so it is crisp on any screen, takes your theme colour, and costs no texture upload.

|  | |
|---|---|
| **Icons** | 303, in 18 categories, drawn as one family |
| **Data** | 20.4 KB for the whole set, 68 bytes per icon on average |
| **Unused icons** | Not linked. Use ten icons and you pay for ten |
| **Dependencies** | `egui`, and nothing else |
| **Rendering** | Vector strokes with round caps and joins, at any size and any DPI |
| **Theming** | Follows the text colour of your `Ui`, greys out when disabled |
| **Weight** | Light, Regular, Bold or any value, and it scales with the icon |
| **Extras** | Ready made icon button, inline label, SVG export, a renderer agnostic path walker |

> [!NOTE]
> The core is independent of egui. Turn off the default `egui` feature and `Icon::walk` hands you flattened polylines, circles and dots in a 24 × 24 grid, ready for any other renderer.

<br>

## 🚀 Quick start

```bash
cargo add ferricons
```

```rust
use ferricons::{icons, IconButton, UiIconExt, Weight};

// Inline. Takes the text colour and the height of button text.
ui.icon(icons::SETTINGS);

// Customised.
ui.add(icons::HEART.size(24.0).color(egui::Color32::LIGHT_RED).weight(Weight::Bold));

// A ghost button: the frame only appears on hover.
if ui.icon_button(icons::TRASH).on_hover_text("Delete").clicked() {
    // ...
}

// With a label, a frame, or a selected state.
ui.add(IconButton::new(icons::SAVE).text("Save").frame(true));
ui.add(IconButton::new(icons::GRID).selected(true));

// Icon and text, inline.
ui.icon_label(icons::INFO, "Everything is fine");

// Low level: paint anywhere you have a painter and a rect.
icons::STAR.paint(ui.painter(), rect, egui::Color32::GOLD);
```

Try everything in the gallery. Search, resize, change the weight, flip the theme, and click a tile to copy `icons::NAME`.

```bash
git clone https://github.com/juliuspleunes4/Ferricons
cd Ferricons
cargo run --release --example gallery
```

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gallery-dark.png">
  <img src="docs/gallery-light.png" alt="The Ferricons gallery example" width="86%">
</picture>

</div>

<br>

## 🧩 The API

| You write | You get |
|---|---|
| `ui.icon(icons::X)` | A plain icon at button text height |
| `ui.add(icons::X.size(20.0).color(c).weight(w))` | The same, customised through `IconWidget` |
| `ui.icon_button(icons::X)` | A ghost icon button with hover state and focus ring |
| `IconButton::new(icons::X).text("Save")` | Icon and label in one button. Also `.frame()`, `.selected()`, `.color()` and `.size()` |
| `ui.icon_label(icons::X, "text")` | An icon followed by a label, laid out inline |
| `icons::X.paint(&painter, rect, color)` | Direct painting, with `paint_weighted` for a custom stroke |
| `Weight::{Light, Regular, Bold, Custom(f32)}` | Stroke width in grid units: 1.25, 1.5, 2.0 or your own |
| `icons::ALL`, `icons::CATEGORIES` | Every icon by name, for pickers and galleries |
| `Icon::walk(scale, callback)` | Flattened paths for other renderers |
| `Icon::to_svg(size, weight)` | A standalone SVG string, behind the `svg` feature |

<details>
<summary><b>Cargo features</b></summary>

<br>

| Feature | Default | What it does |
|---|---|---|
| `egui` | yes | Painting, `IconWidget`, `IconButton`, `UiIconExt` |
| `svg` | no | `Icon::to_svg()` |

The minimum supported Rust version is 1.95, the same as egui 0.38.

</details>

<br>

## 🔀 Compatibility

Ferricons draws with egui, so each release is tied to an egui version.

| Ferricons | egui | Rust |
|---|---|---|
| 1.0 | 0.38 | 1.95 |

egui ships a new `0.x` about every two months. When it does, a dependency bot opens a pull request, CI shows whether Ferricons still builds, and a new minor release follows (1.1, 1.2, and so on). When the egui API did not change, the supported range is widened by hand instead of replaced, so one release covers several egui versions. Older Ferricons releases keep working with the egui version they list.

Icon additions are minor releases, and fixes to a single icon are patch releases. The icon names and constants will not change within 1.x.

<br>

## 🎨 Design principles

One person's idea of consistent is another's inconsistent, so the rules are written down, and a unit test enforces the one that can be checked.

| Rule | Detail |
|---|---|
| **Grid** | 24 × 24, stroke only, geometry on the centre line |
| **Safe margin** | Nothing sits closer than 2 units to the edge. A test checks this for every icon |
| **Keylines** | Circle radius 9, square 16 to 18, wide 18 × 14, tall 14 × 18. Shapes of the same kind share an optical size |
| **Stroke** | 1.5 by default, scaled with the icon so proportions never change |
| **Caps and joins** | Round everywhere. Corner radius 2 on containers, 1 to 1.5 on details |
| **Small details** | Dots and ticks stay at least 2.5 units apart, so they still read at 16 px |
| **One idea each** | No near duplicates. Chevrons are for disclosure, arrows for direction, circles for status |

> [!TIP]
> At 16 to 20 px the default weight lands on a crisp 1 to 1.5 px line. For very small icons or low contrast backgrounds, try `Weight::Bold`.

<br>

## 📦 What it costs

Measured, not estimated. A minimal `eframe` app in release mode (`opt-level = "z"`, LTO, stripped) is **3.5 MB** without Ferricons. Adding it:

| What you use | Added to your binary |
|---|---|
| One icon, including the drawing code | **8.5 KB** |
| Ten icons | **9 KB** |
| Every extra icon | about **55 bytes** |
| All 303 icons and their names | **41 KB**, which is 1.1% of that app |

The drawing code is a fixed cost of about 8 KB. After that, icons are close to free, and icons you never reference are removed by the linker. Ferricons adds no dependencies beyond `egui`, so there is nothing extra to compile either.

<br>

## 🗂 The catalogue

All 303 icons. Names are the constants in `ferricons::icons`: `check-circle` is `icons::CHECK_CIRCLE`.

<details>
<summary><b>Arrows & navigation</b> &nbsp;<sub>18 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/arrow-up.svg" width="32" height="32" alt="arrow-up"><br><sub>arrow-up</sub></td><td align="center" width="96"><img src="docs/icons/arrow-down.svg" width="32" height="32" alt="arrow-down"><br><sub>arrow-down</sub></td><td align="center" width="96"><img src="docs/icons/arrow-left.svg" width="32" height="32" alt="arrow-left"><br><sub>arrow-left</sub></td><td align="center" width="96"><img src="docs/icons/arrow-right.svg" width="32" height="32" alt="arrow-right"><br><sub>arrow-right</sub></td><td align="center" width="96"><img src="docs/icons/arrow-up-right.svg" width="32" height="32" alt="arrow-up-right"><br><sub>arrow-up-right</sub></td><td align="center" width="96"><img src="docs/icons/chevron-up.svg" width="32" height="32" alt="chevron-up"><br><sub>chevron-up</sub></td><td align="center" width="96"><img src="docs/icons/chevron-down.svg" width="32" height="32" alt="chevron-down"><br><sub>chevron-down</sub></td><td align="center" width="96"><img src="docs/icons/chevron-left.svg" width="32" height="32" alt="chevron-left"><br><sub>chevron-left</sub></td><td align="center" width="96"><img src="docs/icons/chevron-right.svg" width="32" height="32" alt="chevron-right"><br><sub>chevron-right</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/chevrons-up-down.svg" width="32" height="32" alt="chevrons-up-down"><br><sub>chevrons-up-down</sub></td><td align="center" width="96"><img src="docs/icons/undo.svg" width="32" height="32" alt="undo"><br><sub>undo</sub></td><td align="center" width="96"><img src="docs/icons/redo.svg" width="32" height="32" alt="redo"><br><sub>redo</sub></td><td align="center" width="96"><img src="docs/icons/refresh.svg" width="32" height="32" alt="refresh"><br><sub>refresh</sub></td><td align="center" width="96"><img src="docs/icons/external-link.svg" width="32" height="32" alt="external-link"><br><sub>external-link</sub></td><td align="center" width="96"><img src="docs/icons/log-in.svg" width="32" height="32" alt="log-in"><br><sub>log-in</sub></td><td align="center" width="96"><img src="docs/icons/log-out.svg" width="32" height="32" alt="log-out"><br><sub>log-out</sub></td><td align="center" width="96"><img src="docs/icons/maximize.svg" width="32" height="32" alt="maximize"><br><sub>maximize</sub></td><td align="center" width="96"><img src="docs/icons/minimize.svg" width="32" height="32" alt="minimize"><br><sub>minimize</sub></td></tr>
</table>

</details>

<details>
<summary><b>Actions</b> &nbsp;<sub>26 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/plus.svg" width="32" height="32" alt="plus"><br><sub>plus</sub></td><td align="center" width="96"><img src="docs/icons/minus.svg" width="32" height="32" alt="minus"><br><sub>minus</sub></td><td align="center" width="96"><img src="docs/icons/x.svg" width="32" height="32" alt="x"><br><sub>x</sub></td><td align="center" width="96"><img src="docs/icons/check.svg" width="32" height="32" alt="check"><br><sub>check</sub></td><td align="center" width="96"><img src="docs/icons/search.svg" width="32" height="32" alt="search"><br><sub>search</sub></td><td align="center" width="96"><img src="docs/icons/zoom-in.svg" width="32" height="32" alt="zoom-in"><br><sub>zoom-in</sub></td><td align="center" width="96"><img src="docs/icons/zoom-out.svg" width="32" height="32" alt="zoom-out"><br><sub>zoom-out</sub></td><td align="center" width="96"><img src="docs/icons/edit.svg" width="32" height="32" alt="edit"><br><sub>edit</sub></td><td align="center" width="96"><img src="docs/icons/copy.svg" width="32" height="32" alt="copy"><br><sub>copy</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/clipboard.svg" width="32" height="32" alt="clipboard"><br><sub>clipboard</sub></td><td align="center" width="96"><img src="docs/icons/trash.svg" width="32" height="32" alt="trash"><br><sub>trash</sub></td><td align="center" width="96"><img src="docs/icons/save.svg" width="32" height="32" alt="save"><br><sub>save</sub></td><td align="center" width="96"><img src="docs/icons/download.svg" width="32" height="32" alt="download"><br><sub>download</sub></td><td align="center" width="96"><img src="docs/icons/upload.svg" width="32" height="32" alt="upload"><br><sub>upload</sub></td><td align="center" width="96"><img src="docs/icons/share.svg" width="32" height="32" alt="share"><br><sub>share</sub></td><td align="center" width="96"><img src="docs/icons/send.svg" width="32" height="32" alt="send"><br><sub>send</sub></td><td align="center" width="96"><img src="docs/icons/link.svg" width="32" height="32" alt="link"><br><sub>link</sub></td><td align="center" width="96"><img src="docs/icons/paperclip.svg" width="32" height="32" alt="paperclip"><br><sub>paperclip</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/filter.svg" width="32" height="32" alt="filter"><br><sub>filter</sub></td><td align="center" width="96"><img src="docs/icons/sliders.svg" width="32" height="32" alt="sliders"><br><sub>sliders</sub></td><td align="center" width="96"><img src="docs/icons/settings.svg" width="32" height="32" alt="settings"><br><sub>settings</sub></td><td align="center" width="96"><img src="docs/icons/power.svg" width="32" height="32" alt="power"><br><sub>power</sub></td><td align="center" width="96"><img src="docs/icons/more-horizontal.svg" width="32" height="32" alt="more-horizontal"><br><sub>more-horizontal</sub></td><td align="center" width="96"><img src="docs/icons/more-vertical.svg" width="32" height="32" alt="more-vertical"><br><sub>more-vertical</sub></td><td align="center" width="96"><img src="docs/icons/menu.svg" width="32" height="32" alt="menu"><br><sub>menu</sub></td><td align="center" width="96"><img src="docs/icons/grip.svg" width="32" height="32" alt="grip"><br><sub>grip</sub></td></tr>
</table>

</details>

<details>
<summary><b>Files & storage</b> &nbsp;<sub>8 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/file.svg" width="32" height="32" alt="file"><br><sub>file</sub></td><td align="center" width="96"><img src="docs/icons/file-text.svg" width="32" height="32" alt="file-text"><br><sub>file-text</sub></td><td align="center" width="96"><img src="docs/icons/folder.svg" width="32" height="32" alt="folder"><br><sub>folder</sub></td><td align="center" width="96"><img src="docs/icons/folder-plus.svg" width="32" height="32" alt="folder-plus"><br><sub>folder-plus</sub></td><td align="center" width="96"><img src="docs/icons/image.svg" width="32" height="32" alt="image"><br><sub>image</sub></td><td align="center" width="96"><img src="docs/icons/package.svg" width="32" height="32" alt="package"><br><sub>package</sub></td><td align="center" width="96"><img src="docs/icons/layers.svg" width="32" height="32" alt="layers"><br><sub>layers</sub></td><td align="center" width="96"><img src="docs/icons/database.svg" width="32" height="32" alt="database"><br><sub>database</sub></td></tr>
</table>

</details>

<details>
<summary><b>Status & feedback</b> &nbsp;<sub>17 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/info.svg" width="32" height="32" alt="info"><br><sub>info</sub></td><td align="center" width="96"><img src="docs/icons/alert-circle.svg" width="32" height="32" alt="alert-circle"><br><sub>alert-circle</sub></td><td align="center" width="96"><img src="docs/icons/alert-triangle.svg" width="32" height="32" alt="alert-triangle"><br><sub>alert-triangle</sub></td><td align="center" width="96"><img src="docs/icons/check-circle.svg" width="32" height="32" alt="check-circle"><br><sub>check-circle</sub></td><td align="center" width="96"><img src="docs/icons/x-circle.svg" width="32" height="32" alt="x-circle"><br><sub>x-circle</sub></td><td align="center" width="96"><img src="docs/icons/help-circle.svg" width="32" height="32" alt="help-circle"><br><sub>help-circle</sub></td><td align="center" width="96"><img src="docs/icons/plus-circle.svg" width="32" height="32" alt="plus-circle"><br><sub>plus-circle</sub></td><td align="center" width="96"><img src="docs/icons/minus-circle.svg" width="32" height="32" alt="minus-circle"><br><sub>minus-circle</sub></td><td align="center" width="96"><img src="docs/icons/bell.svg" width="32" height="32" alt="bell"><br><sub>bell</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/flag.svg" width="32" height="32" alt="flag"><br><sub>flag</sub></td><td align="center" width="96"><img src="docs/icons/shield.svg" width="32" height="32" alt="shield"><br><sub>shield</sub></td><td align="center" width="96"><img src="docs/icons/zap.svg" width="32" height="32" alt="zap"><br><sub>zap</sub></td><td align="center" width="96"><img src="docs/icons/star.svg" width="32" height="32" alt="star"><br><sub>star</sub></td><td align="center" width="96"><img src="docs/icons/heart.svg" width="32" height="32" alt="heart"><br><sub>heart</sub></td><td align="center" width="96"><img src="docs/icons/bookmark.svg" width="32" height="32" alt="bookmark"><br><sub>bookmark</sub></td><td align="center" width="96"><img src="docs/icons/tag.svg" width="32" height="32" alt="tag"><br><sub>tag</sub></td><td align="center" width="96"><img src="docs/icons/pin.svg" width="32" height="32" alt="pin"><br><sub>pin</sub></td></tr>
</table>

</details>

<details>
<summary><b>Media</b> &nbsp;<sub>9 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/play.svg" width="32" height="32" alt="play"><br><sub>play</sub></td><td align="center" width="96"><img src="docs/icons/pause.svg" width="32" height="32" alt="pause"><br><sub>pause</sub></td><td align="center" width="96"><img src="docs/icons/stop.svg" width="32" height="32" alt="stop"><br><sub>stop</sub></td><td align="center" width="96"><img src="docs/icons/skip-back.svg" width="32" height="32" alt="skip-back"><br><sub>skip-back</sub></td><td align="center" width="96"><img src="docs/icons/skip-forward.svg" width="32" height="32" alt="skip-forward"><br><sub>skip-forward</sub></td><td align="center" width="96"><img src="docs/icons/volume.svg" width="32" height="32" alt="volume"><br><sub>volume</sub></td><td align="center" width="96"><img src="docs/icons/volume-off.svg" width="32" height="32" alt="volume-off"><br><sub>volume-off</sub></td><td align="center" width="96"><img src="docs/icons/mic.svg" width="32" height="32" alt="mic"><br><sub>mic</sub></td><td align="center" width="96"><img src="docs/icons/camera.svg" width="32" height="32" alt="camera"><br><sub>camera</sub></td></tr>
</table>

</details>

<details>
<summary><b>Interface & objects</b> &nbsp;<sub>26 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/home.svg" width="32" height="32" alt="home"><br><sub>home</sub></td><td align="center" width="96"><img src="docs/icons/user.svg" width="32" height="32" alt="user"><br><sub>user</sub></td><td align="center" width="96"><img src="docs/icons/users.svg" width="32" height="32" alt="users"><br><sub>users</sub></td><td align="center" width="96"><img src="docs/icons/mail.svg" width="32" height="32" alt="mail"><br><sub>mail</sub></td><td align="center" width="96"><img src="docs/icons/calendar.svg" width="32" height="32" alt="calendar"><br><sub>calendar</sub></td><td align="center" width="96"><img src="docs/icons/clock.svg" width="32" height="32" alt="clock"><br><sub>clock</sub></td><td align="center" width="96"><img src="docs/icons/lock.svg" width="32" height="32" alt="lock"><br><sub>lock</sub></td><td align="center" width="96"><img src="docs/icons/unlock.svg" width="32" height="32" alt="unlock"><br><sub>unlock</sub></td><td align="center" width="96"><img src="docs/icons/key.svg" width="32" height="32" alt="key"><br><sub>key</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/eye.svg" width="32" height="32" alt="eye"><br><sub>eye</sub></td><td align="center" width="96"><img src="docs/icons/eye-off.svg" width="32" height="32" alt="eye-off"><br><sub>eye-off</sub></td><td align="center" width="96"><img src="docs/icons/map-pin.svg" width="32" height="32" alt="map-pin"><br><sub>map-pin</sub></td><td align="center" width="96"><img src="docs/icons/globe.svg" width="32" height="32" alt="globe"><br><sub>globe</sub></td><td align="center" width="96"><img src="docs/icons/sun.svg" width="32" height="32" alt="sun"><br><sub>sun</sub></td><td align="center" width="96"><img src="docs/icons/moon.svg" width="32" height="32" alt="moon"><br><sub>moon</sub></td><td align="center" width="96"><img src="docs/icons/cloud.svg" width="32" height="32" alt="cloud"><br><sub>cloud</sub></td><td align="center" width="96"><img src="docs/icons/wifi.svg" width="32" height="32" alt="wifi"><br><sub>wifi</sub></td><td align="center" width="96"><img src="docs/icons/battery.svg" width="32" height="32" alt="battery"><br><sub>battery</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/grid.svg" width="32" height="32" alt="grid"><br><sub>grid</sub></td><td align="center" width="96"><img src="docs/icons/list.svg" width="32" height="32" alt="list"><br><sub>list</sub></td><td align="center" width="96"><img src="docs/icons/layout.svg" width="32" height="32" alt="layout"><br><sub>layout</sub></td><td align="center" width="96"><img src="docs/icons/toggle-on.svg" width="32" height="32" alt="toggle-on"><br><sub>toggle-on</sub></td><td align="center" width="96"><img src="docs/icons/toggle-off.svg" width="32" height="32" alt="toggle-off"><br><sub>toggle-off</sub></td><td align="center" width="96"><img src="docs/icons/square.svg" width="32" height="32" alt="square"><br><sub>square</sub></td><td align="center" width="96"><img src="docs/icons/check-square.svg" width="32" height="32" alt="check-square"><br><sub>check-square</sub></td><td align="center" width="96"><img src="docs/icons/circle.svg" width="32" height="32" alt="circle"><br><sub>circle</sub></td></tr>
</table>

</details>

<details>
<summary><b>Developer</b> &nbsp;<sub>13 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/terminal.svg" width="32" height="32" alt="terminal"><br><sub>terminal</sub></td><td align="center" width="96"><img src="docs/icons/code.svg" width="32" height="32" alt="code"><br><sub>code</sub></td><td align="center" width="96"><img src="docs/icons/bug.svg" width="32" height="32" alt="bug"><br><sub>bug</sub></td><td align="center" width="96"><img src="docs/icons/git-branch.svg" width="32" height="32" alt="git-branch"><br><sub>git-branch</sub></td><td align="center" width="96"><img src="docs/icons/server.svg" width="32" height="32" alt="server"><br><sub>server</sub></td><td align="center" width="96"><img src="docs/icons/cpu.svg" width="32" height="32" alt="cpu"><br><sub>cpu</sub></td><td align="center" width="96"><img src="docs/icons/command.svg" width="32" height="32" alt="command"><br><sub>command</sub></td><td align="center" width="96"><img src="docs/icons/hash.svg" width="32" height="32" alt="hash"><br><sub>hash</sub></td><td align="center" width="96"><img src="docs/icons/at-sign.svg" width="32" height="32" alt="at-sign"><br><sub>at-sign</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/activity.svg" width="32" height="32" alt="activity"><br><sub>activity</sub></td><td align="center" width="96"><img src="docs/icons/bar-chart.svg" width="32" height="32" alt="bar-chart"><br><sub>bar-chart</sub></td><td align="center" width="96"><img src="docs/icons/pie-chart.svg" width="32" height="32" alt="pie-chart"><br><sub>pie-chart</sub></td><td align="center" width="96"><img src="docs/icons/trending-up.svg" width="32" height="32" alt="trending-up"><br><sub>trending-up</sub></td></tr>
</table>

</details>

<details>
<summary><b>Code & systems</b> &nbsp;<sub>24 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/git-commit.svg" width="32" height="32" alt="git-commit"><br><sub>git-commit</sub></td><td align="center" width="96"><img src="docs/icons/git-merge.svg" width="32" height="32" alt="git-merge"><br><sub>git-merge</sub></td><td align="center" width="96"><img src="docs/icons/git-pull-request.svg" width="32" height="32" alt="git-pull-request"><br><sub>git-pull-request</sub></td><td align="center" width="96"><img src="docs/icons/braces.svg" width="32" height="32" alt="braces"><br><sub>braces</sub></td><td align="center" width="96"><img src="docs/icons/brackets.svg" width="32" height="32" alt="brackets"><br><sub>brackets</sub></td><td align="center" width="96"><img src="docs/icons/binary.svg" width="32" height="32" alt="binary"><br><sub>binary</sub></td><td align="center" width="96"><img src="docs/icons/sigma.svg" width="32" height="32" alt="sigma"><br><sub>sigma</sub></td><td align="center" width="96"><img src="docs/icons/regex.svg" width="32" height="32" alt="regex"><br><sub>regex</sub></td><td align="center" width="96"><img src="docs/icons/network.svg" width="32" height="32" alt="network"><br><sub>network</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/workflow.svg" width="32" height="32" alt="workflow"><br><sub>workflow</sub></td><td align="center" width="96"><img src="docs/icons/puzzle.svg" width="32" height="32" alt="puzzle"><br><sub>puzzle</sub></td><td align="center" width="96"><img src="docs/icons/container.svg" width="32" height="32" alt="container"><br><sub>container</sub></td><td align="center" width="96"><img src="docs/icons/hard-drive.svg" width="32" height="32" alt="hard-drive"><br><sub>hard-drive</sub></td><td align="center" width="96"><img src="docs/icons/sd-card.svg" width="32" height="32" alt="sd-card"><br><sub>sd-card</sub></td><td align="center" width="96"><img src="docs/icons/router.svg" width="32" height="32" alt="router"><br><sub>router</sub></td><td align="center" width="96"><img src="docs/icons/bluetooth.svg" width="32" height="32" alt="bluetooth"><br><sub>bluetooth</sub></td><td align="center" width="96"><img src="docs/icons/signal.svg" width="32" height="32" alt="signal"><br><sub>signal</sub></td><td align="center" width="96"><img src="docs/icons/plug.svg" width="32" height="32" alt="plug"><br><sub>plug</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/rocket.svg" width="32" height="32" alt="rocket"><br><sub>rocket</sub></td><td align="center" width="96"><img src="docs/icons/flask.svg" width="32" height="32" alt="flask"><br><sub>flask</sub></td><td align="center" width="96"><img src="docs/icons/gauge.svg" width="32" height="32" alt="gauge"><br><sub>gauge</sub></td><td align="center" width="96"><img src="docs/icons/line-chart.svg" width="32" height="32" alt="line-chart"><br><sub>line-chart</sub></td><td align="center" width="96"><img src="docs/icons/scatter-chart.svg" width="32" height="32" alt="scatter-chart"><br><sub>scatter-chart</sub></td><td align="center" width="96"><img src="docs/icons/candlestick.svg" width="32" height="32" alt="candlestick"><br><sub>candlestick</sub></td></tr>
</table>

</details>

<details>
<summary><b>Time</b> &nbsp;<sub>4 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/timer.svg" width="32" height="32" alt="timer"><br><sub>timer</sub></td><td align="center" width="96"><img src="docs/icons/hourglass.svg" width="32" height="32" alt="hourglass"><br><sub>hourglass</sub></td><td align="center" width="96"><img src="docs/icons/history.svg" width="32" height="32" alt="history"><br><sub>history</sub></td><td align="center" width="96"><img src="docs/icons/alarm-clock.svg" width="32" height="32" alt="alarm-clock"><br><sub>alarm-clock</sub></td></tr>
</table>

</details>

<details>
<summary><b>Tools & craft</b> &nbsp;<sub>17 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/wrench.svg" width="32" height="32" alt="wrench"><br><sub>wrench</sub></td><td align="center" width="96"><img src="docs/icons/hammer.svg" width="32" height="32" alt="hammer"><br><sub>hammer</sub></td><td align="center" width="96"><img src="docs/icons/scissors.svg" width="32" height="32" alt="scissors"><br><sub>scissors</sub></td><td align="center" width="96"><img src="docs/icons/ruler.svg" width="32" height="32" alt="ruler"><br><sub>ruler</sub></td><td align="center" width="96"><img src="docs/icons/pen-tool.svg" width="32" height="32" alt="pen-tool"><br><sub>pen-tool</sub></td><td align="center" width="96"><img src="docs/icons/brush.svg" width="32" height="32" alt="brush"><br><sub>brush</sub></td><td align="center" width="96"><img src="docs/icons/pipette.svg" width="32" height="32" alt="pipette"><br><sub>pipette</sub></td><td align="center" width="96"><img src="docs/icons/crop.svg" width="32" height="32" alt="crop"><br><sub>crop</sub></td><td align="center" width="96"><img src="docs/icons/palette.svg" width="32" height="32" alt="palette"><br><sub>palette</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/magnet.svg" width="32" height="32" alt="magnet"><br><sub>magnet</sub></td><td align="center" width="96"><img src="docs/icons/lightbulb.svg" width="32" height="32" alt="lightbulb"><br><sub>lightbulb</sub></td><td align="center" width="96"><img src="docs/icons/wand.svg" width="32" height="32" alt="wand"><br><sub>wand</sub></td><td align="center" width="96"><img src="docs/icons/sparkles.svg" width="32" height="32" alt="sparkles"><br><sub>sparkles</sub></td><td align="center" width="96"><img src="docs/icons/marquee.svg" width="32" height="32" alt="marquee"><br><sub>marquee</sub></td><td align="center" width="96"><img src="docs/icons/move.svg" width="32" height="32" alt="move"><br><sub>move</sub></td><td align="center" width="96"><img src="docs/icons/flip.svg" width="32" height="32" alt="flip"><br><sub>flip</sub></td><td align="center" width="96"><img src="docs/icons/signature.svg" width="32" height="32" alt="signature"><br><sub>signature</sub></td></tr>
</table>

</details>

<details>
<summary><b>Text & reading</b> &nbsp;<sub>17 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/type.svg" width="32" height="32" alt="type"><br><sub>type</sub></td><td align="center" width="96"><img src="docs/icons/bold.svg" width="32" height="32" alt="bold"><br><sub>bold</sub></td><td align="center" width="96"><img src="docs/icons/italic.svg" width="32" height="32" alt="italic"><br><sub>italic</sub></td><td align="center" width="96"><img src="docs/icons/underline.svg" width="32" height="32" alt="underline"><br><sub>underline</sub></td><td align="center" width="96"><img src="docs/icons/align-left.svg" width="32" height="32" alt="align-left"><br><sub>align-left</sub></td><td align="center" width="96"><img src="docs/icons/list-checks.svg" width="32" height="32" alt="list-checks"><br><sub>list-checks</sub></td><td align="center" width="96"><img src="docs/icons/quote.svg" width="32" height="32" alt="quote"><br><sub>quote</sub></td><td align="center" width="96"><img src="docs/icons/pilcrow.svg" width="32" height="32" alt="pilcrow"><br><sub>pilcrow</sub></td><td align="center" width="96"><img src="docs/icons/text-cursor.svg" width="32" height="32" alt="text-cursor"><br><sub>text-cursor</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/table.svg" width="32" height="32" alt="table"><br><sub>table</sub></td><td align="center" width="96"><img src="docs/icons/languages.svg" width="32" height="32" alt="languages"><br><sub>languages</sub></td><td align="center" width="96"><img src="docs/icons/book.svg" width="32" height="32" alt="book"><br><sub>book</sub></td><td align="center" width="96"><img src="docs/icons/book-open.svg" width="32" height="32" alt="book-open"><br><sub>book-open</sub></td><td align="center" width="96"><img src="docs/icons/newspaper.svg" width="32" height="32" alt="newspaper"><br><sub>newspaper</sub></td><td align="center" width="96"><img src="docs/icons/sticky-note.svg" width="32" height="32" alt="sticky-note"><br><sub>sticky-note</sub></td><td align="center" width="96"><img src="docs/icons/library.svg" width="32" height="32" alt="library"><br><sub>library</sub></td><td align="center" width="96"><img src="docs/icons/archive.svg" width="32" height="32" alt="archive"><br><sub>archive</sub></td></tr>
</table>

</details>

<details>
<summary><b>Devices & media</b> &nbsp;<sub>21 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/smartphone.svg" width="32" height="32" alt="smartphone"><br><sub>smartphone</sub></td><td align="center" width="96"><img src="docs/icons/tablet.svg" width="32" height="32" alt="tablet"><br><sub>tablet</sub></td><td align="center" width="96"><img src="docs/icons/laptop.svg" width="32" height="32" alt="laptop"><br><sub>laptop</sub></td><td align="center" width="96"><img src="docs/icons/monitor.svg" width="32" height="32" alt="monitor"><br><sub>monitor</sub></td><td align="center" width="96"><img src="docs/icons/tv.svg" width="32" height="32" alt="tv"><br><sub>tv</sub></td><td align="center" width="96"><img src="docs/icons/watch.svg" width="32" height="32" alt="watch"><br><sub>watch</sub></td><td align="center" width="96"><img src="docs/icons/keyboard.svg" width="32" height="32" alt="keyboard"><br><sub>keyboard</sub></td><td align="center" width="96"><img src="docs/icons/mouse.svg" width="32" height="32" alt="mouse"><br><sub>mouse</sub></td><td align="center" width="96"><img src="docs/icons/printer.svg" width="32" height="32" alt="printer"><br><sub>printer</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/headphones.svg" width="32" height="32" alt="headphones"><br><sub>headphones</sub></td><td align="center" width="96"><img src="docs/icons/speaker.svg" width="32" height="32" alt="speaker"><br><sub>speaker</sub></td><td align="center" width="96"><img src="docs/icons/gamepad.svg" width="32" height="32" alt="gamepad"><br><sub>gamepad</sub></td><td align="center" width="96"><img src="docs/icons/cast.svg" width="32" height="32" alt="cast"><br><sub>cast</sub></td><td align="center" width="96"><img src="docs/icons/film.svg" width="32" height="32" alt="film"><br><sub>film</sub></td><td align="center" width="96"><img src="docs/icons/disc.svg" width="32" height="32" alt="disc"><br><sub>disc</sub></td><td align="center" width="96"><img src="docs/icons/piano.svg" width="32" height="32" alt="piano"><br><sub>piano</sub></td><td align="center" width="96"><img src="docs/icons/music.svg" width="32" height="32" alt="music"><br><sub>music</sub></td><td align="center" width="96"><img src="docs/icons/radio.svg" width="32" height="32" alt="radio"><br><sub>radio</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/rss.svg" width="32" height="32" alt="rss"><br><sub>rss</sub></td><td align="center" width="96"><img src="docs/icons/shuffle.svg" width="32" height="32" alt="shuffle"><br><sub>shuffle</sub></td><td align="center" width="96"><img src="docs/icons/repeat.svg" width="32" height="32" alt="repeat"><br><sub>repeat</sub></td></tr>
</table>

</details>

<details>
<summary><b>Communication</b> &nbsp;<sub>9 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/message-square.svg" width="32" height="32" alt="message-square"><br><sub>message-square</sub></td><td align="center" width="96"><img src="docs/icons/message-circle.svg" width="32" height="32" alt="message-circle"><br><sub>message-circle</sub></td><td align="center" width="96"><img src="docs/icons/phone.svg" width="32" height="32" alt="phone"><br><sub>phone</sub></td><td align="center" width="96"><img src="docs/icons/video.svg" width="32" height="32" alt="video"><br><sub>video</sub></td><td align="center" width="96"><img src="docs/icons/megaphone.svg" width="32" height="32" alt="megaphone"><br><sub>megaphone</sub></td><td align="center" width="96"><img src="docs/icons/inbox.svg" width="32" height="32" alt="inbox"><br><sub>inbox</sub></td><td align="center" width="96"><img src="docs/icons/smile.svg" width="32" height="32" alt="smile"><br><sub>smile</sub></td><td align="center" width="96"><img src="docs/icons/thumbs-up.svg" width="32" height="32" alt="thumbs-up"><br><sub>thumbs-up</sub></td><td align="center" width="96"><img src="docs/icons/accessibility.svg" width="32" height="32" alt="accessibility"><br><sub>accessibility</sub></td></tr>
</table>

</details>

<details>
<summary><b>Commerce & work</b> &nbsp;<sub>21 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/shopping-cart.svg" width="32" height="32" alt="shopping-cart"><br><sub>shopping-cart</sub></td><td align="center" width="96"><img src="docs/icons/shopping-bag.svg" width="32" height="32" alt="shopping-bag"><br><sub>shopping-bag</sub></td><td align="center" width="96"><img src="docs/icons/credit-card.svg" width="32" height="32" alt="credit-card"><br><sub>credit-card</sub></td><td align="center" width="96"><img src="docs/icons/wallet.svg" width="32" height="32" alt="wallet"><br><sub>wallet</sub></td><td align="center" width="96"><img src="docs/icons/banknote.svg" width="32" height="32" alt="banknote"><br><sub>banknote</sub></td><td align="center" width="96"><img src="docs/icons/coin.svg" width="32" height="32" alt="coin"><br><sub>coin</sub></td><td align="center" width="96"><img src="docs/icons/receipt.svg" width="32" height="32" alt="receipt"><br><sub>receipt</sub></td><td align="center" width="96"><img src="docs/icons/store.svg" width="32" height="32" alt="store"><br><sub>store</sub></td><td align="center" width="96"><img src="docs/icons/gift.svg" width="32" height="32" alt="gift"><br><sub>gift</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/percent.svg" width="32" height="32" alt="percent"><br><sub>percent</sub></td><td align="center" width="96"><img src="docs/icons/ticket.svg" width="32" height="32" alt="ticket"><br><sub>ticket</sub></td><td align="center" width="96"><img src="docs/icons/calculator.svg" width="32" height="32" alt="calculator"><br><sub>calculator</sub></td><td align="center" width="96"><img src="docs/icons/briefcase.svg" width="32" height="32" alt="briefcase"><br><sub>briefcase</sub></td><td align="center" width="96"><img src="docs/icons/building.svg" width="32" height="32" alt="building"><br><sub>building</sub></td><td align="center" width="96"><img src="docs/icons/id-card.svg" width="32" height="32" alt="id-card"><br><sub>id-card</sub></td><td align="center" width="96"><img src="docs/icons/graduation-cap.svg" width="32" height="32" alt="graduation-cap"><br><sub>graduation-cap</sub></td><td align="center" width="96"><img src="docs/icons/trophy.svg" width="32" height="32" alt="trophy"><br><sub>trophy</sub></td><td align="center" width="96"><img src="docs/icons/medal.svg" width="32" height="32" alt="medal"><br><sub>medal</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/crown.svg" width="32" height="32" alt="crown"><br><sub>crown</sub></td><td align="center" width="96"><img src="docs/icons/gem.svg" width="32" height="32" alt="gem"><br><sub>gem</sub></td><td align="center" width="96"><img src="docs/icons/scale.svg" width="32" height="32" alt="scale"><br><sub>scale</sub></td></tr>
</table>

</details>

<details>
<summary><b>Places & travel</b> &nbsp;<sub>19 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/compass.svg" width="32" height="32" alt="compass"><br><sub>compass</sub></td><td align="center" width="96"><img src="docs/icons/navigation.svg" width="32" height="32" alt="navigation"><br><sub>navigation</sub></td><td align="center" width="96"><img src="docs/icons/map.svg" width="32" height="32" alt="map"><br><sub>map</sub></td><td align="center" width="96"><img src="docs/icons/crosshair.svg" width="32" height="32" alt="crosshair"><br><sub>crosshair</sub></td><td align="center" width="96"><img src="docs/icons/target.svg" width="32" height="32" alt="target"><br><sub>target</sub></td><td align="center" width="96"><img src="docs/icons/anchor.svg" width="32" height="32" alt="anchor"><br><sub>anchor</sub></td><td align="center" width="96"><img src="docs/icons/route.svg" width="32" height="32" alt="route"><br><sub>route</sub></td><td align="center" width="96"><img src="docs/icons/signpost.svg" width="32" height="32" alt="signpost"><br><sub>signpost</sub></td><td align="center" width="96"><img src="docs/icons/car.svg" width="32" height="32" alt="car"><br><sub>car</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/plane.svg" width="32" height="32" alt="plane"><br><sub>plane</sub></td><td align="center" width="96"><img src="docs/icons/sailboat.svg" width="32" height="32" alt="sailboat"><br><sub>sailboat</sub></td><td align="center" width="96"><img src="docs/icons/truck.svg" width="32" height="32" alt="truck"><br><sub>truck</sub></td><td align="center" width="96"><img src="docs/icons/bike.svg" width="32" height="32" alt="bike"><br><sub>bike</sub></td><td align="center" width="96"><img src="docs/icons/tent.svg" width="32" height="32" alt="tent"><br><sub>tent</sub></td><td align="center" width="96"><img src="docs/icons/mountain.svg" width="32" height="32" alt="mountain"><br><sub>mountain</sub></td><td align="center" width="96"><img src="docs/icons/door.svg" width="32" height="32" alt="door"><br><sub>door</sub></td><td align="center" width="96"><img src="docs/icons/bed.svg" width="32" height="32" alt="bed"><br><sub>bed</sub></td><td align="center" width="96"><img src="docs/icons/lamp.svg" width="32" height="32" alt="lamp"><br><sub>lamp</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/lifebuoy.svg" width="32" height="32" alt="lifebuoy"><br><sub>lifebuoy</sub></td></tr>
</table>

</details>

<details>
<summary><b>Nature & weather</b> &nbsp;<sub>16 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/leaf.svg" width="32" height="32" alt="leaf"><br><sub>leaf</sub></td><td align="center" width="96"><img src="docs/icons/tree.svg" width="32" height="32" alt="tree"><br><sub>tree</sub></td><td align="center" width="96"><img src="docs/icons/sprout.svg" width="32" height="32" alt="sprout"><br><sub>sprout</sub></td><td align="center" width="96"><img src="docs/icons/droplet.svg" width="32" height="32" alt="droplet"><br><sub>droplet</sub></td><td align="center" width="96"><img src="docs/icons/flame.svg" width="32" height="32" alt="flame"><br><sub>flame</sub></td><td align="center" width="96"><img src="docs/icons/snowflake.svg" width="32" height="32" alt="snowflake"><br><sub>snowflake</sub></td><td align="center" width="96"><img src="docs/icons/umbrella.svg" width="32" height="32" alt="umbrella"><br><sub>umbrella</sub></td><td align="center" width="96"><img src="docs/icons/wind.svg" width="32" height="32" alt="wind"><br><sub>wind</sub></td><td align="center" width="96"><img src="docs/icons/thermometer.svg" width="32" height="32" alt="thermometer"><br><sub>thermometer</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/cloud-rain.svg" width="32" height="32" alt="cloud-rain"><br><sub>cloud-rain</sub></td><td align="center" width="96"><img src="docs/icons/sunrise.svg" width="32" height="32" alt="sunrise"><br><sub>sunrise</sub></td><td align="center" width="96"><img src="docs/icons/waves.svg" width="32" height="32" alt="waves"><br><sub>waves</sub></td><td align="center" width="96"><img src="docs/icons/rainbow.svg" width="32" height="32" alt="rainbow"><br><sub>rainbow</sub></td><td align="center" width="96"><img src="docs/icons/fish.svg" width="32" height="32" alt="fish"><br><sub>fish</sub></td><td align="center" width="96"><img src="docs/icons/paw-print.svg" width="32" height="32" alt="paw-print"><br><sub>paw-print</sub></td><td align="center" width="96"><img src="docs/icons/crab.svg" width="32" height="32" alt="crab"><br><sub>crab</sub></td></tr>
</table>

</details>

<details>
<summary><b>Life & play</b> &nbsp;<sub>24 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/coffee.svg" width="32" height="32" alt="coffee"><br><sub>coffee</sub></td><td align="center" width="96"><img src="docs/icons/utensils.svg" width="32" height="32" alt="utensils"><br><sub>utensils</sub></td><td align="center" width="96"><img src="docs/icons/wine.svg" width="32" height="32" alt="wine"><br><sub>wine</sub></td><td align="center" width="96"><img src="docs/icons/cake.svg" width="32" height="32" alt="cake"><br><sub>cake</sub></td><td align="center" width="96"><img src="docs/icons/apple.svg" width="32" height="32" alt="apple"><br><sub>apple</sub></td><td align="center" width="96"><img src="docs/icons/ice-cream.svg" width="32" height="32" alt="ice-cream"><br><sub>ice-cream</sub></td><td align="center" width="96"><img src="docs/icons/dumbbell.svg" width="32" height="32" alt="dumbbell"><br><sub>dumbbell</sub></td><td align="center" width="96"><img src="docs/icons/dice.svg" width="32" height="32" alt="dice"><br><sub>dice</sub></td><td align="center" width="96"><img src="docs/icons/skull.svg" width="32" height="32" alt="skull"><br><sub>skull</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/ghost.svg" width="32" height="32" alt="ghost"><br><sub>ghost</sub></td><td align="center" width="96"><img src="docs/icons/robot.svg" width="32" height="32" alt="robot"><br><sub>robot</sub></td><td align="center" width="96"><img src="docs/icons/glasses.svg" width="32" height="32" alt="glasses"><br><sub>glasses</sub></td><td align="center" width="96"><img src="docs/icons/pill.svg" width="32" height="32" alt="pill"><br><sub>pill</sub></td><td align="center" width="96"><img src="docs/icons/heart-pulse.svg" width="32" height="32" alt="heart-pulse"><br><sub>heart-pulse</sub></td><td align="center" width="96"><img src="docs/icons/infinity.svg" width="32" height="32" alt="infinity"><br><sub>infinity</sub></td><td align="center" width="96"><img src="docs/icons/scan.svg" width="32" height="32" alt="scan"><br><sub>scan</sub></td><td align="center" width="96"><img src="docs/icons/qr-code.svg" width="32" height="32" alt="qr-code"><br><sub>qr-code</sub></td><td align="center" width="96"><img src="docs/icons/barcode.svg" width="32" height="32" alt="barcode"><br><sub>barcode</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/mouse-pointer.svg" width="32" height="32" alt="mouse-pointer"><br><sub>mouse-pointer</sub></td><td align="center" width="96"><img src="docs/icons/app-window.svg" width="32" height="32" alt="app-window"><br><sub>app-window</sub></td><td align="center" width="96"><img src="docs/icons/layout-dashboard.svg" width="32" height="32" alt="layout-dashboard"><br><sub>layout-dashboard</sub></td><td align="center" width="96"><img src="docs/icons/kanban.svg" width="32" height="32" alt="kanban"><br><sub>kanban</sub></td><td align="center" width="96"><img src="docs/icons/shapes.svg" width="32" height="32" alt="shapes"><br><sub>shapes</sub></td><td align="center" width="96"><img src="docs/icons/hexagon.svg" width="32" height="32" alt="hexagon"><br><sub>hexagon</sub></td></tr>
</table>

</details>

<details open>
<summary><b>AI</b> &nbsp;<sub>14 icons</sub></summary>

<br>

<table>
<tr><td align="center" width="96"><img src="docs/icons/sparkle-duo.svg" width="32" height="32" alt="sparkle-duo"><br><sub>sparkle-duo</sub></td><td align="center" width="96"><img src="docs/icons/neural-network.svg" width="32" height="32" alt="neural-network"><br><sub>neural-network</sub></td><td align="center" width="96"><img src="docs/icons/brain.svg" width="32" height="32" alt="brain"><br><sub>brain</sub></td><td align="center" width="96"><img src="docs/icons/thinking.svg" width="32" height="32" alt="thinking"><br><sub>thinking</sub></td><td align="center" width="96"><img src="docs/icons/prompt.svg" width="32" height="32" alt="prompt"><br><sub>prompt</sub></td><td align="center" width="96"><img src="docs/icons/ai-chip.svg" width="32" height="32" alt="ai-chip"><br><sub>ai-chip</sub></td><td align="center" width="96"><img src="docs/icons/waveform.svg" width="32" height="32" alt="waveform"><br><sub>waveform</sub></td><td align="center" width="96"><img src="docs/icons/vision.svg" width="32" height="32" alt="vision"><br><sub>vision</sub></td><td align="center" width="96"><img src="docs/icons/ask.svg" width="32" height="32" alt="ask"><br><sub>ask</sub></td></tr>
<tr><td align="center" width="96"><img src="docs/icons/generate-image.svg" width="32" height="32" alt="generate-image"><br><sub>generate-image</sub></td><td align="center" width="96"><img src="docs/icons/decision-tree.svg" width="32" height="32" alt="decision-tree"><br><sub>decision-tree</sub></td><td align="center" width="96"><img src="docs/icons/vector.svg" width="32" height="32" alt="vector"><br><sub>vector</sub></td><td align="center" width="96"><img src="docs/icons/chat-assistant.svg" width="32" height="32" alt="chat-assistant"><br><sub>chat-assistant</sub></td><td align="center" width="96"><img src="docs/icons/tokens.svg" width="32" height="32" alt="tokens"><br><sub>tokens</sub></td></tr>
</table>

</details>

<br>

## 🔧 How it works

An icon is a `&'static [Seg]`. A `Seg` is one of seven things (`M`, `L`, `C`, `Z`, `Circle`, `Rect`, `Dot`), and every coordinate is a single byte in tenths of a grid unit. A cubic curve costs 7 bytes.

```rust
pub const PLUS: Icon = Icon::new(&[M(120,50), L(120,190), M(50,120), L(190,120)]);
```

Drawing an icon walks the segments, flattens curves into short lines at a density that depends on the size in pixels, and hands the result to egui as ordinary line, circle and dot shapes. Round caps are always added, round joins once the stroke is thick enough to show them, and paths that fold back on themselves are split so egui's stroker never draws a miter spike.

<br>

## 🛠 Add an icon

Icons live in [`tools/icons_src.py`](tools/icons_src.py) as small SVG-like snippets: `path`, `circle`, `rect`, `line`, `polygon` and `dot`. Arcs and relative commands are fine, the generator converts them.

```python
("bookmark", P("M7 3h10a1 1 0 0 1 1 1v16.5l-6-4.2-6 4.2V4a1 1 0 0 1 1-1z")),
```

```bash
python tools/gen.py --preview --svgs   # rewrites src/icons.rs, tools/preview.html and docs/icons
cargo test                             # safe margin, unique names, no degenerate segments
```

<br>

## 📄 License

MIT. Use it, change it, ship it. See the [LICENSE](LICENSE) file for the full license text.

<div align="center">

<br>

<img src="docs/logo.svg" alt="" width="28" height="28">

<sub>Named after Ferris, the Rust crab. There is one in the set.</sub>

</div>
