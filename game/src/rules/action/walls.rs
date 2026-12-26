//! The walls (SLUS_200.71 0x2949E8, the motion task's after the skeletons): eight body points against the stage's
//! walls (crate::rules::ground's 0x305E90), the way and depth of the deepest, the push off them (0x2A1B08: the skeleton's
//! nudge) and a fighter backing onto the foe near a wall (0x2A0EC8). Read op by op from the executable (doa2core RE.md
//! "Session 14").

use super::Ac;
use crate::rules as doa2;
use crate::rules::commands::NONE;
use crate::rules::ground::{Ground, Wall};
use crate::rules::vmath::{atan2, cos16, sin16};

/// 0x5A7D88: the wall throw rows (0x2B8D08): character, the actions of columns 0..3 and +0x10 (the wall behind, 0x2B8EA0
/// kind 0); +0xC (the reach) is 2.0 in every row, +0x14 (a lift) is read by the kinds not ported.
const WALL_THROW_ROWS: [(u8, [u16; 4], u8); 7] = [
    (4, [0x14D, 0x16B, 0x16D, 0x16F], 0),
    (4, [0x18D, 0x171, 0x173, 0x175], 1),
    (4, [0x195, 0x177, 0x179, 0x17B], 1),
    (4, [0x19D, 0x17D, 0x17F, 0x181], 0),
    (4, [0xFFFF, 0x15F, 0x161, 0x163], 0),
    (4, [0xFFFF, 0x165, 0x167, 0x169], 1),
    (17, [0x12A, 0x134, 0x136, 0x138], 0),
];

/// 0x5A7570: per stage that has a fall to a lower floor its kind (0 / 1; 2: a ground variant of its own) and the first
/// of its rows in 0x5A7360.. (one per ground variant [64E313]), with the drop (+8) 0x2B6B20 reads.
pub(super) const FALL_STAGES: [(u8, i8, usize, f32); 23] = [
    (0, 0, 2, -3.0),
    (3, 1, 2, 0.0),
    (5, 2, 0, 0.0),
    (10, 0, 4, 0.0),
    (11, 1, 4, 0.0),
    (12, 0, 9, 0.0),
    (13, 1, 9, 0.0),
    (15, 0, 13, -1.0),
    (16, 1, 13, -1.0),
    (1, 0, 13, -1.0),
    (26, 1, 13, -1.0),
    (34, 0, 13, -1.0),
    (35, 1, 13, -1.0),
    (20, 0, 17, -1.0),
    (21, 0, 19, 0.0),
    (30, 1, 27, 0.0),
    (7, 0, 0, 0.0),
    (19, 2, 0, 0.0),
    (8, 0, 31, 0.0),
    (33, 1, 31, 0.0),
    (40, 2, 0, 0.0),
    (41, 0, 32, 0.0),
    (42, 1, 32, 0.0),
];

/// 0x5A7360..: the fall rows: where the stage below has its origin, the way it is turned (+0xC), whether it is a stage
/// of its own (+0xE; 0 takes the kind +0xF instead of the stage's).
const FALL_ROWS: [([f32; 3], u16, u8, i8); 33] = [
    ([0.0, -10.0, 21.0], 0x4000, 0, 0),
    ([0.0, -10.0, -21.0], 0x4000, 0, 0),
    ([0.0, -32.0, 26.0], 0, 1, 0),
    ([0.0, -16.0, 26.0], 0, 1, 0),
    ([0.0, -11.0, 5.0], 0, 1, 0),
    ([11.25, -11.0, 5.0], 0, 1, 0),
    ([-11.25, -11.0, 5.0], 0, 1, 0),
    ([0.0, -11.0, 15.0], 0, 0, 0),
    ([0.0, -11.0, 15.0], 0, 0, 1),
    ([0.0, -15.6, -25.0], 0, 1, 0),
    ([0.0, -15.6, 25.0], 0x8000, 1, 0),
    ([-25.0, -15.6, 0.0], 0x4000, 1, 0),
    ([25.0, -15.6, 0.0], 0xC000, 1, 0),
    ([-26.454, -15.7, -12.914], 0, 1, 0),
    ([15.4643, -15.7, 33.057], 0x4AE3, 1, 0),
    ([-22.9175, -15.7, -6.0476], 0xF156, 0, 0),
    ([-22.9175, -15.7, -6.0476], 0xF156, 0, 1),
    ([10.2513, -8.96, -24.748], 0xE000, 0, 0),
    ([10.2513, -11.52, 24.748], 0x2000, 0, 0),
    ([0.0, 0.0, 0.0], 0, 0, 0),
    ([0.0, 0.0, 0.0], 0, 0, 0),
    ([0.0, 0.0, 0.0], 0, 0, 0),
    ([0.0, 0.0, 0.0], 0, 0, 0),
    ([-5.0, -14.0, -9.0], 0, 1, 0),
    ([-18.0, -18.5, -9.0], 0, 1, 0),
    ([13.1, -27.3, 10.0], 0x4000, 1, 0),
    ([-37.8, -39.5, 20.0], 0x4000, 1, 0),
    ([-5.0, -14.0, -9.0], 0xC000, 1, 0),
    ([-5.0, -18.5, -9.0], 0xC000, 1, 0),
    ([-2.9, -27.3, 1.5], 0, 1, 0),
    ([-23.8, -39.5, 7.5], 0, 1, 0),
    ([9.6, -13.0, 6.0], 0x8000, 1, 0),
    ([0.0, -7.9, 40.4], 0, 1, 0),
];

/// 0x2BC0B0 (0x28D820's for the tumbles 0x200..0x203): whether the stage's fall drags the tumble's start out: no fall
/// row (0x2B6A80 -1) or kind 2, a row of way 0, or a drop (0x2B6B20) that is not 0.
pub(in crate::rules) fn slow_fall(f: &crate::rules::commands::Fight) -> bool {
    let Some(&(_, kind, first, drop)) = FALL_STAGES.iter().find(|r| r.0 == f.e2e0) else { return true };
    if kind == 2 {
        return true;
    }
    let way = FALL_ROWS.get(first + usize::from(f.e313)).map_or(0, |r| r.1);
    way == 0 || drop != 0.0
}

/// 0x52F730: the bones the body points hang on, 0x52F740 their offsets, 0x52F7C0 their flags (+0x52)
const POINT_BONES: [usize; 8] = [2, 1, 9, 3, 13, 7, 14, 8];
const POINT_AT: [[f32; 3]; 8] = [[0.0, -0.1, -0.1], [0.0, 0.3, 0.1], [-0.05, -0.1, -0.05], [0.05, -0.1, -0.05], [0.0; 3], [0.0; 3], [0.0; 3], [0.0; 3]];
const POINT_FLAGS: [u8; 8] = [8, 4, 2, 1, 8, 8, 4, 4];

impl Ac<'_> {
    /// 0x2949E8: both players against the walls (not with [64E452]; with [64EF60] and not [64EF62] only +0x40 cleared).
    /// Stage-specific coverage includes the stage 12 rim, stage 41 columns and several floor drops.
    /// Stage changes, some breakable objects and the other danger zones still need separate handling.
    pub(in crate::rules) fn walls(&mut self, g: &Ground) {
        if self.f.e452 != 0 {
            return;
        }
        if self.f.ef60 != 0 && self.f.ef62 == 0 {
            for s in &mut self.f.sides {
                s.b40 = 0;
            }
            return;
        }
        self.f.f0e2 = 0;
        for s in &mut self.f.sides {
            (s.sk.nudged, s.f0e8, s.f0f0, s.fbc8) = (0, 0, 0, 0);
        }
        let mut join = 0;
        for p in 0..2 {
            self.me(p).b40 = 0;
            let (me, foe) = (self.s(p), self.s(p ^ 1));
            if ((me.state == 0xA && foe.state == 4) || (me.state == 0xB && foe.state == 6)) && me.sc.f100 == 0 {
                join = 1;
            }
        }
        if join == 0 && (self.s(0).b3f == 1 || self.s(1).b3f == 1) {
            // 0x2B95D8
            join = if self.s(0).fbb0 == 1 || self.s(1).fbb0 == 1 { 0 } else { 2 };
        }
        let (mut ang, mut dist) = ([0u32; 2], [0.0f32; 2]);
        for p in 0..2 {
            self.me(p).fc88 = -1;
            if self.no_walls(p) {
                continue;
            }
            let (mut flags, mut acc, mut through) = (0u8, [0.0f32; 2], false);
            // the stage's own wall (0x2BAA00): [64FBC8] 1, the first point's flag, its push; kind 0x12 lets it through
            // the points; its way and depth the deepest's so far
            let post = post_near(posts(self.f.e2e0, self.f.e32d), self.s(p).pos);
            let wall = self.stage_wall(p, g);
            if let Some((_, a, d)) = wall {
                (dist[p], ang[p]) = (d, a);
            }
            if let Some((kind, a, d)) = wall.filter(|w| w.0 >= 8) {
                if kind == 0x12 {
                    through = true;
                } else {
                    let m = self.me(p);
                    (m.f0f0, m.fbc8, m.f0e8) = (a.wrapping_sub(0x4000), 1, kind);
                    flags = POINT_FLAGS[0];
                    acc = [acc[0] + d * sin16(a as i32), acc[1] + d * cos16(a as i32)];
                }
                let met = self.wall_met(p, kind);
                self.me(p).sk.nudged = i8::from(met);
            }
            for k in 0..8 {
                let at = self.s(p).sk.bones[POINT_BONES[k]].point(POINT_AT[k]);
                let mut w = self.wall_at(p, g, at);
                if w.kind < 8
                    && let Some((i, obstacle)) = post.and_then(|i| self.post_met(p, i, at).map(|wall| (i, wall)))
                {
                    self.me(p).fc88 = i as i32;
                    w = obstacle;
                }
                if w.kind < 8 {
                    continue;
                }
                if through {
                    flags |= POINT_FLAGS[k];
                    continue;
                }
                if flags == 0 {
                    let m = self.me(p);
                    (m.f0e8, m.f0f0) = (w.kind, w.angle.wrapping_sub(0x4000));
                    let met = self.wall_met(p, w.kind);
                    self.me(p).sk.nudged = i8::from(met);
                }
                flags |= POINT_FLAGS[k];
                if dist[p] < w.dist {
                    (dist[p], ang[p]) = (w.dist, w.angle);
                }
                acc = [acc[0] + w.dist * sin16(w.angle as i32), acc[1] + w.dist * cos16(w.angle as i32)];
            }
            self.me(p).b52 = flags;
            if !through && self.s(p).sk.nudged != 0 {
                // 0x2BB840: held ([64FBA0] 2 / 4, [64FC10] 1, 0x2A00B8) and moving more than 0.2 ([64B58C]) deep, the
                // wall it was thrown at ([64FC28], [64FC18])
                let s = self.s(p);
                if (s.fba0 == 2 || s.fba0 == 4) && s.fc10 == 1 && self.held_back(p) && !(s.vel[0] == 0.0 && s.vel[2] == 0.0) && 0.2 < dist[p] && s.fc28 >= 8 {
                    let (kind, way) = (u32::from(s.fc28), s.fc18);
                    let m = self.me(p);
                    (m.f0e8, m.f0f0) = (kind, way.wrapping_sub(0x4000));
                    let met = self.wall_met(p, kind);
                    self.me(p).sk.nudged = i8::from(met);
                }
                ang[p] = atan2(acc[0], acc[1]).into();
            }
            let s = self.s(p);
            if (s.b40 == 1 || s.b40 == 4) && (0xA..=0xB).contains(&s.state) && !self.stage_holds(p) && s.b56 == 0 {
                let m = self.me(p);
                m.sc.f240 = m.sc.f240.wrapping_add(1);
                m.b56 = m.sc.f240;
            }
        }
        let [e0, e1] = [0, 1].map(|p| self.s(p).sk.nudged);
        if join == 1 || (join == 2 && (e0 == 1) != (e1 == 1)) {
            let v = ((e0 as u8) | (e1 as u8)) as i8;
            self.f.f0e2 = v;
            for s in &mut self.f.sides {
                s.sk.nudged = v;
            }
            let k = usize::from(dist[0] < dist[1]);
            (dist, ang) = ([dist[k]; 2], [ang[k]; 2]);
        }
        for p in 0..2 {
            self.backed(p, &mut dist[p], &mut ang[p], g);
        }
        for p in 0..2 {
            // 0x2A1B08: the push off the wall into the skeleton's nudge
            let off = !(0.0 < dist[p]) || self.no_walls(p);
            let (sn, cs) = (sin16(ang[p] as i32), cos16(ang[p] as i32));
            self.me(p).sk.nudge = if off { [0.0; 3] } else { [-sn * dist[p], 0.0, -cs * dist[p]] };
        }
        for p in 0..2 {
            self.zone_held(p, g);
        }
    }

    /// 0x2BAA00: `p`'s stage wall (kind, way, depth): held ([64FBA0] 2 / 4, [64FC10] 1, 0x2A00B8) and moving not away
    /// from the place kept (0x5AE750), the wall it was thrown at ([64FC28], [64FC18]) at depth 0; thrown into a fence it
    /// has reached ([64FBE0] and [64F108] 1) the same and held there; over an edge ([64FBB0] 1, unless 0x2C5FA0) the
    /// guide beside the drop (kind 0x12, 0x5A79B8..: `edge_guide`), its speed into the guide turned to half away from it;
    /// else the stage's own wall (`own_wall`: kind 9), both sides [64FCB0] 1 with [64FAA0] 1.
    fn stage_wall(&mut self, p: usize, g: &Ground) -> Option<(u32, u32, f32)> {
        let s = self.s(p);
        if (s.fba0 == 2 || s.fba0 == 4) && s.fc10 == 1 && self.held_back(p) && !(s.vel[0] == 0.0 && s.vel[2] == 0.0) {
            let (dx, dz) = (s.x750[0] - s.pos[0], s.x750[2] - s.pos[2]);
            return (s.vel[0] * dx + s.vel[2] * dz <= 0.0).then_some((u32::from(s.fc28), s.fc18, 0.0));
        }
        if s.fbe0 == 1 && s.sc.f108 == 1 {
            let m = self.me(p);
            (m.fc10, m.fc40, m.b64, m.fba0, m.fbd0) = (1, 0, 4, 4, 0);
            return Some((u32::from(s.fc28), s.fc18, 0.0));
        }
        if self.f.e312 == 0 && s.fbb0 == 1 && !self.held_over(p) {
            let (way, depth) = edge_guide(self.f.e2e0, self.f.e32d, s.fb90, g, s.pos)?;
            if self.held_back(p) {
                let (sn, cs) = (sin16((way as i32).wrapping_neg()), cos16((way as i32).wrapping_neg()));
                let [x, _, z] = s.vel;
                let (along, into) = (x * cs + z * sn, -x * sn + z * cs);
                if 0.0 < into {
                    let off = -into * 0.5;
                    let (sn, cs) = (sin16(way as i32), cos16(way as i32));
                    let m = self.me(p);
                    (m.vel[0], m.vel[2]) = (along * cs + off * sn, -along * sn + off * cs);
                }
            }
            return Some((0x12, way, depth));
        }
        let (all, both) = (self.test(p, 0xF), self.test(p, 0xF) || self.test(p, 0x10));
        let (way, depth) = own_wall(self.f.e2e0, self.f.e32d, all, both, s.pos)?;
        if s.faa0 == 1 {
            for s in &mut self.f.sides {
                s.sc.fcb0 = 1;
            }
        }
        Some((9, way, depth))
    }

    /// 0x2C5FA0: `p` over an edge ([64FBB0] 1) in a hold (states 4 / 6), or thrown (0xA / 0xB) into a wall ([64FC10] 1) or
    /// with the foe over it too.
    fn held_over(&self, p: usize) -> bool {
        let s = self.s(p);
        s.fbb0 == 1 && (matches!(s.state, 4 | 6) || matches!(s.state, 0xA | 0xB) && (s.fc10 == 1 || self.s(p ^ 1).fbb0 == 1))
    }

    /// 0x2B7CF8: +0x63 2 (a script's 0x17) is cleared but on the stages 2, 9, 0xD, 0x14, 0x18, 0x21, 0x24, 0x25,
    /// 0x29, 0x2A, 5 and 0x13 with [64E32D] 1.
    /// +0x40 4 (held by a wall 0xC / 0xD / 0x18): kept only for a blow into it ([64FBA0] 2 / 4, [64FC10] 1,
    /// [64FC40] 0, [64FC20] at most 3) on a stage whose walls hold (0x2BBDC0's list) and not in phase 4 for the side
    /// [64E4E4] or on stages 0xC / 0x29 then, the foe not held so nor [64FBB0]; stages 9, 2, 0xD, 0x14, 0x18, 0x25,
    /// 0x2A (5 with [64E32D] 1) keep it, 0xD / 0x2A (0x29 by its wall 0x18) but thrown (0xA / 0xB); else 1.
    /// shortcut: +0x63 2 on those stages (0x306940, 0x2BA4B0), 0x30BDC0 (stages 0x13 / 0x21 / 0x24) and 0x274CC0 (the stage
    /// below loaded in the other slot: always so in VERSUS) are not ported.
    fn zone_held(&mut self, p: usize, g: &Ground) {
        let (st, e32d, s, foe) = (self.f.e2e0, self.f.e32d, self.s(p), self.s(p ^ 1));
        if st == 36 {
            // 0x2B7E94 / 0x2B8294: either the scripted contact or a
            // physical hit can start the cage's per-player wall response.
            let hit = s.b40 == 4 || s.b63 == 2 && matches!(g.nearest(s.pos[0], s.pos[2], 3).kind, 0xC | 0xD | 0x18);
            if hit {
                self.me(p).sc.x0818 = 1;
                if let Some(c) = &mut self.f.cage {
                    c.impact[p] = u32::from(self.f.e3d0) * 3 / 2;
                }
            }
            if s.b63 == 2 {
                self.me(p).b63 = 0;
            }
        }
        if s.b63 == 2 && !(matches!(st, 2 | 9 | 0xD | 0x14 | 0x18 | 0x21 | 0x24 | 0x25 | 0x29 | 0x2A) || matches!(st, 5 | 0x13) && e32d == 1) {
            self.me(p).b63 = 0;
        }
        let s = self.s(p);
        if s.b40 != 4 {
            return;
        }
        let thrown_only = matches!(st, 0xD | 0x2A) || st == 0x29 && s.f0e8 == 0x18;
        let keep = if thrown_only {
            !(0xA..=0xB).contains(&s.state)
        } else if matches!(st, 9 | 2 | 0x14 | 0x18 | 0x25) || st == 5 && e32d == 1 {
            true
        } else {
            let holds = matches!(st, 0xA..=0xC | 0xF | 1 | 0x22 | 0x10 | 0x1A | 0x23 | 8 | 0x15 | 0x28 | 0x29) || st == 0x13 && e32d == 0;
            let open = st == 0x13 && e32d == 0;
            holds
                && matches!(s.fba0, 2 | 4)
                && s.fc10 == 1
                && (s.fc40 == 0 || open)
                && (f64::from(s.fc20) <= 3.0 || open && s.fc40 != 0)
                && !(self.f.e4e1 == 4 && (usize::from(self.f.e4e4) == p || matches!(st, 0xC | 0x29)))
                && foe.b40 != 4
                && foe.fbb0 == 0
        };
        if !keep {
            self.me(p).b40 = 1;
        }
    }

    /// 0x2B8478: `p` meets a wall of `kind`; +0x40: 1 held by it (the hit walls 0xA..0xD, 0x10, 0x11, 0x14, 0x15,
    /// 0x18; 4 on 0xC / 0xD / 0x18), 2 stopped, 3 passing through (0x2B8340: [64FBB0] 1 unless [64E312] or kind 0x12;
    /// 0xE with [64FB80]); whether the wall pushes it off ([64F0E0]).
    fn wall_met(&mut self, p: usize, kind: u32) -> bool {
        let s = self.s(p);
        if kind != 0x12 && self.f.e312 == 0 && s.fbb0 == 1 {
            self.me(p).b40 = 3;
            return false;
        }
        // moves 0x202C / 0x2211..0x2213 down (+0x4B 2) facing the wall are held early on (0x5A7E30 / 0x5A7E50 / 0x5A7E68)
        if matches!(s.b2c, 0x202C | 0x2211..=0x2213) && kind != 0xE && !(0x16..=0x17).contains(&kind) && s.b4b == 2 && !self.bedc0(p, s.b1c.wrapping_sub(s.f0f0.wrapping_sub(0x8000)), 3) {
            let early = match s.b2c {
                0x202C => 0x44,
                0x2211 => 0x31,
                0x2213 => 0x1E,
                _ => 0,
            };
            if s.fac8 < early {
                self.me(p).b40 = 1;
                return true;
            }
        }
        if !matches!(kind, 0xA..=0xD | 0x10 | 0x11 | 0x14 | 0x15 | 0x18) {
            let through = kind == 0xE && self.wall_flags(p).0 == 1;
            self.me(p).b40 = if through { 3 } else { 2 };
            return !through;
        }
        if self.wall_flags(p).1 != 1 {
            self.me(p).b40 = 2;
            return true;
        }
        let s = self.s(p);
        let mut off = false;
        if s.fbc8 == 0 && self.held_back(p) && !(s.vel[0] == 0.0 && s.vel[2] == 0.0) {
            off = self.bedc0(p, s.fc18.wrapping_sub(s.f0f0.wrapping_add(0x4000)), 2);
            if !off {
                let (dx, dz) = (s.x750[0] - s.pos[0], s.x750[2] - s.pos[2]);
                off = 1.0 < (dx * dx + dz * dz).sqrt();
            }
        }
        self.me(p).b40 = if off {
            2
        } else if matches!(kind, 0xC | 0xD | 0x18) {
            4
        } else {
            1
        };
        true
    }

    /// 0x2B5358: [64FB80] (a wall of kind 0xE lets `p` through) and [64FB88] (a hit wall holds it): [64FBB0] 1; the
    /// foe getting up with [64FC60] 1 (0x2B9600); falling (9) with [64FC60] 1 and [64FB61] 0 (holding with [64FBA0] 2 /
    /// 4); thrown (0xA / 0xB) on its first frames, +0x4A 0, +0x4B 2 / 3 (holding by the record's byte 0xC, 0x2BFE00) or
    /// with [64FBE0] and [64F108] 1; none with [64FB90], [64E312], [64FC00], the copy's +0x4B 1, [64FB80] none with
    /// [64FBA0] 2 / 4, the foe's [64FBB0] or in [64E4E1] 4 the side [64E4E4] without [64FBB0].
    fn wall_flags(&mut self, p: usize) -> (u8, u8) {
        let s = self.s(p);
        let (mut a, mut b) = (u8::from(s.fbb0 == 1), 0);
        if s.fc60 == 1 && self.foe_rising(p) && self.f.e312 == 0 {
            a = 1;
        }
        if s.state == 9 && s.fb61 == 0 && s.fc60 == 1 {
            a = 1;
            if s.fba0 == 2 || s.fba0 == 4 {
                b = 1;
            }
        }
        if (0xA..=0xB).contains(&s.state) {
            if s.sc.f108 == 0 && s.sc.f100 == 1 && s.b4a == 0 && (2..=3).contains(&s.b4b) {
                a = 1;
                if self.thrown_byte(p, 0xC) == 1 {
                    b = 1;
                }
            }
            if s.fbe0 == 1 && s.sc.f108 == 1 {
                b = 1;
            }
        }
        if s.fb90 == 1 || s.was2.b4b == 1 || self.f.e312 == 1 || s.fc00 == 1 {
            (a, b) = (0, 0);
        }
        if s.fba0 == 2 || s.fba0 == 4 || self.s(p ^ 1).fbb0 != 0 || (self.f.e4e1 == 4 && usize::from(self.f.e4e4) == p && s.fbb0 == 0) {
            a = 0;
        }
        let m = self.me(p);
        (m.fb80, m.fb88) = (a, b);
        (a, b)
    }

    /// 0x2B8378: `p` skips the walls: with [64E312] 1 unless [64FBB0] 2, with [64FBD8], getting up from a wall (0xD on
    /// 0xC4 / 0xC5), on 0x35 in 1, with [64FC00] 1 on a foe out of 0xA / 0xB or whose [64F100] is 1, or under test 0x14.
    fn no_walls(&self, p: usize) -> bool {
        let (s, foe) = (self.s(p), self.s(p ^ 1));
        (self.f.e312 == 1 && s.fbb0 != 2)
            || s.fbd8 == 1
            || (s.state == 0xD && s.action.wrapping_sub(0xC4) < 2)
            || (s.state == 1 && s.action == 0x35)
            || (s.fc00 == 1 && (!(0xA..=0xB).contains(&foe.state) || foe.sc.f100 as i8 == 1))
            || self.test(p, 0x14)
    }

    /// `at`, for a fighter down, held or thrown at the height of its torso (0x2BCA9C, 0x2BCB74, 0x2BCF74).
    fn torso_high(&self, p: usize, at: [f32; 3]) -> [f32; 3] {
        let s = self.s(p);
        if s.b4b >= 2 && !matches!(s.state, 1 | 0xD) || matches!(s.state, 4 | 6 | 0xA | 0xB) {
            [at[0], s.place[0][1], at[2]]
        } else {
            at
        }
    }

    /// 0x2BCA68: the wall at a body point, the curved ones of stage 12 and stage 8's ledge first.
    fn wall_at(&self, p: usize, g: &Ground, at: [f32; 3]) -> Wall {
        let own = match self.f.e2e0 {
            12 => curved_wall(self.torso_high(p, at)),
            8 => ledge(self.torso_high(p, at)),
            _ => None,
        };
        own.unwrap_or_else(|| g.wall(at[0], at[2]))
    }

    /// 0x2BCF00: the stage's object `i` at a body point; it pushes along the way from the root (0x307D58), so all points
    /// push the same way. Stage 19's are 0.5 round for a fighter crouching (+0x4B 1, 0x2BCDF8).
    fn post_met(&self, p: usize, i: usize, at: [f32; 3]) -> Option<Wall> {
        let (stage, s) = (self.f.e2e0, self.s(p));
        let crouched = s.b4b == 1 && !matches!(s.state, 4 | 6 | 0xA | 0xB);
        post_met(stage, self.f.e32d, i, s.pos, [at, self.torso_high(p, at)], crouched)
    }

    /// 0x2B5A50 (the fight frame's after the hits): the edges (0x2B5D00) and walls (0x2B5F48); a side they let fall
    /// ([64FBCA]; not the winner's foe in the win phase: [64FBD8] 1 instead) falls to the lower floor (0x2B6EE0,
    /// [64FBCA] 2, [64E312] 1) on stages 0xC / 0x29 at once, else once its place is at most 0x2B6B20's drop over its
    /// floor; [64FBCA] 2 becomes 3. With [64E312] 1 (and [64FBCA] not past 2) 0x29DFE0 (on the fall's frame) and
    /// 0x2B5660 for both sides. shortcut: [64FBBA] 2 (0x2B5B08) is not ported.
    pub(in crate::rules) fn zones(&mut self, tiers: &[Ground]) {
        let Some(g) = doa2::ground(self.f, tiers) else {
            return;
        };
        let g: &Ground = &g;
        let mut slot = -1;
        self.edges(g, &mut slot);
        self.walled(g, &mut slot);
        if slot >= 0 {
            self.f.fbca = slot;
        }
        if self.f.e4e1 == 4 && self.f.e312 == 0 && self.f.fbca != self.f.e4e4 as i8 {
            if let Some(p) = [0, 1].into_iter().find(|&p| p == self.f.fbca as u8 as usize) {
                self.me(p).fbd8 = 1;
            }
            self.f.fbca = -1;
        }
        match self.f.fbca {
            k @ 0..=1 => {
                let p = k as usize;
                if matches!(self.f.e2e0, 0xC | 0x29) || self.f.fbba == 2 || self.s(p).place[0][1] <= self.floor(p, g) + self.drop() {
                    fall_off(self.f, p);
                    (self.f.fbca, self.f.e312) = (2, 1);
                }
            }
            2 => self.f.fbca = 3,
            _ => {}
        }
        // (the fall to the lower floor switched the ground)
        let Some(g) = doa2::ground(self.f, tiers) else {
            return;
        };
        let g: &Ground = &g;
        if self.f.e312 == 1 {
            if self.f.fbca == 2 {
                self.fell(0, g);
                self.fell(1, g);
            }
            self.below(0);
            self.below(1);
        }
        // 0x2B5220, after the wall task consumes this frame's move flags.
        // A later script can set a fresh request for the next tick.
        for s in &mut self.f.sides {
            s.b63 = 0;
        }
    }

    /// 0x2B6B20: how far under its floor a falling side's place gets before it drops to the lower floor (0x5A7570's
    /// row of the stage, +8).
    fn drop(&self) -> f32 {
        FALL_STAGES.iter().find(|r| r.0 == self.f.e2e0).map_or(0.0, |r| r.3)
    }

    /// 0x29DFE0 (on the fall's frame): a side tumbling (+0x4C 1) its tumble's start (0x29F818, once: [64F468] 3) and
    /// where it comes down (0x29FA00).
    fn fell(&mut self, p: usize, g: &Ground) {
        if self.s(p).b4c == 1 {
            if self.s(p).f468 != 3 {
                self.tumble_off(p);
                self.me(p).f468 = 3;
            }
            self.tumble_aim(p, g);
        }
    }

    /// 0x2B5660 (each frame after a fall to the lower floor): the other side jumps down after it (0x33, [64FB68] 3,
    /// facing where the foe lands 0x531C00) once that one is held back (+0x4C 1, 0x2A00B8) or down there ([64FBB0] 2),
    /// on stage 19 from the last fence hit (0x339A00, 0.2 lower; [64FBEA] = `p`) when the foe fell with [64FB90] on
    /// the lower floor: placed there, its floor [64F490] that, [64FCB0] 1; not while a fall is pending ([64FBCA] 0 /
    /// 1), in its 0x33, off its feet (+0x4C) or down there itself; in the win phase the loser instead [64FBB0] 2,
    /// [64FBD8] 1. Else no next action, +0x5B 0. Stages 0x10 / 0x1A / 0x23 jump from their own spots (0x2BD210), stage
    /// 0x15's third area from beside its two rails. shortcut: stage 0x15's fourth area (0x3404F0: from the rail that
    /// broke) is not ported, its rails do not break here.
    fn below(&mut self, p: usize) {
        let q = p ^ 1;
        let s = self.s(p);
        let idle = s.state == 1 && s.action == 0x33 || (self.f.fbca as u8) < 2 || self.f.e4e1 == 2 && s.health == 0 || s.b4c != 0 || s.fbb0 == 2;
        if idle || !(self.s(q).b4c == 1 && self.held_back(q) || self.s(q).fbb0 == 2) {
            let m = self.me(p);
            (m.b5b, m.next) = (0, NONE);
            return;
        }
        if self.f.e4e1 == 4 && p != usize::from(self.f.e4e4) && s.health == 0 {
            let m = self.me(p);
            (m.fbb0, m.fbd8) = (2, 1);
            return;
        }
        if self.f.e2e0 == 0x13 && self.f.e32d == 1 && self.s(q).fb90 == 1 {
            let at = self.f.s19.at;
            self.f.x740 = [at[0], at[1] - f32::from_bits(0x3E4C_CCCD), at[2]];
            self.f.fbea = p as i8;
        }
        if self.f.e2e0 == 21 && self.f.e32d == 2 && self.f.fbea != -1 {
            let near = |x: f32, z: f32| {
                let (dx, dz) = (self.f.x740[0] - x, self.f.x740[2] - z);
                (dx * dx + dz * dz).sqrt()
            };
            let rail = if near(8.0, 1.0) < 2.0 {
                Some([7.5, 2.5])
            } else if near(-26.0, -2.5) < 3.0 {
                Some([-25.5, 0.0])
            } else {
                None
            };
            if let Some([x, z]) = rail {
                (self.f.x740[0], self.f.x740[2]) = (x, z);
            }
        }
        if matches!(self.f.e2e0, 0x10 | 0x1A | 0x23) {
            (self.f.x740, self.f.fbea) = (jump_spot(&self.s(q), self.s(p).pos), p as i8);
        }
        if self.f.fbea != -1 {
            let at = self.f.x740;
            let m = self.me(p);
            let (dx, dz) = (at[0] - m.pos[0], at[2] - m.pos[2]);
            if 0.0 <= (dx * dx + dz * dz).sqrt() {
                (m.f490, m.sc.fcb0, m.pos) = (at[1], 1, at);
            } else {
                m.pos[1] = m.f490;
            }
        }
        let m = self.me(p);
        (m.b42, m.fb68) = (0, 3);
        self.set_action(0x33, p, 0);
        let (to, at) = (self.s(q).x1c00, self.s(p).pos);
        let m = self.me(p);
        (m.b14, m.fbb0) = (u32::from(atan2(-(to[2] - at[2]), to[0] - at[0])), 1);
    }

    /// 0x2B5D00: per side over a danger zone's edge ([64FBB0], or +0x40 3) not yet off it (+0x4C 0) and off its feet
    /// (0x2B6860): a wall throw (0x2B8EA0 kind 1; +0x4C 1, slot in states 4 / 6), else on stage 0x13's lower part
    /// (+0x52 0xF, not 0x2BD550's corners) +0x4C 1 and the tumble (0x2B8978; slot), else back on the ground (0x2B6988)
    /// with nothing pending its [64FBB0] / +0x4C / [64FCA8] 0 ([64FBEA] -1); then [64FBB0] 1 and 0x2BBFC0. After the
    /// fall ([64E312]) one off its feet on [64FBB0] tumbles. shortcut: 0x2B9288 (the raised floors' cells)
    /// and the tail 0x2B9488 (for [64FBBA]) are not ported.
    fn edges(&mut self, g: &Ground, slot: &mut i8) {
        for p in 0..2 {
            let s = self.s(p);
            if self.f.e312 != 0 {
                if s.b4c == 0 && s.fbb0 == 1 && self.off_feet(p) {
                    self.me(p).b4c = 1;
                    self.tumble(p, g);
                }
                continue;
            }
            if s.b40 != 3 && s.fbb0 == 0 {
                continue;
            }
            if s.b4c == 0 && self.off_feet(p) {
                if self.wall_throw(p, 1) {
                    self.me(p).b4c = 1;
                    if matches!(self.s(p).state, 4 | 6) {
                        *slot = p as i8;
                    }
                } else if s.b52 == 0xF && !self.corner(p) {
                    self.me(p).b4c = 1;
                    self.tumble(p, g);
                    *slot = p as i8;
                } else if self.on_ground(p) {
                    let f = &self.f;
                    if f.e312 == 0 && f.fbca == -1 && f.fbba == 0 && s.fb90 == 0 && !matches!(s.f0e8, 8 | 9 | 0xE | 0x16 | 0x17) {
                        let fbca = f.fbca;
                        self.f.fbea = fbca;
                        let m = self.me(p);
                        (m.b4c, m.fbb0, m.fca8) = (0, 0, 0);
                        continue;
                    }
                    self.edge_fall(p, g);
                }
            }
            if self.s(p).fbb0 == 0 {
                self.me(p).fbb0 = 1;
                self.falls_from(p, g);
            }
        }
    }

    /// 0x2B8EA0 kinds 1, 3, 5, 6 (table 0x6344C0): whether `p` is in a wall throw: in states 4 / 6 by its own row
    /// (0x2B8D08 kind 1 / 2: kinds 1 / 5), in 0xA / 0xB by the thrower's (kind 5 / 6 / 7: kinds 1, 5 / 3 / 6).
    /// shortcut: kinds 0, 2 and 4 (the throws turned into wall throws: their lift, next actions, 0x2CEB08 / 0x2C60B8)
    /// are not ported: they answer no.
    pub(super) fn wall_throw(&self, p: usize, kind: u8) -> bool {
        let st = self.s(p).state;
        let (own, thrower) = match kind {
            1 => (Some(1), 5),
            3 => (None, 6),
            5 => (Some(2), 6),
            6 => (None, 7),
            _ => return false,
        };
        matches!(st, 4 | 6) && own.is_some_and(|k| self.wall_throw_row(p, k).is_some()) || (0xA..=0xB).contains(&st) && self.wall_throw_row(p, thrower).is_some()
    }

    /// 0x2BC250 (the fight frame's instead of the state machines for a side with [64FBB0]): a move's end (+0x3B 1,
    /// 0x2CE1C8); down from a fall (+0x4C 2) unless in a wall throw (0x2B8EA0 kind 3): +0x4C 0, [64FBB0] 2 (the foe's
    /// too in kind 4), state 1's 0x33 / 0x37 turned away (0x2C05E0) to 0x3D, else the move's end; +0x46 0. Else with
    /// [64F108] the throw's wall step (kind 2), or with +0x3B 2 a next wall throw (kind 1: +0x3B 3; a throw's or hold's
    /// next against a thrown foe, 0x2CEB08). Then 0x2BC118.
    pub(super) fn zone_frame(&mut self, p: usize, g: &Ground) {
        let s = self.s(p);
        if s.b3b == 1 {
            self.move_end(p);
        } else if s.b4c == 2 {
            if !self.wall_throw(p, 3) {
                let m = self.me(p);
                (m.b4c, m.fbb0) = (0, 2);
                if self.wall_throw(p, 4) {
                    let q = self.me(p ^ 1);
                    (q.b4c, q.fbb0) = (0, 2);
                } else if self.s(p).state == 1 && matches!(self.s(p).action, 0x33 | 0x37) && self.turned(p) {
                    self.set_action(0x3D, p, 0);
                } else {
                    self.move_end(p);
                }
                self.me(p).b46 = 0;
            }
        } else if s.sc.f108 == 1 {
            self.wall_throw(p, 2);
        } else if s.b3b == 2 && s.next != NONE && self.wall_throw(p, 1) {
            self.me(p).b3b = 3;
            if matches!(self.state_of(self.s(p).next, p), 4 | 6) && (0xA..=0xB).contains(&self.s(p ^ 1).state) {
                self.throw_next(p, g);
            }
        }
        self.zone_end();
    }

    /// 0x2BC118: both sides' falls over ([64FBB0] 2; one in state 1 / 9 only once kept there, [64FBD8]): [64FBB0] /
    /// [64FCA8] 0, a downed side's +0x35 / +0x37 (0x2C12F0), [64E312] 0, [64FBEA] / [64FBCA] -1, [64FBBA] 0.
    /// shortcut: [64FBBC] (0 here) is not kept.
    fn zone_end(&mut self) {
        if self.s(0).fbb0 != 2 || self.s(1).fbb0 != 2 || (0..2).any(|p| matches!(self.s(p).state, 1 | 9) && self.s(p).fbd8 != 1) {
            return;
        }
        for p in 0..2 {
            let m = self.me(p);
            (m.fbb0, m.fca8) = (0, 0);
            if m.state == 0xC {
                let q = self.facing_quarter_after_b35(p);
                self.me(p).b37 = q;
            }
        }
        (self.f.e312, self.f.fbea, self.f.fbca, self.f.fbba) = (0, -1, -1, 0);
    }

    /// 0x2B8D08: the wall throw row (0x5A7D88: 7 rows, by character and the action in column `k` & 3) of `p`'s own
    /// character and action (`k` < 4), or of the foe's character and `p`'s action - 1.
    fn wall_throw_row(&self, p: usize, k: u8) -> Option<usize> {
        let s = self.s(p);
        let (chr, a) = if k < 4 { (s.chr, s.action) } else { (self.s(p ^ 1).chr, s.action.wrapping_sub(1)) };
        WALL_THROW_ROWS.iter().position(|r| r.0 == chr && r.1[usize::from(k & 3)] == a)
    }

    /// 0x2B8EA0 kind 0 (not on stage 0x28, nor 0x13 with [64E32D] 0): `p`'s throw of a wall throw row's column 0
    /// turns into the row's column 1 (the foe + 1, both their states, [64FBB0] 1) when the first wall (0x306E88) from
    /// the foe along `p`'s +0x14 + 0x4000 (+ 0x8000 by the row's +0x10) is within the row's 2.0: kind 0xE, or 0xC /
    /// 0xD / 0x18 on the stages 1, 8, 0xF, 0x10, 0x1A, 0x22 and 0x23.
    pub(super) fn wall_throw_start(&mut self, p: usize, g: &Ground) -> bool {
        let st = self.f.e2e0;
        if st == 0x28 || st == 0x13 && self.f.e32d == 0 {
            return false;
        }
        let Some(i) = self.wall_throw_row(p, 0) else { return false };
        let (_, cols, back) = WALL_THROW_ROWS[i];
        let mut way = self.s(p).b14.wrapping_add(0x4000);
        if back == 1 {
            way = way.wrapping_add(0x8000);
        }
        let foe = self.s(p ^ 1);
        let (kind, d) = g.first_hit(foe.pos[0], foe.pos[2], way, 0);
        let near = kind == 0xE || matches!(kind, 0xC | 0xD | 0x18) && matches!(st, 1 | 8 | 0xF | 0x10 | 0x1A | 0x22 | 0x23);
        if !near || !(d < 2.0) {
            return false;
        }
        let q = p ^ 1;
        (self.me(p).action, self.me(q).action) = (cols[1], cols[1].wrapping_add(1));
        for i in [p, q] {
            let st = self.state_of(self.s(i).action, i);
            let s = self.me(i);
            (s.state, s.fbb0) = (st, 1);
        }
        true
    }

    /// 0x2BBF60: whether a wall of kind `k` holds a thrown fighter: not 0x14 / 0x15, nor 0xC / 0xD / 0x18 on stage 0x25.
    pub(super) fn wall_holds(k: u8, stage: u8) -> bool {
        match k {
            0x14 | 0x15 => false,
            0xC | 0xD | 0x18 => stage != 0x25,
            _ => true,
        }
    }

    /// 0x2BB950: a wall throw's foe `q` falls into its wall's danger zone: a wall of kind 0xC / 0xD / 0x18 ([64FC28]) on
    /// the stages 1, 8, 0xA..0xD, 0xF, 0x10, 0x15, 0x1A, 0x22, 0x23, 0x28..0x2A (0x13 with [64E32D] 0) and test 0x12.
    pub(super) fn wall_holds_foe(&self, q: usize) -> bool {
        let st = self.f.e2e0;
        let zone = matches!(st, 1 | 8 | 0xA..=0xD | 0xF | 0x10 | 0x15 | 0x1A | 0x22 | 0x23 | 0x28..=0x2A) || st == 0x13 && self.f.e32d == 0;
        matches!(self.s(q).fc28, 0xC | 0xD | 0x18) && zone && self.test(q, 0x12)
    }

    /// 0x2B7938 (table 0x634430 by stage - 1): the place a wall throw's foe `q` meets its wall (0x5AE750) snapped by
    /// the stage: 10 / 11 x to the middle of its 3.75 step (walls 0xC / 0xD / 0x18 / 0x10 / 0x11); 21 with [64E32D] 2
    /// x to 1.47681 + 3 x round((x - 1.47681) / 3) within -9..2 (wall 0xC), with 3 to the nearest of 0x5A78B0 (0x10 /
    /// 0x11); else to the nearest point of the stage's list (0x2B7898; 18 / 27 by their walls, the others by 0x10 /
    /// 0x11).
    pub(super) fn wall_snap(&mut self, q: usize) {
        const S13: [[f32; 2]; 6] = [[2.33577, -37.645], [-2.33577, -37.645], [-10.93458, 14.2497], [-6.37337, 14.2497], [6.37337, 14.2497], [10.93458, 14.2497]];
        const S1: [[f32; 2]; 8] =
            [[26.96288, -21.42215], [23.36651, -21.26052], [23.10295, -21.50039], [22.94128, -25.09677], [24.44405, 2.71528], [24.18046, 2.47541], [24.01885, -1.12096], [24.25872, -1.38453]];
        const S16: [[f32; 2]; 4] = [[3.78041, -4.86899], [3.85887, -3.24088], [4.17119, 3.2396], [4.24975, 4.86971]];
        const S18: [[f32; 2]; 8] = [[-6.44, 6.87], [-5.0, 8.76], [-2.35, 9.62], [-0.39, 9.18], [3.15, 8.38], [5.21, 8.07], [7.0, 6.1], [8.75, 1.02]];
        const S21: [[f32; 2]; 11] = [
            [-32.05287, 23.45698],
            [-28.4538, 23.53865],
            [-24.85473, 23.62033],
            [-21.25566, 23.702],
            [-17.65658, 23.78367],
            [-14.05751, 23.86535],
            [-10.45843, 23.94702],
            [-6.85936, 24.0287],
            [-3.26029, 24.11037],
            [0.33879, 24.19205],
            [3.93786, 24.27372],
        ];
        const S24: [[f32; 2]; 2] = [[3.0, 0.0], [3.0, 4.25]];
        let k = self.s(q).fc28;
        let side = matches!(k, 0x10 | 0x11);
        let straight = matches!(k, 0xC | 0xD | 0x18);
        let at = &mut self.f.sides[q].x750;
        let points: &[[f32; 2]] = match self.f.e2e0 {
            0xA | 0xB if straight || side => {
                let step = 3.75;
                at[0] = ((at[0] / step).floor() + 0.5) * step;
                return;
            }
            0xD if side => &S13,
            1 | 0xF | 0x22 if side => &S1,
            0x10 | 0x1A | 0x23 if side => &S16,
            0x12 if straight => &S18,
            0x1B if straight || side || matches!(k, 0xA | 0xB | 0x14 | 0x15) => &S18,
            0x15 if self.f.e32d == 2 && k == 0xC => {
                let c = f32::from_bits(0x3FBD_081C);
                at[0] = ((at[0] - c) / 3.0 + 0.5).floor().clamp(-9.0, 2.0) * 3.0 + c;
                return;
            }
            0x15 if self.f.e32d == 3 && side => &S21,
            0x18 if side => &S24,
            _ => return,
        };
        let mut best: Option<(f32, [f32; 2])> = None;
        for &pt in points {
            let d = ((pt[0] - at[0]) * (pt[0] - at[0]) + (pt[1] - at[2]) * (pt[1] - at[2])).sqrt();
            if best.is_none_or(|(b, _)| d < b) {
                best = Some((d, pt));
            }
        }
        if let Some((_, pt)) = best {
            (at[0], at[2]) = (pt[0], pt[1]);
        }
    }

    /// 0x2B6860 (by state, table 0x634340): `p` off its feet: states 1 / 0xE +0x42 3; 2 +0x42 3, or +0x42 0 not
    /// lifted (+0x4B 3); 4 / 6 / 0xA / 0xB [64F108] 1, or [64F100] 1 not lifted; 9 down (+0x46 4), or not lifted with
    /// +0x46 0, or +0x3B 1 on 0x208 / 0x209; others not lifted.
    fn off_feet(&self, p: usize) -> bool {
        let s = self.s(p);
        match s.state {
            1 | 0xE => s.b42 == 3,
            2 => s.b42 == 3 || s.b42 == 0 && s.b4b != 3,
            4 | 6 | 0xA | 0xB => s.sc.f108 == 1 || s.sc.f100 == 1 && s.b4b != 3,
            9 => s.b46 == 4 || s.b46 == 0 && s.b4b != 3 || s.b3b == 1 && (0x208..=0x209).contains(&s.action),
            _ => s.b4b != 3,
        }
    }

    /// 0x2B6988: `p` on the ground: not lifted (+0x4B 3), or in state 9 down (+0x46 4), in 1 / 2 / 0xE landed (+0x42 3).
    fn on_ground(&self, p: usize) -> bool {
        let s = self.s(p);
        s.b4b != 3
            || match s.state {
                9 => s.b46 == 4,
                1 | 2 | 0xE => s.b42 == 3,
                _ => false,
            }
    }

    /// 0x2BD550: stage 0x13's upper floor (+0x52 0xF, [64E32D] 0): in its three corners (z < -3.6 and x > 2.8 or
    /// x < -10.4; z > -3.6 with -10.4 < x < 2.8) the wall 0xE ([64F0E8]) at way 0x8000 / 0 / 0x4000 ([64F0F0]).
    fn corner(&mut self, p: usize) -> bool {
        let s = self.s(p);
        if s.b52 != 0xF || self.f.e2e0 != 0x13 || self.f.e32d != 0 {
            return false;
        }
        let (x, z) = (s.pos[0], s.pos[2]);
        let way = if z < -3.6 && 2.8 < x {
            0x8000
        } else if z < -3.6 && x < -10.4 {
            0
        } else if x < 2.8 && -10.4 < x && -3.6 < z {
            0x4000
        } else {
            return false;
        };
        let m = self.me(p);
        (m.f0e8, m.f0f0) = (0xE, way);
        true
    }

    /// 0x2B8A88. A grounded body partly across the edge uses the second
    /// fall row. Keep it within a quarter turn of the wall normal.
    fn edge_fall(&mut self, p: usize, g: &Ground) {
        let s = self.s(p);
        if !matches!(s.state, 0xA | 0xB) {
            self.me(p).fbd0 = 0;
        }
        self.me(p).fba8 = 5;
        let body = u32::from(self.body_way(p));
        let wall = match self.f.e2e0 {
            1 | 15 | 34 => {
                if s.pos[0] < -s.pos[2] {
                    0x8AAA
                } else {
                    0xFFFF_D555
                }
            }
            16 | 26 | 35 => 0x838E,
            _ if s.f0e8 < 8 => {
                let w = g.nearest(s.pos[0], s.pos[2], 3);
                if w.kind < 8 {
                    s.f0f0
                } else {
                    w.angle.wrapping_add(if w.dist > 0.0 { 0x8000 } else { 0 }).wrapping_sub(0x4000)
                }
            }
            _ => s.f0f0,
        };
        let foe = self.s(p ^ 1);
        let facing = u32::from(atan2(-(foe.pos[2] - s.pos[2]), foe.pos[0] - s.pos[0]));
        let behind = facing.wrapping_sub(wall) as u16 >= 0x8000;
        let way = match body.wrapping_sub(wall) as u16 {
            0x2001..=0x5FFF => wall.wrapping_add(if behind { 0x2000 } else { 0x6000 }),
            0xA001..=0xDFFF => wall.wrapping_add(if behind { 0xA000 } else { 0xE000 }),
            _ => body,
        };
        let m = self.me(p);
        (m.f0f0, m.b1c) = (wall, way);
        self.tumble_start(p, 1, g);
        self.me(p).fca8 = 1;
    }

    /// 0x2B8978: `p` tumbles off the edge (not in state 1's 0x33, nor by a wall throw 0x2B8EA0 kind 1): [64FBD0] 0,
    /// [64FBA8] 3; the first time ([64FCA8] 0) its way by its body (0x2C59A0) and the fall 0x2B87E0 kind 0,
    /// [64FCA8] 1; again [64FBA0] 3. shortcut: [64FBD0] in states 0xA / 0xB (0x2CDED8) is not ported.
    fn tumble(&mut self, p: usize, g: &Ground) {
        let s = self.s(p);
        if s.state == 1 && s.action == 0x33 || self.wall_throw(p, 1) {
            return;
        }
        let m = self.me(p);
        (m.fbd0, m.fba8) = (0, 3);
        if m.fca8 == 1 {
            m.fba0 = 3;
            return;
        }
        let way = self.body_way(p);
        self.me(p).b1c = u32::from(way);
        self.tumble_start(p, 0, g);
        self.me(p).fca8 = 1;
    }

    /// 0x2C59A0: the way `p`'s body lies: from its place (0x531B80) to the pelvis's y axis (0x531170) when that leans
    /// more than it stands (by the pelvis's z axis 0x531150 in the guard / hit states, turned round upside down; else
    /// +0x1C as it is), turned round unless +0x35.
    fn body_way(&self, p: usize) -> u16 {
        let s = self.s(p);
        let pl = s.place[0];
        let v = [s.sk.up[0] - pl[0], s.sk.up[1] - pl[1], s.sk.up[2] - pl[2]];
        let flat = (v[0] * v[0] + v[2] * v[2]).sqrt();
        let (x, z) = if flat < v[1].abs() {
            if !((7..=0xB).contains(&s.state) || s.state == 0xF) {
                return s.b1c as u16;
            }
            let w = [s.sk.fwd[0] - pl[0], s.sk.fwd[2] - pl[2]];
            if v[1] < 0.0 {
                (-w[0], -w[1])
            } else {
                (w[0], w[1])
            }
        } else if s.b35 != 0 {
            (v[0], v[2])
        } else {
            (-v[0], -v[2])
        };
        atan2(-z, x)
    }

    /// 0x2B87E0: `p` starts falling off (row `k` of 0x5A7D78): out of a wall ([64F0E8] < 8) [64F0F0] by the nearest
    /// wall (0x307D18; turned round when in front of it) - 0x4000; +0x14 its +0x1C, its height its place's; the
    /// reaction by +0x35 (lifted) and whether it is turned from the wall (0x2BEDC0 kind 1: +0x45 0xA, else 0xB).
    fn tumble_start(&mut self, p: usize, k: usize, g: &Ground) {
        const FALLS: [[u16; 4]; 2] = [[0x200, 0x202, 0x201, 0x203], [0x21F, 0x222, 0x221, 0x220]];
        let s = self.s(p);
        if s.f0e8 < 8 {
            let w = g.nearest(s.pos[0], s.pos[2], 3);
            if w.kind >= 8 {
                let way = if 0.0 < w.dist { w.angle.wrapping_add(0x8000) } else { w.angle };
                self.me(p).f0f0 = way.wrapping_sub(0x4000);
            }
        }
        let m = self.me(p);
        (m.b14, m.pos[1]) = (m.b1c, m.place[0][1]);
        let turned = self.bedc0(p, self.s(p).b1c.wrapping_sub(self.s(p).f0f0), 1);
        let row = FALLS.get(k).copied().unwrap_or_default();
        let lifted = usize::from(self.s(p).b35 == 1) * 2;
        let (b45, a) = if turned { (0xA, row[lifted]) } else { (0xB, row[lifted + 1]) };
        self.me(p).b45 = b45;
        self.fall(a, p);
    }

    /// 0x2B5A50 (the fight frame's after the hits): 0x2B5F48: per player held by a wall (+0x40 1 / 4) its wall reaction:
    /// +0x36 1 when the pelvis's y axis is below bone 2's height (0x531170 + 16p, 0x531B80 + 0x20p), +0x1C its way
    /// (from the place 0x531B80 to 0x531150), 0x2BEDC0 kind 1; with [64FBA0] 2 / 4 the reaction 0x2BA4F8 of kind 5
    /// after a blow into the wall ([64FC10] 1, [64FC40] set), 7 on a wall 0x2BBDC0 breaks, else 0; else by its move
    /// (0x2BA5C8); then (not with [64FBB0]) after the blow its side by [64FC40], its yaw to the wall and the place it
    /// met it (0x5AE750), else turned by [652E70]; [64FBD0] 0, [64FBA8] 1, [64FB90] 1. On +0x40 4 (walls 0xC / 0xD /
    /// 0x18) a blow on a danger zone's stage falls (`zone_hit`; stage 0x13 with [64E32D] 0 and [64FC40]: kind 5), no
    /// damage. shortcut: 0x2B5D00 (the raised floors, 0x2B9288 / 0x2B6860 / 0x2B6988), [64FBCA] / [64FBBA]
    /// (0x2B5AA8..), 0x2B4D68 and the stage objects (0x30A9A0, stages 13, 41, 42) are not ported.
    fn walled(&mut self, g: &Ground, slot: &mut i8) {
        for p in 0..2 {
            let s = self.s(p);
            let st = self.f.e2e0;
            if !matches!(s.b40, 1 | 4) {
                continue;
            }
            if matches!(st, 0xD | 0x29 | 0x2A) && !(st == 0x29 && s.f0e8 != 0x18) && (0xA..=0xB).contains(&s.state) {
                continue;
            }
            let b36 = u8::from(!(0.0 <= s.sk.up[1] - s.place[0][1]));
            let pl = s.place[0];
            let mut way = u32::from(atan2(-(s.sk.fwd[2] - pl[2]), s.sk.fwd[0] - pl[0]));
            if b36 == 1 {
                way = (way + 0x8000) & 0xFFFF;
            }
            (self.me(p).b36, self.me(p).b1c) = (b36, way);
            self.bedc0(p, way.wrapping_sub(s.f0f0), 1);
            let blow = s.fc10 == 1 && s.fc40 != 0;
            let danger = matches!(s.fba0, 2 | 4);
            let thirteen = st == 0x13 && self.f.e32d == 0;
            // 0x2B61C4 / 0x2B6220
            let zone = s.b40 == 4 && danger && !(thirteen && blow) && zone(st, self.f.e32d, s.f0e8);
            let a = if zone {
                self.zone_hit(p, g, slot)
            } else if danger {
                self.wall_reaction(
                    p,
                    if blow {
                        5
                    } else if !self.breaks(s.fc28) {
                        7
                    } else {
                        0
                    },
                )
            } else if matches!(s.b2c, 0x202C | 0x2211 | 0x2213) {
                // 0x2BA5C8: by the move's frames [64FAC8 + 2p]
                let list: &[(u16, u16)] = match s.b2c {
                    0x202C => &[(0x44, 0x253), (0x33, 0x252), (0x2A, 0x251), (0x24, 0x253), (0x1C, 0x252), (1, 0x251)],
                    0x2211 => &[(0x31, 0x252), (0x2A, 0x251), (0x23, 0x253), (0x1D, 0x252), (1, 0x251)],
                    _ => &[(0x1E, 0x252), (0x15, 0x251), (0xD, 0x253), (7, 0x252), (1, 0x251)],
                };
                list.iter().find(|e| s.fac8 >= e.0).map_or(NONE, |e| e.1)
            } else {
                self.wall_reaction(p, if s.b2c == 0x2212 { 6 } else { 0 })
            };
            self.fall(a, p);
            let s = self.s(p);
            // 0x2B654C: on +0x40 4 the blow's damage by 0x5A7790's row [64E5A8] (always 2): [64FBA0] 4 0.16 x
            // [64FBD0] + 4, 2 10
            if s.b40 == 4 && !zone && !(thirteen && blow) {
                match s.fba0 {
                    4 => self.me(p).fce8 = (f32::from(s.fbd0) * f32::from_bits(0x3E23_F141) + 4.0) as i32 as u16,
                    2 => self.me(p).fce8 = 10,
                    _ => {}
                }
            }
            if s.fbb0 == 0 {
                let m = self.me(p);
                if matches!(s.fba0, 2 | 4) && s.fc10 == 1 {
                    match s.fc40 {
                        1 => m.b3a = 0,
                        2 => m.b3a = 1,
                        _ => {}
                    }
                    let behind = matches!(s.b45, 1 | 4 | 6 | 9 | 0xB);
                    m.b14 = if behind { s.fc18.wrapping_sub(0x4000) } else { s.fc18.wrapping_add(0x4000) };
                    (m.pos[0], m.pos[2]) = (s.x750[0], s.x750[2]);
                } else {
                    m.b14 = if s.x2e70 == 1 { s.f0f0.wrapping_add(0x8000) } else { s.f0f0 };
                }
                m.b1c = m.b14;
            }
            let m = self.me(p);
            if m.fba0 != 4 {
                m.fbd0 = 0;
            }
            (m.fba8, m.fb90) = (1, 1);
        }
    }

    /// 0x2B62DC: a blow into a danger zone's wall: [64FBB0] 1, the place it falls from (0x2BBFC0); its way +0x14 off
    /// the wall's (turned round unless hit from behind: +0x45 1 / 4 / 6 / 9 / 0xB), at most 0x1555 (0xAAA on stage
    /// 0xC) off [64F0F0], turned back; reaction kind 2 (1 on stages 0xB / 0xC, 8 on 0x29, those with [64FCA8] 1).
    /// With [64FBE0] 1 (a wall throw's) +0x45 is the wall throw record's side ([64FC48], 0x2BF360: 1, else 0) and
    /// +0x14 the wall's way - 0x4000.
    fn zone_hit(&mut self, p: usize, g: &Ground, slot: &mut i8) -> u16 {
        let st = self.f.e2e0;
        self.me(p).fbb0 = 1;
        self.falls_from(p, g);
        if self.s(p).fbe0 == 1 {
            self.wall_side(p);
            let m = self.me(p);
            m.b14 = m.fc18.wrapping_sub(0x4000);
        }
        let behind = matches!(self.s(p).b45, 1 | 4 | 6 | 9 | 0xB);
        let m = self.me(p);
        if m.fbe0 != 1 && !behind {
            m.b14 = m.b14.wrapping_add(0x8000);
        }
        let lim: i32 = if st == 0xC { 0xAAA } else { 0x1555 };
        let off = (m.b14.wrapping_sub(m.f0f0).wrapping_add(0x8000) & 0xFFFF) as i32 - 0x8000;
        if lim < off {
            m.b14 = m.f0f0.wrapping_add(lim as u32);
        } else if off < -lim {
            m.b14 = m.f0f0.wrapping_sub(lim as u32);
        }
        if !behind {
            m.b14 = m.b14.wrapping_add(0x8000);
        }
        if matches!(st, 0xB | 0xC | 0x29) {
            m.fca8 = 1;
        }
        if matches!(st, 0xC | 0x29) {
            *slot = p as i8;
        }
        self.wall_reaction(
            p,
            match st {
                0xB | 0xC => 1,
                0x29 => 8,
                _ => 2,
            },
        )
    }

    /// 0x2BBFC0: the first side to fall ([64FBEA] -1) sets the place it falls from (0x5AE740): its place on its floor
    /// (0x2A02F0), moved to 0.5 off the nearest wall (0x307D18 = 0x306090 mode 3) when there is one; [64FBEA] = `p`.
    fn falls_from(&mut self, p: usize, g: &Ground) {
        if self.f.fbea != -1 {
            return;
        }
        let s = self.s(p);
        let mut at = [s.pos[0], self.floor(p, g), s.pos[2]];
        let w = g.nearest(at[0], at[2], 3);
        if w.kind >= 8 {
            let d = w.dist - 0.5;
            at[0] -= d * sin16(w.angle as i32);
            at[2] -= d * cos16(w.angle as i32);
        }
        (self.f.x740, self.f.fbea) = (at, p as i8);
    }

    /// 0x2BA4F8: the wall reaction of `kind` (0x5A7D30: front, behind, lifted front, lifted behind).
    fn wall_reaction(&self, p: usize, kind: usize) -> u16 {
        let s = self.s(p);
        self.wall_reaction_for(kind, s.b45, s.b36)
    }

    pub(super) fn wall_reaction_for(&self, kind: usize, b45: u8, b36: u8) -> u16 {
        const WALL: [[u16; 4]; 9] = [
            [0x227, 0x228, 0x235, 0x236],
            [0x20E, 0x20F, 0x210, 0x211],
            [0x180, 0x181, 0x16A, 0x16B],
            [0x216, 0x217, 0x219, 0x21A],
            [0x218, 0x217, 0x219, 0x21A],
            [0x237, 0x238, 0x239, 0x23A],
            [0x251, 0x251, 0x252, 0x252],
            [0x24D, 0x24E, 0x24F, 0x250],
            [0x212, 0x213, 0x214, 0x215],
        ];
        let behind = matches!(b45, 1 | 4 | 6 | 9 | 0xB);
        WALL.get(kind).map_or(NONE, |r| r[2 * usize::from(b36 == 1) + usize::from(behind)])
    }

    /// 0x2BBDC0: whether a wall of `kind` breaks on this stage (the walls 0xC / 0xD / 0x18 but on stages 0xC, 0x29,
    /// 0x13 and 0x15's 0xD where some stages keep them; 0x10 / 0x11 on stages 0xA / 0xB; never 0x14 / 0x15; all others).
    pub(super) fn breaks(&self, kind: u8) -> bool {
        let st = self.f.e2e0;
        match kind {
            0xC | 0xD | 0x18 => {
                if matches!(st, 0x12 | 0x25) {
                    return false;
                }
                let kept = matches!(st, 0xA..=0xC | 0xF | 1 | 0x22 | 0x10 | 0x1A | 0x23 | 8 | 0x15 | 0x28 | 0x29) || st == 0x13 && self.f.e32d == 0;
                !kept || matches!(st, 0xC | 0x29 | 0x13) || st == 0x15 && kind == 0xD
            }
            0x10 | 0x11 => matches!(st, 0xA | 0xB),
            0x14 | 0x15 => false,
            _ => true,
        }
    }

    /// 0x2BD690: the stages whose walls hold a thrown fighter: 13 and 42, 41 with [64FC28] 0x18.
    pub(super) fn stage_holds(&self, p: usize) -> bool {
        match self.f.e2e0 {
            0xD | 0x2A => true,
            0x29 => self.s(p).fc28 == 0x18,
            _ => false,
        }
    }

    /// 0x2A0EC8: `p` stepping (2 / 3) within 0.6 ([64B4E0]) of the foe (0.25 once against a wall), the foe not getting
    /// up (0x2C1658), [64FBB0] of the foe not 1, `p` not turned away (0x2C05E0): a wall a unit along its way (half
    /// width 0x2000, mode 1) behind the foe pushes it back by what is left of 0.6.
    fn backed(&mut self, p: usize, dist: &mut f32, ang: &mut u32, g: &Ground) {
        let (me, foe) = (self.s(p), self.s(p ^ 1));
        let (dx, dz) = (foe.pos[0] - me.pos[0], foe.pos[2] - me.pos[2]);
        let d = (dx * dx + dz * dz).sqrt();
        if !(d < 0.6) || !matches!(me.state, 2 | 3) || (me.sk.nudged != 0 && !(d < 0.25)) {
            return;
        }
        if foe.fbb0 == 1 || self.foe_rising(p) || self.turned(p) {
            return;
        }
        let w = g.ray((1.0, 0x2000, 0), foe.pos[0], foe.pos[2], self.yaw(p).wrapping_add(0x4000), 1);
        if w.kind >= 8 {
            (*ang, *dist) = (w.angle, 0.6 - d);
            self.me(p).sk.nudged = 1;
        }
    }
}

/// 0x2B61C4: whether a blow into a wall of `kind` (0xC / 0xD / 0x18) sends its fighter over it.
fn zone(stage: u8, area: u8, kind: u32) -> bool {
    matches!(stage, 1 | 8 | 0xA..=0xC | 0xF | 0x10 | 0x15 | 0x1A | 0x22 | 0x23 | 0x28) || stage == 0x13 && area == 0 || stage == 0x29 && kind != 0x18
}
pub(super) fn breaks_through(stage: u8, area: u8, kind: u8) -> bool {
    matches!(kind, 0xC | 0xD | 0x18) && zone(stage, area, kind.into())
}

/// A stage object (0x30A8F0): its place, its radius, its height over it.
type Post = ([f32; 3], f32, f32);

/// Stage 41, 0x3680F8: eight short posts between two rows of tall columns.
/// shortcut: the posts a fighter was thrown into (0x3681B8 / 0x3681E8) stay standing; port with their blast
const POSTS_41: [Post; 18] = {
    const fn low(x: f32, z: f32) -> Post {
        ([x, 0.0, z], 0.5, 2.7)
    }
    const fn tall(x: f32, z: f32) -> Post {
        ([x, 0.0, z], 0.4, 10.0)
    }
    [
        low(-8.75, -7.5),
        low(-8.75, -2.5),
        low(-8.75, 2.5),
        low(-8.75, 7.5),
        low(8.75, -7.5),
        low(8.75, -2.5),
        low(8.75, 2.5),
        low(8.75, 7.5),
        tall(-16.0, 7.0),
        tall(-16.0, 2.0),
        tall(-16.0, -3.0),
        tall(-16.0, -8.0),
        tall(-5.0, 15.0),
        tall(5.0, 15.0),
        tall(16.0, 2.0),
        tall(16.0, -3.0),
        tall(16.0, 7.0),
        tall(16.0, -8.0),
    ]
};
/// Stage 19, 0x3392E8: the places of its model's nodes 52, 47, 49, 50 (upper floor only).
const POSTS_19: [Post; 4] =
    [([-11.4, 1.1999997, -2.600003], 0.4, 5.0), ([3.799998, 1.1999997, -2.600003], 0.4, 5.0), ([11.4, 1.1999997, -10.20001], 0.4, 5.0), ([11.4, 1.6374997, -2.600005], 0.4, 5.0)];
/// Stage 34, 0x354EA8 (0x36FE68): its model's trees.
const POSTS_34: [Post; 4] =
    [([-0.6500019, 1.2997051, -17.5], 0.25, 3.5), ([18.268995, 1.6903584, -14.693001], 0.25, 3.5), ([18.074997, 1.8113842, 3.6089988], 0.25, 3.5), ([17.214998, 1.8759276, 13.208996], 0.25, 3.5)];

/// 0x30A890 / 0x30A8F0: the stage's objects. shortcut: stages 1, 13, 15 and 42 (not in VERSUS); port with their modes
pub(super) fn posts(stage: u8, area: u8) -> &'static [Post] {
    match stage {
        19 if area == 0 => &POSTS_19,
        34 => &POSTS_34,
        41 => &POSTS_41,
        _ => &[],
    }
}

/// The place of object `i`.
pub(super) fn post_place(stage: u8, area: u8, i: usize) -> [f32; 3] {
    posts(stage, area).get(i).map_or([0.0; 3], |p| p.0)
}

/// The wall kind object `i` counts as (0x2BD008, 0x306BC4, 0x307DE8).
fn post_kind(stage: u8, i: usize) -> u32 {
    if stage == 41 && i < 8 {
        0x18
    } else {
        0xB
    }
}

/// 0x306940: the first object within two metres of the root.
fn post_near(posts: &[Post], [x, _, z]: [f32; 3]) -> Option<usize> {
    posts.iter().position(|&([cx, _, cz], ..)| (cx - x) * (cx - x) + (cz - z) * (cz - z) < 4.0)
}

/// 0x306A10: how deep a body point is in an object.
fn post_depth(&([cx, cy, cz], radius, height): &Post, [x, y, z]: [f32; 3]) -> Option<f32> {
    if height < y - cy {
        return None;
    }
    let (dx, dz) = (cx - x, cz - z);
    let (u, v) = (dx / radius, dz / radius);
    let d = v * v + u * u;
    if 1.0 <= d {
        return None;
    }
    let r = d.sqrt();
    if r == 0.0 {
        return Some(radius);
    }
    let (a, b) = (dx * (1.0 - r) / r, dz * (1.0 - r) / r);
    Some((b * b + a * a).sqrt())
}

/// 0x2BCC68: the same for stage 34's trees, thick at the root (0x5A7B90).
fn tree_depth(&([cx, cy, cz], _, height): &Post, [x, y, z]: [f32; 3]) -> Option<f32> {
    let h = y - cy;
    if height < h {
        return None;
    }
    let (dx, dz) = (cx - x, cz - z);
    let r = if 2.5 < h {
        (0.3 - 0.2) / (3.5 - 2.5) * (h - 2.5) + 0.2
    } else if 1.2 < h {
        (0.2 - 0.6) / (2.5 - 1.2) * (h - 1.2) + 0.6
    } else {
        0.6
    };
    let d = (dx * dx + dz * dz).sqrt();
    (d < r).then_some(r - d)
}

/// 0x3066E8: the object nearest the way `way` from (`x`, `z`), its near side within `reach` and its middle within `half`
/// of the way (and a little more near by: [64B900]); its index, the way to its middle and the distance to its side.
pub(super) fn post_ray(stage: u8, area: u8, x: f32, z: f32, reach: f32, way: u32, half: i32) -> Option<(usize, Wall)> {
    let mut best: Option<(f32, usize, Wall)> = None;
    for (i, &([cx, _, cz], radius, _)) in posts(stage, area).iter().enumerate() {
        let (dx, dz) = (cx - x, cz - z);
        let angle = u32::from(atan2(dx, dz));
        let (a, b) = (sin16(angle as i32) * radius * 0.5, cos16(angle as i32) * radius * 0.5);
        let dist = (dz * dz + dx * dx).sqrt() - (b * b + a * a).sqrt();
        let off = (((angle.wrapping_sub(way).wrapping_add(0x8000) & 0xFFFF) as i32 - 0x8000) as f32).abs();
        if reach < dist || half as f32 + 4368.6 / dist < off || best.is_some_and(|b| b.0 <= off) {
            continue;
        }
        best = Some((off, i, Wall { kind: post_kind(stage, i), angle, dist, off: 0 }));
    }
    best.map(|(_, i, w)| (i, w))
}

/// 0x2BCF00: object `i` at a body point (and as high as the torso) of a fighter at `root`.
pub(super) fn post_met(stage: u8, area: u8, i: usize, root: [f32; 3], [at, torso]: [[f32; 3]; 2], crouched: bool) -> Option<Wall> {
    let post = posts(stage, area).get(i)?;
    let own = match stage {
        34 => tree_depth(post, torso),
        19 if crouched => post_depth(&(post.0, 0.5, post.2), at),
        _ => None,
    };
    let dist = own.or_else(|| post_depth(post, at))?;
    Some(Wall { kind: post_kind(stage, i), angle: atan2(post.0[0] - root[0], post.0[2] - root[2]).into(), dist, off: 0 })
}

/// 0x2BC970: stage 8's ledge over its back wall leans in below (0x5A7E80).
pub(super) fn ledge([x, y, z]: [f32; 3]) -> Option<Wall> {
    if !(-4.9..=-0.5).contains(&x) {
        return None;
    }
    let edge = if y < 1.3 {
        -7.7
    } else if y < 1.7 {
        (-7.9 - -7.7) / (1.7 - 1.3) * (y - 1.3) + -7.7
    } else {
        -7.9
    };
    (z < edge).then_some(Wall { kind: 0x14, angle: 0x8000, dist: edge - z, off: 0 })
}

// 0x2BC6D8. The four openings have different centres (0x5A7B20)
// but share a piecewise-linear rim profile (0x5A7B60).
pub(super) fn curved_wall([x, y, z]: [f32; 3]) -> Option<Wall> {
    let (angle, across, height, depth) = if z > 8.0 {
        (0, x, y - 2.89275, 8.3725 - z)
    } else if x > 8.0 {
        (0x4000, z, y - 2.89275, 8.5725 - x)
    } else if z < -8.0 {
        (0x8000, x, y - 2.78025, z + 8.391)
    } else if x < -8.0 {
        (0xC000, z, y - 2.78025, x + 8.591)
    } else {
        return None;
    };
    if across.abs() >= 2.72253 {
        return None;
    }
    let h = height - 1.0;
    let r = (across * across + h * h).sqrt();
    let rim = if r < 2.46164 {
        0.0
    } else if r < 2.53984 {
        0.16953_f32 / (2.53984_f32 - 2.46164) * (r - 2.46164)
    } else if r < 2.72253 {
        (0.29584_f32 - 0.16953) / (2.72253_f32 - 2.53984) * (r - 2.53984) + 0.16953
    } else {
        0.29584
    };
    (depth < rim).then_some(Wall { kind: 12, angle, dist: rim - depth, off: 0 })
}

/// 0x2B6EE0: the fall of `p` to the lower floor, by the stage's kind (0x2B6A80: 0x5A7570's row): kind 2 (stages 5, 19,
/// 40) only takes the ground of the variant [64E313] (`area`); 0 / 1 bring the fight into the lower floor's system
/// (out of it), on another stage ([64E34E] the other of the two loaded) when the row says so. Then [64E32D]
/// (0x2B6B80). shortcut: [64FBBC] and 0x3053B8's [650784] / [650788] are not ported.
pub(super) fn fall_off(f: &mut doa2::commands::Fight, p: usize) {
    let at = f.sides[p].pos;
    f.e313 = area(f.e2e0, f.e313, f.fbba, at[0], at[2]);
    f.fbba = 0;
    let row = FALL_STAGES.iter().find(|r| r.0 == f.e2e0).filter(|r| r.1 != 2);
    if let Some((&(_, kind, ..), &(origin, way, other, own))) = row.and_then(|r| Some((r, FALL_ROWS.get(r.2 + usize::from(f.e313))?))) {
        moved(f, origin, way, if other == 1 { kind } else { own });
        if other == 1 {
            lower_stage(f);
        }
    }
    // 0x2B6B80
    f.e32d = if matches!(f.e2e0, 5 | 19 | 21 | 40) { f.e313 } else { 0 };
}

/// 0x2B6BE0 (by stage, table 0x634380): the part [64E313] of the lower floor a side at `x`, `z` falls to, from the one it
/// is on (`was`), `held` [64FBBA].
fn area(stage: u8, was: u8, held: u8, x: f32, z: f32) -> u8 {
    match stage {
        0 => u8::from(held == 2),
        1 | 15 | 34 => u8::from(x >= -z),
        5 | 19 | 40 => was ^ 1,
        7 => u8::from(0.0 >= z),
        10 if 5.625 < x => 1,
        10 if x < -5.625 => 2,
        11 if 4.0 < z => 3,
        11 => match was {
            3 => 4,
            4 => 0,
            _ => was,
        },
        12 => match (x < -z, z < x) {
            (true, true) => 0,
            (true, false) => 2,
            (false, _) if x < z => 1,
            _ => 3,
        },
        13 => was,
        16 | 26 | 35 if x < -5.0 => 2,
        16 | 26 | 35 => match was {
            2 => 3,
            3 => 0,
            _ => was,
        },
        20 => u8::from(z >= 0.0),
        21 => match was + 1 {
            1 if z < x && z < -3.0 => 4,
            1 if -z - 5.0 < x => 2,
            2 if -20.0 < x && z < 0.0 => 5,
            3 if 8.0 < x => 6,
            n @ 1..=3 => n,
            _ if x < -35.0 => 7,
            _ => 0,
        },
        30 => was & 3,
        _ => 0,
    }
}

/// 0x2B6F90 (`kind` 0) / 0x2B7420 (1): both fighters, their speeds and floors, the place fallen from and the camera into
/// the system at `origin` turned by `way`, or out of it.
fn moved(f: &mut doa2::commands::Fight, origin: [f32; 3], way: u16, kind: i8) {
    let into = kind == 0;
    let turn = if into { u32::from(way).wrapping_neg() } else { u32::from(way) };
    let (sn, cs) = (sin16(turn as u16 as i32), cos16(turn as u16 as i32));
    let rotate = |[x, y, z]: [f32; 3]| [x * cs + z * sn, y, -x * sn + z * cs];
    let point = |p: [f32; 3]| {
        if into {
            rotate(std::array::from_fn(|i| p[i] - origin[i]))
        } else {
            let q = rotate(p);
            std::array::from_fn(|i| q[i] + origin[i])
        }
    };
    for s in &mut f.sides {
        s.pos = point(s.pos);
        s.place = s.place.map(point);
        s.kept = point(s.kept);
        s.vel = rotate(s.vel);
        s.f490 += if into { -origin[1] } else { origin[1] };
        for a in [&mut s.b14, &mut s.b18, &mut s.b1c] {
            *a = a.wrapping_add(turn) & 0xffff;
        }
    }
    f.x740 = point(f.x740);
    let k = &mut f.cam;
    k.cur.eye = point(k.e480);
    let look = rotate(std::array::from_fn(|i| k.e490[i] - k.e480[i]));
    k.cur.target = std::array::from_fn(|i| k.cur.eye[i] + look[i]);
    k.cur.angles(1);
}

/// 0x2749B8 and [64E34E] ^ 1: the fight goes on on the other of the two stages loaded.
fn lower_stage(f: &mut doa2::commands::Fight) {
    (f.e2e0, f.e34e) = (doa2::other_stage(f.e2e0), f.e34e ^ 1);
    doa2::camera::sway_set_up(f);
    if f.e2e0 == 13 {
        // 0x32FC30: two sets of 21 pieces of glass, two or four float
        // offsets and two angles per piece. Their draws are still missing.
        for group in [4, 2] {
            for _ in 0..21 {
                for _ in 0..group {
                    f.rng_f();
                }
                f.rand();
                f.rand();
            }
        }
    }
}

/// 0x2BA6A8: how far (`x`, `z`) is past the line from (x0, z0) to (x1, z1), between its ends, and the way there.
fn past_line(&[x0, z0, x1, z1]: &[f32; 4], x: f32, z: f32) -> Option<(u32, f32)> {
    let (dx, dz) = (x1 - x0, z1 - z0);
    let way = u32::from(atan2(dx, dz));
    let (sn, cs) = (sin16(way as i32), cos16(way as i32));
    let (rx, rz) = (x - x0, z - z0);
    let (along, past) = (cs * rz + sn * rx, -sn * rz + cs * rx);
    (0.0 <= along && along <= (dx * dx + dz * dz).sqrt() && 0.0 < past).then_some((way.wrapping_add(0x4000), past))
}

/// 0x2BA820: the first of the lines passed.
fn past_lines(lines: &[[f32; 4]], [x, _, z]: [f32; 3]) -> Option<(u32, f32)> {
    lines.iter().find_map(|l| past_line(l, x, z))
}

/// 0x2BAA00's first switch: the guides a fighter over an edge slides along, by stage (0x5A79B8..0x5A7B08) and its area
/// ([64E32D]); some not with [64FB90]. shortcut: stage 21's third area's guide goes with its rail ([6508FC] 0,
/// 0x340720), which does not break here.
fn edge_guide(stage: u8, area: u8, fb90: u8, g: &Ground, pos: [f32; 3]) -> Option<(u32, f32)> {
    let free = |lines| if fb90 == 0 { past_lines(lines, pos) } else { None };
    match stage {
        0 => past_lines(&[[5.0, 26.0, -15.0, 22.5], [-15.0, 22.5, -20.0, 10.5]], pos),
        10 => past_lines(&[[16.5, 3.5, 17.5, 6.0], [-17.5, 6.0, -16.5, 3.5]], pos),
        1 | 15 | 34 => past_lines(&[[11.75, 19.5, 14.25, 22.0], [10.75, 25.0, 8.5, 21.5], [-16.5, -15.0, -12.0, -16.5]], pos).or_else(|| free(&[[-11.5, -10.75, -18.5, -8.75]])),
        16 | 26 | 35 => free(&[[-12.0, 0.5, -16.0, 1.0], [-15.0, -4.0, -12.25, -4.0]]),
        // the standing fences' (gp+0x5E4, 0x304E2C: 0.75 in from each)
        19 if area == 0 => past_lines(&[[3.8, -3.0, 3.2, -2.5], [-11.0, -2.5, -11.5, -3.0]], pos).or_else(|| past_lines(&g.fence_lines(), pos)),
        20 => past_lines(&[[11.0, 15.5, 15.0, 20.0], [5.0, 30.0, 0.5, 22.5], [0.5, -22.5, 5.0, -30.0], [15.0, -20.0, 11.0, -15.5]], pos),
        21 => match area {
            0 => free(&[[-19.0, -5.5, -6.0, -5.5], [7.0, -0.25, 30.0, -0.25]]),
            1 => free(&[[-31.75, 2.0, -31.75, -4.0], [-31.75, -4.0, -26.0, -4.0], [-7.25, 1.5, -7.25, 5.5]]),
            2 => past_lines(&[[7.75, 12.0, 7.75, 15.5]], pos),
            _ => None,
        },
        _ => None,
    }
}

/// 0x2BAA00's second switch: the stage's own wall for a side in the test 0xF (`all`) or 0xF / 0x10 (`both`).
fn own_wall(stage: u8, area: u8, all: bool, both: bool, pos: [f32; 3]) -> Option<(u32, f32)> {
    let [x, _, z] = pos;
    let toward = |(dx, dz, depth): (f32, f32, f32)| (u32::from(atan2(dx, dz)), depth);
    // 0x2BA968: a post, its middle that way and `r` round
    let post = |cx: f32, cz: f32, r: f32| {
        let (dx, dz) = (cx - x, cz - z);
        let d = (dx * dx + dz * dz).sqrt();
        (d < r).then(|| toward((dx, dz, r - d)))
    };
    let past = |way: u32, depth: f32| (0.0 < depth).then_some((way, depth));
    match stage {
        1 | 15 | 34 if both => past_lines(&[[31.5, -18.0, 31.5, -12.5], [31.5, -12.5, 26.5, -5.5], [32.5, -13.5, 30.5, -11.5]], pos),
        10 if both => radial_wall(x, z - 4.0, 17.0).map(toward),
        12 if all => radial_wall(x, z, 7.0).map(toward),
        13 if all => past(0, z - 14.5),
        19 if both && area == 0 => {
            // 0x2BB14C: the front rail, else the middle of the cell stood on (7.6 wide), 3 round it
            if 2.0 < z {
                return Some((0, z - 2.0));
            }
            let cell = |v: f32| (v / 7.6) as i32 - i32::from(v < 0.0);
            let (i, j) = (cell(x + 3.8).clamp(-2, 2), cell(z + 3.8 - 1.2).clamp(-2, 0));
            let i = match i {
                -1 if j < 0 => -2,
                0 if j < 0 => 1,
                _ => i,
            };
            radial_wall(x - i as f32 * 7.6, z - (j as f32 * 7.6 + 1.2), 3.0).map(toward)
        }
        19 if both && area == 1 => box_wall(x, z, [-8.0, 0.5], [f32::NEG_INFINITY, -6.0]).map(toward),
        20 if both => past_lines(&[[-3.0, 16.0, -6.5, 0.0], [-6.5, 0.0, -3.0, -16.0], [-3.0, -16.0, 1.5, -23.0]], pos),
        21 if both => match area {
            0 => past(0x8000, -4.5 - z),
            1 => past(0x4000, x + 7.5),
            2 => post(-6.5, 4.5, 2.0),
            3 => past(0x4000, x - 7.0),
            _ => None,
        },
        30 if both => post(17.0, 1.0, 2.0).or_else(|| post(-17.0, -1.0, 2.0)),
        31 if all => post(-7.0, 11.0, 3.0),
        33 if both => bank(x, z),
        37 if both => past_lines(&[[3.5, 8.5, -3.5, 8.5], [-8.5, 3.5, -8.5, -3.5], [-3.5, -8.5, 3.5, -8.5], [8.5, -3.5, 8.5, 3.5]], pos),
        40 if all && area == 0 => box_wall(x, z, [-4.5, 4.5], [-7.0, 7.0]).map(toward),
        _ => None,
    }
}

/// 0x2B47B8: stage 33's bank (0x5A7690): past the nearest of its lines (0x2B4920) by how much and the way.
fn bank(x: f32, z: f32) -> Option<(u32, f32)> {
    const LINE: [[f32; 2]; 27] = [
        [15.5, -1.5],
        [15.5, -0.5],
        [15.0, 0.0],
        [12.0, 0.0],
        [11.0, 0.5],
        [6.0, 0.5],
        [4.0, 3.5],
        [2.0, 4.0],
        [1.0, 5.0],
        [-1.0, 5.0],
        [-1.5, 4.5],
        [-1.5, 1.5],
        [-3.5, 0.0],
        [-5.5, 0.0],
        [-5.75, -0.5],
        [-5.5, -1.0],
        [-4.5, -1.0],
        [-4.0, -1.5],
        [7.0, -4.5],
        [8.0, -6.0],
        [8.0, -11.5],
        [8.5, -11.75],
        [9.0, -11.5],
        [9.0, -8.0],
        [9.5, -7.5],
        [11.0, -7.5],
        [15.5, -1.5],
    ];
    let mut best: Option<(u32, f32)> = None;
    for l in LINE.windows(2) {
        let ([x0, z0], [x1, z1]) = (l[0], l[1]);
        let (dx, dz) = (x1 - x0, z1 - z0);
        let len = (dx * dx + dz * dz).sqrt();
        let (ux, uz, rx, rz) = (dx / len, dz / len, x - x0, z - z0);
        let (along, side) = (uz * rz + ux * rx, uz * rx - ux * rz);
        let (vx, vz, mut d) = if along <= 0.0 {
            (rx, rz, (rz * rz + rx * rx).sqrt())
        } else if len <= along {
            let (ex, ez) = (x - x1, z - z1);
            (ex, ez, (ez * ez + ex * ex).sqrt())
        } else {
            (uz, -ux, side)
        };
        let mut way = u32::from(atan2(vx, vz));
        if side < 0.0 && 0.0 < d {
            (way, d) = (way.wrapping_add(0x8000), -d);
        }
        if best.is_none_or(|b| d.abs() < b.1.abs()) {
            best = Some((way, d));
        }
    }
    best.filter(|b| 0.0 < b.1)
}

/// 0x2BD210 (0x5A7EA0): where the winner at `pos` jumps down from after `foe` on stages 0x10 / 0x1A / 0x23.
fn jump_spot(foe: &doa2::commands::Side, [x, _, z]: [f32; 3]) -> [f32; 3] {
    const SPOTS: [[f32; 3]; 5] = [[12.5, 16.6, -0.4], [8.1, 17.9, -4.6], [4.7, 16.9, 6.3], [2.5, 16.8, 8.1], [-0.1, 16.8, 9.3]];
    if foe.fb90 == 0 && foe.fb98 == 0 {
        return SPOTS[0];
    }
    if z < -1.0 {
        return SPOTS[1];
    }
    let far = |s: &[f32; 3]| (s[0] - x) * (s[0] - x) + (s[2] - z) * (s[2] - z);
    SPOTS[2..].iter().copied().min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(SPOTS[2])
}

fn radial_wall(x: f32, z: f32, radius: f32) -> Option<(f32, f32, f32)> {
    let dist = (x * x + z * z).sqrt();
    (dist > radius).then_some((x, z, dist - radius))
}

fn box_wall(x: f32, z: f32, xs: [f32; 2], zs: [f32; 2]) -> Option<(f32, f32, f32)> {
    let dx = x - x.clamp(xs[0], xs[1]);
    let dz = z - z.clamp(zs[0], zs[1]);
    (dx != 0.0 || dz != 0.0).then_some((dx, dz, (dx * dx + dz * dz).sqrt()))
}

#[test]
fn each_window_leads_into_the_lower_hall() {
    use crate::rules::commands::Fight;
    for (slot, at) in [[0., 1., -9.], [0., 1., 9.], [-9., 1., 0.], [9., 1., 0.]].into_iter().enumerate() {
        let mut f = Fight { e2e0: 12, ..Default::default() };
        for s in &mut f.sides {
            s.pos = at;
            s.place = [at; 2];
            s.vel = [at[0], -0.1, at[2]];
        }
        fall_off(&mut f, 0);
        assert_eq!((f.e2e0, f.e34e, f.e313), (13, 1, slot as u8));
        for s in f.sides {
            assert_eq!(s.place, [s.pos; 2]);
            assert!(s.pos[0].abs() < 0.00001 && (s.pos[2] - 16.).abs() < 0.00001);
            assert!((s.pos[1] - 16.6).abs() < 0.00001);
            assert!((s.vel[2] + 9.).abs() < 0.00001);
            assert_eq!(s.vel[1], -0.1);
        }
    }
}

#[test]
fn columns_check_the_limb_height_and_push_along_the_root_bearing() {
    let post = POSTS_41[0];
    let [x, _, z] = post.0;
    assert_eq!(post_near(&POSTS_41, [x, 0.0, z - 1.0]), Some(0));
    assert_eq!(post_near(&POSTS_41, [x, 0.0, z - 2.0]), None);
    assert_eq!(post_depth(&post, [x + 0.25, 2.7, z]), Some(0.25));
    assert_eq!(post_depth(&post, [x, 2.701, z]), None);
    assert_eq!(post_depth(&post, [x + 0.5, 0., z]), None);
}

#[test]
fn trees_are_thick_at_the_root_and_a_blow_finds_the_post_ahead() {
    let tree = POSTS_34[0];
    let [x, y, z] = tree.0;
    assert!(tree_depth(&tree, [x + 0.5, y + 1.0, z]).is_some());
    assert!(tree_depth(&tree, [x + 0.5, y + 2.5, z]).is_none());
    assert!(tree_depth(&tree, [x, y + 3.6, z]).is_none());
    let (i, w) = post_ray(41, 0, -8.75, -5.5, 2.0, 0x8000, 0xAAA).unwrap();
    assert_eq!((i, w.kind, w.angle, w.dist), (0, 0x18, 0x8000, 1.75));
    assert!(post_ray(41, 0, -8.75, -5.5, 1.7, 0x8000, 0xAAA).is_none());
    assert!(post_ray(41, 0, -8.75, -5.5, 2.0, 0x4000, 0xAAA).is_none());
    assert!(posts(19, 1).is_empty() && posts(8, 0).is_empty());
}

#[test]
fn stage_8s_ledge_leans_in_below() {
    let depth = |y: f32| ledge([-2.8, y, -7.95]).map(|w| w.dist);
    assert!(depth(1.0).unwrap() > depth(1.5).unwrap() && depth(1.5).unwrap() > depth(2.0).unwrap());
    assert!(ledge([-5.0, 1.0, -7.95]).is_none() && ledge([-2.8, 2.0, -7.85]).is_none());
}

#[test]
fn curved_rims_have_an_open_centre_and_four_different_planes() {
    assert!(curved_wall([0., 3.89275, 8.3]).is_none());
    assert!(curved_wall([2.6, 3.89275, 8.3]).is_some());
    for (v, a) in [([0., 3.89275, 8.5], 0), ([8.7, 3.89275, 0.], 0x4000), ([0., 3.78025, -8.5], 0x8000), ([-8.7, 3.78025, 0.], 0xc000)] {
        let hit = curved_wall(v).unwrap();
        assert_eq!((hit.kind, hit.angle), (12, a));
        assert!(hit.dist > 0.1 && hit.dist < 0.13);
    }
}

#[test]
fn special_walls_measure_only_the_penetration() {
    assert_eq!(radial_wall(3.0, 4.0, 5.0), None);
    assert_eq!(radial_wall(3.0, 4.0, 4.0), Some((3.0, 4.0, 1.0)));
    assert_eq!(box_wall(4.5, -7.0, [-4.5, 4.5], [-7.0, 7.0]), None);
    assert_eq!(box_wall(7.5, -11.0, [-4.5, 4.5], [-7.0, 7.0]), Some((3.0, -4.0, 5.0)));
}

#[test]
fn stages_keep_their_own_walls_and_guides() {
    // stage 20's own wall runs left of its middle, its guides beside the two openings
    let (way, depth) = own_wall(20, 0, true, true, [-7.0, 0.0, 0.5]).unwrap_or_default();
    assert!((0.0..1.0).contains(&depth) && (0xC000 - 0x1000..=0xC000 + 0x1000).contains(&(way & 0xFFFF)), "{way:x} {depth}");
    assert_eq!(own_wall(20, 0, true, true, [0.0; 3]), None);
    assert_eq!(own_wall(20, 0, false, false, [-7.0, 0.0, 0.5]), None);
    let g = Ground::default();
    assert!(edge_guide(20, 0, 0, &g, [13.5, 0.0, 17.5]).is_some());
    assert_eq!(edge_guide(20, 0, 0, &g, [13.5, 0.0, 0.0]), None);
    // stage 33's bank: free inside its line, pushed back outside
    assert_ne!(bank(3.0, 0.0).is_some(), bank(3.0, 6.0).is_some());
    // stage 19's upper floor: the front rail, else the cell stood on
    assert_eq!(own_wall(19, 0, true, true, [0.0, 0.0, 3.0]), Some((0, 1.0)));
    assert_eq!(own_wall(19, 0, true, true, [0.5, 0.0, 1.0]), None);
}
