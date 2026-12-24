//! Repères tracés dans le monde.

use super::{BLEU, NUIT, ROUILLE, SABLE, VERT};
use crate::{ennemis::*, monde::*, relief::altitude, train::*, unites::*};
use bevy::prelude::*;

/// Cercles de sélection, destinations et barres de vie dans le monde.
pub fn dessiner(
    mut gizmos: Gizmos,
    sel: Res<Selection>,
    convoi: Res<Convoi>,
    pointeur: Res<Pointeur>,
    vue: Res<Vue>,
    unites: Query<(Entity, &Transform, &Unite)>,
    ennemis: Query<(Entity, &Transform, &Ennemi)>,
    butins: Query<(Entity, &Transform, &Butin)>,
) {
    let a_plat = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    // Cercle couché sur la pente, à l'endroit demandé
    let couche = |p: Vec3| Isometry3d::new(p, cap_pente(plan(p), 0.0) * a_plat);
    let mut barre = |o: Vec3, part: f32, largeur: f32, couleur: Color| {
        let d = Vec3::new(0.707, 0.0, 0.707) * largeur;
        gizmos.line(o - d, o + d, NUIT);
        gizmos.line(o - d, o - d + d * 2.0 * part.clamp(0.0, 1.0), couleur);
    };
    for (e, t, u) in unites.iter().filter(|u| u.2.expose() || vue.coupe()) {
        let part = u.pv / PV_MAX;
        if sel.unites.contains(&e) || part < 0.95 {
            barre(t.translation + Vec3::Y * 3.0, part, RAYON * 1.3, if part > 0.4 { VERT } else { ROUILLE });
        }
    }
    for (_, t, n) in ennemis.iter().filter(|n| n.2.entame()) {
        barre(t.translation + Vec3::Y * (n.espece.fiche().hauteur * 2.0 + 0.8), n.part(), n.espece.fiche().rayon * 1.3, ROUILLE);
    }
    for (_, t, b) in butins.iter().filter(|b| b.2.progres > 0.0) {
        barre(t.translation + Vec3::Y * 2.6, b.progres, 1.6, BLEU);
    }
    for (e, t, u) in &unites {
        if !sel.unites.contains(&e) {
            continue;
        }
        let pied = t.translation + Vec3::Y * 0.12;
        gizmos.circle(if u.lieu == Lieu::Sol { couche(pied) } else { Isometry3d::new(pied, a_plat) }, RAYON * 1.25, SABLE);
        let but = match u.ordre {
            Ordre::Aller(q) => Some((sol(q), VERT)),
            Ordre::Attaquer(c) => ennemis.get(c).ok().map(|n| (n.1.translation, ROUILLE)),
            Ordre::Recolter(b) => butins.get(b).ok().map(|b| (b.1.translation, BLEU)),
            Ordre::Embarquer(w) => convoi.info(w).map(|w| (sol(w.rect.centre), SABLE)),
            _ => None,
        };
        if let Some((b, c)) = but {
            let b = b + Vec3::Y * 0.12;
            gizmos.line(pied, b, c.with_alpha(0.55));
            gizmos.circle(couche(b), 0.6 + vue.hauteur * 0.004, c);
        }
    }
    let mut contour = |w: &InfoWagon, c: Color| {
        gizmos.rect(
            Isometry3d::new(crate::monde::a_plat(w.rect.centre) + Vec3::Y * (altitude(w.rect.centre) + 0.6), cap(w.rect.cap) * a_plat),
            w.rect.demi * 2.0 + 1.0,
            c,
        );
    };
    if let Some(w) = sel.wagon.and_then(|w| convoi.info(w)) {
        contour(w, SABLE);
    }
    if let Some(w) = pointeur.wagon.and_then(|w| convoi.info(w)) {
        contour(w, SABLE.with_alpha(0.45));
    }
    if let Some((_, t, n)) = pointeur.ennemi.and_then(|e| ennemis.get(e).ok()) {
        gizmos.circle(couche(t.translation + Vec3::Y * 0.12), n.espece.fiche().rayon * 1.5, ROUILLE);
    }
    if let Some((_, t, _)) = pointeur.butin.and_then(|e| butins.get(e).ok()) {
        gizmos.circle(couche(t.translation + Vec3::Y * 0.12), 2.0, BLEU);
    }
}
