//! Relief du terrain : collines tirées au hasard, adoucies le long de la voie et sous les ruines.
//!
//! L'altitude est demandée partout (pose des objets, déplacements, tirs) : elle vit dans une
//! variable globale en lecture partagée plutôt que dans une ressource à passer à chaque fonction.

use bevy::prelude::*;
use std::sync::RwLock;

#[derive(Default)]
struct Terrain {
    graine: u32,
    /// Points de la voie, d'ouest en est.
    voie: Vec<Vec2>,
    /// Terrains aplanis : centre, rayon.
    plats: Vec<(Vec2, f32)>,
    /// Rudesse des collines, par tranche de `pas` mètres vers l'est.
    rudesse: Vec<f32>,
    pas: f32,
}

static TERRAIN: RwLock<Terrain> =
    RwLock::new(Terrain { graine: 1, voie: vec![], plats: vec![], rudesse: vec![], pas: 1.0 });

fn ecrire(f: impl FnOnce(&mut Terrain)) {
    f(&mut TERRAIN.write().unwrap_or_else(|e| e.into_inner()));
}

/// Nouvelle carte : tout repart d'une autre graine.
pub fn nouvelle_carte(graine: u32, rudesse: Vec<f32>, pas: f32) {
    ecrire(|t| *t = Terrain { graine, voie: vec![], plats: vec![], rudesse, pas });
}
pub fn tracer_voie(points: Vec<Vec2>) {
    ecrire(|t| t.voie = points);
}
pub fn aplanir(centre: Vec2, rayon: f32) {
    ecrire(|t| t.plats.push((centre, rayon)));
}
pub fn oublier_avant(x: f32) {
    ecrire(|t| t.plats.retain(|p| p.0.x > x));
}

fn alea(graine: u32, x: i32, y: i32) -> f32 {
    let mut n = graine ^ (x as u32).wrapping_mul(0x9e37_79b9) ^ (y as u32).wrapping_mul(0x85eb_ca6b);
    n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    n = (n ^ (n >> 12)).wrapping_mul(0x297a_2d39);
    ((n ^ (n >> 15)) >> 8) as f32 / (1 << 24) as f32
}

/// Bruit lissé, entre 0 et 1.
fn bruit(graine: u32, p: Vec2) -> f32 {
    let i = p.floor();
    let f = p - i;
    let k = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let (x, y) = (i.x as i32, i.y as i32);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    l(
        l(alea(graine, x, y), alea(graine, x + 1, y), k.x),
        l(alea(graine, x, y + 1), alea(graine, x + 1, y + 1), k.x),
        k.y,
    )
}

fn doux(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Terrain {
    /// Grandes ondulations suivies par la voie.
    fn fond(&self, p: Vec2) -> f32 {
        (bruit(self.graine, p / 330.0) - 0.5) * 24.0
    }
    /// Collines et ravines, hors des couloirs aplanis.
    fn collines(&self, p: Vec2) -> f32 {
        let g = self.graine;
        let masse = bruit(g ^ 77, p / 230.0);
        let bosses = bruit(g ^ 11, p / 70.0) * 0.76 + bruit(g ^ 23, p / 30.0) * 0.24;
        let h = (bosses - 0.36) * (20.0 + 46.0 * masse);
        // Par endroits, le haut des collines est arasé en plateau à falaises.
        let table = doux(0.52, 0.66, bruit(g ^ 41, p / 190.0));
        h + (h.min(7.0 + (h - 7.0).max(0.0) * 0.12) - h) * table
    }
    fn rudesse(&self, x: f32) -> f32 {
        if self.rudesse.is_empty() {
            return 1.0;
        }
        let n = (x / self.pas).round();
        let en = |i: f32| self.rudesse[i.max(0.0) as usize % self.rudesse.len()];
        let t = doux(-60.0, 60.0, x - n * self.pas);
        en(n - 1.0) * (1.0 - t) + en(n) * t
    }
    fn altitude(&self, p: Vec2) -> f32 {
        const PORTEE: f32 = 52.0;
        let i = self.voie.partition_point(|q| q.x < p.x - PORTEE);
        let mut d2 = PORTEE * PORTEE;
        for q in self.voie[i..].iter().take_while(|q| q.x < p.x + PORTEE) {
            d2 = d2.min(q.distance_squared(p));
        }
        let mut part = doux(8.0, PORTEE - 3.0, d2.sqrt());
        for (c, r) in &self.plats {
            if (c.x - p.x).abs() < r * 1.5 {
                part *= doux(*r, r * 1.5, c.distance(p));
            }
        }
        let fond = self.fond(p);
        if part <= 0.0 { fond } else { fond + self.collines(p) * part * self.rudesse(p.x) }
    }
}

fn lire<T>(f: impl FnOnce(&Terrain) -> T) -> T {
    f(&TERRAIN.read().unwrap_or_else(|e| e.into_inner()))
}

pub fn altitude(p: Vec2) -> f32 {
    lire(|t| t.altitude(p))
}

/// Normale du terrain.
pub fn normale(p: Vec2) -> Vec3 {
    lire(|t| {
        const D: f32 = 1.2;
        let g = |a: Vec2| t.altitude(p + a) - t.altitude(p - a);
        Vec3::new(-g(Vec2::X * D), 2.0 * D, -g(Vec2::Y * D)).normalize()
    })
}

/// Une crête sépare-t-elle deux points situés à hauteur d'homme ?
pub fn crete(a: Vec2, b: Vec2) -> bool {
    const OEIL: f32 = 1.5;
    let n = (a.distance(b) / 8.0) as i32;
    lire(|t| {
        let (ya, yb) = (t.altitude(a) + OEIL, t.altitude(b) + OEIL);
        (1..n).any(|i| {
            let k = i as f32 / n as f32;
            t.altitude(a.lerp(b, k)) > ya + (yb - ya) * k
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn terrain(graine: u32) -> Terrain {
        let voie = (0..200).map(|i| Vec2::new(i as f32 * 8.0, (i as f32 * 0.05).sin() * 60.0)).collect();
        Terrain { graine, voie, plats: vec![(Vec2::new(600.0, 200.0), 100.0)], rudesse: vec![1.0], pas: 1300.0 }
    }

    #[test]
    fn la_voie_reste_praticable_et_les_collines_existent() {
        for g in [3, 99, 4242] {
            let t = terrain(g);
            let pente = t.voie.windows(2).map(|w| (t.altitude(w[0]) - t.altitude(w[1])).abs() / w[0].distance(w[1]));
            assert!(pente.fold(0.0, f32::max) < 0.16);
            let hauts = (0..400).map(|i| {
                let p = Vec2::new((i % 20) as f32 * 70.0, 160.0 + (i / 20) as f32 * 40.0);
                t.altitude(p) - t.fond(p)
            });
            assert!(hauts.fold(0.0, f32::max) > 7.0);
        }
    }

    #[test]
    fn le_terrain_est_continu_et_plat_sous_les_villes() {
        let t = terrain(7);
        for i in 0..4000 {
            let p = Vec2::new(i as f32 * 0.4, 130.0);
            assert!((t.altitude(p) - t.altitude(p + Vec2::X * 0.4)).abs() < 0.8);
        }
        let c = Vec2::new(620.0, 190.0);
        assert_eq!(t.altitude(c), t.fond(c));
    }
}
