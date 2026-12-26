//! A match on DOA2's rules, from its choices (round::start), then `doa2::frame` every 60th of a second (rounds, K.O.,
//! replay, win as the game runs them), drawn from the fight's own bones and camera, 16:9 (the game's vertical field of
//! view kept: Hor+).
//! Sound (audio/sound.json): the sounds the move scripts ask for (the queue 0x531870, equal to the game's per frame),
//! the announcer by the messages [64E4F1] / [64E4F3] the round sets, the VS music by the game's rotation.
//! The CPU (`doa2::cpu`, the game's own AI) is at the options' NORMAL.
//! The stages' sounds (their banks: the converter's `stages`) are asked by the rules' stage tasks (`Fight::heard`).
//! shortcut: no menus of the game's own, the sounds' pans (0x2B0B18) not played; upgrade: the game's menu.json.
use crate::arena::Arena;
use crate::gpu::{Camera, Renderer, SkinnedModel};
use crate::rules as doa2;
use crate::rules::chooser::{Common, Fighter};
use crate::rules::commands::{Fight, Heard};
use crate::rules::ground::Ground;
use anyhow::{Context, Result};
use glam::{Mat4, Vec3};
use kumite_sdk::{button, ui::Painter};
use ok_pak_assets::sound::{Sound, Track};
use ok_pak_assets::Character;
use serde_json::Value;
use std::path::Path;

/// The fighters: their fight data's name, costume prefix, character id (the game's, 0x5A5AE0 + 1 a side) and name.
pub const ROSTER: [(&str, &str, u8, &str); 14] = [
    ("kasumi", "kas", 5, "KASUMI"),
    ("ayane", "aya", 13, "AYANE"),
    ("zack", "zac", 0, "ZACK"),
    ("tina", "tin", 1, "TINA"),
    ("janlee", "jan", 2, "JANN LEE"),
    ("karate", "kte", 3, "EIN"),
    ("ryu", "ryu", 4, "RYU HAYABUSA"),
    ("genfu", "gen", 6, "GEN FU"),
    ("hika", "hik", 7, "HELENA"),
    ("bayman", "bay", 8, "LEON"),
    ("bass", "bas", 9, "BASS"),
    ("leifang", "lei", 12, "LEI FANG"),
    ("tengu", "tng", 17, "TENGU"),
    ("sambo", "sam", 24, "BAYMAN"),
];

/// What the pack offers: each fighter's costumes (the game's numbers) and their folders (`zac01`), the stages (`stageNN`).
pub struct Choices {
    pub(crate) costumes: Vec<Vec<u8>>,
    pub(crate) folders: Vec<Vec<String>>,
    pub(crate) stages: Vec<String>,
}

impl Choices {
    pub fn of(root: &Path) -> Result<Choices> {
        let m = doa2::manifest(root)?;
        let list = |k: &str| -> Vec<String> { m[k].as_array().map(|v| v.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default() };
        let (fighters, stages) = (list("fighters"), list("stages"));
        // (a costume's folder by 0x2EF710's table, common.json "costumes": the game's rows whose folder is the fighter's own
        // and not an earlier row's (the others fall back on kas00, aya00, bay01); folder NN = costume NN in packs before it)
        let common: Value = serde_json::from_slice(&kumite_fs::read(&root.join("gameplay/common.json"))?).context("gameplay/common.json: not JSON")?;
        let folders: Vec<Vec<String>> = ROSTER
            .iter()
            .map(|r| match common["costumes"][usize::from(r.2)].as_array() {
                Some(rows) => rows.iter().map(|f| f.as_str().unwrap_or_default().to_string()).collect(),
                None => (0..100).map(|n| format!("{}{n:02}", r.1)).collect(),
            })
            .collect();
        let costumes = ROSTER
            .iter()
            .zip(&folders)
            .map(|(r, f)| (0..f.len()).filter(|&c| f[c].starts_with(r.1) && fighters.contains(&f[c]) && !f[..c].contains(&f[c])).filter_map(|c| u8::try_from(c).ok()).collect())
            .collect();
        // (only the stages whose ground reads: stage25's does not yet)
        let index: Value = serde_json::from_slice(&kumite_fs::read(&root.join("stage_data/index.json"))?).context("stage_data/index.json: not JSON")?;
        let reads = |st: &String| -> Option<()> {
            let data = kumite_fs::read(&root.join("stage_data").join(index[st.as_str()]["file"].as_str()?)).ok()?;
            Ground::new(&index[st.as_str()]["ground"][0], &data).map(|_| ())
        };
        // (the arenas of VERSUS's stage list, stage_data's "vs"; all in packs before it: stage 14, a 3 m set, is not one)
        let old = index.as_object().is_some_and(|i| i.values().all(|e| e.get("vs").is_none()));
        let stages: Vec<String> = stages.into_iter().filter(|st| (old || index[st.as_str()]["vs"] == true) && reads(st).is_some()).collect();
        anyhow::ensure!(!stages.is_empty(), "the Dead or Alive 2 pack has no stages");
        Ok(Choices { costumes, folders, stages })
    }

    /// The fighter and the costume drawn from this folder.
    pub(crate) fn costume(&self, folder: &str) -> Option<(usize, u8)> {
        let k = ROSTER.iter().position(|r| folder.starts_with(r.1))?;
        Some((k, *self.costumes[k].iter().find(|&&c| self.folders[k][usize::from(c)] == folder)?))
    }
}

/// A match's choices: roster indexes, costume numbers, a stage of [`Choices::stages`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Pick {
    pub fighter: [usize; 2],
    pub costume: [u8; 2],
    pub stage: usize,
}

/// A side's PS2 pad bits (0x5A5AE4 +4: active high) from the engine's: the directions, and the four buttons by their
/// places on the pad (KEY CONFIGURATION's square / triangle / cross / circle = DOA2's FREE / P / F+P / K); L1 / L2 are
/// L and R1 / R2 are F+P+K in the PS2 driver's configuration.
pub(crate) fn ps2(pad: u16) -> u16 {
    let [f, p, fp, k] = button::ATTACKS;
    let [l1, l2, r1, r2] = button::SHOULDERS;
    let bits = [(button::LEFT, 0x8000), (button::DOWN, 0x4000), (button::RIGHT, 0x2000), (button::UP, 0x1000), (f, 0x80), (p, 0x10), (fp, 0x40), (k, 0x20), (l1, 4), (l2, 1), (r1, 8), (r2, 2)];
    bits.iter().fold(0, |v, &(b, x)| if pad & b != 0 { v | x } else { v })
}

/// The same from a pad script's.
pub(crate) fn ps2_pad(p: ok_pak_common::input::Pad) -> u16 {
    let bit = |on: bool, b: u16| if on { b } else { 0 };
    ps2(bit(p.left, button::LEFT) | bit(p.down, button::DOWN) | bit(p.right, button::RIGHT) | bit(p.up, button::UP) | u16::from(p.buttons & 15))
}

pub(crate) fn play_sound(s: &Sound) {
    if let Some(path) = s.file.to_str() {
        kumite_sdk::sound_file(kumite_sdk::SoundFile { path, volume: s.volume, speed: s.speed, voice: s.voice, loop_at: s.loop_at });
    }
}

pub(crate) fn play_music(track: Option<&Track>) {
    kumite_sdk::music_file(track.and_then(|t| Some(kumite_sdk::MusicFile { path: t.file.to_str()?, gain: t.gain, looped: t.looped, start: t.start, loop_at: t.loop_at })));
}

/// The PS2's levels over OpenKumite's volumes (music 0.55, effects 0.9), measured in PCSX2 (doa2core RE.md M3): a
/// bank sample plays at about 0.74 of its split x sample volume, the music at 0.92 of full scale.
const SE_LEVEL: f64 = 0.74 / 0.9;
const MUSIC_LEVEL: f32 = 0.92 / 0.55;
/// Cross-fight mixes this track with voices and impacts from other games.
/// Match the Night Rig recording, 7.7 dB below the standalone DOA2 mix.
const CROSSOVER_MUSIC_LEVEL: f32 = 0.38 / 0.55;

/// What a VS fight plays: the converter's audio/sound.json (FORMATS.md "Sound"); without it the fight is silent.
pub struct Sounds {
    dir: std::path::PathBuf,
    j: Value,
}

impl Sounds {
    pub fn load(root: &Path) -> Option<Sounds> {
        let dir = root.join("audio");
        match kumite_fs::read(&dir.join("sound.json")).map_err(anyhow::Error::from).and_then(|b| Ok(serde_json::from_slice(&b)?)) {
            Ok(j) => Some(Sounds { dir, j }),
            Err(e) => {
                kumite_sdk::log(&format!("DOA2 sound: {e:#}"));
                None
            }
        }
    }

    fn sound(&self, file: &Value, volume: f64, speed: f64) -> Option<Sound> {
        Some(Sound { file: self.dir.join(file.as_str()?), volume: volume as f32, speed: speed as f32, voice: None, loop_at: None })
    }

    /// A streamed sound by its ROM_00.BIN file index (0x2B23A8 / 0x2B2410).
    fn file(&self, index: u32) -> Option<Sound> {
        self.sound(&self.j["files"][index.to_string()], 1.0, 1.0)
    }

    /// Sound `id` (0x2B0928 / 0x2B0A88) in a fight of characters `chr`: 0x8000 + k the English stream k; below 0x37
    /// fight_se1's note id + 12, below 0x1000 fight_se2's; else the bank whose sound id is id & 0xFF00 (a fighter's
    /// voices, 0x4000 stage `stage`'s), note (id + 12) & 0x7F.
    pub fn of(&self, id: u32, chr: [u8; 2], stage: u8) -> Vec<Sound> {
        if id >= 0x8000 {
            let index = self.j["streams"][(id & 0x7FFF) as usize].as_u64();
            return index.and_then(|i| self.file(i as u32)).into_iter().collect();
        }
        let bank = match id {
            0..0x37 => Some("fight_se1"),
            0x37..0x1000 => Some("fight_se2"),
            0x4000..0x4100 => self.j["stages"][stage.to_string()].as_str(),
            _ => chr.iter().map(|c| &self.j["voices"][c.to_string()]).find(|v| v["id"].as_u64() == Some(u64::from(id & 0xFF00))).and_then(|v| v["bank"].as_str()),
        };
        let Some(bank) = bank else { return Vec::new() };
        let layers = self.j["banks"][bank][((id + 12) & 0x7F).to_string()].as_array().cloned().unwrap_or_default();
        let one = |l: &Value| Some(Sound { loop_at: l["loop"].as_f64(), ..self.sound(&l["file"], l["gain"].as_f64()? * SE_LEVEL, l["speed"].as_f64()?)? });
        layers.iter().filter_map(one).collect()
    }

    pub fn crossover_music(&self) -> Option<Track> {
        let mut track = self.music(0)?;
        track.gain = CROSSOVER_MUSIC_LEVEL;
        Some(track)
    }

    /// The music of the `n`th VS match: [64E32A] steps through 0x4F0E28's 12 characters, each one's track 0x4F08C8
    /// (0x276658 with [64E4E0] 1: VS).
    pub fn music(&self, n: u32) -> Option<Track> {
        let chr = self.j["vs_bgm"][(n % 12) as usize].as_u64()?;
        let bgm = self.j["bgm_of_chr"][chr as usize].as_u64()?;
        let stem = self.j["bgm"][bgm as usize].as_str()?;
        Some(Track { gain: MUSIC_LEVEL, ..Track::plain(&self.dir.join(format!("music/{stem}.flac")), true) })
    }
}

/// A side's voice sounds keep `VOICES` of the engine's voices, so that one runs over the next but its last can be cut
/// (0x5A5A30: the note it keyed on last); the stage's sounds have the `VOICES` after both sides'.
const VOICES: u8 = 8;

#[derive(Clone, Default)]
pub struct Voices {
    next: [u8; 3],
    last: [Vec<u8>; 2],
}

/// The stage's sounds stopped: a match over, the next one's.
pub(crate) fn silence() {
    let mut out = Vec::new();
    Voices::default().play(Heard::StageCut, |_| Vec::new(), &mut out);
    out.iter().for_each(play_sound);
}

impl Voices {
    /// What `h` starts (`of`: a sound id's) and stops, into `out`. shortcut: a paused fight's queue (kept by the
    /// original) sounds again each frame; no pause menu yet, upgrade with it.
    pub fn play(&mut self, h: Heard, of: impl Fn(u16) -> Vec<Sound>, out: &mut Vec<Sound>) {
        let off = |v: u8| Sound { file: Default::default(), volume: 0.0, speed: 1.0, voice: Some(v), loop_at: None };
        let mut take = |k: usize| {
            let v = k as u8 * VOICES + self.next[k];
            self.next[k] = (self.next[k] + 1) % VOICES;
            Some(v)
        };
        match h {
            Heard::Cut(p) => out.extend(self.last[p].drain(..).map(off)),
            Heard::StageCut => out.extend((2 * VOICES..3 * VOICES).map(off)),
            Heard::Stage(id) => out.extend(of(id).into_iter().map(|s| Sound { voice: if id < 0x4000 { None } else { take(2) }, ..s })),
            // (0x2B0B18 keeps the banks' notes below 0x2000: a fighter's own voice)
            Heard::Fighter(p, id @ 0x1000..0x2000) => {
                let sounds: Vec<_> = of(id).into_iter().map(|s| Sound { voice: take(p), ..s }).collect();
                self.last[p] = sounds.iter().filter_map(|s| s.voice).collect();
                out.extend(sounds);
            }
            Heard::Fighter(_, id) => out.extend(of(id)),
        }
    }
}

/// The announcer's file (ROM_00.BIN index, sound/sys/) when the round shows message [64E4F3] (0x2D52B4.., 0x2D5430:
/// K.O., time over, double K.O., the perfect ones) or [64E4F1] (0x270238: GET READY, FIGHT; 0x269564: WINNER).
fn announced(e4f1: u8, e4f3: u8, was: (u8, u8)) -> Option<u32> {
    let by_e4f3 = match e4f3 {
        5 => Some(0x507),
        7 => Some(0x508),
        0xC => Some(0x500),
        0xE => Some(0x505),
        0xF => Some(0x506),
        _ => None,
    };
    let by_e4f1 = match e4f1 {
        4 => Some(0x50B),
        8 => Some(0x509),
        _ => None,
    };
    by_e4f3.filter(|_| e4f3 != was.1).or(by_e4f1.filter(|_| e4f1 != was.0))
}

/// A match: the fight and what draws it.
pub struct Bout {
    d: [Fighter; 2],
    c: Common,
    pub f: Fight,
    before: [u16; 2],
    chars: [Character; 2],
    /// The costumes' chains (cords, ponytails, ...), moved each frame as 0x22B538 does (None until the first).
    chains: [doa2::chains::Chains; 2],
    chains_on: bool,
    /// The costumes' cloths (skirts, coat tails, Tengu's fan), moved with the chains, and the body parts they are in.
    cloths: [(doa2::cloth::Cloths, Vec<usize>); 2],
    bodies: [Vec<(bool, SkinnedModel, Vec<u32>)>; 2],
    /// The costumes' face and hand targets (`<id>.face.json`; none in packs before them), the parts they move and the
    /// weights and hands they were last drawn with.
    faces: [(doa2::face::Targets, Vec<usize>); 2],
    faces_shown: [Option<([[f32; 24]; 2], [doa2::face::Hand; 2], f32)>; 2],
    /// The stage they are on.
    arena: Arena,
    /// the fighters' lights' task (crate::rules::light) and the stage's and the fighters' lights after the last frame
    light: doa2::light::Director,
    lights: Option<[doa2::light::Lights; 2]>,
    /// the costumes' shadow chunks, [652D94] (the shadows' level) and the last frame's way and darkness (crate::rules::shadow)
    shadows: [crate::front::Shadows; 2],
    shadow_level: u16,
    shade: Option<([f32; 4], u8)>,
    pub names: [&'static str; 2],
    sounds: Option<Sounds>,
    /// [64E4F1] / [64E4F3] the frame before (the announcer speaks on a change)
    said: (u8, u8),
    /// The engine's voices: per side those of its last voice sound and the next to take (`VOICES` each), the stage's.
    voices: Voices,
    /// the HUD task (its last frame's sprites) and their pictures (None: the pack has no hud/)
    hud: doa2::hud::Hud,
    art: Option<crate::hud::Hud>,
}

impl Bout {
    pub fn load(r: &Renderer, root: &Path, ch: &Choices, pick: Pick, seed: u32, cpu: [bool; 2]) -> Result<Bout> {
        let json = |name: &str| -> Result<Value> { serde_json::from_slice(&kumite_fs::read(&root.join(name))?).with_context(|| format!("{name}: not JSON")) };
        let index = json("motion/index.json")?;
        let mot = |name: &str| -> Result<doa2::mot::Mot> {
            let file = index[name].as_str().with_context(|| format!("motion/index.json: no {name}"))?;
            Ok(doa2::mot::Mot(kumite_fs::read(&root.join("motion").join(file))?))
        };
        let who = pick.fighter.map(|k| ROSTER.get(k).copied().unwrap_or(ROSTER[0]));
        let fighter = |k: usize| -> Result<Fighter> {
            let mut d = Fighter::from_json(&json(&format!("gameplay/{}.json", who[k].0))?).with_context(|| format!("gameplay/{}.json: not a fighter's", who[k].0))?;
            d.mot = mot(who[k].0)?;
            Ok(d)
        };
        let mut d = [fighter(0)?, fighter(1)?];
        let mut c = Common::from_json(&json("gameplay/common.json")?).context("gameplay/common.json: not the common tables")?;
        c.mot = mot("common")?;
        c.camera.bytes = kumite_fs::read(&root.join("gameplay/camera.bin"))?;
        let stage = ch.stages.get(pick.stage).context("no such stage")?;
        let mut arena = Arena::load(r, root, stage)?;
        let folder = |k: usize| ch.folders.get(pick.fighter[k]).and_then(|f| f.get(usize::from(pick.costume[k]))).cloned().unwrap_or_default();
        let ids = [folder(0), folder(1)];
        let setup = doa2::setup(root, [&ids[0], &ids[1]], stage)?;
        let m = doa2::round::Match { chr: who.map(|w| w.2), costume: pick.costume, stage: arena.number, seed, blink: [54, 120], cpu };
        let f = doa2::round::start(&m, &c, &arena.grounds[0]);
        let chars = [Character::load(&setup.fighters[0])?, Character::load(&setup.fighters[1])?];
        let chains = setup.fighters.each_ref().map(|f| crate::front::chains_of(f));
        let bodies = [crate::front::body(r, &chars[0]), crate::front::body(r, &chars[1])];
        let faces = [0, 1].map(|k| crate::front::face_of(&setup.fighters[k], &bodies[k]));
        let cloths = [0, 1].map(|k| crate::front::cloths_of(&setup.fighters[k], &bodies[k]));
        let shadows = setup.fighters.each_ref().map(|f| crate::front::shadows_of(f));
        (d[0].chest, d[1].chest) = (faces[0].0.chest, faces[1].0.chest);
        arena.begin(&f);
        let art = crate::hud::Hud::load(root, who.map(|w| w.2));
        if art.is_none() {
            kumite_sdk::log("hud/index.json: missing or not the HUD's (convert the game again): no HUD");
        }
        Ok(Bout {
            d,
            c,
            f,
            before: [0; 2],
            chars,
            chains,
            chains_on: false,
            cloths,
            shadows,
            shadow_level: 0xFF,
            shade: None,
            bodies,
            faces,
            faces_shown: [None; 2],
            arena,
            light: Default::default(),
            lights: None,
            names: who.map(|w| w.3),
            sounds: Sounds::load(root),
            said: (0xFF, 0xFF),
            voices: Voices::default(),
            hud: doa2::hud::Hud { widths: art.as_ref().map(|a| a.widths()).unwrap_or_default(), ..Default::default() },
            art,
        })
    }

    /// One frame from both sides' PS2 pad bits.
    pub fn step(&mut self, held: [u16; 2]) {
        let pads = [0, 1].map(|p| doa2::input::Pad::from_pad(held[p], self.before[p]));
        self.before = held;
        self.arena.begin(&self.f);
        doa2::frame(&mut self.f, [&self.d[0], &self.d[1]], &self.c, &self.arena.grounds, pads, Some(&mut self.hud));
        self.arena.step(&mut self.f);
        self.lights = self.c.light.as_ref().map(|t| [doa2::light::stage(t, &self.f), self.light.frame(t, &self.f)]);
        self.shade = self.c.light.as_ref().and_then(|t| doa2::shadow::light(&self.f, &doa2::light::records(t, &self.f)[1], &mut self.shadow_level));
        // (the ground the fight is on after the frame, as crate::rules::frame takes it)
        let g = self.arena.ground(&self.f);
        // shortcut: the chains reset once, at the match's first frame; upgrade: where the game resets them (rounds?)
        // (0x234EE0: a side off the stage, +0x53 0 (the other's intro turn, the loser in the win pose), is neither
        // drawn nor its chains stepped)
        for (p, c) in self.chains.iter_mut().enumerate().filter(|(p, _)| self.f.sides[*p].b53 != 0) {
            let bones = &self.f.sides[p].sk.bones;
            let inv: Vec<_> = bones.iter().take(15).map(doa2::vmath::Mat::rigid_inverse).collect();
            if self.chains_on {
                c.step(bones, &inv, g);
            } else {
                c.reset(bones, &inv, g);
            }
            let cl = &mut self.cloths[p].0;
            let body = doa2::cloth::Body { bones, inv: &inv, held: cl.held(bones) };
            cl.frame(!self.chains_on, &body, g, &self.f.sides[p]);
        }
        self.chains_on = true;
    }

    /// What the last frame made heard: both sides' sounds queued (0x29CA40, at most 4 each), the announcer.
    pub fn heard(&mut self) -> Vec<Sound> {
        let Some(s) = &self.sounds else { return Vec::new() };
        let chr = [self.f.sides[0].chr, self.f.sides[1].chr];
        let sides = self.f.sides.iter().enumerate().flat_map(|(p, d)| {
            let cut = (d.sc.s4 != 0).then_some(Heard::Cut(p));
            cut.into_iter().chain(d.sc.sounds.iter().take(d.sc.sn as usize).map(move |&id| Heard::Fighter(p, id as u16)))
        });
        let mut v = Vec::new();
        for h in sides.chain(self.f.heard.iter().copied()) {
            self.voices.play(h, |id| s.of(id.into(), chr, self.f.e2e0), &mut v);
        }
        v.extend(announced(self.f.e4f1, self.f.e4f3, self.said).and_then(|i| s.file(i)));
        self.said = (self.f.e4f1, self.f.e4f3);
        v
    }

    /// The music of this match, the `n`th of the session.
    pub fn music(&self, n: u32) -> Option<Track> {
        self.sounds.as_ref()?.music(n)
    }

    /// The match is over: its end's menu (0x26E6B8) is up.
    pub fn over(&self) -> bool {
        matches!(self.f.win.0, 6 | 7)
    }

    /// FNV-1a of the fight's state (its Debug text: every field; the replay ring's is empty).
    pub fn hash(&self) -> u64 {
        format!("{:?}", self.f).bytes().fold(0xCBF2_9CE4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01B3))
    }

    pub fn draw(&mut self, r: &mut Renderer) -> Result<()> {
        for k in 0..2 {
            // (the game's bone matrices are row vectors: their rows are glam's columns)
            let bones = &self.f.sides[k].sk.bones;
            let mut nodes: Vec<Mat4> = (0..self.chars[k].nodes.len()).map(|b| bones.get(b).map_or(Mat4::IDENTITY, |m| Mat4::from_cols_slice(&m.0.concat()))).collect();
            let inv: Vec<_> = bones.iter().take(15).map(doa2::vmath::Mat::rigid_inverse).collect();
            for (j, m) in self.chains[k].joints(bones, &inv) {
                if let Some(n) = nodes.get_mut(j) {
                    *n = Mat4::from_cols_slice(&m.0.concat());
                }
            }
            let skin = self.chars[k].skin_matrices(&nodes, Mat4::IDENTITY);
            for (_, m, _) in &self.bodies[k] {
                r.update_bones(m, &skin);
            }
            // the face's, hands' and chest's vertices moved by their weights and poses when they change (0x238D70: the
            // channel's +0x130; the hands' +0x44); the cloths' each frame
            let hands = self.f.hands[k].map(|h| h.shown());
            let shown = Some((self.f.faces[k].map(|m| m.weights), hands, self.f.chests[k].out));
            let (cl, parts) = &self.cloths[k];
            if shown != self.faces_shown[k] || !parts.is_empty() {
                self.faces_shown[k] = shown;
                let placed = crate::front::cloth_places(cl, &self.chars[k], &skin);
                crate::front::face(r, &self.chars[k], &self.bodies[k], &self.faces[k], &self.f.faces[k], &hands, self.f.chests[k].out, (&placed, parts));
            }
        }
        let cam = &self.f.cam;
        let mut camera = Camera::new(Vec3::from(cam.e480), Vec3::from(cam.e490), cam.e4a0.to_radians());
        // (the game's frame starts with a black 640x448 sprite: behind the stage is black)
        camera.background = Some([0, 0, 0]);
        // (the GS modulates, fogs and blends the VU1's byte colours: the frame's bytes)
        camera.gamma = true;
        camera.clip = Some(doa2::stage::CLIP);
        camera.strips_depth = true;
        camera.light = self.lights.as_ref().map(|l| crate::front::fighter_light(&l[0]));
        if let Some([stage, own]) = &self.lights {
            for b in &self.bodies {
                crate::front::own_lights(r, b, stage, own);
            }
        }
        if let Some(t) = &self.c.light {
            crate::front::set_fog(&mut camera, t, &self.f);
        }
        // 0x23ECB0: the drawn sides' shadows (shortcut: [64F2C0 + p] / [64F2C8 + 4p], a side faded under 0.1, not ported)
        let g = self.arena.ground(&self.f);
        let chunks = self.shade.map_or_else(Vec::new, |(way, d)| {
            (0..2)
                .filter(|&p| self.f.sides[p].b53 != 0)
                .flat_map(|p| doa2::shadow::places(&self.f.sides[p].sk.bones, way, g, self.f.e2e0).map(|at| crate::front::shadow_chunks(&self.shadows[p], &at, d)).unwrap_or_default())
                .collect()
        });
        r.set_shadow_volumes(chunks);
        let statics = self.arena.draw(r, &self.f, self.names);
        // both fighters' opaque parts before any blended one
        let on = |p: &usize| self.f.sides[*p].b53 != 0;
        let mut models: Vec<&(bool, SkinnedModel, Vec<u32>)> = self.bodies.iter().enumerate().filter(|(p, _)| on(p)).flat_map(|(_, b)| b).collect();
        models.sort_by_key(|m| m.0);
        let models: Vec<&SkinnedModel> = models.into_iter().map(|m| &m.1).collect();
        r.render_with(&camera, &[], &statics, &models, None, &[], None)?;
        Ok(())
    }

    /// The HUD (crate::hud).
    pub fn hud(&mut self, painter: &Painter) {
        if let Some(a) = self.art.as_mut() {
            a.draw(painter, &self.hud.sprites);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stages_sounds_come_from_its_bank_and_a_voice_is_cut_alone() {
        let note = |f: &str, l: Option<f64>| serde_json::json!([{"file": f, "speed": 1.0, "gain": 1.0, "loop": l}]);
        let j = serde_json::json!({"stages": {"37": "ironhell"}, "voices": {"5": {"bank": "kasumi", "id": 0x1000}},
            "banks": {"ironhell": {"12": note("a", Some(0.25))}, "kasumi": {"12": note("b", None)}, "fight_se1": {"18": note("c", None)}}});
        let sounds = Sounds { dir: "audio".into(), j };
        let of = |id: u16| sounds.of(id.into(), [5, 13], 37);
        assert_eq!(of(0x4000)[0].loop_at, Some(0.25));
        // (a stage without a bank, a pak from before the banks)
        assert!(sounds.of(0x4000, [5, 13], 2).is_empty());
        let (mut v, mut out) = (Voices::default(), Vec::new());
        for h in [Heard::Fighter(1, 0x1000), Heard::Fighter(1, 0x1000), Heard::Stage(0x4000), Heard::Stage(6), Heard::Cut(1), Heard::Cut(1)] {
            v.play(h, of, &mut out);
        }
        // both cries run on, the last one is cut (once); the stage's has its own voice, a blast none
        assert_eq!(out.iter().map(|s| s.voice).collect::<Vec<_>>(), [Some(8), Some(9), Some(16), None, Some(9)]);
        assert_eq!(out[4].file, std::path::PathBuf::new());
    }

    #[test]
    fn crossover_changes_only_the_music_gain() {
        let sounds = Sounds { dir: "audio".into(), j: serde_json::json!({"vs_bgm": [0], "bgm_of_chr": [0], "bgm": ["theme"]}) };
        let mut cross = sounds.crossover_music().unwrap();
        let original = sounds.music(0).unwrap();
        assert!((0.55 * cross.gain - 0.38).abs() < 1e-6);
        assert!((0.55 * original.gain - 0.92).abs() < 1e-6);
        cross.gain = original.gain;
        assert_eq!(cross, original);
    }

    #[test]
    fn the_pad_bits_are_the_ps2_drivers() {
        // left + up, square (FREE) + circle (K)
        let p = ok_pak_common::input::Pad { left: true, up: true, buttons: 1 | 8, ..Default::default() };
        assert_eq!(ps2_pad(p), 0x8000 | 0x1000 | 0x80 | 0x20);
        assert_eq!(button::SHOULDERS.map(ps2), [4, 1, 8, 2]);
    }
}
