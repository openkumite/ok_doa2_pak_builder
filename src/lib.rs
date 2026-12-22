//! Dead or Alive 2 Hardcore's pak builder: the game's logic (`game/`, built into `logic/doa2.wasm`) and the player's own disc, as
//! `ok_doa2_converter` reads it, become one pak.

use anyhow::{ensure, Result};
use ok_doa2_converter::pack;
use ok_pak_common::builder::{Game, Input, Job, Kind, Out, Pak, PakBuilder, Renamed, Sources};

const LOGIC: &[u8] = include_bytes!("../logic/doa2.wasm");
const MANIFEST: &str = include_str!("../logic/manifest.json");

const GAME: Game = Game {
    id: "doa2",
    name: "Dead or Alive 2 Hardcore",
    stage: Some("ALPHA"),
    inputs: &[Input {
        id: "doa2",
        name: "Dead or Alive 2 Hardcore",
        about: "PlayStation 2, USA (SLUS-20071) or Japan (SLPS-25026).",
        choose: "Choose its disc image: the .cue (its .bin file beside it), .iso, .chd, or a .zip of it.",
        required: true,
        kind: Kind::Image,
        optional: &[],
    }],
};

pub struct Doa2;

impl PakBuilder for Doa2 {
    fn games(&self) -> &'static [Game] {
        &[GAME]
    }
    fn build(&self, game: &str, from: &Sources, job: &Job, out: &mut dyn Out) -> Result<()> {
        ensure!(game == GAME.id, "no game {game}");
        let disc = job.disc(from, GAME.id)?;
        let pak = Pak::new(MANIFEST, LOGIC, job, out)?;
        // (its list of fighters and stages lies beside its assets)
        let files = Renamed { to: &pak, name: &|path| Some(path.strip_prefix("assets/").unwrap_or(path).into()) };
        pack::convert_disc(&disc, &files, job.log)?;
        pak.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_logic_and_its_manifest_make_a_pak_of_the_game() {
        let file = std::env::temp_dir().join(format!("ok_doa2_{}.pak", std::process::id()));
        let manifest: kumite_pak::Manifest = serde_json::from_str(MANIFEST).unwrap();
        let pak = kumite_pak::Writer::new(std::fs::File::create(&file).unwrap(), &manifest, LOGIC).unwrap();
        pak.finish().unwrap();
        let made = kumite_pak::Pak::open(std::fs::File::open(&file).unwrap()).unwrap();
        std::fs::remove_file(&file).unwrap();
        assert_eq!((made.manifest().id.as_str(), made.manifest().name.as_str()), (GAME.id, GAME.name));
    }
}
