//! Zombies, hyènes et pillards : dormeurs des ruines, vagues et raids motorisés.

use crate::{biomes::Climat, combat::*, kit::*, modeles::*, monde::*, particules::particule, partie::*, regles::*, sons::*, tempete::*, train::*, unites::*};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Espece {
    Zombie,
    Hyene,
    Pillard,
    Moto,
    Technical,
    Camion,
}

pub struct Fiche {
    pub pv: f32,
    pub vmax: f32,
    pub rayon: f32,
    pub hauteur: f32,
    pub butin: f32,
}

impl Espece {
    pub const TOUTES: [Self; 6] =
        [Self::Zombie, Self::Hyene, Self::Pillard, Self::Moto, Self::Technical, Self::Camion];
    pub fn fiche(self) -> Fiche {
        let f = |pv, vmax, rayon, hauteur, butin| Fiche { pv, vmax, rayon, hauteur, butin };
        match self {
            Self::Zombie => f(42.0, 3.4, 0.9, 1.2, 0.0),
            Self::Hyene => f(38.0, 12.5, 0.9, 0.8, 0.0),
            Self::Pillard => f(55.0, 4.6, 0.8, 1.2, 1.5),
            Self::Moto => f(70.0, 19.0, 1.2, 1.2, 5.0),
            Self::Technical => f(260.0, 16.0, 2.0, 1.4, 14.0),
            Self::Camion => f(1300.0, 13.0, 3.2, 2.2, 70.0),
        }
    }
    pub fn machine(self) -> bool {
        matches!(self, Self::Moto | Self::Technical | Self::Camion)
    }
    /// Arme à distance ; `None` pour ceux qui mordent.
    fn arme(self) -> Option<Arme> {
        let a = |degats, delai, portee, dispersion, vitesse, souffle, son| {
            Some(Arme { degats, delai, portee, dispersion, vitesse, plombs: 1, souffle, cout: 0.0, son })
        };
        match self {
            Self::Zombie | Self::Hyene => None,
            Self::Pillard => a(6.0, 0.7, 42.0, 0.055, 75.0, 0.0, Son::Tir),
            Self::Moto => a(5.0, 0.55, 36.0, 0.07, 75.0, 0.0, Son::Tir),
            Self::Technical => a(8.0, 0.24, 50.0, 0.055, 80.0, 0.0, Son::Tir),
            Self::Camion => a(75.0, 3.6, 70.0, 0.03, 48.0, 4.5, Son::TirLourd),
        }
    }
}

#[derive(Component)]
pub struct Ennemi {
    pub espece: Espece,
    pub pv: f32,
    pv_max: f32,
    pub vel: Vec2,
    pub dormant: bool,
    recharge: f32,
    allure: f32,
    /// Sens de rotation autour de la cible, pour les véhicules.
    sens: f32,
}

pub fn creer(
    commands: &mut Commands,
    mats: &Matieres,
    modeles: &Modeles,
    h: &mut Hasard,
    espece: Espece,
    p: Vec2,
    menace: f32,
    dormant: bool,
) {
    let f = espece.fiche();
    let pv = f.pv * (0.85 + 0.15 * menace);
    commands.spawn((
        EntiteDePartie,
        Ennemi {
            espece,
            pv,
            pv_max: pv,
            vel: Vec2::ZERO,
            dormant,
            recharge: h.entre(0.3, 1.5),
            allure: f.vmax * h.entre(0.8, 1.2),
            sens: h.signe(),
        },
        modeles.get(Cle::Ennemi(espece)),
        MeshMaterial3d(mats.peint.clone()),
        Transform::from_translation(sol(p)).with_rotation(cap(h.entre(0.0, 6.3))),
    ));
}

#[derive(Resource)]
pub struct Directeur {
    delai: f32,
    vagues: u32,
}

impl Default for Directeur {
    fn default() -> Self {
        Self { delai: 28.0, vagues: 0 }
    }
}

pub const POPULATION_MAX: usize = 150;

/// Lance les attaques. À l'arrêt, le bruit attire davantage de monde.
pub fn diriger(
    mut commands: Commands,
    time: Res<Time>,
    mats: Res<Matieres>,
    modeles: Res<Modeles>,
    convoi: Res<Convoi>,
    partie: Res<crate::partie::Partie>,
    voie: Res<Voie>,
    tempete: Res<Tempete>,
    climat: Res<Climat>,
    obstacles: Res<Obstacles>,
    mut d: ResMut<Directeur>,
    mut h: ResMut<Hasard>,
    mut annonce: ResMut<Annonce>,
    mut sons: ResMut<Sons>,
    ennemis: Query<&Ennemi>,
) {
    d.delai -= time.delta_secs() * if convoi.vitesse < 1.0 { 1.35 } else { 1.0 };
    if d.delai > 0.0 {
        return;
    }
    if ennemis.iter().filter(|e| !e.dormant).count() > POPULATION_MAX {
        d.delai = 6.0;
        return;
    }
    let danger = menace(partie.distance(convoi.s));
    d.vagues += 1;
    d.delai = h.entre(26.0, 42.0) / danger.powf(0.35);
    let q = voie.en(convoi.s + convoi.vitesse * 9.0);
    let (avant, cote) = (Vec2::from_angle(q.cap), h.signe());
    let flanc = avant.perp() * cote;
    let ou = if cote > 0.0 { "au sud" } else { "au nord" };
    let n = |base: f32| (base * danger.powf(0.8)) as usize;
    let mut vague = |espece: Espece, nombre: usize, centre: Vec2, etendue: f32, h: &mut Hasard| {
        for _ in 0..nombre {
            let p = centre + Vec2::new(h.entre(-1.0, 1.0), h.entre(-1.0, 1.0)) * etendue;
            let p = obstacles.degager(p, 2.0);
            creer(&mut commands, &mats, &modeles, h, espece, p, danger, false);
        }
    };
    if d.vagues.is_multiple_of(7) {
        annonce.alerter(format!("Camion de guerre {ou} !"));
        vague(Espece::Camion, 1 + (danger / 4.0) as usize, q.p + flanc * 150.0, 14.0, &mut h);
        vague(Espece::Moto, n(2.0), q.p + flanc * 140.0, 16.0, &mut h);
    } else {
        // Chaque biome a ses assaillants ; dans la tempête, seules les bêtes et les morts attaquent.
        let mut poids = climat.fiche().vagues;
        if tempete.etat == Etat::Active {
            poids = [poids[0].max(1), poids[1], 0, 0];
        }
        let mut tirage = h.indice(poids.iter().sum());
        let genre = poids.iter().position(|p| {
            let trouve = tirage < *p;
            tirage = tirage.saturating_sub(*p);
            trouve
        });
        match genre.unwrap_or(0) {
            0 => {
                annonce.dire(format!("Horde de zombies {ou}"));
                vague(Espece::Zombie, n(9.0).min(60), q.p + flanc * 75.0 + avant * 25.0, 20.0, &mut h);
            }
            1 => {
                annonce.dire(format!("Meute de hyènes {ou}"));
                vague(Espece::Hyene, n(5.0).min(30), q.p + flanc * 130.0, 12.0, &mut h);
            }
            2 => {
                annonce.alerter(format!("Raid de pillards {ou}"));
                vague(Espece::Moto, n(3.0).min(16), q.p + flanc * 145.0 - avant * 40.0, 16.0, &mut h);
                vague(Espece::Technical, n(0.8).min(8), q.p + flanc * 155.0 - avant * 40.0, 14.0, &mut h);
            }
            _ => {
                annonce.alerter(format!("Embuscade {ou}, plus loin sur la voie"));
                let e = voie.en(convoi.s + 130.0 + convoi.vitesse * 6.0);
                vague(Espece::Pillard, n(4.0).min(22), e.p + flanc * 32.0, 11.0, &mut h);
            }
        }
    }
    sons.jouer(Son::Alerte);
}

pub fn agir(
    mut commands: Commands,
    time: Res<Time>,
    mats: Res<Matieres>,
    convoi: Res<Convoi>,
    obstacles: Res<Obstacles>,
    mut h: ResMut<Hasard>,
    mut sons: ResMut<Sons>,
    mut ennemis: Query<(Entity, &mut Transform, &mut Ennemi)>,
    mut unites: Query<(Entity, &Transform, &mut Unite), Without<Ennemi>>,
    mut wagons: Query<&mut Wagon>,
) {
    let dt = time.delta_secs();
    let exposes: Vec<(Entity, Vec3, bool, Vec2)> = unites
        .iter()
        .filter(|(_, _, u)| u.expose())
        .map(|(e, t, u)| (e, t.translation, u.lieu == Lieu::Sol, u.vel))
        .collect();
    let mut places: Vec<(Vec2, f32)> = Vec::with_capacity(ennemis.iter().len());

    for (e, mut t, mut n) in &mut ennemis {
        let f = n.espece.fiche();
        let p = plan(t.translation);
        n.recharge -= dt;

        // Proie : l'unité au sol la plus proche, sinon le wagon le plus proche.
        let unite = exposes
            .iter()
            .filter(|u| u.2)
            .map(|u| (plan(u.1).distance(p), u))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let wagon = convoi.proie(p);
        let d_unite = unite.map_or(f32::MAX, |u| u.0);
        let d_wagon = wagon.map_or(f32::MAX, |w| w.1);
        let au_sol = d_unite * 0.8 < d_wagon;
        let distance = if au_sol { d_unite } else { d_wagon };
        if n.dormant {
            if distance < 46.0 || n.pv < n.pv_max {
                n.dormant = false;
            } else {
                places.push((p, f.rayon));
                continue;
            }
        }
        if distance > 330.0 {
            commands.entity(e).despawn();
            continue;
        }
        let (proie, vel_proie) = match (au_sol, unite, wagon) {
            (true, Some((_, u)), _) => (plan(u.1), u.3),
            (_, _, Some((w, _))) => (w.rect.plus_proche(p), convoi.vel(w)),
            _ => continue,
        };
        let vers = (proie - p).normalize_or(Vec2::X);
        let vue = obstacles.vue_libre(p, proie);
        let mut regard = n.vel;
        // Une proie de l'autre côté du train : il faut en faire le tour.
        let detour = if au_sol { convoi.contourner(p, proie, f.rayon) } else { None };

        let voulu = match n.espece.arme() {
            None => {
                let portee = if au_sol { 1.7 } else { 1.2 };
                if distance < portee && detour.is_none() {
                    regard = vers;
                    if n.recharge <= 0.0 {
                        n.recharge = 1.0;
                        let degats = if n.espece == Espece::Hyene { 11.0 } else { 9.0 };
                        // Une hyène bondit sur ceux qui se tiennent sur les toits.
                        let victime = if au_sol {
                            unite.map(|u| u.1.0)
                        } else if n.espece == Espece::Hyene {
                            exposes.iter().find(|u| plan(u.1).distance(p) < 4.0).map(|u| u.0)
                        } else {
                            None
                        };
                        if let Some((_, ut, mut u)) = victime.and_then(|v| unites.get_mut(v).ok()) {
                            u.pv -= degats * u.protection(&convoi);
                            if n.espece == Espece::Zombie && u.infection == 0.0 && h.chance(0.12) {
                                u.infection = 0.01;
                            }
                            gerbe(&mut commands, &mats, &mut h, &mats.sang, ut.translation + Vec3::Y, 3, 2.5);
                            sons.jouer(Son::Blessure);
                        } else if let Some(mut w) = wagon.and_then(|w| wagons.get_mut(w.0.entite).ok()) {
                            w.pv -= degats;
                            sons.jouer(Son::Impact);
                        }
                    }
                    vel_proie
                } else {
                    let but = detour.unwrap_or(proie + vel_proie * (distance / n.allure).min(2.0));
                    let but = obstacles.contourner(p, but, f.rayon);
                    (but - p).normalize_or_zero() * n.allure
                }
            }
            Some(arme) => {
                let bonne = distance < arme.portee * 0.85 && vue;
                if bonne {
                    regard = vers;
                }
                if n.recharge <= 0.0 && distance < arme.portee && vue {
                    n.recharge = arme.delai * h.entre(0.8, 1.3);
                    // Contre le train : tantôt la tôle, tantôt un défenseur visible.
                    let homme = exposes
                        .iter()
                        .filter(|u| plan(u.1).distance(proie) < 9.0)
                        .nth(h.indice(4));
                    let (cible, v) = match homme {
                        Some(u) if au_sol || h.chance(0.55) => (u.1 + Vec3::Y, u.3),
                        _ if au_sol => (sol(proie) + Vec3::Y, vel_proie),
                        _ => (sol(proie) + Vec3::Y * 2.4, vel_proie),
                    };
                    let o = t.translation + Vec3::Y * (f.hauteur + 0.5);
                    let point = anticiper(o, cible, a_plat(v), arme.vitesse);
                    tirer(&mut commands, &mats, &mut h, o, point, &arme, false);
                    sons.jouer(arme.son);
                }
                if n.espece.machine() {
                    // Tourne autour de sa proie en suivant sa marche.
                    let angle = (p - proie).to_angle() + n.sens * 0.45;
                    let but = proie + vel_proie + Vec2::from_angle(angle) * arme.portee * 0.6;
                    let but = obstacles.contourner(p, but, f.rayon);
                    ((but - p) * 0.8 + vel_proie).clamp_length_max(n.allure)
                } else if bonne {
                    Vec2::ZERO
                } else {
                    let but = obstacles.contourner(p, detour.unwrap_or(proie), f.rayon);
                    (but - p).normalize_or_zero() * n.allure
                }
            }
        };
        let souplesse = if n.espece.machine() { 1.6 } else { 7.0 };
        let vel = n.vel.lerp(voulu, (dt * souplesse).min(1.0));
        n.vel = vel;
        let mut q = obstacles.degager(p + vel * dt, f.rayon * 0.8);

        // Happé par la locomotive lancée
        if let Some(loco) = convoi.wagons.first().filter(|_| convoi.vitesse > 3.0) {
            let l = loco.rect.local(q);
            if l.x > DEMI.x - 1.5 && l.x < DEMI.x + 1.5 && l.y.abs() < DEMI.y + f.rayon * 0.5 {
                n.pv -= convoi.vitesse * 30.0 * dt * 12.0;
                if n.pv <= 0.0 {
                    sons.jouer(Son::Impact);
                }
            }
        }
        q = convoi.bloquer(q, f.rayon * 0.6);
        // Écartement mutuel, pour que les hordes ne s'empilent pas.
        for (autre, r) in places.iter().rev().take(60) {
            let ecart = q - *autre;
            let mini = (r + f.rayon) * 0.8;
            if ecart.length_squared() < mini * mini {
                q += ecart.normalize_or(Vec2::Y) * (mini - ecart.length()) * 0.4;
            }
        }
        places.push((q, f.rayon));

        let regard = if n.espece.machine() { n.vel } else { regard };
        if regard.length_squared() > 0.1 {
            let vise = if n.espece.machine() { cap_pente(q, regard.to_angle()) } else { cap(regard.to_angle()) };
            t.rotation = t.rotation.slerp(vise, (dt * 8.0).min(1.0));
        }
        let pas = if n.espece.machine() { 0.0 } else { (time.elapsed_secs() * 9.0 + p.x).sin().abs() * n.vel.length() * 0.03 };
        t.translation = sol(q) + Vec3::Y * pas;
        if n.espece.machine() && n.vel.length() > 5.0 && h.chance(dt * 7.0) {
            particule(&mut commands, &mats, &mats.poussiere, sol(q) + Vec3::Y * 0.4, Vec3::Y, 1.0, 1.3, true);
        }
    }
}

pub fn ramasser_morts(
    mut commands: Commands,
    mats: Res<Matieres>,
    mut partie: ResMut<Partie>,
    mut h: ResMut<Hasard>,
    mut sons: ResMut<Sons>,
    ennemis: Query<(Entity, &Transform, &Ennemi, &Mesh3d)>,
) {
    for (e, t, n, mesh) in &ennemis {
        if n.pv > 0.0 {
            continue;
        }
        commands.entity(e).despawn();
        partie.elimines += 1;
        let f = n.espece.fiche();
        let centre = t.translation + Vec3::Y * f.hauteur;
        if f.butin > 0.0 {
            partie.ranger(Denree::Ferraille, f.butin);
            partie.ranger(Denree::Munitions, f.butin * 0.5);
        }
        if n.espece.machine() {
            explosion(&mut commands, &mats, &mut h, centre, if n.espece == Espece::Camion { 4.0 } else { 1.6 });
            sons.jouer(Son::Explosion);
        } else {
            gerbe(&mut commands, &mats, &mut h, &mats.sang, centre, 5, 3.5);
            tache(&mut commands, &mats, &mut h, &mats.sang, t.translation, 1.7, 40.0);
            sons.jouer(Son::Mort);
        }
        // Le corps ou la carcasse reste un moment sur place.
        let (pose, matiere) = if n.espece.machine() {
            (Transform::from_translation(t.translation).with_rotation(t.rotation), mats.brulure.clone())
        } else {
            let couche = t.rotation * Quat::from_rotation_z(1.5) * Quat::from_rotation_y(h.entre(-0.5, 0.5));
            (Transform::from_translation(sol(plan(t.translation)) + Vec3::Y * 0.35).with_rotation(couche), mats.peint.clone())
        };
        commands.spawn((EntiteDePartie, Trace(35.0), mesh.clone(), MeshMaterial3d(matiere), pose));
    }
}

impl Ennemi {
    pub fn part(&self) -> f32 {
        self.pv / self.pv_max
    }
    pub fn entame(&self) -> bool {
        self.pv < self.pv_max
    }
}
