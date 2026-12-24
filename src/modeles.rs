//! Tous les modèles du jeu, sculptés une fois puis partagés. Ils regardent vers +X.

use crate::{ennemis::Espece, kit::*, regles::Hasard, ruines, train::{Affut, Genre}, unites::Classe, wagons};
use bevy::prelude::*;
use std::collections::HashMap;

#[derive(Hash, PartialEq, Eq, Clone, Copy, Debug)]
pub enum Cle {
    Wagon(Genre, bool),
    /// Paroi et demi-toit amovibles.
    Capot(Genre, bool),
    Lampes(Genre),
    Essieu,
    Motrice,
    Bielle,
    Affut(Affut),
    Unite(Classe),
    Ennemi(Espece),
    Immeuble(usize),
    Maison(usize),
    Palmier(usize),
    Rocher(usize),
    Voiture(usize),
    Cactus,
    Caisse(usize),
    Survivant,
    Poteau,
    ArbreMort(usize),
    Sapin(usize),
    Fissure(usize),
    Flaque(usize),
    Cristal(usize),
    Conteneur(usize),
    Baril,
    Roseaux,
    Congere,
    Ossements,
    Pylone,
    /// Grande ruine propre à un biome.
    Monument(usize),
}

#[derive(Resource)]
pub struct Modeles {
    meshes: HashMap<Cle, Handle<Mesh>>,
    /// Emprise au sol (demi-dimensions) et hauteur des bâtiments.
    pub emprises: HashMap<Cle, (Vec2, f32)>,
}

pub const IMMEUBLES: usize = 7;
pub const MAISONS: usize = 6;

impl Modeles {
    pub fn get(&self, c: Cle) -> Mesh3d {
        Mesh3d(self.meshes[&c].clone())
    }
}

impl FromWorld for Modeles {
    fn from_world(world: &mut World) -> Self {
        let mut faits: Vec<(Cle, Modele)> = vec![];
        let mut emprises = HashMap::new();
        for g in Genre::TOUS {
            for epave in [false, true] {
                faits.push((Cle::Wagon(g, epave), wagons::corps(g, epave)));
                faits.push((Cle::Capot(g, epave), wagons::capot(g, epave)));
            }
            faits.push((Cle::Lampes(g), wagons::lampes(g)));
        }
        faits.push((Cle::Essieu, wagons::essieu(1.0, false)));
        faits.push((Cle::Motrice, wagons::essieu(1.75, true)));
        faits.push((Cle::Bielle, wagons::bielle()));
        for a in Affut::TOUS {
            faits.push((Cle::Affut(a), wagons::affut(a)));
        }
        for c in Classe::TOUTES {
            faits.push((Cle::Unite(c), unite(c)));
        }
        for e in Espece::TOUTES {
            faits.push((Cle::Ennemi(e), ennemi(e)));
        }
        for i in 0..IMMEUBLES {
            let (m, d, t) = immeuble(i as u32);
            emprises.insert(Cle::Immeuble(i), (d, t));
            faits.push((Cle::Immeuble(i), m));
        }
        for i in 0..MAISONS {
            let (m, d, t) = maison(i as u32);
            emprises.insert(Cle::Maison(i), (d, t));
            faits.push((Cle::Maison(i), m));
        }
        for i in 0..3 {
            faits.push((Cle::Palmier(i), palmier(i as u32)));
            faits.push((Cle::Rocher(i), rocher(i as u32)));
            faits.push((Cle::Voiture(i), voiture([0x8c4a2c, 0x4f6474, 0xb9a98a][i])));
        }
        for (i, teinte) in [0x1f1d1c, 0x7a5a38, 0x8a8f4a, 0x5b6238, 0x8f4a2a].into_iter().enumerate() {
            let mut m = Modele::default();
            if i == 1 {
                // Bois : tas de bûches
                for (x, y, n) in [(-0.6, 0.25, 0), (0.0, 0.25, 1), (0.6, 0.25, 0), (-0.3, 0.72, 1), (0.3, 0.72, 0)] {
                    m.tube([teinte, 0x6b4c2e][n], [x, y, 0.0], Vec3::Z, 0.52, 2.2, 1.0);
                }
                faits.push((Cle::Caisse(i), m));
                continue;
            }
            m.bloc(teinte, [0.0, 0.5, 0.0], [1.5, 1.0, 1.1])
                .bloc(teinte, [1.0, 0.35, 0.9], [0.9, 0.7, 0.9])
                .bloc(0x7a5636, [0.0, 1.03, 0.0], [1.6, 0.08, 1.2]);
            faits.push((Cle::Caisse(i), m));
        }
        let mut m = Modele::default();
        soldat(&mut m, 0x9b8a6c, 0x5a4a3a, 0.0, 0.0);
        faits.push((Cle::Survivant, m));
        let mut m = Modele::default();
        m.bloc(0x5d4229, [0.0, 3.8, 0.0], [0.24, 7.6, 0.24]).bloc(0x5d4229, [0.0, 6.9, 0.0], [0.18, 0.18, 2.4]);
        faits.push((Cle::Poteau, m));
        let mut m = Modele::default();
        m.tube(0x587341, [0.0, 1.3, 0.0], Vec3::Y, 0.55, 2.6, 0.8);
        for c in [-1.0, 1.0] {
            m.bloc(0x587341, [c * 0.5, 1.3, 0.0], [0.7, 0.3, 0.3])
                .bloc(0x587341, [c * 0.8, 1.75, 0.0], [0.3, 1.1, 0.3]);
        }
        faits.push((Cle::Cactus, m));

        faits.extend(ruines::objets());
        for (i, (m, d, t)) in ruines::monuments().into_iter().enumerate() {
            emprises.insert(Cle::Monument(i), (d, t));
            faits.push((Cle::Monument(i), m));
        }

        let mut assets = world.resource_mut::<Assets<Mesh>>();
        let meshes = faits.into_iter().map(|(c, m)| (c, assets.add(m.mesh()))).collect();
        Self { meshes, emprises }
    }
}

/// Fantassin stylisé, un peu grossi pour rester lisible de loin.
fn soldat(m: &mut Modele, tenue: u32, casque: u32, arme: f32, epaisseur: f32) {
    for z in [-0.2, 0.2] {
        m.bloc(0x4a3a28, [0.0, 0.42, z], [0.3, 0.84, 0.28]);
    }
    m.bloc(tenue, [0.0, 1.2, 0.0], [0.46, 0.84, 0.78])
        .bloc(0x3f3322, [-0.36, 1.22, 0.0], [0.28, 0.62, 0.54])
        .bloc(0xc99a74, [0.03, 1.82, 0.0], [0.36, 0.36, 0.36])
        .bloc(casque, [0.0, 2.02, 0.0], [0.5, 0.24, 0.5])
        .bloc(tenue, [0.36, 1.35, 0.28], [0.7, 0.18, 0.18])
        .bloc(tenue, [0.3, 1.35, -0.28], [0.6, 0.18, 0.18]);
    if arme > 0.0 {
        m.bloc(0x1b1a19, [0.5 + arme / 2.0, 1.42, 0.1], [arme, epaisseur, epaisseur]);
    }
}

fn unite(c: Classe) -> Modele {
    let mut m = Modele::default();
    match c {
        Classe::Fusilier => soldat(&mut m, 0x5f6640, 0x474d2f, 1.1, 0.13),
        Classe::Mitrailleur => soldat(&mut m, 0x4a5236, 0x33391f, 1.5, 0.2),
        Classe::Sniper => {
            soldat(&mut m, 0x9c8659, 0x6f5a38, 1.9, 0.1);
            m.bloc(0x6f5a38, [0.0, 1.95, 0.0], [0.9, 0.06, 0.9]);
        }
        Classe::Medecin => {
            soldat(&mut m, 0xd9d3c4, 0xd9d3c4, 0.7, 0.12);
            m.bloc(0xa82a20, [-0.52, 1.25, 0.0], [0.04, 0.4, 0.14]).bloc(0xa82a20, [-0.52, 1.25, 0.0], [0.05, 0.14, 0.4]);
        }
        Classe::Mecano => soldat(&mut m, 0xc9762b, 0xd8a24a, 0.9, 0.16),
        Classe::Roquette => {
            soldat(&mut m, 0x6b5a48, 0x2f2a25, 0.0, 0.0);
            m.tube(0x3c4030, [0.2, 1.7, 0.36], Vec3::X, 0.26, 2.0, 1.0);
        }
    }
    m
}

fn ennemi(e: Espece) -> Modele {
    let mut m = Modele::default();
    match e {
        Espece::Zombie => {
            for z in [-0.2f32, 0.22] {
                m.bloc(0x4b4a3e, [0.1 * z.signum(), 0.42, z], [0.28, 0.84, 0.26]);
            }
            m.bloc_tourne(0x5a5344, [0.08, 1.2, 0.0], [0.42, 0.86, 0.7], Quat::from_rotation_z(-0.2))
                .bloc(0x7f9468, [0.3, 1.76, 0.05], [0.38, 0.4, 0.36])
                .bloc(0x7f9468, [0.65, 1.45, 0.3], [0.85, 0.16, 0.16])
                .bloc(0x7f9468, [0.6, 1.36, -0.3], [0.75, 0.16, 0.16])
                .bloc(0x6d1a14, [0.3, 1.2, 0.1], [0.06, 0.4, 0.3]);
        }
        Espece::Hyene => {
            m.bloc(0xa07f52, [0.0, 0.85, 0.0], [1.5, 0.6, 0.5])
                .bloc(0x4d3a28, [0.2, 1.2, 0.0], [1.0, 0.2, 0.14])
                .bloc(0xa07f52, [0.95, 1.15, 0.0], [0.55, 0.46, 0.42])
                .bloc(0x4d3a28, [1.3, 1.05, 0.0], [0.35, 0.24, 0.26]);
            for (x, z) in [(-0.6, -0.2), (-0.6, 0.2), (0.55, -0.2), (0.55, 0.2)] {
                m.bloc(0x4d3a28, [x, 0.32, z], [0.17, 0.66, 0.17]);
            }
        }
        Espece::Pillard => {
            soldat(&mut m, 0x4a2f25, 0x7a1f1a, 1.1, 0.13);
            m.bloc(0xb3261c, [0.0, 2.2, 0.0], [0.5, 0.3, 0.1]);
        }
        Espece::Moto => {
            m.roue(-0.85, 0.0, 0.85, 0.24).roue(0.9, 0.0, 0.85, 0.24);
            m.bloc(0x8a2f20, [0.0, 0.8, 0.0], [1.4, 0.4, 0.36])
                .bloc(0x33363a, [0.75, 1.1, 0.0], [0.14, 0.6, 0.9])
                .bloc(0x3b2a20, [-0.2, 1.45, 0.0], [0.46, 0.9, 0.66])
                .bloc(0xc99a74, [-0.1, 2.05, 0.0], [0.36, 0.34, 0.34])
                .bloc(0xb3261c, [-0.15, 2.32, 0.0], [0.5, 0.26, 0.1])
                .bloc(0x1b1a19, [0.5, 1.6, 0.3], [1.1, 0.13, 0.13]);
        }
        Espece::Technical => {
            for (x, z) in [(-1.6, 1.0), (1.6, 1.0), (-1.6, -1.0), (1.6, -1.0)] {
                m.roue(x, z, 1.1, 0.4);
            }
            m.bloc(0x7c3522, [0.0, 1.0, 0.0], [4.8, 0.65, 1.9])
                .bloc(0x5b2618, [0.6, 1.7, 0.0], [1.5, 0.8, 1.7])
                .bloc(0x171514, [1.36, 1.7, 0.0], [0.06, 0.4, 1.4])
                .tube(0x33363a, [-1.4, 1.9, 0.0], Vec3::Y, 0.25, 1.2, 1.0)
                .bloc(0x1b1a19, [-0.6, 2.5, 0.0], [2.1, 0.22, 0.22])
                .bloc(0x3b2a20, [-1.9, 2.1, 0.0], [0.4, 1.1, 0.6]);
            for i in 0..4 {
                m.bloc(0xb9b09a, [2.6, 0.9, -0.7 + i as f32 * 0.47], [0.6, 0.1, 0.1]);
            }
        }
        Espece::Camion => {
            for x in [-3.2, -1.7, 2.6] {
                for z in [-1.4, 1.4] {
                    m.roue(x, z, 1.5, 0.5);
                }
            }
            m.bloc(0x2a2421, [0.0, 1.2, 0.0], [8.6, 0.6, 2.5])
                .bloc(0x7a1f1a, [2.8, 2.4, 0.0], [2.4, 2.0, 2.6])
                .bloc(0x121110, [4.02, 2.8, 0.0], [0.08, 0.6, 2.0])
                .bloc(0x6e4630, [-1.7, 2.2, 0.0], [5.4, 1.5, 2.7])
                .tube(0x33363a, [-1.7, 3.2, 0.0], Vec3::Y, 1.6, 0.6, 1.0);
            for z in [-0.4, 0.4] {
                m.bloc(0x171514, [-1.2, 3.8, z], [2.6, 0.5, 0.5]);
            }
            for i in 0..6 {
                m.bloc(0xb9b09a, [4.8, 1.0, -1.1 + i as f32 * 0.44], [1.1, 0.18, 0.18]);
            }
        }
    }
    m
}

/// Barre d'habitation éventrée : fenêtres, balcons, pièces ouvertes au sommet.
fn immeuble(graine: u32) -> (Modele, Vec2, f32) {
    let mut h = Hasard::graine(graine.wrapping_mul(7919) + 17);
    let mut m = Modele::default();
    for _ in 0..5 {
        h.f();
    }
    let (l, p) = (h.entre(15.0, 26.0), h.entre(9.0, 12.0));
    let etages = 3 + h.indice(4);
    let mur = [0xb9ab92, 0xc4a878, 0xa39a8b, 0xbfb6a6][h.indice(4)];
    let ombre = [0x7d7263, 0x8a744e, 0x6d665b, 0x857d70][h.indice(4)];
    let haut = etages as f32 * 3.0;
    m.bloc(mur, [0.0, haut / 2.0, 0.0], [l, haut, p]);
    let n = (l / 2.4) as i32;
    for e in 0..etages {
        let y = e as f32 * 3.0 + 1.6;
        m.bloc(ombre, [0.0, e as f32 * 3.0 + 2.95, 0.0], [l + 0.2, 0.14, p + 0.2]);
        for i in 0..n {
            let x = (i as f32 - (n - 1) as f32 / 2.0) * 2.4;
            for z in [-1.0f32, 1.0] {
                if h.chance(0.9) {
                    m.bloc(0x2a2724, [x, y, z * p / 2.0], [1.05, 1.35, 0.12]);
                }
                if e > 0 && i % 3 == 1 && h.chance(0.8) {
                    m.bloc(ombre, [x, y - 0.95, z * (p / 2.0 + 0.55)], [2.0, 0.16, 1.1])
                        .bloc(mur, [x, y - 0.5, z * (p / 2.0 + 1.06)], [2.0, 0.8, 0.08]);
                }
            }
        }
        for z in [-0.25, 0.25] {
            for x in [-1.0, 1.0] {
                m.bloc(0x2a2724, [x * l / 2.0, y, z * p], [0.12, 1.35, 1.1]);
            }
        }
        // Trous d'obus
        if h.chance(0.5) {
            let (x, z) = (h.entre(-0.4, 0.4) * l, h.signe());
            m.bloc(0x3a322a, [x, y, z * p / 2.0], [h.entre(1.8, 3.4), h.entre(1.6, 2.6), 0.2]);
        }
    }
    // Dernier étage à ciel ouvert, cloisons apparentes d'un côté, toit de l'autre.
    let part = h.entre(0.35, 0.65);
    let (x0, lt) = (-l / 2.0 + l * part / 2.0, l * part);
    m.bloc(mur, [x0, haut + 1.4, 0.0], [lt, 2.8, p]).bloc(0x9c9384, [x0, haut + 2.9, 0.0], [lt + 0.3, 0.2, p + 0.3]);
    let debut = -l / 2.0 + lt;
    let cases = ((l - lt) / 3.2).max(1.0) as i32;
    m.bloc(0x6b6154, [debut + (l - lt) / 2.0, haut + 0.05, 0.0], [l - lt, 0.1, p]);
    for i in 0..=cases {
        let x = debut + (l - lt) * i as f32 / cases as f32;
        let t = h.entre(0.7, 2.5);
        m.bloc(mur, [x, haut + t / 2.0, h.entre(-0.1, 0.1) * p], [0.25, t, p * h.entre(0.5, 0.95)]);
    }
    for z in [-1.0, 1.0] {
        for i in 0..cases {
            let x = debut + (l - lt) * (i as f32 + 0.5) / cases as f32;
            let t = h.entre(0.5, 2.6);
            m.bloc(mur, [x, haut + t / 2.0, z * p / 2.0], [(l - lt) / cases as f32, t, 0.25]);
        }
    }
    // Citernes et édicules de toiture
    for _ in 0..3 {
        let (x, z) = (x0 + h.entre(-0.4, 0.4) * lt, h.entre(-0.35, 0.35) * p);
        if h.chance(0.5) {
            m.tube(0x23262a, [x, haut + 3.6, z], Vec3::Y, 1.1, 1.3, 0.9);
        } else {
            m.bloc(0xa79d8c, [x, haut + 3.8, z], [1.8, 1.7, 1.6]);
        }
    }
    // Éboulis au pied
    for _ in 0..14 {
        let (x, z) = (h.entre(-0.55, 0.55) * l, h.signe() * (p / 2.0 + h.entre(0.4, 2.2)));
        let s = h.entre(0.4, 1.5);
        m.bloc_tourne(ombre, [x, s * 0.2, z], [s * 1.4, s * 0.6, s], Quat::from_rotation_y(h.entre(0.0, 3.0)));
    }
    (m, Vec2::new(l / 2.0, p / 2.0), haut + 2.8)
}

/// Maison basse à toit plat avec sa cour ceinte d'un mur ébréché.
fn maison(graine: u32) -> (Modele, Vec2, f32) {
    let mut h = Hasard::graine(graine.wrapping_mul(104_729) + 31);
    let mut m = Modele::default();
    for _ in 0..5 {
        h.f();
    }
    let (l, p, t) = (h.entre(7.0, 11.0), h.entre(6.0, 9.0), h.entre(3.0, 4.0));
    let mur = [0xc2a678, 0xb59a72, 0xcbbd9f][h.indice(3)];
    m.bloc(mur, [0.0, t / 2.0, 0.0], [l, t, p]).bloc(0x9d8a68, [0.0, t - 0.1, 0.0], [l - 0.6, 0.25, p - 0.6]);
    for z in [-1.0, 1.0] {
        m.bloc(mur, [0.0, t + 0.2, z * (p / 2.0 - 0.15)], [l, 0.5, 0.3]);
        m.bloc(mur, [z * (l / 2.0 - 0.15), t + 0.2, 0.0], [0.3, 0.5, p]);
        m.bloc(0x2a2724, [z * l * 0.25, 1.7, p / 2.0], [1.0, 1.1, 0.12]);
        m.bloc(0x2a2724, [z * l * 0.25, 1.7, -p / 2.0], [1.0, 1.1, 0.12]);
    }
    m.bloc(0x4b3420, [0.0, 1.05, p / 2.0], [1.1, 2.1, 0.14]);
    if h.chance(0.6) {
        m.bloc(mur, [l * 0.2, t + 1.3, 0.0], [l * 0.45, 2.4, p * 0.6]);
    } else {
        m.tube(0x23262a, [-l * 0.25, t + 0.7, 0.5], Vec3::Y, 1.2, 1.3, 0.9);
    }
    // Mur de cour en segments inégaux, de part et d'autre de la maison
    for cote in [-1.0, 1.0] {
        for i in 0..5 {
            let hm = h.entre(0.3, 2.0);
            m.bloc(0xa98f64, [cote * (l / 2.0 + 1.0 + i as f32 * 1.6), hm / 2.0, -p / 2.0], [1.6, hm, 0.3]);
        }
    }
    (m, Vec2::new(l / 2.0, p / 2.0), t)
}

fn palmier(graine: u32) -> Modele {
    let mut h = Hasard::graine(graine + 71);
    let mut m = Modele::default();
    let t = 5.0 + graine as f32 * 1.4;
    let penche = Vec3::new(0.12, 1.0, 0.08 * graine as f32);
    m.tube(0x6f5535, (penche * t / 2.0).into(), penche, 0.42, t, 0.6);
    let sommet = penche * t;
    for i in 0..9 {
        let a = i as f32 * 0.7 + h.entre(0.0, 0.3);
        let vert = if i % 2 == 0 { 0x5d7a32 } else { 0x4a6529 };
        let q = Quat::from_rotation_y(a) * Quat::from_rotation_z(h.entre(-0.55, 0.15));
        let bout = sommet + q * (Vec3::X * 1.3);
        m.bloc_tourne(vert, bout.into(), [2.6, 0.07, 0.55], q);
        let q2 = q * Quat::from_rotation_z(-0.7);
        let bout = sommet + q * (Vec3::X * 2.5) + q2 * (Vec3::X * 0.6);
        m.bloc_tourne(vert, bout.into(), [1.3, 0.06, 0.4], q2);
    }
    m
}

fn rocher(graine: u32) -> Modele {
    let mut h = Hasard::graine(graine * 13 + 5);
    let mut m = Modele::default();
    for i in 0..5 {
        let s = h.entre(0.6, 2.4);
        let q = Quat::from_euler(EulerRot::XYZ, h.entre(-0.5, 0.5), h.entre(0.0, 3.0), h.entre(-0.4, 0.4));
        let teinte = [0x9a7650, 0x876342, 0xaa8860][i % 3];
        m.bloc_tourne(teinte, [h.entre(-2.0, 2.0), s * 0.22, h.entre(-2.0, 2.0)], [s * 1.3, s * 0.9, s], q);
    }
    m
}

fn voiture(teinte: u32) -> Modele {
    let mut m = Modele::default();
    for (x, z) in [(-1.3, 0.85), (1.3, 0.85), (-1.3, -0.85)] {
        m.roue(x, z, 0.7, 0.24);
    }
    m.bloc(teinte, [0.0, 0.72, 0.0], [4.2, 0.65, 1.8])
        .bloc(0x25211e, [-0.2, 1.25, 0.0], [2.2, 0.5, 1.55])
        .bloc(teinte, [-0.2, 1.53, 0.0], [1.9, 0.08, 1.5])
        .bloc(0x5b2f1c, [1.5, 1.06, 0.0], [1.1, 0.04, 1.6]);
    m
}
