//! The floors of a stage for the fighters of any game (crossover-v1, OpenKumite's own): what a body meets at the
//! stage's walls, which of them open onto the floor below, and the way there as this game's own fall takes it.
use super::walls::{breaks_through, curved_wall, fall_off, ledge, post_met, posts, FALL_STAGES};
use crate::rules as doa2;
use crate::rules::commands::Fight;
use crate::rules::ground::{Ground, Wall};
use crate::rules::vmath::{cos16, sin16};
use glam::{Vec2, Vec3};
use std::sync::Arc;

/// Where on the stage a fight is, one step of its floors after another.
#[derive(Clone, Debug)]
pub struct Floors {
    grounds: Arc<[Ground]>,
    first: u8,
    /// [64E2E0], [64E34E], [64E313], [64E32D]
    at: (u8, u8, u8, u8),
}

/// What a body meets: `out`, the way off it with its depth, and whether it opens onto the floor below.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meet {
    pub out: Vec2,
    pub opens: bool,
}

/// From the floor left to the one fallen to: every place turned about the height, then moved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passage {
    pub turn: f32,
    pub by: Vec3,
}
impl Passage {
    pub fn way(&self, v: Vec3) -> Vec3 {
        glam::Quat::from_rotation_y(self.turn) * v
    }
    pub fn place(&self, p: Vec3) -> Vec3 {
        self.way(p) + self.by
    }
}

impl Floors {
    /// `grounds`: the stage's four, then those of the stage below (`crate::arena::Arena`).
    pub fn new(stage: u8, grounds: Arc<[Ground]>) -> Self {
        Self { grounds, first: stage, at: (stage, 0, 0, 0) }
    }
    /// Back on the first floor.
    pub fn reset(&mut self) {
        self.at = (self.first, 0, 0, 0);
    }
    pub fn stage(&self) -> u8 {
        self.at.0
    }
    pub fn fallen(&self) -> bool {
        self.at != (self.first, 0, 0, 0)
    }
    /// Has `f` (which only draws the stage) on this floor.
    pub fn show(&self, f: &mut Fight) {
        (f.e2e0, f.e34e, f.e313, f.e32d) = self.at;
    }
    pub fn ground(&self) -> &Ground {
        let (_, below, variant, _) = self.at;
        &self.grounds[doa2::ground_at(below, variant, self.grounds.len())]
    }

    /// 0x2B6EE0's floor for one who falls at `p`, and the way there.
    fn next(&self, p: Vec3) -> Option<(Self, Passage)> {
        let kind = FALL_STAGES.iter().find(|r| r.0 == self.at.0)?.1;
        // (the stages 5, 19 and 40 have two floors, [64E313] the other of them)
        if kind == 2 && self.at.2 != 0 {
            return None;
        }
        let mut f = Fight::default();
        self.show(&mut f);
        (f.sides[0].pos, f.sides[1].pos) = (p.to_array(), (p + Vec3::X).to_array());
        fall_off(&mut f, 0);
        let to = Self { at: (f.e2e0, f.e34e, f.e313, f.e32d), ..self.clone() };
        // (a pack without the stage below; the last floor's fall leads back up)
        if to.at.1 < self.at.1 || to.at.1 == 1 && self.grounds.len() < 8 {
            return None;
        }
        let [a, b] = [0, 1].map(|k| Vec3::from(f.sides[k].pos));
        let turn = (-(b - a).z).atan2((b - a).x);
        let way = Passage { turn, by: Vec3::ZERO };
        let by = a - way.place(p);
        // (nothing falls upwards)
        let left = self.ground().height(p.x, p.z) + by.y;
        (to.ground().height(a.x, a.z) < left - 0.5).then_some((to, Passage { by, ..way }))
    }
    /// One who falls at `p` takes the fight to the floor below.
    pub fn fall(&mut self, p: Vec3) -> Option<Passage> {
        let (to, way) = self.next(p)?;
        *self = to;
        Some(way)
    }
    /// What the fall to this floor costs, of 240.
    pub fn damage(&self) -> u16 {
        super::fall_damage(self.at.0, self.at.3)
    }

    /// The deepest wall or column at the body points `points` of a fighter at `root`.
    pub fn meet(&self, root: Vec3, points: impl Iterator<Item = Vec3>) -> Option<Meet> {
        let (g, stage, area) = (self.ground(), self.at.0, self.at.3);
        let mut best: Option<Wall> = None;
        for p in points {
            let own = match stage {
                12 => curved_wall(p.to_array()),
                8 => ledge(p.to_array()),
                _ => None,
            };
            let post = posts(stage, area).iter().position(|o| root.with_y(0.).distance_squared(Vec3::from(o.0).with_y(0.)) < 4.);
            let post = post.and_then(|i| post_met(stage, area, i, root.to_array(), [p.to_array(); 2], false));
            for w in [own.unwrap_or_else(|| g.wall(p.x, p.z))].into_iter().chain(post) {
                if w.kind >= 8 && w.dist > best.map_or(0., |b| b.dist) {
                    best = Some(w);
                }
            }
        }
        best.map(|w| {
            let out = -Vec2::new(sin16(w.angle as i32), cos16(w.angle as i32)) * w.dist;
            Meet { out, opens: self.opens(w.kind as u8, root) }
        })
    }
    /// Whether a wall of `kind` lets one who is knocked into it fall: an open edge, and the fences, windows and rails of
    /// the danger zones (0x2B61C4).
    fn opens(&self, kind: u8, p: Vec3) -> bool {
        (kind == 0xE || breaks_through(self.at.0, self.at.3, kind)) && self.next(p).is_some()
    }
    /// The walls that hold for good: their ends and the way in.
    pub fn walls(&self) -> Vec<([Vec2; 2], Vec2)> {
        self.ground().standing(|k, p| !self.opens(k, Vec3::new(p.x, 0., p.y)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn flat(height: f32) -> Ground {
        Ground::plane(height).unwrap()
    }
    #[test]
    fn a_fall_leads_down_and_ends_on_the_last_floor() {
        // The church's window (stage 12) onto stage 13, 15.6 below and 25 out.
        let grounds: Arc<[Ground]> = (0..8).map(|_| flat(1.)).collect();
        let mut at = Floors::new(12, grounds);
        assert!(!at.fallen());
        let from = Vec3::new(0., 1., -9.);
        let way = at.fall(from).unwrap();
        assert_eq!((at.stage(), at.fallen()), (13, true));
        // still in the air above the lower floor, by as much as it lies below
        assert!((way.place(from).y - 1. - 15.6).abs() < 1e-3, "{way:?}");
        assert!((way.way(Vec3::X).length() - 1.).abs() < 1e-4);
        assert!(at.damage() > 0);
        assert_eq!(at.fall(Vec3::ZERO), None);
        at.reset();
        assert!(!at.fallen());
    }
    #[test]
    fn a_pack_without_the_floor_below_has_no_fall() {
        let mut at = Floors::new(12, (0..4).map(|_| flat(1.)).collect());
        assert_eq!(at.fall(Vec3::new(0., 1., -9.)), None);
        assert_eq!(Floors::new(9, (0..4).map(|_| flat(1.)).collect()).fall(Vec3::ZERO), None);
    }
    /// On a converted pack ($OPENKUMITE_ASSETS, its `packs` within): from the middle of each stage a fighter is held in
    /// on every side, every way over an edge leads down, and the walls' insides face in.
    #[test]
    #[ignore = "needs a converted pack"]
    fn every_stage_holds_its_fighters_or_leads_down() {
        let root = std::path::PathBuf::from(std::env::var("OPENKUMITE_ASSETS").unwrap()).join("packs/doa2/assets/stage_data");
        let index: serde_json::Value = serde_json::from_slice(&std::fs::read(root.join("index.json")).unwrap()).unwrap();
        let grounds = |n: u8| -> Vec<Ground> {
            let st = &index[format!("stage{n:02}")];
            let data = std::fs::read(root.join(st["file"].as_str().unwrap())).unwrap();
            st["ground"].as_array().unwrap().iter().filter_map(|g| Ground::new(g, &data)).map(|g| g.as_loaded(n)).collect()
        };
        for n in (0..=44u8).filter(|&n| n == 44 || index[format!("stage{n:02}")]["vs"] == true) {
            let mut all = grounds(n);
            if doa2::other_stage(n) != n {
                all.extend(grounds(doa2::other_stage(n)));
            }
            let mut at = Floors::new(n, all.into());
            let mut from = Vec3::ZERO;
            // (the opera's foyer, stage 11, leads down to itself again)
            for floor in 0..5 {
                let mut open = None;
                let mut out = 0;
                for a in 0..64 {
                    let way = glam::Quat::from_rotation_y(a as f32 * std::f32::consts::TAU / 64.) * Vec3::X;
                    let hit = (1..4000).map(|k| from + way * (k as f32 * 0.05)).find_map(|p| at.meet(p, [p].into_iter()).map(|m| (p, m)));
                    match hit {
                        Some((p, m)) if m.opens => {
                            out += 1;
                            open = open.or(Some(p));
                        }
                        Some(_) => {}
                        None => panic!("stage {n} floor {floor}: no end at {way}"),
                    }
                }
                let mut wrong = 0;
                let walls = at.walls();
                for ([a, b], inward) in &walls {
                    let p = (a + b) * 0.5 + inward * 0.05;
                    let q = (a + b) * 0.5 - inward * 0.05;
                    let met = |p: Vec2| at.meet(Vec3::new(p.x, 0., p.y), [Vec3::new(p.x, 0., p.y)].into_iter()).is_some();
                    wrong += u32::from(met(p) && !met(q));
                }
                assert!(wrong * 10 <= walls.len() as u32, "stage {n} floor {floor}: {wrong} of {} walls face out", walls.len());
                println!("stage {n} floor {floor} ({:?}): {out}/64 ways down, first {open:?}; {} walls, {wrong} face out; height {:.2}", at.at, walls.len(), at.ground().height(from.x, from.z));
                let Some(p) = open else { break };
                let way = at.fall(p).unwrap();
                from = way.place(p);
                assert!(at.damage() > 0);
            }
        }
    }
}
