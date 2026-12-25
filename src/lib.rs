//! Dead or Alive 2 Hardcore's pak builder: the game's logic (`game/`, built into `logic/doa2.wasm`) and the player's own disc, as
//! `ok_doa2_converter` reads it, become one pak.

use anyhow::{ensure, Result};
use ok_doa2_converter::pack;
use ok_pak_common::builder::{Game, Input, InputKind, Job, Out, Pak, PakBuilder, Renamed, Sources};

const LOGIC: &[u8] = include_bytes!("../logic/doa2.wasm");

pub const GAME: Game = Game {
    id: "doa2",
    name: "Dead or Alive 2 Hardcore",
    // (the builder's: OpenKumite offers a pak its new logic only when they differ)
    version: env!("CARGO_PKG_VERSION"),
    data: 0,
    stage: Some("ALPHA"),
    inputs: &[Input {
        id: "doa2",
        name: "Dead or Alive 2 Hardcore",
        about: "PlayStation 2, USA (SLUS-20071) or Japan (SLPS-25026).",
        choose: "Choose its disc image: the .cue (its .bin file beside it), .iso, .chd, or a .zip of it.",
        required: true,
        kind: InputKind::Image,
        types: &[],
        bytes: 750_000_000,
        optional: &[],
    }],
};

pub struct Doa2;

impl PakBuilder for Doa2 {
    fn games(&self) -> &'static [Game] {
        &[GAME]
    }
    fn logic(&self) -> &'static [u8] {
        LOGIC
    }
    fn build(&self, game: &str, from: &Sources, job: &Job, out: &mut dyn Out) -> Result<()> {
        ensure!(game == GAME.id, "no game {game}");
        let disc = job.disc(from, GAME.id)?;
        let pak = Pak::new(&GAME, LOGIC, job, out)?;
        // (its list of fighters and stages lies beside its assets)
        let files = Renamed { to: &pak, name: &|path| Some(path.strip_prefix("assets/").unwrap_or(path).into()) };
        pack::convert_disc(&disc, &files, job.log)?;
        pak.finish()
    }
}
