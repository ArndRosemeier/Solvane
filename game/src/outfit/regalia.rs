//! Shaped armour on top of the fitted shells. Built by the wardrobe worker
//! only when equipment changes. No texture variants or per-piece draws.
mod forge;
use super::{srgb_hex, Layered, Slot, Style, Wear};
use engine::{anim::SkinMesh, glam::Vec3};
use forge::{Forge, Profile, KITE, LEAF, SHELL, SHIELD};
use Style::*;

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const SIDES: [f32; 2] = [-1., 1.];

pub(super) fn attach(meshes: &mut Vec<SkinMesh>, layers: &[Layered], wear: &[Wear]) {
    let mut batch = forge::blank();
    for (i, w) in wear.iter().enumerate() {
        let Some((style, slot)) = w.relief else {
            continue;
        };
        let (Some(dye), Some(rim)) = (
            w.colour.as_deref().and_then(srgb_hex),
            w.trim.as_deref().and_then(srgb_hex),
        ) else {
            continue;
        };
        let Some(host) = layers
            .iter()
            .filter(|l| l.garment == Some(i))
            .map(|l| &meshes[l.mesh])
            .filter(|s| !s.indices.is_empty())
            .max_by_key(|s| s.indices.len())
        else {
            continue;
        };
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for &idx in host.indices.iter() {
            let p = host.positions[idx as usize];
            lo = lo.min(p);
            hi = hi.max(p);
        }
        // Rest-pose height of the slot is much more stable across cuts
        // than its width (a coif includes the neck and shoulders).
        let reference = match slot {
            Slot::Head => 182.,
            Slot::Shoulders => 154.,
            Slot::Chest => 151.,
            Slot::Waist => 107.,
            Slot::Wrists => 122.,
            // Hose also sits under robes and hauberks. Only the outer
            // greaves can safely carry a projecting knee guard.
            Slot::Legs if w.id == "med-greaves" => 53.,
            Slot::Feet => {
                if w.id == "ankle-boots" {
                    21.
                } else {
                    33.
                }
            }
            _ => continue,
        };
        let mut f = Forge {
            mesh: &mut batch,
            host,
            scale: hi.y / reference,
            pin: 0,
            dye,
            rim,
        };
        match slot {
            Slot::Head => f.helm(style, hi),
            Slot::Shoulders => f.shoulders(style, lo, hi),
            Slot::Chest | Slot::Waist => f.torso(style, lo, hi, slot == Slot::Waist),
            Slot::Wrists | Slot::Feet | Slot::Legs => f.limbs(style, lo, hi, slot),
            _ => (),
        }
    }
    if !batch.indices.is_empty() {
        meshes.push(batch)
    }
}

fn profile(style: Style) -> Profile {
    match style {
        Starweaver => KITE,
        Briar => LEAF,
        Tideguard => SHELL,
        Sunward => SHIELD,
    }
}

impl Forge<'_> {
    fn helm(&mut self, style: Style, hi: Vec3) {
        let s = self.scale;
        self.anchor(Y * hi.y);
        if style == Sunward {
            // A swept sagittal comb, stepping down over the nape.
            for i in 0..7 {
                let t = i as f32;
                let axis = Y * (8. - t * 0.68) + Z * (3. - t * 1.65);
                self.plate(
                    SHIELD,
                    axis * 0.56 - Z * (t * 1.25) - Y * 1.1,
                    Z * 3.,
                    axis,
                    X,
                    2.,
                    self.dye,
                );
            }
        }
        for side in SIDES {
            let x = X * side;
            self.anchor(Y * (hi.y - 5. * s) + x * hi.x);
            match style {
                Starweaver => {
                    // Paired horns frame the open centre above the hood.
                    for (a, b, width) in [
                        (Vec3::ZERO, x * 5. + Y * 6., 3.1),
                        (x * 5. + Y * 5., x * 4. + Y * 12., 2.2),
                        (x * 4. + Y * 11., -x * 2. + Y * 17., 1.35),
                    ] {
                        let v = (b - a) * 0.63;
                        self.plate(
                            LEAF,
                            (a + b) * 0.5,
                            v.cross(Z).normalize() * width,
                            v,
                            Z,
                            2.,
                            self.rim * 0.72,
                        );
                    }
                }
                Briar | Tideguard => {
                    let leaf = style == Briar;
                    for k in 0..if leaf { 3 } else { 5 } {
                        let i = k as f32;
                        let v = if leaf {
                            x * 2. + Y * (8. - i * 2.7) - Z * (5. + i * 1.4)
                        } else {
                            x * 1.5 + Y * (4. - i * 1.5) - Z * (5. + i * 0.7)
                        };
                        self.plate(
                            profile(style),
                            v * 0.78 - Y * i,
                            v.cross(x).normalize() * 2.9,
                            v,
                            x,
                            1.35,
                            self.dye,
                        );
                    }
                }
                Sunward => self.plate(SHIELD, -Y * 2., Z * 4., Y * 7., x, 2.1, self.dye),
            }
        }
    }

    fn shoulders(&mut self, style: Style, lo: Vec3, hi: Vec3) {
        for side in SIDES {
            let x = X * side;
            self.anchor(x * hi.x * 0.82 + Y * hi.y + Z * (hi.z + lo.z) * 0.5);
            // The broad saddle lies over the top of the shoulder. The
            // overlapping lames turn down its outside, away from the neck.
            let (rows, width) = match style {
                Starweaver => (2, 8.),
                Briar => (3, 9.),
                Tideguard => (3, 10.),
                Sunward => (3, 13.),
            };
            self.plate(
                profile(style),
                x * 2. - Y * 1.8,
                Z * width,
                x * 10. - Y * 3.8,
                Y,
                5.,
                self.dye,
            );
            if style != Sunward {
                for sign in SIDES {
                    let z = Z * sign;
                    let v = if style == Briar {
                        x * 5. + Y * 6.
                    } else {
                        Y * 6.5
                    };
                    self.plate(
                        profile(style),
                        x * 2. + z * (width - 1.) - Y * 4.,
                        x * 7.,
                        v,
                        z,
                        3.8,
                        self.dye,
                    );
                }
            }
            for k in 0..rows {
                let i = k as f32;
                let center = x * (7. + i * 1.4) - Y * (3. + i * 5.);
                let v = Y * 6. - x * 1.8;
                if style == Tideguard {
                    for j in -1..=1 {
                        let t = j as f32;
                        self.plate(
                            SHELL,
                            center + Z * t * 6. - x * t.abs() * 1.7 - Y * (1. - t.abs()),
                            Z * 4.5 - x * t * 2.,
                            v,
                            x,
                            2.7,
                            self.dye,
                        );
                    }
                } else {
                    self.plate(profile(style), center, Z * (width - i), v, x, 3.8, self.dye);
                }
            }
            match style {
                Starweaver => {
                    for i in [-1.0_f32, 0., 1.] {
                        let v = x * (5. - i.abs()) + Y * (7. - i.abs() * 3.) + Z * i * 3.;
                        self.plate(
                            KITE,
                            x * 4. + Z * i * 4. + v * 0.7,
                            Z * 2.7,
                            v,
                            x - Y * 0.4,
                            1.7,
                            self.dye,
                        );
                    }
                }
                Briar => {
                    for k in 0..5 {
                        let t = k as f32;
                        let v = x * (8. - t) + Y * (3. + t * 0.8) - Z * (3. + t * 1.65);
                        self.plate(
                            LEAF,
                            x * 4. + Z * (7. - t * 3.) + v * 0.65,
                            Z * 3.4,
                            v,
                            Y,
                            1.8,
                            self.dye,
                        );
                    }
                }
                Tideguard => {
                    for k in 0..3 {
                        let t = k as f32;
                        let v = x * (4. - t) + Y * (4. + t) - Z * (5. + t);
                        self.plate(
                            SHELL,
                            x * 4. - Z * t * 3. + v * 0.54,
                            Z * 3.8,
                            v,
                            Y,
                            1.8,
                            self.dye,
                        );
                    }
                }
                Sunward => {
                    for sign in SIDES {
                        let z = Z * sign;
                        self.plate(
                            SHIELD,
                            x * 3. + z * 10. - Y * 5.,
                            x * 10.,
                            Y * 9.,
                            z,
                            4.,
                            self.dye,
                        );
                        self.plate(
                            KITE,
                            x * 3. + z * 13.6 - Y * 5.,
                            x * 3.,
                            Y * 5.,
                            z,
                            2.,
                            self.rim,
                        );
                    }
                }
            }
        }
    }
}

impl Forge<'_> {
    fn torso(&mut self, style: Style, lo: Vec3, hi: Vec3, belt: bool) {
        let s = self.scale;
        if belt {
            self.hip_guards(style, lo, hi);
        }
        for side in SIDES {
            let z = Z * side;
            let surface = if side > 0. { hi.z } else { lo.z };
            let y = if belt {
                (hi.y + lo.y) * 0.5
            } else {
                hi.y - 19. * s
            };
            let pin = self.anchor(Y * y + Z * surface);
            let center = -X * pin.x / s;
            // Keep the wings above the fullest part of a curved breastplate.
            // Limit the lift so the boss still embeds in the centre seam.
            let lift = ((surface - pin.z) * side / s).clamp(0., 2.4);
            let center = center + z * lift;
            if belt {
                self.plate(profile(style), center, X * 6.2, Y * 5., z, 2.4, self.dye);
                self.plate(KITE, center + z * 2., X * 2., Y * 3., z, 1.3, self.rim);
                continue;
            }
            match style {
                Tideguard => self.scales(center, z),
                Briar => self.bough(center, z),
                Starweaver | Sunward => self.crest(style, center, z),
            }
        }
    }

    fn scales(&mut self, c: Vec3, z: Vec3) {
        // Stagger the seams like real overlapping fish scales.
        for (row, n) in [4, 5, 4, 3, 2].into_iter().enumerate() {
            for j in 0..n {
                let x = (j as f32 - (n - 1) as f32 * 0.5) * 5.2;
                let y = 6. - row as f32 * 4.3 + x.abs() * 0.32;
                let p = c + X * x + Y * y + z * (1.9 - 0.017 * x * x - 0.009 * y * y);
                self.plate(
                    SHELL,
                    p,
                    X * 3.35 - z * x * 0.11,
                    Y * 4.8 - z * 0.95,
                    z,
                    2.1,
                    self.dye,
                );
            }
        }
    }

    fn bough(&mut self, c: Vec3, z: Vec3) {
        let v = (Y + X * z.z).normalize();
        let perp = v.cross(z);
        self.plate(LEAF, c + z, v.cross(z) * 3., v * 17., z, 2.2, self.dye);
        for k in -2..=2 {
            let t = k as f32;
            let root = c + v * (t * 5.) + z * (3. - t * t * 0.58);
            let dir = v * 4. + perp * if k % 2 == 0 { 5. } else { -5. } - z * 0.8;
            self.plate(
                LEAF,
                root + dir * 0.7,
                dir.cross(z).normalize() * 3.5,
                dir,
                z,
                2.,
                self.dye,
            );
        }
        self.plate(KITE, c + z * 3., X * 2.7, Y * 4., z, 1.3, self.rim);
    }

    fn crest(&mut self, style: Style, c: Vec3, z: Vec3) {
        if style == Starweaver {
            for side in SIDES {
                let v = X * side * 6.8 + Y * 4. - z;
                self.plate(
                    KITE,
                    c + z * 2. + v,
                    X * side * 2. - Y * 2.8,
                    v * 1.25,
                    z,
                    1.9,
                    self.dye,
                );
            }
            self.plate(
                KITE,
                c - Y * 5. + z * 1.6,
                X * 4.8,
                Y * 12. + z * 2.,
                z,
                2.7,
                self.dye,
            );
        } else {
            for hand in SIDES {
                let x = X * hand;
                for k in 0..3 {
                    let i = k as f32;
                    let root = c - Y * (i * 4.5) + z * 2.3;
                    let v = x * (7. - i) + Y * (4. - i * 3.) - z * 0.85;
                    self.plate(
                        SHIELD,
                        root + v,
                        v.cross(z).normalize() * 3.4,
                        v * 1.23,
                        z,
                        2.6,
                        self.dye,
                    );
                }
            }
            self.plate(SHIELD, c - Y * 3. + z, X * 5., Y * 11., z, 3.8, self.dye);
        }
        let jewel = c + z * 4.;
        let n = if style == Starweaver { 4 } else { 10 };
        for k in 0..n {
            let (a, b) = (std::f32::consts::TAU * k as f32 / n as f32).sin_cos();
            let v = X * a + Y * b;
            self.plate(KITE, jewel + v * 3., v.cross(z), v * 3.6, z, 0.9, self.rim);
        }
        self.plate(
            profile(style),
            jewel,
            X * 2.5,
            Y * 3.,
            z,
            1.6,
            self.dye * 1.8,
        );
    }

    // Tassets stay outboard of the hips, leaving the thighs free to
    // swing forward. Their top row overlaps the belt, like a folded hinge.
    fn hip_guards(&mut self, style: Style, lo: Vec3, hi: Vec3) {
        for side in SIDES {
            let x = X * side;
            self.anchor(x * hi.x + Y * (lo.y + hi.y) * 0.5);
            for j in -1..=1 {
                let t = j as f32;
                let axis = x * 2.7 - Y * if j == 0 { 10. } else { 7. } + Z * t * 2.;
                let c = Z * t * 5. + axis * 0.68 - x * (1. + t.abs());
                self.plate(
                    profile(style),
                    c,
                    Z * 4.8 - x * t * 1.6,
                    axis,
                    x,
                    2.4,
                    self.dye,
                );
            }
        }
    }

    fn limbs(&mut self, style: Style, lo: Vec3, hi: Vec3, slot: Slot) {
        let s = self.scale;
        for side in SIDES {
            let x = X * side;
            let (target, u, v, out) = match slot {
                Slot::Wrists => (
                    x * hi.x + Y * (hi.y + lo.y) * 0.5 + Z * (hi.z + lo.z) * 0.5,
                    Z * 5.,
                    Y * 9. - x * 5. - Z * 4.,
                    x,
                ),
                Slot::Legs => (x * hi.x * 0.61 + Y * 47. * s + Z * hi.z, X * 5.6, Y * 8., Z),
                _ => (x * hi.x + Y * hi.y * 0.68, Z * 4., Y * 5., x),
            };
            self.anchor(target);
            self.plate(profile(style), Vec3::ZERO, u, v, out, 2.5, self.dye);
            self.plate(KITE, out * 2., u * 0.35, v * 0.52, out, 1.2, self.rim);
        }
    }
}
