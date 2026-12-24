//! Tempêtes (sable, cendres, neige…) : vue réduite, unités au sol en danger, mécanique usée par la vitesse.

use crate::{biomes::Climat, partie::*, regles::*, sons::*, train::*, unites::*};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Etat {
    Calme,
    Alerte,
    Active,
}

#[derive(Resource)]
pub struct Tempete {
    pub etat: Etat,
    pub reste: f32,
    /// 0 = ciel dégagé, 1 = plein sable.
    pub intensite: f32,
}

impl Default for Tempete {
    fn default() -> Self {
        Self { etat: Etat::Calme, reste: 120.0, intensite: 0.0 }
    }
}

pub fn evoluer(
    time: Res<Time>,
    mut tempete: ResMut<Tempete>,
    mut partie: ResMut<Partie>,
    mut annonce: ResMut<Annonce>,
    mut h: ResMut<Hasard>,
    mut sons: ResMut<Sons>,
    convoi: Res<Convoi>,
    climat: Res<Climat>,
    mut unites: Query<&mut Unite>,
    mut wagons: Query<&mut Wagon>,
) {
    let dt = time.delta_secs();
    tempete.reste -= dt;
    if tempete.reste <= 0.0 {
        (tempete.etat, tempete.reste) = match tempete.etat {
            Etat::Calme => {
                annonce.alerter(format!("{} en approche : faites monter tout le monde [R]", climat.fiche().tempete));
                sons.jouer(Son::Alerte);
                (Etat::Alerte, 16.0)
            }
            Etat::Alerte => (Etat::Active, h.entre(28.0, 45.0)),
            Etat::Active => {
                annonce.dire("La tempête se dissipe");
                (Etat::Calme, h.entre(120.0, 200.0))
            }
        };
    }
    let but = if tempete.etat == Etat::Active { 1.0 } else { 0.0 };
    tempete.intensite += (but - tempete.intensite).clamp(-dt * 0.3, dt * 0.3);
    let s = tempete.intensite;
    if s < 0.3 {
        return;
    }
    for mut u in &mut unites {
        if u.lieu == Lieu::Sol {
            u.pv -= 2.2 * s * dt;
            u.energie = (u.energie - 1.5 * s * dt).max(0.0);
        } else if u.expose() {
            u.pv -= 0.5 * s * dt;
        }
    }
    let exces = (convoi.vitesse - CRANS[2]).max(0.0);
    if exces > 0.0 {
        for mut w in wagons.iter_mut().filter(|w| w.genre == Genre::Loco) {
            w.pv -= exces * 1.1 * s * dt;
        }
        partie.secousse = partie.secousse.max(0.15);
    }
}
