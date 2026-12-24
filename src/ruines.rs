//! Décors propres aux biomes, sculptés comme le reste. Ils regardent vers +X.

use crate::{kit::*, modeles::Cle, regles::Hasard};
use bevy::prelude::*;

/// Petits décors, sans emprise.
pub fn objets() -> Vec<(Cle, Modele)> {
    let mut v = vec![];
    for i in 0..3 {
        v.push((Cle::ArbreMort(i), arbre_mort(i as u32)));
        v.push((Cle::Sapin(i), sapin(i as u32)));
        v.push((Cle::Fissure(i), fissure(i as u32)));
        v.push((Cle::Flaque(i), flaque(i as u32)));
        v.push((Cle::Cristal(i), cristal(i as u32)));
        v.push((Cle::Conteneur(i), conteneur([0x9c4a28, 0x4d6470, 0x8a7a3c][i], i == 1)));
    }
    let mut m = Modele::default();
    for (x, z, couche) in [(0.0, 0.0, false), (0.9, 0.5, false), (0.3, -1.3, true)] {
        let (axe, y) = if couche { (Vec3::X, 0.4) } else { (Vec3::Y, 0.6) };
        m.tube(0xb59a28, [x, y, z], axe, 0.8, 1.2, 1.0).tube(0x2a2724, [x, y, z], axe, 0.84, 0.25, 1.0);
    }
    v.push((Cle::Baril, m));

    let mut m = Modele::default();
    let mut h = Hasard::graine(31);
    for _ in 0..16 {
        let penche = Vec3::new(h.entre(-0.25, 0.25), 1.0, h.entre(-0.25, 0.25));
        let t = h.entre(1.0, 2.6);
        let p = Vec3::new(h.entre(-1.3, 1.3), 0.0, h.entre(-1.3, 1.3)) + penche * t * 0.5;
        m.tube(0x6d7440, p.into(), penche, 0.12, t, 0.4);
    }
    v.push((Cle::Roseaux, m));

    let mut m = Modele::default();
    for (x, z, d) in [(0.0, 0.0, 5.0), (2.2, 1.0, 3.4), (-1.9, -0.8, 3.8f32)] {
        m.tube(0xf2f6fb, [x, d * 0.06, z], Vec3::Y, d, d * 0.12, 0.72);
        m.tube(0xf2f6fb, [x, d * 0.15, z], Vec3::Y, d * 0.72, d * 0.07, 0.5);
    }
    v.push((Cle::Congere, m));

    // Squelette géant à demi enseveli
    let mut m = Modele::default();
    m.bloc(0xcfc2a4, [0.0, 0.35, 0.0], [9.0, 0.5, 0.5]);
    for i in 0..6 {
        let (x, r) = (i as f32 * 1.4 - 3.4, 2.4 - (i as f32 - 2.5).abs() * 0.35);
        for c in [-1.0, 1.0f32] {
            m.tube(0xd8ccb0, [x, r * 0.5, c * r * 0.45], Vec3::new(0.0, 1.0, c * 0.5), 0.3, r, 0.8);
            m.tube(0xd8ccb0, [x, r * 1.12, c * r * 0.42], Vec3::new(0.0, 0.8, -c), 0.24, r * 0.8, 0.5);
        }
    }
    m.bloc(0xd8ccb0, [5.6, 0.7, 0.0], [2.2, 1.3, 1.5]).bloc(0x2a221c, [6.2, 0.95, 0.0], [0.5, 0.4, 1.56]);
    v.push((Cle::Ossements, m));

    // Pylône haute tension plié
    let mut m = Modele::default();
    let acier = 0x6f4a38;
    for (x, z) in [(-1.6, -1.6), (1.6, -1.6), (-1.6, 1.6), (1.6, 1.6f32)] {
        m.tube(acier, [x * 0.7, 5.0, z * 0.7], Vec3::new(-x * 0.1, 1.0, -z * 0.1), 0.24, 10.2, 1.0);
    }
    for y in [2.0, 4.6, 7.2, 9.6] {
        let l = 3.2 - y * 0.2;
        for z in [-l / 2.0, l / 2.0] {
            m.bloc(acier, [0.0, y, z], [l, 0.14, 0.14]).bloc(acier, [z, y, 0.0], [0.14, 0.14, l]);
        }
    }
    let q = Quat::from_rotation_z(-1.05);
    m.bloc_tourne(acier, [2.3, 11.0, 0.0], [0.9, 5.4, 0.9], q);
    for d in [1.0, 3.0] {
        m.bloc_tourne(acier, [1.0 + d, 10.2 + d * 0.55, 0.0], [0.16, 0.16, 6.4], q);
    }
    v.push((Cle::Pylone, m));
    v
}

fn arbre_mort(graine: u32) -> Modele {
    let mut h = Hasard::graine(graine * 19 + 3);
    let mut m = Modele::default();
    let t = 3.6 + graine as f32 * 1.1;
    let penche = Vec3::new(h.entre(-0.2, 0.2), 1.0, h.entre(-0.2, 0.2));
    m.tube(0x33291f, (penche * t / 2.0).into(), penche, 0.62, t, 0.45);
    for i in 0..7 {
        let base = penche * t * h.entre(0.45, 0.98);
        let a = i as f32 * 0.9 + h.entre(0.0, 0.5);
        let dir = Vec3::new(a.cos(), h.entre(0.5, 1.1), a.sin()).normalize();
        let l = h.entre(1.1, 2.3);
        m.tube(0x3b3026, (base + dir * l / 2.0).into(), dir, 0.24, l, 0.35);
        let d2 = (dir + Vec3::new(h.entre(-0.8, 0.8), 0.3, h.entre(-0.8, 0.8))).normalize();
        m.tube(0x3b3026, (base + dir * l * 0.8 + d2 * 0.5).into(), d2, 0.13, 1.1, 0.3);
    }
    m
}

fn sapin(graine: u32) -> Modele {
    let mut h = Hasard::graine(graine * 7 + 2);
    let mut m = Modele::default();
    let t = 5.0 + graine as f32 * 1.5;
    m.tube(0x3a2c22, [0.0, t * 0.5, 0.0], Vec3::Y, 0.5, t, 0.3);
    for i in 0..5 {
        let k = i as f32 / 5.0;
        let d = (3.4 - 2.7 * k) * h.entre(0.85, 1.1);
        let y = t * (0.25 + 0.72 * k);
        m.tube(0x33443c, [0.0, y, 0.0], Vec3::Y, d, 1.3, 0.25);
        m.tube(0xeef3f9, [0.0, y + 0.24, 0.0], Vec3::Y, d * 0.80, 1.0, 0.2);
    }
    m
}

/// Crevasse de lave, posée au sol (matière lumineuse).
fn fissure(graine: u32) -> Modele {
    let mut h = Hasard::graine(graine * 23 + 9);
    let mut m = Modele::default();
    let mut p = Vec2::new(-6.0, 0.0);
    let mut a: f32 = 0.0;
    for i in 0..9 {
        a = (a + h.entre(-0.7, 0.7)).clamp(-0.9, 0.9);
        let l = h.entre(1.1, 1.8);
        let q = p + Vec2::from_angle(a) * l;
        let large = 0.75 * (1.0 - (i as f32 / 4.0 - 1.0).abs() * 0.75);
        let c = (p + q) / 2.0;
        m.bloc_tourne(0xffffff, [c.x, 0.03, c.y], [l * 1.15, 0.05, large], Quat::from_rotation_y(-a));
        p = q;
    }
    m
}

/// Mare aux contours irréguliers (matière lumineuse).
fn flaque(graine: u32) -> Modele {
    let mut h = Hasard::graine(graine * 41 + 1);
    let mut m = Modele::default();
    let n = 18;
    let (r, f) = (3.2 + graine as f32, h.entre(0.0, 6.0));
    let bord: Vec<Vec3> = (0..n)
        .rev()
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let d = r * (1.0 + 0.22 * (a * 3.0 + f).sin() + 0.12 * (a * 5.0 + f).cos());
            Vec3::new(a.cos() * d, 0.05, a.sin() * d * 0.75)
        })
        .collect();
    m.face(0xffffff, &bord, Vec3::Y);
    m
}

fn cristal(graine: u32) -> Modele {
    let mut h = Hasard::graine(graine * 5 + 8);
    let mut m = Modele::default();
    for _ in 0..6 {
        let axe = Vec3::new(h.entre(-0.6, 0.6), 1.0, h.entre(-0.6, 0.6)).normalize();
        let t = h.entre(1.0, 3.0);
        m.tube(0xffffff, (axe * t * 0.45).into(), axe, t * 0.24, t, 0.12);
    }
    m
}

fn conteneur(teinte: u32, double: bool) -> Modele {
    let mut m = Modele::default();
    let mut boite = |y: f32, a: f32| {
        m.repere = Transform::from_xyz(0.0, y, 0.0).with_rotation(Quat::from_rotation_y(a));
        m.bloc(teinte, [0.0, 1.25, 0.0], [6.0, 2.5, 2.4]);
        for i in 0..9 {
            m.bloc(0x4a2f22, [i as f32 * 0.68 - 2.7, 1.25, 0.0], [0.12, 2.3, 2.5]);
        }
    };
    boite(0.0, 0.0);
    if double {
        boite(2.5, 0.35);
    }
    m
}

/// Grandes ruines : une par biome, dans l'ordre de `Biome`, avec emprise et hauteur.
pub fn monuments() -> Vec<(Modele, Vec2, f32)> {
    vec![cargo(), raffinerie(), chateau_eau(), avion(), portique(), tour_froide()]
}

/// Cargo échoué dans les dunes.
fn cargo() -> (Modele, Vec2, f32) {
    let mut m = Modele::default();
    let (coque, bas) = (0x6e4030, 0x3d2a24);
    m.repere = Transform::from_rotation(Quat::from_rotation_x(0.10));
    m.bloc(bas, [0.0, 1.0, 0.0], [44.0, 3.0, 10.4]).bloc(coque, [0.0, 4.0, 0.0], [46.0, 3.4, 11.4]);
    // Étrave en gradins
    for i in 0..5 {
        let l = 10.4 - i as f32 * 2.0;
        m.bloc(coque, [23.8 + i as f32 * 1.5, 4.2, 0.0], [1.7, 3.8, l]);
    }
    m.bloc(0x54504a, [0.0, 5.75, 0.0], [45.0, 0.2, 10.6]);
    m.bloc(0xb8b0a0, [-16.0, 9.0, 0.0], [8.0, 6.4, 9.0])
        .bloc(0x25211e, [-11.9, 10.6, 0.0], [0.2, 1.0, 7.6])
        .bloc(0x8f3b26, [-18.0, 13.6, 0.0], [2.6, 3.6, 2.6]);
    for (i, t) in [0x9c4a28, 0x4d6470, 0x8a7a3c, 0x5d6a48, 0x9c4a28].into_iter().enumerate() {
        m.bloc(t, [i as f32 * 5.6 - 6.0, 7.1, if i % 2 == 0 { -2.2 } else { 1.8 }], [5.2, 2.5, 2.4]);
    }
    m.tube(0x54504a, [18.0, 9.5, 0.0], Vec3::Y, 0.5, 7.5, 0.6);
    (m, Vec2::new(24.0, 5.9), 9.0)
}

/// Cuves et torchère d'une raffinerie.
fn raffinerie() -> (Modele, Vec2, f32) {
    let mut m = Modele::default();
    for (x, z, d, t) in [(-8.0, -4.0, 9.0, 7.0), (-8.0, 5.5, 7.5, 5.5), (2.0, -4.5, 7.0, 9.0f32)] {
        m.tube(0x8d8274, [x, t / 2.0, z], Vec3::Y, d, t, 1.0)
            .tube(0x5d4a3e, [x, t * 0.55, z], Vec3::Y, d + 0.2, 0.7, 1.0)
            .tube(0x3a322c, [x, t + 0.1, z], Vec3::Y, d * 0.86, 0.3, 0.9);
    }
    for (x, t) in [(8.0, 17.0), (11.0, 13.0)] {
        m.tube(0x6d5a50, [x, t / 2.0, 3.0], Vec3::Y, 2.2, t, 0.7).tube(0x9a4a32, [x, t * 0.8, 3.0], Vec3::Y, 1.9, 1.4, 0.95);
    }
    for z in [3.5, 5.0, 6.5] {
        m.tube(0x74675c, [2.0, 3.0, z], Vec3::X, 0.6, 16.0, 1.0);
    }
    for x in [-3.0, 3.0, 8.0] {
        m.bloc(0x4a3f38, [x, 1.5, 5.0], [0.5, 3.0, 4.4]);
    }
    (m, Vec2::new(12.8, 9.0), 7.0)
}

/// Château d'eau penché et cabane sur pilotis.
fn chateau_eau() -> (Modele, Vec2, f32) {
    let mut m = Modele::default();
    m.repere = Transform::from_rotation(Quat::from_rotation_x(0.13));
    for (x, z) in [(-2.4, -2.4), (2.4, -2.4), (-2.4, 2.4), (2.4, 2.4)] {
        m.tube(0x59452f, [x, 5.0, z], Vec3::Y, 0.5, 10.0, 1.0);
    }
    for y in [3.0, 6.5] {
        m.bloc(0x59452f, [0.0, y, -2.4], [5.2, 0.3, 0.3]).bloc(0x59452f, [0.0, y, 2.4], [5.2, 0.3, 0.3]);
    }
    m.tube(0x7d6a4c, [0.0, 12.6, 0.0], Vec3::Y, 7.2, 5.4, 1.0)
        .tube(0x3f382e, [0.0, 11.2, 0.0], Vec3::Y, 7.35, 0.3, 1.0)
        .tube(0x3f382e, [0.0, 14.0, 0.0], Vec3::Y, 7.35, 0.3, 1.0)
        .tube(0x5a4a36, [0.0, 16.2, 0.0], Vec3::Y, 7.8, 2.0, 0.12);
    (m, Vec2::new(3.6, 3.6), 3.0)
}

/// Avion de ligne écrasé, brisé en deux.
fn avion() -> (Modele, Vec2, f32) {
    let mut m = Modele::default();
    let (blanc, bande) = (0xd4d8dc, 0x7c3a34);
    let mut troncon = |x: f32, l: f32, a: f32, z: f32| {
        m.repere = Transform::from_xyz(x, 2.0, z).with_rotation(Quat::from_rotation_y(a));
        m.tube(blanc, [0.0, 0.0, 0.0], Vec3::X, 4.4, l, 1.0).bloc(bande, [0.0, 0.2, 0.0], [l * 0.98, 0.5, 4.5]);
        m.tube(0x24211f, [l / 2.0 + 0.05, 0.0, 0.0], Vec3::X, 4.0, 0.1, 1.0);
    };
    troncon(9.0, 13.0, 0.16, 0.6);
    troncon(-8.0, 14.0, -0.10, 0.0);
    m.repere = Transform::from_xyz(9.0, 2.0, 0.6).with_rotation(Quat::from_rotation_y(0.16));
    m.tube(blanc, [8.0, -0.2, 0.0], Vec3::X, 4.4, 3.4, 0.35).bloc(0x24211f, [7.4, 1.2, 0.0], [1.2, 0.7, 2.6]);
    m.repere = Transform::from_xyz(-8.0, 2.0, 0.0).with_rotation(Quat::from_rotation_y(-0.10));
    m.bloc_tourne(bande, [-6.0, 4.6, 0.0], [3.0, 6.0, 0.4], Quat::from_rotation_z(0.35))
        .bloc(blanc, [-6.2, 1.0, 0.0], [2.4, 0.3, 11.0]);
    m.bloc_tourne(blanc, [4.0, -0.9, 9.0], [4.6, 0.45, 14.0], Quat::from_rotation_y(0.35))
        .bloc_tourne(blanc, [3.6, -1.2, -6.5], [4.6, 0.45, 9.0], Quat::from_rotation_y(-0.35))
        .tube(0x5d6268, [6.0, -1.0, 7.0], Vec3::X, 2.0, 3.6, 0.8);
    (m, Vec2::new(17.0, 3.0), 4.0)
}

/// Portique de chantier naval et pile de conteneurs.
fn portique() -> (Modele, Vec2, f32) {
    let mut m = Modele::default();
    let acier = 0x9a5a2c;
    for x in [-9.0, 9.0] {
        for z in [-3.6, 3.6] {
            m.bloc(acier, [x, 7.5, z], [1.0, 15.0, 1.0]);
        }
        m.bloc(acier, [x, 14.6, 0.0], [1.0, 1.0, 8.2]).bloc(acier, [x, 6.0, 0.0], [0.6, 0.6, 7.2]);
    }
    m.bloc(acier, [0.0, 15.6, -1.4], [30.0, 1.3, 0.8]).bloc(acier, [0.0, 15.6, 1.4], [30.0, 1.3, 0.8]);
    m.bloc(0x4d4640, [4.0, 15.4, 0.0], [3.0, 2.0, 3.4]).bloc(0x2a2622, [4.0, 11.4, 0.0], [0.14, 6.4, 0.14]);
    let teintes = [0x9c4a28, 0x4d6470, 0x8a7a3c, 0x6d3a2a, 0x5d6a48];
    for i in 0..8 {
        let (x, y) = ((i % 3) as f32 * 6.2 - 6.2, (i / 3) as f32 * 2.5 + 1.25);
        m.bloc(teintes[i % 5], [x, y, if i % 2 == 0 { -0.7 } else { 0.6 }], [6.0, 2.5, 2.4]);
        m.bloc(teintes[(i + 2) % 5], [x, 1.25, 3.0], [5.6, 2.5, 2.2]);
    }
    (m, Vec2::new(10.0, 4.4), 7.5)
}

/// Tour de refroidissement éventrée.
fn tour_froide() -> (Modele, Vec2, f32) {
    let mut m = Modele::default();
    let beton = 0xa8a698;
    let (mut y, profil) = (0.0, [(24.0, 20.5, 7.0), (20.5, 17.6, 7.0), (17.6, 16.6, 6.0), (16.6, 17.8, 6.0f32)]);
    for (i, (bas, haut, t)) in profil.into_iter().enumerate() {
        m.tube([beton, 0x9c9a8c][i % 2], [0.0, y + t / 2.0, 0.0], Vec3::Y, bas, t, haut / bas);
        y += t;
    }
    m.tube(0x1d1f1c, [0.0, y + 0.05, 0.0], Vec3::Y, 16.4, 0.12, 1.0);
    // Bandes de balisage et brèche
    m.tube(0x8c3a30, [0.0, y - 1.4, 0.0], Vec3::Y, 17.9, 1.2, 1.0);
    m.bloc_tourne(0x1d1f1c, [-6.6, y - 5.0, 6.4], [3.4, 6.0, 3.4], Quat::from_rotation_y(0.78));
    for i in 0..9 {
        let a = i as f32 * 0.7;
        m.bloc_tourne(beton, [a.cos() * 13.5, 0.6, a.sin() * 13.5], [2.2, 1.3, 1.7], Quat::from_rotation_y(a * 2.0));
    }
    (m, Vec2::new(11.0, 11.0), 20.0)
}
