# Changelog

All notable changes to Ferricons are written down here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.0.0] - 2026-12-31

First release.

### Added

- 303 stroke icons in 18 categories, drawn on a 24 × 24 grid: Arrows & navigation, Actions,
  Files & storage, Status & feedback, Media, Interface & objects, Developer, Code & systems,
  Time, Tools & craft, Text & reading, Devices & media, Communication, Commerce & work,
  Places & travel, Nature & weather, Life & play and AI.
- `Icon`, `Seg` and `Weight`: icons are `const` slices of 7 byte path segments, with a stroke
  weight of Light (1.25), Regular (1.5), Bold (2.0) or any custom value.
- `Icon::walk`, a renderer agnostic walker that flattens icons into polylines, circles and dots.
- egui integration behind the default `egui` feature: `Icon::paint`, `IconWidget`,
  `IconButton` (ghost, framed, selected, with optional text) and the `UiIconExt` methods
  `icon`, `icon_button` and `icon_label`.
- `Icon::to_svg` behind the optional `svg` feature.
- `icons::ALL` and `icons::CATEGORIES` for pickers and galleries.
- `gallery` and `showcase` examples.
- `tools/gen.py`, which builds `src/icons.rs` from `tools/icons_src.py`.

[Unreleased]: https://github.com/juliuspleunes4/Ferricons/compare/v1.0.0...HEAD
[1.0.0]: https://github.com/juliuspleunes4/Ferricons/releases/tag/v1.0.0
