//! A stage with what its draw code keeps from frame to frame: its floors, its scenery and moving pieces, and the stage
//! under it where a fall leads to one. The matches and the Cross-fight play on the same.
use crate::front::Scenery;
use crate::gpu::{Renderer, StaticMesh};
use crate::rules as doa2;
use crate::rules::commands::Fight;
use crate::rules::ground::Ground;
use anyhow::{Context, Result};
use ok_pak_assets::Stage;
use serde_json::Value;
use std::path::Path;

pub struct Arena {
    pub number: u8,
    /// The stage's grounds by [64E313] (its tiers), then the stage below's four.
    pub grounds: Vec<Ground>,
    scenery: Scenery,
    /// The stage below, and whether the fight is there ([64E34E]).
    lower: Option<Scenery>,
    /// stage 9's clock [6530E8] before the frame (crate::rules::stage::Nine::of)
    clock: i32,
    /// stage 9's intro tables (its data file's; None: drawn without the intro)
    intro: Option<doa2::stage::Intro>,
    /// Unpaused game ticks for stage 14's flip-books and stage 5's fans.
    drawn: u32,
    notice_tick: u32,
    /// stage 10's curtain lights 0x682FE0 (1 lit; crate::rules::stage::ten_lights)
    lit: [u8; 9],
    /// stage 37's gates' height (None: before the stage's load)
    // shortcut: kept from the match's first round (the game's load sets it each round, 0 once a round is won: it has sunk by then)
    gate: Option<f32>,
    /// stage 19's fences' fade [gp+0x8E0] and the round it was loaded in (0x335198: each round)
    // shortcut: [gp+0x8FB] taken as [64E4DF] 0 (0x339F38's [64E4DA] case not kept)
    fade19: Option<(u8, u8)>,
    fences: Vec<(u32, doa2::vmath::Mat, f32)>,
    /// stage 38's draw tables (the stage's "storm")
    storm: doa2::stage::StormTables,
    /// stage 38's bolts before the frame (crate::rules::stage::thirty_eight)
    bolts: [(u16, i32); 6],
}

impl Arena {
    /// `stage`: `stage36`, from the pack's game root.
    pub fn load(r: &Renderer, root: &Path, stage: &str) -> Result<Self> {
        let index: Value = serde_json::from_slice(&kumite_fs::read(&root.join("stage_data/index.json"))?).context("stage_data/index.json: not JSON")?;
        let st = &index[stage];
        let data = kumite_fs::read(&root.join("stage_data").join(st["file"].as_str().with_context(|| format!("stage_data: no {stage}"))?))?;
        let number: u8 = stage.trim_start_matches("stage").parse().with_context(|| format!("{stage}: not a stage number"))?;
        let mut grounds: Vec<Ground> = st["ground"].as_array().into_iter().flatten().filter_map(|g| Ground::new(g, &data)).map(|g| g.as_loaded(number)).collect();
        anyhow::ensure!(!grounds.is_empty(), "stage_data: {stage} has no ground");
        let scenery = crate::front::stage(r, &Stage::load(&root.join(format!("models/stage/{stage}.glb")))?, &doa2::stage::walls(&st["walls"]), number);
        // The lower arena isn't a separate VERSUS choice. Older packs
        // without a complete second map still support the upper floor.
        let under = doa2::other_stage(number);
        let lower = if under != number && grounds.len() == 4 {
            let name = format!("stage{under:02}");
            let lower = &index[&name];
            let load = || -> Option<_> {
                let map = kumite_fs::read(&root.join("stage_data").join(lower["file"].as_str()?)).ok()?;
                let tiers: Vec<_> = lower["ground"].as_array()?.iter().map(|g| Some(Ground::new(g, &map)?.as_loaded(under))).collect::<Option<_>>()?;
                if tiers.len() != 4 {
                    return None;
                }
                let under_stage = Stage::load(&root.join(format!("models/stage/{name}.glb"))).ok()?;
                Some((tiers, crate::front::stage(r, &under_stage, &doa2::stage::walls(&lower["walls"]), under)))
            };
            load().map(|(tiers, stage)| {
                grounds.extend(tiers);
                stage
            })
        } else {
            None
        };
        Ok(Self {
            number,
            grounds,
            scenery,
            lower,
            clock: 0,
            intro: if number == 9 { doa2::stage::Intro::new(&data) } else { None },
            drawn: 0,
            notice_tick: 0,
            lit: [1; 9],
            gate: None,
            fade19: None,
            fences: Vec::new(),
            storm: doa2::stage::StormTables::from_json(&st["storm"]).unwrap_or_default(),
            bolts: Default::default(),
        })
    }

    /// The ground the fight is on.
    pub fn ground(&self, f: &Fight) -> &Ground {
        &self.grounds[doa2::ground_index(f, &self.grounds)]
    }

    /// Before the fight's frame: what the draws take as it was.
    pub fn begin(&mut self, f: &Fight) {
        (self.clock, self.bolts) = (f.x30e8, f.s38.bolts);
    }

    /// After the fight's frame.
    pub fn step(&mut self, f: &mut Fight) {
        // A redraw can present the same tick twice or skip one entirely.
        if f.e452 == 0 {
            self.drawn = self.drawn.wrapping_add(1);
        }
        match f.e2e0 {
            10 => doa2::stage::ten_lights(&mut self.lit, f),
            37 => {
                let was = self.gate.unwrap_or_else(|| doa2::stage::thirty_seven_gate(None, f));
                let now = doa2::stage::thirty_seven_gate(self.gate, f);
                f.heard.extend(doa2::stage::thirty_seven_heard(was, now));
                self.gate = Some(now);
            }
            19 => {
                let s = &f.s19;
                let zone = |p: [f32; 3]| doa2::camera::zone19(f.e313, p[0], p[2]);
                let x8e0 = self.fade19.filter(|d| d.0 == f.e4ce).map_or(0, |d| d.1);
                let t = doa2::stage::Nineteen {
                    eye: f.cam.e480,
                    yaw: f.cam.e46c,
                    zone: s.zone[0],
                    zones: [zone(f.sides[0].pos), zone(f.sides[1].pos)],
                    e4e1: f.e4e1,
                    e32d: f.e32d,
                    // ([64E337] is not kept: 0 in a fight)
                    e337: 0,
                    x8e0,
                    x8fb: u8::from(f.e4df == 0),
                    x8fc: s.pieces.x8fc,
                    x8fd: s.pieces.x8fd,
                    obj: s.obj,
                };
                let (draws, fading) = doa2::stage::nineteen(&t);
                // 0x338470: the fences' fade counts to 40 while [gp+0x8E1], else back to 0
                self.fences = draws;
                if f.e452 == 0 {
                    self.fade19 = Some((f.e4ce, if fading { (x8e0 + 1).min(40) } else { x8e0.saturating_sub(1) }));
                }
            }
            _ => {}
        }
        if f.e2e0 == 36 && f.e452 == 0 {
            self.notice_tick = self.notice_tick.wrapping_add(1);
        }
    }

    /// What of the stage the fight's frame shows. `names`: the fighters', for the cage's board.
    pub fn draw(&mut self, r: &Renderer, f: &Fight, names: [&str; 2]) -> Vec<&StaticMesh> {
        let cam = &f.cam;
        match f.e2e0 {
            9 => {
                let mut draws = doa2::stage::nine(&doa2::stage::Nine::of(f, self.clock), self.intro.as_ref());
                let mut tints = vec![[1.0; 4]; draws.len()];
                if let Some((c, m, t)) = doa2::stage::flare(f.x30e8, &f.cam) {
                    draws.push((c, m));
                    tints.push(t);
                }
                self.scenery.place_faded(r, &draws, &tints);
            }
            2 => {
                // shortcut: the flares' random numbers from the frame's last state, not those 0x317758 took mid-frame (the
                // fight keeps no copy: camera::stage_task only takes them); upgrade if their flicker must match
                let mut g = doa2::commands::Fight { rng: f.rng, ..Default::default() };
                let rand: [f32; 24] = std::array::from_fn(|_| g.rng_f());
                let draws = doa2::stage::two(&f.cam, (f.e4df != 0).then_some(&rand));
                let tints: Vec<[f32; 4]> = draws.iter().map(|d| [1.0, 1.0, 1.0, d.2]).collect();
                let draws: Vec<_> = draws.into_iter().map(|(c, m, _)| (c, m)).collect();
                self.scenery.place_faded(r, &draws, &tints);
            }
            14 => self.scenery.place(r, &doa2::stage::fourteen(self.drawn)),
            20 => self.scenery.place(r, &doa2::stage::twenty(&f.cam)),
            21 | 41 => {
                let sides = [0, 1].map(|p| {
                    Some(&f.sides[p]).filter(|s| s.b53 != 0).map(|s| {
                        let [x, y, z, _] = s.sk.joints[0];
                        [s.pos, [x, y, z]]
                    })
                });
                let draws = if f.e2e0 == 21 {
                    doa2::stage::twenty_one(cam.e480)
                } else {
                    doa2::stage::forty_one(&doa2::stage::FortyOne { eye: cam.e480, to: cam.e490, yaw: cam.e46c, pitch: cam.e468, sides })
                };
                let tints: Vec<[f32; 4]> = draws.iter().map(|d| [1.0, 1.0, 1.0, d.2]).collect();
                let draws: Vec<_> = draws.into_iter().map(|(c, m, _)| (c, m)).collect();
                self.scenery.place_faded(r, &draws, &tints);
            }
            40 => self.scenery.place(r, &doa2::stage::forty(self.drawn.wrapping_sub(1))),
            24 => {
                let draws = doa2::stage::twenty_four(&f.cam);
                let tints: Vec<[f32; 4]> = draws.iter().map(|d| [1.0, 1.0, 1.0, d.2]).collect();
                let draws: Vec<_> = draws.into_iter().map(|(c, m, _)| (c, m)).collect();
                self.scenery.place_faded(r, &draws, &tints);
            }
            // shortcut: the flip-book's counter and the blades' turns start at 0 (the stage's load sets them by rand)
            5 => {
                let spin = [(self.drawn << 9) as i32; 5];
                let five = doa2::stage::Five { flip: self.drawn, s5: f.s5, spin, yaw: f.cam.e46c, eye: cam.e480 };
                self.scenery.place(r, &doa2::stage::five(&five));
            }
            10 => {
                let t = doa2::stage::Ten { eye: cam.e480, yaw: cam.e46c as u16, fighters: [f.sides[0].pos, f.sides[1].pos], lit: self.lit };
                let (draws, fades) = (doa2::stage::ten(&t), doa2::stage::ten_fades(&t));
                let tints: Vec<[f32; 4]> = draws.iter().map(|d| [1.0, 1.0, 1.0, fades.iter().find(|f| f.0 == d.0).map_or(1.0, |f| f.1)]).collect();
                self.scenery.place_faded(r, &draws, &tints);
            }
            18 => self.scenery.place(r, &doa2::stage::eighteen(self.drawn, f.cam.e46c)),
            37 => {
                let gate = self.gate.unwrap_or_else(|| doa2::stage::thirty_seven_gate(None, f));
                let s = &f.s37;
                let draws = doa2::stage::thirty_seven(&doa2::stage::ThirtySeven { eye: cam.e480, to: cam.e490, gate, glow: s.glow, flicker: s.flicker });
                // (0x35D908: chunk 51 by 0x2A9BC8 at the flicker's alpha)
                let tints: Vec<[f32; 4]> = draws.iter().map(|d| [1.0, 1.0, 1.0, if d.0 == 51 { s.flicker } else { 1.0 }]).collect();
                self.scenery.place_faded(r, &draws, &tints);
            }
            19 => {
                let draws = &self.fences;
                let tints: Vec<[f32; 4]> = draws.iter().map(|d| [1.0, 1.0, 1.0, d.2]).collect();
                let draws: Vec<_> = draws.iter().map(|&(c, m, _)| (c, m)).collect();
                self.scenery.place_faded(r, &draws, &tints);
            }
            36 => {
                let door = f.cage.map_or(0.0, doa2::stage::Cage::pose);
                self.scenery.notice(r, names, self.notice_tick, None);
                self.scenery.place_cage(r, &doa2::stage::ThirtySix { eye: cam.e480, to: cam.e490, yaw: cam.e46c, door });
            }
            38 | 44 => {
                let g = &self.grounds[doa2::ground_index(f, &self.grounds)];
                self.scenery.place_rig(r, &self.storm, f, &self.bolts, g);
            }
            _ => {}
        }
        let (stage, n) = (f.e2e0, self.drawn.wrapping_sub(1));
        let scenery = if f.e34e == 1 { self.lower.as_mut().unwrap_or(&mut self.scenery) } else { &mut self.scenery };
        if stage == 13 {
            scenery.place(r, &doa2::stage::thirteen(cam.e480));
        }
        scenery.flip(|c| doa2::stage::flips(stage, n, c));
        scenery.shown(r, cam.e480, doa2::light::dusk(f))
    }
}
