//! Règles pures : voie ferrée, vitesse, économie, géométrie. Sans ECS, donc testables.

use bevy::math::{Vec2, Vec3};
use std::collections::VecDeque;

/// Générateur xorshift : suffisant pour un jeu, sans dépendance.
#[derive(bevy::prelude::Resource, Clone)]
pub struct Hasard(u32);

impl Default for Hasard {
    fn default() -> Self {
        let graine = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.subsec_nanos() ^ d.as_secs() as u32);
        Self::graine(graine)
    }
}

impl Hasard {
    pub fn graine(g: u32) -> Self {
        Self(g | 1)
    }
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
    pub fn entre(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn signe(&mut self) -> f32 {
        if self.f() < 0.5 { -1.0 } else { 1.0 }
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
    /// Entier dans 0..n (n > 0).
    pub fn indice(&mut self, n: usize) -> usize {
        ((self.f() * n as f32) as usize).min(n - 1)
    }
    pub fn vecteur(&mut self) -> Vec3 {
        Vec3::new(self.entre(-1.0, 1.0), self.entre(-1.0, 1.0), self.entre(-1.0, 1.0))
    }
}

/// Pas d'échantillonnage de la voie, en mètres.
pub const PAS: f32 = 2.0;
/// Accélération latérale tolérée avant que le train ne souffre (m/s²).
const LATERALE: f32 = 1.5;

#[derive(Clone, Copy, Debug)]
pub struct PointVoie {
    pub p: Vec2,
    /// Cap en radians : la voie avance vers (cos, sin).
    pub cap: f32,
    pub courbure: f32,
}

/// Voie sans fin, prolongée devant le train et oubliée derrière lui.
#[derive(bevy::prelude::Resource)]
pub struct Voie {
    points: VecDeque<PointVoie>,
    /// Numéro absolu du premier point conservé.
    base: usize,
    courbure_visee: f32,
    reste: f32,
}

impl Default for Voie {
    fn default() -> Self {
        let mut points = VecDeque::new();
        points.push_back(PointVoie { p: Vec2::ZERO, cap: 0.0, courbure: 0.0 });
        // Longue ligne droite de départ.
        Self { points, base: 0, courbure_visee: 0.0, reste: 330.0 }
    }
}

impl Voie {
    pub fn debut(&self) -> f32 {
        self.base as f32 * PAS
    }
    pub fn fin(&self) -> f32 {
        (self.base + self.points.len() - 1) as f32 * PAS
    }
    pub fn prolonger(&mut self, jusqua: f32, h: &mut Hasard) {
        while self.fin() < jusqua {
            let d = self.points[self.points.len() - 1];
            if self.reste <= 0.0 {
                if self.courbure_visee == 0.0 {
                    let rayon = h.entre(75.0, 190.0);
                    let angle = h.entre(0.35, 1.25);
                    // Le cap reste tourné vers l'est : la voie ne se recoupe jamais.
                    let sens = if d.cap.abs() > 0.45 { -d.cap.signum() } else { h.signe() };
                    self.courbure_visee = sens / rayon;
                    self.reste = rayon * angle;
                } else {
                    self.courbure_visee = 0.0;
                    self.reste = h.entre(50.0, 190.0);
                }
            }
            let courbure = d.courbure + (self.courbure_visee - d.courbure).clamp(-0.0012, 0.0012);
            let mut cap = d.cap + courbure * PAS;
            if cap.abs() > 1.3 {
                cap = cap.clamp(-1.3, 1.3);
                self.reste = 0.0;
            }
            self.points.push_back(PointVoie { p: d.p + Vec2::from_angle(cap) * PAS, cap, courbure });
            self.reste -= PAS;
        }
    }
    /// Un point sur `n`, d'ouest en est.
    pub fn jalons(&self, n: usize) -> Vec<Vec2> {
        self.points.iter().step_by(n).map(|q| q.p).collect()
    }
    pub fn oublier(&mut self, avant: f32) {
        while self.debut() + PAS < avant && self.points.len() > 2 {
            self.points.pop_front();
            self.base += 1;
        }
    }
    pub fn en(&self, s: f32) -> PointVoie {
        let x = (s / PAS - self.base as f32).clamp(0.0, (self.points.len() - 1) as f32);
        let i = (x as usize).min(self.points.len().saturating_sub(2));
        let (a, b, k) = (self.points[i], self.points[(i + 1).min(self.points.len() - 1)], x - i as f32);
        PointVoie {
            p: a.p.lerp(b.p, k),
            cap: a.cap + (b.cap - a.cap) * k,
            courbure: a.courbure + (b.courbure - a.courbure) * k,
        }
    }
    pub fn distance(&self, p: Vec2) -> f32 {
        self.points.iter().step_by(2).map(|q| q.p.distance_squared(p)).fold(f32::MAX, f32::min).sqrt()
    }
    /// Prochaine portion plus lente que `vitesse` : (distance, limite).
    pub fn prochain_virage(&self, s: f32, vitesse: f32, portee: f32) -> Option<(f32, f32)> {
        let mut d = 0.0;
        while d < portee {
            let l = vitesse_limite(self.en(s + d).courbure);
            if l < vitesse {
                // Le plus serré des 60 m suivants donne la vraie limite.
                let min = (0..30)
                    .map(|i| vitesse_limite(self.en(s + d + i as f32 * PAS).courbure))
                    .fold(l, f32::min);
                return Some((d, min));
            }
            d += PAS * 2.0;
        }
        None
    }
}

pub fn vitesse_limite(courbure: f32) -> f32 {
    (LATERALE / courbure.abs().max(1e-4)).sqrt()
}

/// Dégâts par seconde sur tout le convoi quand un virage est pris trop vite.
pub fn degats_virage(vitesse: f32, courbure: f32) -> f32 {
    (vitesse - vitesse_limite(courbure)).max(0.0) * 3.0
}

/// Vitesse visée (m/s) par cran : arrêt, pas, croisière, rapide.
pub const CRANS: [f32; 4] = [0.0, 4.5, 10.0, 17.0];
pub const NOMS_CRANS: [&str; 4] = ["Arrêt", "Au pas", "Croisière", "Rapide"];

/// Charbon brûlé par seconde, plus lourd avec le nombre de wagons.
pub fn consommation(cran: usize, wagons: usize) -> f32 {
    [0.0, 0.08, 0.2, 0.5][cran.min(3)] * (0.7 + 0.06 * wagons as f32)
}

/// Danger croissant avec les kilomètres : 1 au départ, sans plafond.
pub fn menace(distance: f32) -> f32 {
    1.0 + distance / 2500.0
}

/// Rectangle orienté au sol : bâtiment ou wagon.
#[derive(Clone, Copy, Debug)]
pub struct Emprise {
    pub centre: Vec2,
    pub demi: Vec2,
    pub cap: f32,
}

impl Emprise {
    pub fn local(&self, p: Vec2) -> Vec2 {
        Vec2::from_angle(-self.cap).rotate(p - self.centre)
    }
    pub fn distance(&self, p: Vec2) -> f32 {
        (self.local(p).abs() - self.demi).max(Vec2::ZERO).length()
    }
    pub fn plus_proche(&self, p: Vec2) -> Vec2 {
        let l = self.local(p).clamp(-self.demi, self.demi);
        self.centre + Vec2::from_angle(self.cap).rotate(l)
    }
    /// Repousse un disque hors du rectangle.
    pub fn repousser(&self, p: Vec2, rayon: f32) -> Option<Vec2> {
        let l = self.local(p);
        let d = self.demi + rayon - l.abs();
        if d.x <= 0.0 || d.y <= 0.0 {
            return None;
        }
        let signe = |v: f32| if v < 0.0 { -1.0 } else { 1.0 };
        let l = if d.x < d.y {
            Vec2::new(signe(l.x) * (self.demi.x + rayon), l.y)
        } else {
            Vec2::new(l.x, signe(l.y) * (self.demi.y + rayon))
        };
        Some(self.centre + Vec2::from_angle(self.cap).rotate(l))
    }
    /// Le segment a→b traverse-t-il le rectangle ?
    pub fn coupe(&self, a: Vec2, b: Vec2) -> bool {
        let (a, b) = (self.local(a), self.local(b));
        let d = b - a;
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        for i in 0..2 {
            if d[i].abs() < 1e-6 {
                if a[i].abs() > self.demi[i] {
                    return false;
                }
            } else {
                let (u, v) = ((-self.demi[i] - a[i]) / d[i], (self.demi[i] - a[i]) / d[i]);
                t0 = t0.max(u.min(v));
                t1 = t1.min(u.max(v));
            }
        }
        t0 <= t1
    }
}

/// Fait le tour d'un train, obstacle plein du premier au dernier wagon.
/// Rend le prochain point de passage, ou `None` si le chemin est déjà libre.
pub fn contourner_train(wagons: &[Emprise], p: Vec2, but: Vec2, rayon: f32) -> Option<Vec2> {
    let joint = Vec2::new(0.8, 0.0);
    if !wagons.iter().any(|w| Emprise { demi: w.demi + joint, ..*w }.coupe(p, but)) {
        return None;
    }
    let proche = |q: Vec2| (0..wagons.len()).min_by(|a, b| wagons[*a].distance(q).total_cmp(&wagons[*b].distance(q)));
    let (i, j) = (proche(p)?, proche(but)?);
    let cote = |k: usize, q: Vec2| if wagons[k].local(q).y < 0.0 { -1.0 } else { 1.0 };
    let (ici, la) = (cote(i, p), cote(j, but));
    let bout = wagons.len() - 1;
    let point = |k: usize, x: f32, c: f32| {
        let w = &wagons[k];
        w.centre + Vec2::from_angle(w.cap).rotate(Vec2::new(x, c * (w.demi.y + rayon + 1.0)))
    };
    // Déjà devant la tête ou derrière la queue : gagner le coin du bon côté avant de longer.
    for (k, sens) in [(0, 1.0), (bout, -1.0)] {
        let (l, demi) = (wagons[k].local(p), wagons[k].demi);
        if i == k && l.x * sens > demi.x && l.y.abs() < demi.y + rayon {
            return Some(point(k, (demi.x + rayon + 1.2) * sens, la));
        }
    }
    let vers_tete = if ici == la { j < i } else { i + j <= (bout - i) + (bout - j) };
    let (extremite, sens) = if vers_tete { (0, 1.0) } else { (bout, -1.0) };
    if i != extremite {
        return Some(point(if vers_tete { i - 1 } else { i + 1 }, 0.0, ici));
    }
    let x = wagons[i].demi.x + rayon + 1.2;
    let passe = wagons[i].local(p).x * sens > x - 0.8;
    Some(point(i, x * sens, if passe { la } else { ici }))
}

/// Le segment a→b touche-t-il la sphère ? Renvoie la fraction parcourue au plus près.
pub fn segment_touche(a: Vec3, b: Vec3, centre: Vec3, rayon: f32) -> Option<f32> {
    let ab = b - a;
    let l2 = ab.length_squared();
    let t = if l2 < 1e-6 { 0.0 } else { ((centre - a).dot(ab) / l2).clamp(0.0, 1.0) };
    ((a + ab * t).distance_squared(centre) <= rayon * rayon).then_some(t)
}

/// Point à viser pour toucher une cible mobile.
pub fn anticiper(origine: Vec3, cible: Vec3, vitesse_cible: Vec3, v_projectile: f32) -> Vec3 {
    let mut point = cible;
    for _ in 0..3 {
        point = cible + vitesse_cible * (origine.distance(point) / v_projectile);
    }
    point
}

/// Places d'une formation en carré, tournée vers `cap`, centrée sur l'origine.
pub fn formation(n: usize, espace: f32, cap: f32) -> Vec<Vec2> {
    let cote = (n as f32).sqrt().ceil().max(1.0) as usize;
    let rangs = n.div_ceil(cote);
    (0..n)
        .map(|i| {
            let x = (rangs as f32 - 1.0) / 2.0 - (i / cote) as f32;
            let y = (i % cote) as f32 - (cote as f32 - 1.0) / 2.0;
            Vec2::from_angle(cap).rotate(Vec2::new(x, y) * espace)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voie(graine: u32, longueur: f32) -> Voie {
        let mut v = Voie::default();
        v.prolonger(longueur, &mut Hasard::graine(graine));
        v
    }

    #[test]
    fn la_voie_tourne_mais_avance_toujours() {
        for g in [3, 77, 1234, 98765] {
            let v = voie(g, 20_000.0);
            let caps: Vec<f32> = (0..2000).map(|i| v.en(i as f32 * 10.0).cap).collect();
            assert!(caps.iter().any(|c| *c > 0.4) && caps.iter().any(|c| *c < -0.4), "pas de virage");
            assert!(caps.iter().all(|c| c.abs() < 1.35));
            assert!((1..2000).all(|i| v.en(i as f32 * 10.0).p.x > v.en((i - 1) as f32 * 10.0).p.x));
        }
    }

    #[test]
    fn oublier_ne_deplace_pas_la_voie() {
        let mut v = voie(5, 3000.0);
        let avant = v.en(2001.0).p;
        v.oublier(1500.0);
        assert!(v.debut() >= 1490.0);
        assert!(v.en(2001.0).p.distance(avant) < 1e-3);
    }

    #[test]
    fn les_virages_imposent_de_ralentir() {
        let v = voie(9, 20_000.0);
        assert!(v.prochain_virage(0.0, CRANS[3], 15_000.0).is_some());
        assert!(v.prochain_virage(0.0, CRANS[1], 15_000.0).is_none(), "au pas, tout passe");
        assert_eq!(degats_virage(CRANS[3], 0.0), 0.0);
        assert!(degats_virage(CRANS[3], 1.0 / 80.0) > 0.0);
    }

    #[test]
    fn rectangle_oriente() {
        let r = Emprise { centre: Vec2::new(10.0, 0.0), demi: Vec2::new(4.0, 1.0), cap: std::f32::consts::FRAC_PI_2 };
        assert!(r.coupe(Vec2::ZERO, Vec2::new(20.0, 0.0)));
        assert!(r.coupe(Vec2::new(0.0, 3.0), Vec2::new(20.0, 3.0)));
        assert!(!r.coupe(Vec2::new(0.0, 5.0), Vec2::new(20.0, 5.0)));
        let p = r.repousser(Vec2::new(10.5, 0.0), 0.5).unwrap();
        assert!((r.distance(p) - 0.5).abs() < 1e-3);
        assert!(r.repousser(Vec2::new(20.0, 0.0), 0.5).is_none());
    }

    #[test]
    fn on_fait_le_tour_du_train_sans_le_traverser() {
        let wagons: Vec<Emprise> = (0..7)
            .map(|i| Emprise { centre: Vec2::new(-13.2 * i as f32, 0.0), demi: Vec2::new(6.0, 1.65), cap: 0.0 })
            .collect();
        for (depart, but) in [(Vec2::new(-20.0, 8.0), Vec2::new(-25.0, -8.0)), (Vec2::new(-70.0, -5.0), Vec2::new(-60.0, 9.0)), (Vec2::new(-2.0, 4.0), Vec2::new(-75.0, -4.0)), (Vec2::new(9.0, 0.2), Vec2::new(-50.0, -6.0)), (Vec2::new(-90.0, 0.0), Vec2::new(-20.0, 5.0))] {
            let mut p = depart;
            let mut pas = 0;
            while p.distance(but) > 0.6 {
                let vers = contourner_train(&wagons, p, but, 0.8).unwrap_or(but);
                let q = p + (vers - p).normalize_or_zero() * 0.3;
                assert!(wagons.iter().all(|w| w.distance(q) > 0.0), "traverse le train en {q}");
                p = q;
                pas += 1;
                assert!(pas < 1200, "ne trouve pas le chemin depuis {depart}");
            }
        }
    }

    #[test]
    fn formation_sans_superposition() {
        let f = formation(11, 2.0, 0.7);
        assert_eq!(f.len(), 11);
        for i in 0..11 {
            for j in 0..i {
                assert!(f[i].distance(f[j]) > 1.9);
            }
        }
    }

    #[test]
    fn le_tir_anticipe_touche_la_cible() {
        let (cible, v) = (Vec3::new(20.0, 0.0, 10.0), Vec3::new(-8.0, 0.0, 0.0));
        let p = anticiper(Vec3::ZERO, cible, v, 80.0);
        assert!((cible + v * (p.length() / 80.0)).distance(p) < 0.1);
        assert!(segment_touche(Vec3::ZERO, p, p, 0.5).is_some());
    }
}
