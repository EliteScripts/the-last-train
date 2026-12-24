//! Le train, sculpté pièce par pièce : châssis, roues, intérieurs, toits et tourelles.
//!
//! Chaque wagon est en deux morceaux : le corps, et le « capot » (paroi et demi-toit côté
//! caméra) que l'on retire pour voir l'intérieur. Avant vers +X, caméra du côté +Z.

use crate::{
    kit::*,
    train::{Affut, Genre},
};
use bevy::prelude::*;

pub const PLANCHER: f32 = 1.27;
pub const TOIT: f32 = 3.76;
/// Limite entre le demi-toit fixe et le demi-toit amovible.
const COUPE: f32 = 0.15;
const NOIR: u32 = 0x2b2a29;
const ACIER: u32 = 0x5d5f60;
const LAITON: u32 = 0xb98a3c;
const BOIS: u32 = 0x6d4a2e;

/// Caisse, toit et liseré de chaque genre.
fn teintes(g: Genre) -> [u32; 3] {
    match g {
        Genre::Loco => [0x7c2d20, 0x34373a, LAITON],
        Genre::Dortoir => [0x365a70, 0x5f584d, 0xc9a45a],
        Genre::Stockage => [0x80502d, 0x66412a, 0x4b2f1d],
        Genre::Combat => [0x515a36, 0x434a30, 0x2f3521],
        Genre::Infirmerie => [0xc9c3b4, 0xaca696, 0xa82a20],
        Genre::Atelier => [0xa8602a, 0x5a544b, 0x3d3a36],
        Genre::Tourelle => [0x464b4e, 0x383c3f, 0x8f8a7e],
    }
}

/// Centres des fenêtres ou des meurtrières, et leur largeur.
fn ouvertures(g: Genre) -> (&'static [f32], f32) {
    match g {
        Genre::Dortoir => (&[-4.2, -1.4, 1.4, 4.2], 1.5),
        Genre::Infirmerie => (&[-3.9, 0.0, 3.9], 1.6),
        Genre::Atelier => (&[-3.2, 3.2], 2.6),
        Genre::Combat => (&[-4.3, -2.2, 0.0, 2.2, 4.3], 0.8),
        Genre::Tourelle => (&[-3.6, 3.6], 0.8),
        _ => (&[], 0.0),
    }
}

struct Atelier {
    m: Modele,
    epave: bool,
}

impl Atelier {
    fn c(&self, hex: u32) -> u32 {
        if self.epave { 0x231e1b } else { hex }
    }
    fn b(&mut self, hex: u32, pos: [f32; 3], taille: [f32; 3]) -> &mut Self {
        let c = self.c(hex);
        self.m.bloc(c, pos, taille);
        self
    }
    fn t(&mut self, hex: u32, pos: [f32; 3], axe: Vec3, d: f32, l: f32, bout: f32) -> &mut Self {
        let c = self.c(hex);
        self.m.tube(c, pos, axe, d, l, bout);
        self
    }
    fn chassis(&mut self) {
        for z in [-0.95, 0.95] {
            self.b(NOIR, [0.0, 0.98, z], [11.9, 0.30, 0.20]);
            // Tirants sous caisse
            self.b(ACIER, [0.0, 0.55, z], [4.6, 0.07, 0.07]);
            for s in [-1.0f32, 1.0] {
                let c = self.c(ACIER);
                self.m.bloc_tourne(c, [s * 2.75, 0.72, z], [1.0, 0.07, 0.07], Quat::from_rotation_z(s * 0.36));
                // Bogies : longeron, ressorts, boîtes d'essieu
                self.b(0x3a3735, [s * 4.0, 0.62, z * 1.22], [2.3, 0.22, 0.14]);
                for dx in [-0.75, 0.75] {
                    self.b(ACIER, [s * 4.0 + dx, 0.52, z * 1.30], [0.30, 0.34, 0.14]);
                }
                self.t(0x4a4643, [s * 4.0, 0.80, z * 1.24], Vec3::Y, 0.30, 0.26, 1.0);
                // Tampons et marchepieds
                self.t(ACIER, [s * 6.10, 1.0, z * 0.9], Vec3::X, 0.22, 0.42, 1.0);
                self.t(0x3a3735, [s * 6.32, 1.0, z * 0.9], Vec3::X, 0.46, 0.07, 1.0);
                self.b(ACIER, [s * 5.4, 0.62, z * 1.62], [0.7, 0.06, 0.28]);
            }
        }
        for x in [-5.6, -4.0, -1.4, 1.4, 4.0, 5.6] {
            self.b(NOIR, [x, 0.98, 0.0], [0.24, 0.24, 2.0]);
        }
        self.b(0x4b3a2a, [0.4, 0.72, 1.12], [1.7, 0.46, 0.5]).t(0x4a4643, [-1.3, 0.70, 0.0], Vec3::X, 0.42, 1.5, 1.0);
        // Attelage et passerelle vers le wagon suivant
        self.b(ACIER, [-6.45, 0.95, 0.0], [0.9, 0.16, 0.24]).b(BOIS, [-6.55, 1.20, 0.0], [1.15, 0.07, 1.0]);
        for z in [-0.52, 0.52] {
            self.b(ACIER, [-6.55, 1.75, z], [1.10, 0.05, 0.05]);
        }
    }
    /// Paroi longitudinale percée d'ouvertures, à partir de la hauteur `bas`.
    fn paroi(&mut self, g: Genre, z: f32, bas: f32) {
        let [caisse, _, lisere] = teintes(g);
        let (fen, l) = ouvertures(g);
        // Une meurtrière est plus basse et plus fine qu'une fenêtre.
        let (y0, y1) = if matches!(g, Genre::Combat | Genre::Tourelle) { (2.35, 2.75) } else { (2.10, 3.00) };
        let (dehors, haut) = (z + z.signum() * 0.07, 3.55);
        self.b(caisse, [0.0, (bas + y0) / 2.0, z], [11.7, y0 - bas, 0.10]);
        self.b(caisse, [0.0, (y1 + haut) / 2.0, z], [11.7, haut - y1, 0.10]);
        let mut x = -5.85;
        for f in fen.iter().chain([&(5.85 + l / 2.0)]) {
            let fin = f - l / 2.0;
            self.b(caisse, [(x + fin) / 2.0, (y0 + y1) / 2.0, z], [fin - x, y1 - y0, 0.10]);
            x = f + l / 2.0;
        }
        for f in fen {
            self.b(lisere, [*f, y0 - 0.03, dehors], [l + 0.16, 0.07, 0.10]).b(lisere, [*f, y1 + 0.03, dehors], [l + 0.16, 0.07, 0.10]);
            if l > 1.0 {
                self.b(lisere, [*f, (y0 + y1) / 2.0, z], [0.07, y1 - y0, 0.07]);
            } else {
                // Volet blindé relevé
                let c = self.c(ACIER);
                let q = Quat::from_rotation_x(z.signum() * -0.6);
                self.m.bloc_tourne(c, [*f, y1 + 0.16, dehors + z.signum() * 0.16], [l + 0.1, 0.05, 0.42], q);
            }
        }
        // Bardage, liseré et montants rivetés
        for i in 0..4 {
            let y = bas + 0.16 + i as f32 * 0.24;
            if y < y0 - 0.08 {
                self.b(0x2a2320, [0.0, y, z + z.signum() * 0.052], [11.6, 0.025, 0.01]);
            }
        }
        self.b(lisere, [0.0, 3.30, dehors], [11.75, 0.08, 0.04]);
        for i in 0..7 {
            let x = -5.82 + i as f32 * 1.94;
            if fen.iter().all(|f| (f - x).abs() > l / 2.0) {
                self.b(NOIR, [x, (bas + haut) / 2.0, dehors - z.signum() * 0.01], [0.10, haut - bas, 0.07]);
            }
        }
    }
    fn pignons(&mut self, g: Genre, cote: f32) {
        let [caisse, _, lisere] = teintes(g);
        for x in [-5.86, 5.86] {
            self.b(caisse, [x, 2.42, cote * 1.02], [0.10, 2.28, 1.02]).b(lisere, [x, 2.38, cote * 0.50], [0.14, 2.20, 0.08]);
            if cote < 0.0 {
                self.b(caisse, [x, 3.42, 0.0], [0.10, 0.28, 1.0]);
                // Échelle de toit
                for i in 0..7 {
                    self.b(ACIER, [x + x.signum() * 0.16, 1.4 + i as f32 * 0.36, -1.15], [0.05, 0.05, 0.5]);
                }
            }
        }
    }
    fn toiture(&mut self, g: Genre, amovible: bool) {
        let [_, toit, lisere] = teintes(g);
        let (z0, z1) = if amovible { (COUPE, 1.72) } else { (-1.72, COUPE) };
        self.b(toit, [0.0, 3.64, (z0 + z1) / 2.0], [12.1, 0.14, z1 - z0]);
        for i in 0..8 {
            self.b(lisere, [-5.6 + i as f32 * 1.6, 3.72, (z0 + z1) / 2.0], [0.08, 0.05, z1 - z0]);
        }
        let bord = if amovible { 1.68 } else { -1.68 };
        self.b(NOIR, [0.0, 3.60, bord], [12.1, 0.20, 0.08]);
        if !amovible {
            for i in 0..3 {
                self.b(BOIS, [0.0, 3.75, -0.86 + i as f32 * 0.30], [11.8, 0.05, 0.26]);
            }
            // Main courante du côté opposé à la caméra
            self.b(ACIER, [0.0, 4.30, -1.62], [11.4, 0.05, 0.05]);
            for i in 0..6 {
                self.b(ACIER, [-5.6 + i as f32 * 2.24, 4.0, -1.62], [0.05, 0.62, 0.05]);
            }
        }
    }
}

fn atelier(epave: bool) -> Atelier {
    Atelier { m: Modele::default(), epave }
}

/// Corps du wagon : tout sauf le capot et les roues.
pub fn corps(g: Genre, epave: bool) -> Modele {
    let mut a = atelier(epave);
    match g {
        Genre::Loco => locomotive(&mut a),
        _ => {
            a.chassis();
            for i in 0..12 {
                a.b([BOIS, 0x634329][i % 2], [-5.42 + i as f32 * 0.985, 1.20, 0.0], [0.96, 0.12, 3.0]);
            }
            a.paroi(g, -1.52, PLANCHER);
            a.pignons(g, -1.0);
            a.toiture(g, false);
            // Muret bas côté caméra : le reste part avec le capot
            let [caisse, _, lisere] = teintes(g);
            a.b(caisse, [0.0, 1.40, 1.52], [11.7, 0.28, 0.10]).b(lisere, [0.0, 1.55, 1.53], [11.7, 0.05, 0.13]);
            if !epave {
                interieur(&mut a, g);
                dessus(&mut a, g);
            }
        }
    }
    a.m
}

/// Partie amovible, côté caméra.
pub fn capot(g: Genre, epave: bool) -> Modele {
    let mut a = atelier(epave);
    match g {
        Genre::Loco => {
            let [caisse, toit, _] = teintes(g);
            a.b(caisse, [-2.1, 2.15, 1.42], [2.7, 1.0, 0.10]).b(caisse, [-2.1, 3.85, 1.42], [2.7, 0.35, 0.10]);
            for x in [-3.40, -0.80] {
                a.b(caisse, [x, 3.15, 1.42], [0.16, 1.1, 0.10]);
            }
            a.b(LAITON, [-2.1, 2.68, 1.50], [2.6, 0.06, 0.06]).b(toit, [-2.15, 4.12, 0.95], [3.3, 0.14, 1.6]);
        }
        _ => {
            a.paroi(g, 1.52, 1.56);
            a.pignons(g, 1.0);
            a.toiture(g, true);
            if !epave {
                match g {
                    Genre::Infirmerie => {
                        a.b(0xa82a20, [1.95, 2.45, 1.60], [1.3, 0.38, 0.05]).b(0xa82a20, [1.95, 2.45, 1.61], [0.38, 1.2, 0.05]);
                    }
                    Genre::Stockage => {
                        // Grande porte coulissante
                        a.b(0x5f3a1f, [0.0, 2.45, 1.60], [2.8, 1.85, 0.08]).b(ACIER, [0.0, 3.42, 1.64], [5.8, 0.08, 0.08]);
                        let q = Quat::from_rotation_z(0.58);
                        a.m.bloc_tourne(0x4b2f1d, [0.0, 2.45, 1.65], [3.1, 0.14, 0.05], q);
                    }
                    Genre::Combat => {
                        for i in 0..9 {
                            let t = [0xb09a6e, 0xa08a5f][i % 2];
                            a.b(t, [-5.2 + i as f32 * 1.3, 3.92, 1.42], [1.2, 0.36, 0.42]);
                        }
                        a.b(ACIER, [0.0, 1.95, 1.61], [10.8, 0.55, 0.06]);
                    }
                    Genre::Tourelle => {
                        a.b(ACIER, [0.0, 2.45, 1.61], [4.6, 1.5, 0.08]);
                    }
                    _ => {}
                }
            }
        }
    }
    a.m
}

fn interieur(a: &mut Atelier, g: Genre) {
    let y = PLANCHER;
    match g {
        Genre::Dortoir => {
            for i in 0..4 {
                let x = -4.2 + i as f32 * 2.8;
                for (h, drap) in [(0.42, [0x8a4a3a, 0x4f6a52][i % 2]), (1.42, [0x4a5f7a, 0x9a7f4a][i % 2])] {
                    a.b(BOIS, [x, y + h - 0.10, -0.98], [2.25, 0.10, 0.92])
                        .b(0xd8d0bc, [x, y + h, -0.98], [2.15, 0.14, 0.82])
                        .b(drap, [x - 0.35, y + h + 0.05, -0.98], [1.35, 0.12, 0.86])
                        .b(0xeee8d8, [x + 0.85, y + h + 0.10, -0.98], [0.36, 0.12, 0.62]);
                }
                for dx in [-1.12, 1.12] {
                    a.b(0x4b3220, [x + dx, y + 0.95, -0.56], [0.08, 1.9, 0.08]);
                }
            }
            // Poêle, table et tabourets, côté couloir
            a.t(0x2a2827, [0.0, y + 0.45, 0.95], Vec3::Y, 0.62, 0.9, 1.0)
                .b(0xe06a24, [0.0, y + 0.40, 1.27], [0.26, 0.20, 0.03])
                .b(BOIS, [3.4, y + 0.72, 0.95], [1.6, 0.08, 0.7])
                .b(0x4b3220, [3.4, y + 0.35, 0.95], [0.12, 0.7, 0.4])
                .t(0x4b3220, [2.3, y + 0.24, 0.95], Vec3::Y, 0.42, 0.48, 1.0)
                .t(0xc9c3b4, [3.6, y + 0.84, 0.95], Vec3::Y, 0.18, 0.16, 1.0)
                .b(0x5b6238, [-3.6, y + 0.22, 1.05], [0.9, 0.44, 0.6])
                .b(0x7a5636, [-4.8, y + 0.30, 1.05], [0.7, 0.60, 0.6]);
        }
        Genre::Stockage => {
            for (x, h, t) in [(-5.0, 1.5, 0x7a5636), (-3.7, 1.0, 0x5b6238), (-2.5, 1.7, 0x8c6a42), (2.6, 1.3, 0x6b4a30), (3.9, 1.8, 0x5b6238), (5.1, 1.1, 0x7a5636)] {
                a.b(t, [x, y + h / 2.0, -0.85], [1.1, h, 1.1])
                    .b(0x3d2a1c, [x, y + h * 0.5, -0.28], [1.12, 0.08, 0.04])
                    .b(0x3d2a1c, [x, y + h + 0.01, -0.85], [0.12, 0.04, 1.12]);
            }
            for (x, t) in [(-0.9, 0x9a3a24), (-0.1, 0x3f5a6a), (0.7, 0xb59a28)] {
                a.t(t, [x, y + 0.55, -0.95], Vec3::Y, 0.72, 1.1, 1.0).t(NOIR, [x, y + 0.55, -0.95], Vec3::Y, 0.75, 0.10, 1.0);
            }
            // Bûches et sacs
            for i in 0..5 {
                let (dx, dy) = ((i % 3) as f32 * 0.34, (i / 3) as f32 * 0.30);
                a.t([0x7a5a38, 0x6b4c2e][i % 2], [-4.6 + dx, y + 0.18 + dy, 0.95], Vec3::Z, 0.32, 0.9, 1.0);
            }
            a.b(0xb7a27a, [4.4, y + 0.22, 0.95], [0.9, 0.44, 0.6]).b(0xa8926a, [4.6, y + 0.58, 0.95], [0.7, 0.32, 0.5]);
        }
        Genre::Combat => {
            for x in [-4.6, -2.2, 0.2, 2.6] {
                a.b(0x3a3f28, [x, y + 0.20, -1.15], [0.9, 0.40, 0.5]).b(0xc9a24a, [x, y + 0.42, -1.15], [0.6, 0.06, 0.3]);
            }
            // Râtelier d'armes
            a.b(BOIS, [4.7, y + 0.95, -1.36], [1.5, 0.10, 0.10]).b(BOIS, [4.7, y + 0.35, -1.36], [1.5, 0.10, 0.10]);
            for i in 0..5 {
                a.b(NOIR, [4.1 + i as f32 * 0.30, y + 0.75, -1.27], [0.07, 1.2, 0.09]);
            }
            a.b(0x5a4a34, [0.0, y + 0.03, 0.2], [9.0, 0.05, 0.9]);
        }
        Genre::Infirmerie => {
            for i in 0..4 {
                let x = -4.2 + i as f32 * 2.8;
                a.b(0x9aa0a2, [x, y + 0.38, -0.80], [2.2, 0.08, 0.95])
                    .b(0xf0ece2, [x, y + 0.50, -0.80], [2.1, 0.16, 0.85])
                    .b(0x9ec0c4, [x - 0.35, y + 0.57, -0.80], [1.3, 0.08, 0.88])
                    .b(0x9aa0a2, [x + 1.10, y + 0.55, -0.80], [0.06, 0.9, 0.95])
                    .t(0xb8bcbe, [x + 1.20, y + 0.95, -0.15], Vec3::Y, 0.05, 1.9, 1.0)
                    .b(0xd8e6e0, [x + 1.20, y + 1.70, -0.15], [0.16, 0.30, 0.10]);
            }
            a.b(0xe4e0d6, [-4.9, y + 0.55, 1.05], [1.0, 1.1, 0.6])
                .b(0xa82a20, [-4.9, y + 0.75, 1.36], [0.40, 0.12, 0.03])
                .b(0xa82a20, [-4.9, y + 0.75, 1.36], [0.12, 0.40, 0.03])
                .b(0xb8bcbe, [4.6, y + 0.80, 1.0], [1.3, 0.06, 0.6]);
        }
        Genre::Atelier => {
            a.b(BOIS, [-3.0, y + 0.85, -1.05], [4.4, 0.12, 0.85]);
            for x in [-5.0, -1.0] {
                a.b(0x4b3220, [x, y + 0.42, -1.05], [0.14, 0.84, 0.7]);
            }
            a.b(0x3f5a6a, [-4.4, y + 1.08, -1.0], [0.5, 0.34, 0.4])
                .t(ACIER, [-2.6, y + 1.05, -1.0], Vec3::X, 0.30, 0.9, 1.0)
                .b(0x9a3a24, [-1.5, y + 1.02, -1.0], [0.6, 0.24, 0.4]);
            for i in 0..6 {
                a.b(0x8f9496, [-4.8 + i as f32 * 0.62, y + 0.95 + 0.6, -1.42], [0.10, 0.5, 0.04]);
            }
            // Enclume, forge et tour
            a.b(0x4b3220, [1.0, y + 0.25, -0.5], [0.5, 0.5, 0.5])
                .b(0x4a4d50, [1.0, y + 0.62, -0.5], [0.95, 0.22, 0.34])
                .b(0x5a4a42, [3.4, y + 0.50, -0.95], [1.5, 1.0, 1.0])
                .b(0xe06a24, [3.4, y + 1.02, -0.95], [0.9, 0.08, 0.6])
                .t(0x33363a, [3.4, y + 1.70, -1.2], Vec3::Y, 0.36, 1.3, 1.0)
                .b(0x6b6e70, [4.9, y + 0.40, 0.95], [1.2, 0.8, 0.6])
                .t(NOIR, [-4.6, y + 0.36, 1.0], Vec3::Z, 0.72, 0.24, 1.0);
        }
        Genre::Tourelle => {
            a.t(ACIER, [0.0, y + 1.2, -0.3], Vec3::Y, 0.8, 2.3, 1.0);
            for x in [-3.4, -2.2, 2.2, 3.4] {
                a.b(0x3a3f28, [x, y + 0.40, -1.0], [1.0, 0.8, 0.8]).b(0xc9a24a, [x, y + 0.84, -1.0], [0.8, 0.08, 0.5]);
            }
        }
        Genre::Loco => {}
    }
}

/// Équipement posé sur le demi-toit fixe.
fn dessus(a: &mut Atelier, g: Genre) {
    match g {
        Genre::Dortoir => {
            a.t(0x33363a, [0.0, 4.25, -1.30], Vec3::Y, 0.28, 1.1, 1.0).t(NOIR, [0.0, 4.82, -1.30], Vec3::Y, 0.50, 0.12, 0.4);
        }
        Genre::Stockage => {
            a.b(0x5b6238, [0.0, 3.98, -1.28], [2.2, 0.44, 0.6]);
        }
        Genre::Combat => {
            for i in 0..9 {
                a.b([0xb09a6e, 0xa08a5f][i % 2], [-5.2 + i as f32 * 1.3, 3.92, -1.42], [1.2, 0.36, 0.42]);
            }
        }
        Genre::Infirmerie => {
            a.t(0x7f8a8c, [-1.0, 4.05, -1.25], Vec3::X, 0.66, 2.4, 1.0);
        }
        Genre::Atelier => {
            // Grue de levage repliée
            a.b(0x33363a, [0.0, 4.4, -1.30], [0.34, 1.4, 0.34]).b(0xd8a24a, [1.6, 5.05, -1.30], [3.8, 0.24, 0.24]).b(NOIR, [3.3, 4.7, -1.30], [0.06, 0.7, 0.06]);
        }
        Genre::Tourelle => {
            a.t(ACIER, [0.0, 3.86, -0.30], Vec3::Y, 2.3, 0.34, 1.0);
        }
        Genre::Loco => {}
    }
}

fn locomotive(a: &mut Atelier) {
    let [rouge, sombre, laiton] = teintes(Genre::Loco);
    let chaudiere = 0x303336;
    // Châssis et traverse avant
    for z in [-0.72, 0.72] {
        a.b(NOIR, [0.0, 1.12, z], [12.0, 0.42, 0.18]);
    }
    a.b(rouge, [5.95, 1.12, 0.0], [0.22, 0.55, 2.9]);
    for z in [-0.95, 0.95] {
        a.t(ACIER, [6.20, 1.12, z], Vec3::X, 0.24, 0.4, 1.0).t(NOIR, [6.42, 1.12, z], Vec3::X, 0.50, 0.08, 1.0);
    }
    // Chasse-pierres blindé, à lames
    for i in -4..=4 {
        let z = i as f32 * 0.36;
        let c = a.c([0x85827a, 0x6d6a63][(i & 1) as usize]);
        a.m.bloc_tourne(c, [6.75 - z.abs() * 0.38, 0.62, z], [1.5, 0.12, 0.20], Quat::from_rotation_z(-0.62));
    }
    a.b(0x85827a, [6.15, 0.28, 0.0], [0.3, 0.12, 3.0]);
    // Tablier latéral, cylindres, sablières
    for z in [-1.36, 1.36] {
        a.b(sombre, [1.8, 1.86, z], [8.2, 0.10, 0.52]).b(rouge, [1.8, 1.72, z * 1.17], [8.2, 0.16, 0.06]);
        a.t(chaudiere, [4.75, 1.08, z * 1.02], Vec3::X, 0.78, 1.35, 1.0)
            .t(laiton, [5.46, 1.08, z * 1.02], Vec3::X, 0.62, 0.08, 1.0)
            .b(ACIER, [3.55, 1.08, z * 1.02], [1.2, 0.09, 0.09])
            .b(NOIR, [4.75, 1.60, z], [0.9, 0.36, 0.42]);
        // Plaques de blindage rapportées
        for (x, l, t) in [(-0.1, 1.5, 0x6d4a34), (1.6, 1.7, 0x77604a), (3.3, 1.5, 0x5d4434)] {
            a.b(t, [x, 2.28, z * 1.04], [l, 0.74, 0.06]);
            for dx in [-0.42, 0.42] {
                a.b(0x9a9488, [x + dx * l, 2.52, z * 1.07], [0.07, 0.07, 0.04]);
            }
        }
        a.b(laiton, [2.4, 3.42, z * 0.86], [6.0, 0.06, 0.06]);
    }
    // Chaudière cerclée, boîte à fumée, porte
    a.t(chaudiere, [2.0, 2.92, 0.0], Vec3::X, 2.35, 5.6, 1.0).t(0x232527, [5.05, 2.92, 0.0], Vec3::X, 2.45, 1.1, 1.0);
    a.t(0x3a3d40, [5.66, 2.92, 0.0], Vec3::X, 2.05, 0.14, 0.86).t(laiton, [5.78, 2.92, 0.0], Vec3::X, 0.30, 0.12, 0.6);
    a.b(ACIER, [5.76, 2.92, 0.0], [0.05, 0.09, 1.7]);
    for x in [-0.2, 1.1, 2.4, 3.7] {
        a.t(laiton, [x, 2.92, 0.0], Vec3::X, 2.42, 0.10, 1.0);
    }
    // Cheminée évasée, dômes, sifflet, soupapes
    a.t(0x1e1f20, [4.95, 4.45, 0.0], Vec3::Y, 0.66, 1.1, 1.0)
        .t(0x1e1f20, [4.95, 5.15, 0.0], Vec3::Y, 0.70, 0.45, 1.65)
        .t(laiton, [4.95, 5.40, 0.0], Vec3::Y, 1.18, 0.10, 1.0)
        .t(rouge, [2.9, 4.28, 0.0], Vec3::Y, 1.05, 0.62, 0.94)
        .t(laiton, [2.9, 4.68, 0.0], Vec3::Y, 0.98, 0.26, 0.45)
        .t(chaudiere, [1.2, 4.24, 0.0], Vec3::Y, 0.92, 0.50, 0.9)
        .t(laiton, [0.1, 4.35, 0.32], Vec3::Y, 0.14, 0.62, 0.8)
        .t(laiton, [0.1, 4.30, -0.30], Vec3::Y, 0.20, 0.44, 1.0);
    // Phare
    a.b(NOIR, [5.35, 4.38, 0.0], [0.5, 0.56, 0.6]).t(laiton, [5.64, 4.38, 0.0], Vec3::X, 0.52, 0.12, 1.0);
    // Cabine : plancher, foyer, commandes, paroi du fond, toit fixe
    a.b(0x4a3a2a, [-2.1, 1.52, 0.0], [2.8, 0.14, 2.8]);
    a.b(rouge, [-2.1, 2.55, -1.42], [2.7, 1.95, 0.10]).b(rouge, [-2.1, 3.85, -1.42], [2.7, 0.35, 0.10]);
    a.b(rouge, [-2.1, 1.70, 1.42], [2.7, 0.30, 0.10]);
    a.b(sombre, [-2.15, 4.12, -0.75], [3.3, 0.14, 1.85]).b(laiton, [-2.15, 4.20, -1.66], [3.3, 0.08, 0.06]);
    a.b(0x26282a, [-0.90, 2.70, 0.0], [0.34, 2.3, 2.3])
        .b(0x141414, [-1.09, 2.25, 0.10], [0.06, 0.66, 0.86])
        .t(laiton, [-1.12, 3.20, 0.45], Vec3::X, 0.30, 0.06, 1.0)
        .t(laiton, [-1.12, 3.20, -0.10], Vec3::X, 0.24, 0.06, 1.0)
        .t(0xa82a20, [-1.18, 2.90, -0.60], Vec3::X, 0.40, 0.05, 1.0)
        .b(laiton, [-1.25, 2.75, 0.85], [0.06, 0.6, 0.06]);
    // Tender : caisse et tas de charbon
    a.b(rouge, [-4.85, 2.05, 0.0], [2.3, 1.25, 2.9]).b(laiton, [-4.85, 2.70, 0.0], [2.36, 0.08, 2.96]).b(NOIR, [-4.85, 1.36, 0.0], [2.5, 0.2, 2.6]);
    for i in 0..14 {
        let (x, z) = (-5.7 + (i % 5) as f32 * 0.42, -0.95 + (i / 5) as f32 * 0.8 + (i % 2) as f32 * 0.22);
        let c = a.c([0x17171a, 0x222226, 0x101012][i % 3]);
        a.m.bloc_tourne(c, [x, 2.76 + (i % 3) as f32 * 0.07, z], [0.52, 0.36, 0.48], Quat::from_rotation_y(i as f32 * 0.8));
    }
    a.b(ACIER, [-6.45, 0.95, 0.0], [0.9, 0.16, 0.24]).b(BOIS, [-6.55, 1.20, 0.0], [1.15, 0.07, 1.0]);
}

/// Lampes, fenêtres éclairées et feu : matière lumineuse.
pub fn lampes(g: Genre) -> Modele {
    let mut m = Modele::default();
    match g {
        Genre::Loco => {
            m.tube(0xffffff, [5.72, 4.38, 0.0], Vec3::X, 0.42, 0.06, 1.0).bloc(0xff9a50, [-1.13, 2.22, 0.10], [0.04, 0.44, 0.62]);
        }
        _ => {
            for x in [-2.8, 2.8] {
                m.tube(0xffffff, [x, 3.36, -0.35], Vec3::Y, 0.22, 0.24, 0.7);
            }
            m.bloc(0xff9a50, [-5.95, 3.30, 0.75], [0.06, 0.16, 0.16]);
        }
    }
    m
}

/// Essieu de wagon : deux roues à rayons et leur axe.
pub fn essieu(diametre: f32, rouge: bool) -> Modele {
    let mut m = Modele::default();
    let jante = if rouge { 0x8f2a20 } else { 0x3a3836 };
    m.tube(ACIER, [0.0; 3], Vec3::Z, 0.16, 2.1, 1.0);
    for z in [-0.92, 0.92] {
        m.tube(0x8d8a84, [0.0, 0.0, z], Vec3::Z, diametre, 0.13, 1.0);
        let face = z + z.signum() * 0.07;
        m.tube(0x1c1b1a, [0.0, 0.0, face], Vec3::Z, diametre * 0.84, 0.03, 1.0);
        for i in 0..4 {
            let q = Quat::from_rotation_z(i as f32 * std::f32::consts::FRAC_PI_4);
            m.bloc_tourne(jante, [0.0, 0.0, face + z.signum() * 0.02], [diametre * 0.86, 0.10, 0.05], q);
        }
        m.tube(jante, [0.0, 0.0, face + z.signum() * 0.03], Vec3::Z, diametre * 0.30, 0.08, 1.0);
        if rouge {
            // Contrepoids, qui rend la rotation lisible de loin
            m.bloc(jante, [0.0, -diametre * 0.32, face + z.signum() * 0.02], [diametre * 0.5, diametre * 0.2, 0.07]);
        }
    }
    m
}

/// Bielles d'accouplement des trois essieux moteurs.
pub fn bielle() -> Modele {
    let mut m = Modele::default();
    for z in [-1.14, 1.14] {
        m.bloc(0xa8a49a, [0.0, 0.0, z], [4.3, 0.17, 0.08]);
        for x in [-1.9, 0.0, 1.9] {
            m.tube(LAITON, [x, 0.0, z], Vec3::Z, 0.30, 0.14, 1.0);
        }
    }
    m
}

/// Tourelle à poser sur un toit ; pivote autour de l'origine.
pub fn affut(a: Affut) -> Modele {
    let mut m = Modele::default();
    m.tube(0x33363a, [0.0, 0.10, 0.0], Vec3::Y, 1.25, 0.22, 1.0);
    match a {
        Affut::Mitrailleuse => {
            m.tube(ACIER, [0.0, 0.45, 0.0], Vec3::Y, 0.30, 0.6, 1.0)
                .bloc(0x4c5230, [0.0, 0.88, 0.0], [0.95, 0.36, 0.5])
                .bloc(0x5d6438, [0.45, 1.0, 0.0], [0.10, 0.95, 1.35])
                .bloc(0x6a5a30, [-0.1, 0.80, 0.48], [0.5, 0.40, 0.36]);
            for z in [-0.13, 0.13] {
                m.tube(0x1b1a19, [1.20, 0.92, z], Vec3::X, 0.13, 1.5, 1.0);
            }
        }
        Affut::Canon => {
            m.bloc(0x4a4f52, [-0.10, 0.70, 0.0], [1.5, 0.85, 1.25])
                .bloc_tourne(0x565c60, [0.72, 0.72, 0.0], [0.5, 0.75, 1.2], Quat::from_rotation_z(0.4))
                .tube(0x2a2c2e, [1.75, 0.80, 0.0], Vec3::X, 0.28, 2.3, 0.85)
                .tube(0x1b1a19, [2.90, 0.80, 0.0], Vec3::X, 0.40, 0.36, 1.0)
                .tube(0x3a3d40, [-0.3, 1.18, 0.25], Vec3::Y, 0.5, 0.14, 1.0);
        }
        Affut::LanceFlammes => {
            m.tube(ACIER, [0.0, 0.42, 0.0], Vec3::Y, 0.34, 0.55, 1.0)
                .tube(0x9a3a24, [-0.45, 0.85, -0.30], Vec3::X, 0.46, 1.0, 1.0)
                .tube(0x9a3a24, [-0.45, 0.85, 0.30], Vec3::X, 0.46, 1.0, 1.0)
                .bloc(0x4a4f52, [0.28, 0.85, 0.0], [0.5, 0.42, 0.55])
                .tube(0x2a2c2e, [1.05, 0.88, 0.0], Vec3::X, 0.20, 1.2, 1.4)
                .bloc(0xe06a24, [1.70, 0.76, 0.0], [0.14, 0.08, 0.08]);
        }
    }
    m
}
