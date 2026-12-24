//! Icônes de l'interface : formes vectorielles sur une grille de 24, tracées une fois
//! au lancement dans une seule texture blanche, puis teintées à l'affichage.

use crate::{partie::Denree, train::{Affut, Genre}, unites::Classe};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::f32::consts::{PI, TAU};

/// Élément de dessin ; les coordonnées vont de 0 à 24, y vers le bas.
enum Forme {
    /// Trait à bouts ronds : départ, arrivée, épaisseur.
    Trait([f32; 4], f32),
    Disque(f32, f32, f32),
    /// Centre, rayon, épaisseur, angle médian, demi-ouverture.
    Arc(f32, f32, f32, f32, f32, f32),
    /// x, y, largeur, hauteur, arrondi.
    Pave(f32, f32, f32, f32, f32),
    Poly(&'static [(f32, f32)]),
    /// Retire la forme de ce qui est déjà dessiné.
    Moins(Box<Forme>),
}
use Forme::*;

fn moins(f: Forme) -> Forme {
    Moins(Box::new(f))
}
fn t(x1: f32, y1: f32, x2: f32, y2: f32, e: f32) -> Forme {
    Trait([x1, y1, x2, y2], e)
}
fn anneau(x: f32, y: f32, r: f32, e: f32) -> Forme {
    Arc(x, y, r, e, 0.0, PI)
}
fn chevron(x: f32) -> [Forme; 2] {
    [t(x, 6.5, x + 5.0, 12.0, 2.6), t(x + 5.0, 12.0, x, 17.5, 2.6)]
}
fn balle(x: f32) -> [Forme; 3] {
    [Pave(x - 1.9, 10.2, 3.8, 7.6, 0.3), Arc(x, 9.4, 0.4, 3.0, 0.0, PI), Pave(x - 2.2, 18.8, 4.4, 1.7, 0.4)]
}
/// Tête et épaules, à l'échelle `k`.
fn buste(x: f32, y: f32, k: f32) -> [Forme; 2] {
    [Disque(x, y, 2.4 * k), Pave(x - 3.2 * k, y + 3.1 * k, 6.4 * k, 5.2 * k, 2.0 * k)]
}
fn roues(y: f32) -> [Forme; 2] {
    [Disque(7.0, y, 1.9), Disque(17.0, y, 1.9)]
}

impl Forme {
    /// Distance signée au contour, négative à l'intérieur.
    fn distance(&self, p: Vec2) -> f32 {
        match self {
            Trait([x1, y1, x2, y2], e) => {
                let (a, d) = (Vec2::new(*x1, *y1), Vec2::new(x2 - x1, y2 - y1));
                let k = ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
                p.distance(a + d * k) - e / 2.0
            }
            Disque(x, y, r) => p.distance(Vec2::new(*x, *y)) - r,
            Arc(x, y, r, e, milieu, demi) => {
                let v = p - Vec2::new(*x, *y);
                let ecart = (v.to_angle() - milieu + PI).rem_euclid(TAU) - PI;
                let a = milieu + ecart.clamp(-demi, *demi);
                v.distance(Vec2::from_angle(a) * *r) - e / 2.0
            }
            Pave(x, y, l, h, r) => {
                let demi = Vec2::new(*l, *h) / 2.0;
                let q = (p - Vec2::new(*x, *y) - demi).abs() - demi + *r;
                q.max(Vec2::ZERO).length() + q.max_element().min(0.0) - r
            }
            Poly(points) => {
                let (mut d, mut dedans) = (f32::MAX, false);
                for i in 0..points.len() {
                    let (a, b) = (Vec2::from(points[i]), Vec2::from(points[(i + 1) % points.len()]));
                    let k = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
                    d = d.min(p.distance(a.lerp(b, k)));
                    if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
                        dedans = !dedans;
                    }
                }
                if dedans { -d } else { d }
            }
            Moins(f) => f.distance(p),
        }
    }
}

macro_rules! icones {
    ($($nom:ident => [$($groupe:expr),* $(,)?]),* $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        #[repr(usize)]
        pub enum Icone { $($nom),* }

        impl Icone {
            const TOUTES: &[Self] = &[$(Self::$nom),*];
            fn dessin(self) -> Vec<Forme> {
                let mut v: Vec<Forme> = vec![];
                match self { $(Self::$nom => { $(v.extend($groupe);)* })* }
                v
            }
        }
    };
}

icones! {
    // Stocks
    Charbon => [[
        Poly(&[(3.0, 15.5), (6.0, 8.0), (12.5, 4.0), (19.0, 8.0), (21.5, 15.0), (16.5, 20.5), (7.5, 20.5)]),
        moins(t(12.5, 4.0, 11.5, 12.5, 1.1)), moins(t(11.5, 12.5, 3.0, 15.5, 1.1)),
        moins(t(11.5, 12.5, 16.5, 20.5, 1.1)), moins(t(11.5, 12.5, 19.0, 8.0, 1.1)),
    ]],
    Bois => [[
        Disque(7.0, 16.3, 4.7), Disque(17.0, 16.3, 4.7), Disque(12.0, 7.7, 4.7),
        moins(anneau(7.0, 16.3, 2.5, 1.0)), moins(anneau(17.0, 16.3, 2.5, 1.0)), moins(anneau(12.0, 7.7, 2.5, 1.0)),
    ]],
    Munitions => [balle(5.6), balle(12.0), balle(18.4)],
    Vivres => [[
        t(8.0, 3.5, 8.0, 20.5, 2.2), t(4.9, 3.5, 4.9, 8.2, 1.5), t(11.1, 3.5, 11.1, 8.2, 1.5),
        Arc(8.0, 7.8, 3.1, 1.8, PI / 2.0, PI / 2.0),
        t(17.0, 4.0, 17.0, 20.5, 2.2), Poly(&[(16.0, 3.0), (19.2, 5.5), (20.0, 10.0), (19.2, 13.8), (16.0, 13.8)]),
    ]],
    Ferraille => [
        (0..8).map(|i| {
            let (s, c) = (i as f32 * TAU / 8.0 + 0.2).sin_cos();
            t(12.0, 12.0, 12.0 + c * 8.3, 12.0 + s * 8.3, 3.2)
        }),
        [Disque(12.0, 12.0, 7.0), moins(Disque(12.0, 12.0, 3.1))],
    ],
    // Équipiers
    Fusilier => [[
        t(9.0, 13.2, 21.0, 6.3, 1.9), Poly(&[(2.0, 18.2), (9.5, 11.0), (12.8, 14.0), (9.5, 16.0), (5.0, 21.0)]),
        t(13.2, 12.0, 15.4, 16.6, 2.3), t(16.5, 7.2, 17.5, 5.4, 1.4),
    ]],
    Mitrailleur => [[
        Pave(2.0, 8.6, 14.0, 4.4, 0.8), t(15.0, 10.4, 22.0, 10.4, 1.8), t(15.5, 12.0, 12.5, 20.0, 1.6),
        t(15.5, 12.0, 18.5, 20.0, 1.6), Pave(6.0, 14.0, 4.6, 4.4, 0.6), t(6.0, 7.0, 11.0, 7.0, 1.4),
    ]],
    Sniper => [[
        anneau(12.0, 12.0, 6.8, 1.9), Disque(12.0, 12.0, 1.5), t(12.0, 2.2, 12.0, 7.0, 1.9),
        t(12.0, 17.0, 12.0, 21.8, 1.9), t(2.2, 12.0, 7.0, 12.0, 1.9), t(17.0, 12.0, 21.8, 12.0, 1.9),
    ]],
    Medecin => [[Pave(8.8, 3.0, 6.4, 18.0, 1.2), Pave(3.0, 8.8, 18.0, 6.4, 1.2)]],
    Mecano => [[
        t(5.8, 18.2, 14.5, 9.5, 3.8), Disque(16.2, 7.8, 5.3), moins(t(16.8, 7.2, 23.0, 1.0, 4.0)), moins(Disque(5.8, 18.2, 0.9)),
    ]],
    Roquette => [[
        t(9.0, 15.0, 14.5, 9.5, 5.6), Poly(&[(21.2, 2.8), (18.8, 10.6), (13.4, 5.2)]),
        Poly(&[(3.6, 13.4), (8.0, 10.6), (9.0, 14.4)]), Poly(&[(10.6, 20.4), (13.4, 16.0), (9.6, 15.0)]),
        t(5.8, 18.2, 3.2, 20.8, 2.2), moins(Disque(14.6, 9.4, 1.3)),
    ]],
    // Wagons
    Locomotive => [[
        Pave(2.6, 5.0, 7.0, 12.0, 0.6), moins(Pave(4.2, 7.0, 3.6, 3.6, 0.4)), Pave(1.8, 3.8, 8.6, 1.8, 0.5),
        Pave(9.0, 9.0, 11.0, 7.6, 1.8), Poly(&[(14.6, 9.5), (14.0, 4.0), (18.4, 4.0), (17.8, 9.5)]),
        Poly(&[(19.0, 15.0), (22.6, 20.2), (19.0, 20.2)]),
        moins(Disque(6.2, 18.2, 3.7)), moins(Disque(12.4, 18.8, 3.0)), moins(Disque(17.4, 18.8, 3.0)),
        Disque(6.2, 18.2, 2.9), Disque(12.4, 18.8, 2.2), Disque(17.4, 18.8, 2.2),
    ]],
    Dortoir => [[
        t(3.0, 5.5, 3.0, 19.5, 2.0), Pave(2.6, 12.2, 19.2, 4.2, 0.8), t(21.0, 13.0, 21.0, 19.5, 2.0),
        Disque(7.2, 9.4, 2.1), Pave(10.2, 8.2, 11.4, 3.2, 1.4),
    ]],
    Stockage => [[
        Pave(7.4, 2.8, 9.2, 8.4, 0.9), Pave(2.4, 12.4, 9.0, 8.6, 0.9), Pave(12.6, 12.4, 9.0, 8.6, 0.9),
        moins(Pave(10.6, 2.8, 2.8, 3.4, 0.0)), moins(Pave(5.5, 12.4, 2.8, 3.4, 0.0)), moins(Pave(15.7, 12.4, 2.8, 3.4, 0.0)),
    ]],
    Combat => [[
        Poly(&[(12.0, 2.4), (20.4, 5.4), (19.8, 12.8), (16.6, 17.8), (12.0, 21.6), (7.4, 17.8), (4.2, 12.8), (3.6, 5.4)]),
        moins(Poly(&[(12.0, 5.2), (17.8, 7.2), (17.4, 12.2), (15.0, 16.0), (12.0, 18.6)])),
    ]],
    Infirmerie => [[
        Pave(2.6, 5.0, 18.8, 15.0, 2.0), Arc(12.0, 5.0, 3.2, 1.8, -PI / 2.0, PI / 2.0),
        moins(Pave(10.4, 7.8, 3.2, 9.4, 0.4)), moins(Pave(7.3, 10.9, 9.4, 3.2, 0.4)),
    ]],
    Atelier => [[
        t(5.0, 19.8, 13.0, 10.2, 3.0), t(9.6, 5.6, 17.0, 11.8, 5.0), Poly(&[(16.0, 7.0), (21.4, 11.8), (17.6, 16.0), (13.0, 12.0)]),
    ]],
    Tourelle => [[
        Poly(&[(4.0, 21.0), (7.4, 15.4), (15.6, 15.4), (19.0, 21.0)]), Disque(10.6, 11.4, 4.7), t(12.0, 10.2, 21.6, 5.6, 2.6),
    ]],
    // Tourelles
    Mitrailleuse => [[
        Pave(2.6, 7.2, 8.6, 8.4, 1.0), t(11.0, 9.4, 21.6, 9.4, 1.7), t(11.0, 13.4, 21.6, 13.4, 1.7),
        t(7.0, 15.0, 7.0, 20.0, 2.4), t(3.0, 20.6, 11.0, 20.6, 2.0),
    ]],
    Canon => [[t(8.0, 14.0, 20.0, 6.6, 5.0), moins(Disque(8.0, 16.0, 5.7)), Disque(8.0, 16.0, 4.8), moins(Disque(8.0, 16.0, 1.7)), t(8.0, 20.4, 2.4, 20.4, 1.6)]],
    LanceFlammes => [[
        t(3.0, 18.4, 8.4, 15.0, 3.6), Disque(15.4, 11.6, 4.6),
        Poly(&[(8.6, 14.8), (11.0, 8.6), (14.6, 7.6), (15.6, 3.4), (18.2, 7.6), (21.6, 5.8), (20.0, 12.4), (16.6, 16.0)]),
        moins(Disque(14.4, 12.6, 2.1)),
    ]],
    // Allures
    Pause => [[Pave(5.6, 4.6, 4.6, 14.8, 1.0), Pave(13.8, 4.6, 4.6, 14.8, 1.0)]],
    Arret => [[Pave(5.6, 5.6, 12.8, 12.8, 1.6)]],
    AuPas => [chevron(9.6)],
    Croisiere => [chevron(6.2), chevron(12.8)],
    Rapide => [chevron(2.8), chevron(9.4), chevron(16.0)],
    // Ordres
    Monter => [[
        t(14.0, 4.0, 20.5, 4.0, 2.2), t(20.5, 4.0, 20.5, 20.0, 2.2), t(20.5, 20.0, 14.0, 20.0, 2.2),
        t(3.0, 12.0, 13.0, 12.0, 2.6), t(9.6, 7.4, 14.2, 12.0, 2.6), t(14.2, 12.0, 9.6, 16.6, 2.6),
    ]],
    Debarquer => [[
        t(10.0, 4.0, 3.5, 4.0, 2.2), t(3.5, 4.0, 3.5, 20.0, 2.2), t(3.5, 20.0, 10.0, 20.0, 2.2),
        t(8.5, 12.0, 20.0, 12.0, 2.6), t(16.4, 7.4, 21.0, 12.0, 2.6), t(21.0, 12.0, 16.4, 16.6, 2.6),
    ]],
    Escorter => [buste(7.2, 7.4, 1.6), chevron(15.4)],
    Tenir => [[t(5.6, 3.4, 5.6, 21.0, 2.2), Poly(&[(6.0, 4.0), (20.4, 8.4), (6.0, 13.4)])]],
    Dormir => [[Disque(11.4, 12.6, 8.8), moins(Disque(15.6, 9.2, 7.6))]],
    Dedans => [
        [Pave(2.4, 3.4, 19.2, 15.4, 1.6), moins(Pave(4.6, 5.6, 14.8, 11.0, 0.6))],
        buste(12.0, 9.0, 1.0),
        roues(20.6),
    ],
    Toit => [[Pave(2.4, 13.4, 19.2, 5.2, 1.0)], buste(12.0, 4.4, 1.0), roues(20.6)],
    Avant => [[t(3.6, 12.0, 19.0, 12.0, 2.8), t(13.6, 6.0, 19.8, 12.0, 2.8), t(19.8, 12.0, 13.6, 18.0, 2.8)]],
    Arriere => [[t(20.4, 12.0, 5.0, 12.0, 2.8), t(10.4, 6.0, 4.2, 12.0, 2.8), t(4.2, 12.0, 10.4, 18.0, 2.8)]],
    Demonter => [[
        Arc(6.6, 12.0, 3.8, 2.4, PI, PI * 0.72), Arc(17.4, 12.0, 3.8, 2.4, 0.0, PI * 0.72),
        t(12.0, 3.4, 12.0, 6.6, 1.8), t(12.0, 17.4, 12.0, 20.6, 1.8), t(7.6, 4.0, 9.0, 6.4, 1.6), t(16.4, 20.0, 15.0, 17.6, 1.6),
    ]],
    Rappel => [[
        Disque(12.0, 4.0, 1.7), Disque(12.0, 10.4, 6.2), Poly(&[(5.8, 10.4), (18.2, 10.4), (19.8, 17.6), (4.2, 17.6)]),
        t(3.8, 17.4, 20.2, 17.4, 2.0), Arc(12.0, 19.4, 1.3, 1.8, PI / 2.0, PI / 2.0),
    ]],
    Oeil => [[
        Poly(&[(1.6, 12.0), (5.6, 7.6), (12.0, 5.2), (18.4, 7.6), (22.4, 12.0), (18.4, 16.4), (12.0, 18.8), (5.6, 16.4)]),
        moins(Disque(12.0, 12.0, 4.7)), Disque(12.0, 12.0, 2.7),
    ]],
    Oui => [[t(4.0, 12.8, 9.8, 18.2, 3.2), t(9.8, 18.2, 20.2, 6.2, 3.2)]],
    Non => [[t(5.4, 5.4, 18.6, 18.6, 3.2), t(18.6, 5.4, 5.4, 18.6, 3.2)]],
    Jouer => [[Poly(&[(6.4, 3.4), (20.6, 12.0), (6.4, 20.6)])]],
    Quitter => [[Arc(12.0, 13.0, 7.6, 2.6, PI / 2.0, PI * 0.78), t(12.0, 3.4, 12.0, 11.6, 2.6)]],
    // État du convoi
    Compteur => [[
        Arc(12.0, 14.0, 8.8, 2.2, -PI / 2.0, PI * 0.62), t(12.0, 14.0, 16.4, 8.4, 2.0), Disque(12.0, 14.0, 2.2),
    ]],
    Virage => [[t(6.0, 21.0, 6.0, 14.0, 2.8), Arc(12.0, 14.0, 6.0, 2.8, -PI * 0.75, PI / 4.0), t(12.0, 8.0, 18.0, 8.0, 2.8), t(14.6, 3.6, 19.4, 8.0, 2.6), t(19.4, 8.0, 14.6, 12.4, 2.6)]],
    Horde => [[
        Disque(12.0, 10.4, 8.2), Pave(7.4, 14.0, 9.2, 7.4, 1.6), moins(Disque(8.6, 10.8, 2.3)), moins(Disque(15.4, 10.8, 2.3)),
        moins(Poly(&[(12.0, 13.0), (13.4, 15.8), (10.6, 15.8)])), moins(t(10.5, 18.8, 10.5, 22.0, 0.9)), moins(t(13.5, 18.8, 13.5, 22.0, 0.9)),
    ]],
    Flamme => [[
        Poly(&[(12.4, 1.6), (16.8, 7.4), (19.2, 12.6), (18.4, 17.0), (12.0, 21.0), (5.6, 17.0), (4.9, 12.6), (7.4, 8.6), (9.4, 10.6), (10.4, 6.2)]),
        Disque(12.0, 15.0, 7.0), moins(Disque(12.0, 17.0, 3.1)), moins(Poly(&[(12.4, 10.4), (14.9, 16.0), (9.1, 16.0)])),
    ]],
    Horloge => [[anneau(12.0, 12.0, 8.8, 2.2), t(12.0, 12.0, 12.0, 7.0, 2.0), t(12.0, 12.0, 15.6, 14.2, 2.0)]],
    Route => [[
        Poly(&[(9.2, 3.0), (14.8, 3.0), (21.6, 21.0), (2.4, 21.0)]), moins(t(12.0, 4.6, 12.0, 6.4, 1.2)),
        moins(t(12.0, 10.0, 12.0, 12.4, 1.6)), moins(t(12.0, 16.2, 12.0, 19.2, 2.0)),
    ]],
    Monde => [[
        Poly(&[(1.6, 20.0), (8.6, 7.0), (12.4, 13.6), (15.0, 10.0), (22.4, 20.0)]), Disque(18.0, 5.6, 2.6),
        moins(t(6.2, 13.4, 8.4, 11.6, 1.2)), moins(t(8.4, 11.6, 11.2, 13.6, 1.2)),
    ]],
    Ville => [[
        Pave(2.6, 9.0, 6.4, 12.0, 0.4), Pave(8.6, 3.0, 7.0, 18.0, 0.4), Pave(15.2, 11.0, 6.2, 10.0, 0.4),
        moins(Pave(10.4, 5.6, 1.3, 1.8, 0.0)), moins(Pave(12.7, 5.6, 1.3, 1.8, 0.0)), moins(Pave(10.4, 9.6, 1.3, 1.8, 0.0)),
        moins(Pave(12.7, 9.6, 1.3, 1.8, 0.0)), moins(Pave(4.4, 12.0, 1.3, 1.8, 0.0)), moins(Pave(17.6, 13.8, 1.3, 1.8, 0.0)),
        moins(t(8.8, 9.0, 8.8, 21.0, 0.7)), moins(t(15.4, 11.0, 15.4, 21.0, 0.7)),
    ]],
    Infection => [
        (0..8).flat_map(|i| {
            let (s, c) = (i as f32 * TAU / 8.0).sin_cos();
            [t(12.0, 12.0, 12.0 + c * 8.6, 12.0 + s * 8.6, 1.5), Disque(12.0 + c * 8.8, 12.0 + s * 8.8, 1.5)]
        }),
        [Disque(12.0, 12.0, 5.8), moins(Disque(10.2, 10.6, 1.5)), moins(Disque(14.0, 13.4, 1.2))],
    ],
    Record => [[
        Poly(&[(6.4, 3.0), (17.6, 3.0), (16.8, 10.6), (14.0, 13.8), (10.0, 13.8), (7.2, 10.6)]),
        Arc(6.4, 7.0, 3.0, 1.7, PI, PI / 2.0), Arc(17.6, 7.0, 3.0, 1.7, 0.0, PI / 2.0),
        t(12.0, 13.0, 12.0, 18.6, 2.4), Pave(7.0, 18.4, 10.0, 2.8, 0.8),
    ]],
    Equipage => [buste(16.6, 7.0, 1.3), [moins(Disque(8.8, 8.2, 5.4)), moins(Pave(2.6, 12.0, 12.4, 10.6, 3.6))], buste(8.8, 8.2, 1.65)],
}

impl From<Denree> for Icone {
    fn from(d: Denree) -> Self {
        [Self::Charbon, Self::Bois, Self::Munitions, Self::Vivres, Self::Ferraille][d as usize]
    }
}
impl From<Classe> for Icone {
    fn from(c: Classe) -> Self {
        [Self::Fusilier, Self::Mitrailleur, Self::Sniper, Self::Medecin, Self::Mecano, Self::Roquette][c as usize]
    }
}
impl From<Genre> for Icone {
    fn from(g: Genre) -> Self {
        [Self::Locomotive, Self::Dortoir, Self::Stockage, Self::Combat, Self::Infirmerie, Self::Atelier, Self::Tourelle][g as usize]
    }
}
impl From<Affut> for Icone {
    fn from(a: Affut) -> Self {
        [Self::Mitrailleuse, Self::Canon, Self::LanceFlammes][a as usize]
    }
}

/// Pixels par icône : le double de la taille affichée, pour rester nette.
const COTE: usize = 56;
const COLONNES: usize = 8;

/// Couverture d'une icône, de 0 à 255, ligne par ligne.
fn tracer(i: Icone) -> Vec<u8> {
    let formes = i.dessin();
    let echelle = COTE as f32 / 24.0;
    let mut v = Vec::with_capacity(COTE * COTE);
    for y in 0..COTE {
        for x in 0..COTE {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / echelle;
            let mut a = 0.0f32;
            for f in &formes {
                // Bord adouci sur un pixel et demi, à cause de la réduction à l'affichage.
                let c = (0.5 - f.distance(p) * echelle / 1.5).clamp(0.0, 1.0);
                a = if matches!(f, Moins(_)) { a.min(1.0 - c) } else { a.max(c) };
            }
            v.push((a * 255.0) as u8);
        }
    }
    v
}

#[derive(Resource)]
pub struct Icones(Handle<Image>);

impl Icones {
    pub fn image(&self, i: Icone, couleur: Color) -> ImageNode {
        let coin = Vec2::new((i as usize % COLONNES) as f32, (i as usize / COLONNES) as f32) * COTE as f32;
        ImageNode {
            color: couleur,
            image: self.0.clone(),
            rect: Some(Rect::from_corners(coin, coin + COTE as f32)),
            ..default()
        }
    }
}

impl FromWorld for Icones {
    fn from_world(world: &mut World) -> Self {
        let (l, h) = (COLONNES * COTE, Icone::TOUTES.len().div_ceil(COLONNES) * COTE);
        let mut octets = vec![255u8; l * h * 4];
        octets.iter_mut().skip(3).step_by(4).for_each(|a| *a = 0);
        for (n, i) in Icone::TOUTES.iter().enumerate() {
            let (cx, cy) = (n % COLONNES * COTE, n / COLONNES * COTE);
            for (k, a) in tracer(*i).into_iter().enumerate() {
                octets[((cy + k / COTE) * l + cx + k % COTE) * 4 + 3] = a;
            }
        }
        let taille = Extent3d { width: l as u32, height: h as u32, depth_or_array_layers: 1 };
        let image = Image::new(taille, TextureDimension::D2, octets, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
        Self(world.resource_mut::<Assets<Image>>().add(image))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_icone_est_lisible_et_unique() {
        let traces: Vec<Vec<u8>> = Icone::TOUTES.iter().map(|i| tracer(*i)).collect();
        for (n, a) in traces.iter().enumerate() {
            let nom = Icone::TOUTES[n];
            let plein = a.iter().map(|v| *v as f32 / 255.0).sum::<f32>() / a.len() as f32;
            // Ni vide, ni pâté.
            assert!((0.05..0.75).contains(&plein), "{nom:?} couvre {plein}");
            // Rien ne doit être coupé par le bord de sa case, ni baver sur la voisine.
            let bord = (0..COTE).any(|i| a[i] > 128 || a[(COTE - 1) * COTE + i] > 128 || a[i * COTE] > 128 || a[i * COTE + COTE - 1] > 128);
            assert!(!bord, "{nom:?} touche le bord");
            assert!(traces[..n].iter().all(|b| a != b), "{nom:?} est en double");
        }
    }

    /// Planche de contrôle : `ICONES_PLANCHE=/chemin/x.pgm cargo test planche`.
    #[test]
    fn planche() {
        let Ok(chemin) = std::env::var("ICONES_PLANCHE") else { return };
        let (l, h) = (COLONNES * COTE, Icone::TOUTES.len().div_ceil(COLONNES) * COTE);
        let mut v = vec![20u8; l * h];
        for (n, i) in Icone::TOUTES.iter().enumerate() {
            for (k, a) in tracer(*i).into_iter().enumerate() {
                v[(n / COLONNES * COTE + k / COTE) * l + n % COLONNES * COTE + k % COTE] = a.max(20);
            }
        }
        let mut sortie = format!("P5\n{l} {h}\n255\n").into_bytes();
        sortie.extend(v);
        std::fs::write(chemin, sortie).unwrap();
    }
}
