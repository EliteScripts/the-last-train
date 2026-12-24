//! Armes, projectiles, explosions, particules et traces au sol.

use crate::{ennemis::*, kit::*, monde::*, particules::particule, partie::*, regles::*, relief::altitude, sons::*, train::*, unites::*};
use bevy::{light::NotShadowCaster, prelude::*};

#[derive(Clone, Copy)]
pub struct Arme {
    pub degats: f32,
    /// Secondes entre deux tirs.
    pub delai: f32,
    pub portee: f32,
    pub dispersion: f32,
    pub vitesse: f32,
    pub plombs: u32,
    /// Rayon d'explosion (0 = balle simple).
    pub souffle: f32,
    /// Munitions consommées par tir.
    pub cout: f32,
    pub son: Son,
}

#[derive(Component)]
pub struct Projectile {
    vel: Vec3,
    degats: f32,
    souffle: f32,
    ami: bool,
    vie: f32,
}

/// Lumière brève d'une explosion.
#[derive(Component)]
pub struct Eclat(f32);

/// Cratère, tache ou cadavre : disparaît après un moment.
#[derive(Component)]
pub struct Trace(pub f32);

/// Ennemis vivants, relevés une fois par image pour toutes les visées.
#[derive(Resource, Default)]
pub struct Cibles(pub Vec<Cible>);

#[derive(Clone, Copy)]
pub struct Cible {
    pub entite: Entity,
    pub centre: Vec3,
    pub vel: Vec3,
    pub rayon: f32,
}

impl Cibles {
    /// Ennemi le plus proche à portée et en vue.
    pub fn meilleure(&self, o: Vec3, portee: f32, obstacles: &Obstacles) -> Option<&Cible> {
        let mut proches: Vec<_> = self
            .0
            .iter()
            .map(|c| (plan(c.centre).distance_squared(plan(o)), c))
            .filter(|(d, _)| *d < portee * portee)
            .collect();
        proches.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        // Six candidats suffisent : inutile de tester la vue sur toute une horde.
        proches.into_iter().take(6).map(|p| p.1).find(|c| obstacles.vue_libre(plan(o), plan(c.centre)))
    }
}

pub fn relever_cibles(mut cibles: ResMut<Cibles>, ennemis: Query<(Entity, &Transform, &Ennemi)>) {
    cibles.0.clear();
    cibles.0.extend(ennemis.iter().filter(|e| e.2.pv > 0.0).map(|(entite, t, n)| {
        let f = n.espece.fiche();
        Cible { entite, centre: t.translation + Vec3::Y * f.hauteur, vel: a_plat(n.vel), rayon: f.rayon }
    }));
}

pub fn tirer(commands: &mut Commands, mats: &Matieres, h: &mut Hasard, o: Vec3, vers: Vec3, arme: &Arme, ami: bool) {
    let dir = (vers - o).normalize_or(Vec3::X);
    for _ in 0..arme.plombs {
        let dir = (dir + h.vecteur() * arme.dispersion).normalize();
        let taille = if arme.souffle > 0.0 { Vec3::new(0.9, 0.3, 0.3) } else { Vec3::new(1.9, 0.11, 0.11) };
        commands.spawn((
            EntiteDePartie,
            NotShadowCaster,
            Projectile {
                vel: dir * arme.vitesse,
                degats: arme.degats,
                souffle: arme.souffle,
                ami,
                vie: arme.portee * 1.25 / arme.vitesse,
            },
            Mesh3d(mats.cube.clone()),
            MeshMaterial3d(if ami { mats.traceur.clone() } else { mats.traceur_ennemi.clone() }),
            Transform::from_translation(o + dir * 1.3)
                .with_rotation(Quat::from_rotation_arc(Vec3::X, dir))
                .with_scale(taille),
        ));
    }
    particule(commands, mats, &mats.feu, o + dir * 1.4, Vec3::ZERO, 0.55, 0.05, false);
}

pub fn gerbe(commands: &mut Commands, mats: &Matieres, h: &mut Hasard, m: &Handle<StandardMaterial>, pos: Vec3, n: u32, force: f32) {
    for _ in 0..n {
        let vel = (h.vecteur() + Vec3::Y * 0.8) * force;
        let (taille, duree) = (h.entre(0.12, 0.34), h.entre(0.3, 0.7));
        particule(commands, mats, m, pos, vel, taille, duree, false);
    }
}

pub fn tache(commands: &mut Commands, mats: &Matieres, h: &mut Hasard, m: &Handle<StandardMaterial>, p: Vec3, taille: f32, duree: f32) {
    commands.spawn((
        EntiteDePartie,
        NotShadowCaster,
        Trace(duree),
        Mesh3d(mats.disque.clone()),
        MeshMaterial3d(m.clone()),
        Transform::from_translation(sol(plan(p)) + Vec3::Y * h.entre(0.05, 0.10))
            .with_rotation(cap_pente(plan(p), 0.0))
            .with_scale(Vec3::new(taille, 1.0, taille * h.entre(0.7, 1.0))),
    ));
}

/// Boule de feu, colonne de poussière brune et cratère.
pub fn explosion(commands: &mut Commands, mats: &Matieres, h: &mut Hasard, pos: Vec3, ampleur: f32) {
    let r = ampleur.sqrt();
    gerbe(commands, mats, h, &mats.feu, pos, 14, 9.0 * r);
    gerbe(commands, mats, h, &mats.brulure, pos, 14, 8.0 * r);
    for i in 0..9 {
        let vel = h.vecteur() * 2.2 + Vec3::Y * (2.0 + i as f32 * 0.9);
        let m = if i % 3 == 0 { &mats.poussiere } else { &mats.fumee_noire };
        particule(commands, mats, m, pos + h.vecteur() * r, vel, 1.3 * r, h.entre(1.6, 3.0), true);
    }
    tache(commands, mats, h, &mats.brulure, pos, 4.0 * r, 90.0);
    commands.spawn((
        EntiteDePartie,
        Eclat(0.16),
        PointLight { color: rgb(0xff9a40), intensity: 9_000_000.0 * ampleur, range: 45.0, ..default() },
        Transform::from_translation(pos + Vec3::Y * 2.0),
    ));
}

/// Éteint les éclats et efface les traces anciennes.
pub fn estomper(
    mut commands: Commands,
    time: Res<Time>,
    mut eclats: Query<(Entity, &mut Eclat)>,
    mut traces: Query<(Entity, &mut Trace)>,
) {
    let dt = time.delta_secs();
    let restes = eclats.iter_mut().map(|(e, r)| (e, r.map_unchanged(|r| &mut r.0)));
    for (e, mut reste) in restes.chain(traces.iter_mut().map(|(e, r)| (e, r.map_unchanged(|r| &mut r.0)))) {
        *reste -= dt;
        if *reste <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}

pub fn deplacer_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    mats: Res<Matieres>,
    cibles: Res<Cibles>,
    obstacles: Res<Obstacles>,
    convoi: Res<Convoi>,
    (mut partie, mut h, mut sons): (ResMut<Partie>, ResMut<Hasard>, ResMut<Sons>),
    mut projectiles: Query<(Entity, &mut Transform, &mut Projectile)>,
    mut ennemis: Query<&mut Ennemi>,
    mut unites: Query<(&Transform, &mut Unite), Without<Projectile>>,
    mut wagons: Query<&mut Wagon>,
) {
    let dt = time.delta_secs();
    for (e, mut t, mut p) in &mut projectiles {
        p.vie -= dt;
        let a = t.translation;
        let mut b = a + p.vel * dt;
        t.translation = b;
        let mut impact = false;

        if p.ami {
            let touche = cibles
                .0
                .iter()
                .filter_map(|c| segment_touche(a, b, c.centre, c.rayon).map(|k| (k, c)))
                .min_by(|x, y| x.0.total_cmp(&y.0));
            if let Some((k, c)) = touche {
                b = a.lerp(b, k);
                impact = true;
                if p.souffle == 0.0
                    && let Ok(mut n) = ennemis.get_mut(c.entite)
                {
                    n.pv -= p.degats;
                    let m = if n.espece.machine() { &mats.traceur } else { &mats.sang };
                    gerbe(&mut commands, &mats, &mut h, m, b, 3, 3.5);
                }
            }
        } else {
            let touche = unites
                .iter_mut()
                .filter(|(_, u)| u.expose())
                .find(|(ut, _)| segment_touche(a, b, ut.translation + Vec3::Y, RAYON).is_some());
            if let Some((_, mut u)) = touche {
                impact = true;
                if p.souffle == 0.0 {
                    u.pv -= p.degats * u.protection(&convoi);
                }
                gerbe(&mut commands, &mats, &mut h, &mats.sang, b, 3, 3.0);
                sons.jouer(Son::Blessure);
            } else if b.y < altitude(plan(b)) + 4.3
                && let Some(w) = convoi.wagons.iter().find(|w| w.rect.distance(plan(b)) < 0.1)
            {
                impact = true;
                if p.souffle == 0.0
                    && let Ok(mut w) = wagons.get_mut(w.entite)
                {
                    w.pv -= p.degats;
                }
                gerbe(&mut commands, &mats, &mut h, &mats.traceur, a, 3, 4.0);
                sons.jouer(Son::Impact);
            }
        }
        if !impact && !obstacles.passage_libre(plan(a), plan(b)) {
            impact = true;
            particule(&mut commands, &mats, &mats.poussiere, a, Vec3::Y, 0.9, 0.7, true);
        }
        if !impact && b.y < altitude(plan(b)) + 0.05 {
            impact = true;
            particule(&mut commands, &mats, &mats.poussiere, sol(plan(b)) + Vec3::Y * 0.2, Vec3::Y * 1.5, 0.7, 0.6, true);
        }
        if !impact {
            if p.vie <= 0.0 {
                commands.entity(e).despawn();
            }
            continue;
        }
        commands.entity(e).despawn();
        if p.souffle > 0.0 {
            explosion(&mut commands, &mats, &mut h, b, p.souffle * 0.4);
            sons.jouer(Son::Explosion);
            partie.secousse = partie.secousse.max(0.35);
            let force = |d: f32| (1.0 - d.max(0.0) / (p.souffle * 1.5)).clamp(0.0, 1.0) * p.degats;
            if p.ami {
                for c in &cibles.0 {
                    let f = force(c.centre.distance(b) - c.rayon);
                    if f > 0.0
                        && let Ok(mut n) = ennemis.get_mut(c.entite)
                    {
                        n.pv -= f;
                    }
                }
            } else {
                for (ut, mut u) in unites.iter_mut().filter(|(_, u)| u.expose()) {
                    u.pv -= force(ut.translation.distance(b)) * u.protection(&convoi);
                }
                for w in &convoi.wagons {
                    if let Ok(mut c) = wagons.get_mut(w.entite) {
                        c.pv -= force(w.rect.distance(plan(b)));
                    }
                }
            }
        }
    }
}
