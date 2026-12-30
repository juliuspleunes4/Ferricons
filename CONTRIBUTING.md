# Contributing to Ferricons

Thanks for helping. The most useful contribution is a new icon, so that is what most of this
page is about.

## Before you start

Ferricons stays small and consistent on purpose. Every icon has to earn its place:

- **One idea each.** No near duplicates and no variants of an existing icon (`file-plus`,
  `bell-off`, `user-check` and so on). If an idea is a combination of two icons, it usually
  does not need its own.
- **Recognisable at 16 px.** If it needs more detail than that to read, it is too complicated.
- **Useful in an app.** Think toolbars, menus, status messages and settings screens.

Not sure? Open an [icon request](../../issues/new?template=icon-request.yml) first and we
can talk it over before you draw anything.

## Setup

You need Rust (the minimum version is in `Cargo.toml`) and Python 3. There are no Python packages
to install.

```bash
git clone https://github.com/juliuspleunes4/Ferricons
cd Ferricons
cargo test
cargo run --release --example gallery
```

## Adding an icon

Icons live in [`tools/icons_src.py`](tools/icons_src.py). It holds one list per category, and each
icon is a name and a few SVG-like elements.

1. **Pick a category** in `tools/icons_src.py`, or add a new one at the end of the file.
2. **Draw the icon** as a string of elements. Supported are `path`, `circle`, `rect`, `line`,
   `polyline`, `polygon` and a custom `dot`. The helpers `P`, `C`, `R`, `D` and `poly` write them for you:

   ```python
   ("bookmark", P("M7 3h10a1 1 0 0 1 1 1v16.5l-6-4.2-6 4.2V4a1 1 0 0 1 1-1z")),
   ("search", C(11, 11, 7) + P("M20.5 20.5L16 16")),
   ```

   Paths can use `M L H V C S Q A Z`, absolute or relative. Arcs are converted for you. Write
   arc flags with spaces (`a2 2 0 0 1 4 0`).
3. **Generate** the Rust code and the previews:

   ```bash
   python tools/gen.py --preview --svgs
   ```

   This rewrites `src/icons.rs` (never edit it by hand), `tools/preview.html` and `docs/icons/`.
4. **Look at it.** Open `tools/preview.html`, and run the gallery to see it painted by egui at
   different sizes and weights. Check it at 16 px too.
5. **Test** with `cargo test`.
6. **Add it to the README** catalogue if you like. It is a list of the icons in `docs/icons`.

### Design rules

| Rule | Detail |
|---|---|
| Grid | 24 × 24, stroke only, geometry on the centre line |
| Safe margin | Keep every point at least 2 units from the edge. `cargo test` fails if you do not |
| Keylines | Circle radius 9, square 16 to 18, wide 18 × 14, tall 14 × 18 |
| Stroke | Drawn at weight 1.5, round caps and joins. Do not draw outlines or fills |
| Corners | Radius 2 on containers, 1 to 1.5 on small details |
| Detail spacing | Keep dots and ticks at least 2.5 units apart |
| Precision | Coordinates are stored in tenths of a unit, so one decimal is enough |
| Names | Lowercase, words joined by `-`, and unique. `check-circle` becomes `icons::CHECK_CIRCLE` |

Two things that cause trouble in the painter, so avoid them: a path that turns back on itself
at a sharp point (draw the two halves as separate paths, as `gift` does), and zero length
segments.

## Code changes

- Run `cargo fmt`, `cargo clippy --all-features --all-targets` and `cargo test --all-features`.
  CI runs the same checks.
- `src/icons.rs` is generated. Change `tools/icons_src.py` or `tools/gen.py` instead.
- Keep the crate dependency free apart from `egui`.
- A change that touches the public API needs a line in `CHANGELOG.md` under *Unreleased*.

## Commits and pull requests

Commit messages start with a type:

```
feat: add the globe-lock icon
docs: explain weights in the readme
chore: update egui to 0.39
```

Keep pull requests small. One new icon, or a few related ones, per pull request is ideal.
Include a screenshot from the gallery if you can.

## Releasing

For maintainers.

1. Bump `version` in `Cargo.toml`, and the compatibility table in the README if egui changed.
2. Move the *Unreleased* notes in `CHANGELOG.md` under the new version and date.
3. Run `cargo fmt --check`, `cargo clippy --all-features --all-targets` and `cargo test --all-features`.
4. Commit as `chore: release x.y.z`, then `cargo publish`.
5. Tag `vx.y.z` and create the GitHub release with the changelog notes.

## License

By contributing you agree that your work is released under the [MIT license](LICENSE).
