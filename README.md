# ok_doa2_pak_builder

Makes Dead or Alive 2 Hardcore's game pak for [OpenKumite](https://github.com/openkumite/openkumite) from your own disc.

[Download `doa2.builder`](https://github.com/openkumite/ok_doa2_pak_builder/releases/latest) and add it in OpenKumite (GAME DATA, GAME PAKS, ADD A PAK OR BUILDER), then choose your disc. Or make the pak from source:

```sh
sh build_logic.sh
cargo run --release -- doa2 doa2.pak --doa2 "/path/to/Dead or Alive 2 Hardcore.cue"
```

Open the pak with `openkumite doa2.pak`, or add it in the launcher. It holds data from your disc: keep it for your own use.

- `docs/`: [how to play](docs/playing.md) and how the logic is built
- `game/`: the game's logic (rules, menus, modes, picture)
- `build_logic.sh`: builds the logic as WASM into `logic/` (not in git), which goes into the pak
- `src/`: the pak builder. [ok_doa2_converter](https://github.com/openkumite/ok_doa2_converter) reads the disc

`sh check.sh` runs every check.
