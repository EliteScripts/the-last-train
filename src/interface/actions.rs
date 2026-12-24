//! Effet de chaque bouton et de chaque raccourci.

use super::{Action, Demande};
use crate::{kit::*, modeles::*, monde::*, partie::*, sauvegarde::*, sons::*, survie::*, survivants::*, train::*, unites::*};
use bevy::prelude::*;

pub const PRIX_REPARATION: f32 = 12.0;

pub fn executer(
    demande: On<Demande>,
    mut commands: Commands,
    mats: Res<Matieres>,
    modeles: Res<Modeles>,
    touches: Res<ButtonInput<KeyCode>>,
    mut temps: ResMut<Time<Virtual>>,
    mut suivant: ResMut<NextState<Ecran>>,
    mut sortie: MessageWriter<AppExit>,
    mut reprise: ResMut<Reprise>,
    (mut partie, mut annonce, mut sons, mut convoi, mut sel, mut vue, mut foyer): (
        ResMut<Partie>,
        ResMut<Annonce>,
        ResMut<Sons>,
        ResMut<Convoi>,
        ResMut<Selection>,
        ResMut<Vue>,
        ResMut<Foyer>,
    ),
    unites: Query<(Entity, &Transform, &Unite)>,
    mut wagons: Query<(Entity, &mut Wagon)>,
) {
    sons.jouer(Son::Clic);
    let n = wagons.iter().len();
    let arrete = convoi.vitesse < 0.5;
    let choisi = sel.wagon.and_then(|w| wagons.get(w).ok()).map(|(_, w)| (w.rang, w.genre));
    match demande.0 {
        Action::Jouer => suivant.set(Ecran::EnJeu),
        Action::Continuer => {
            if let Some(s) = charger() {
                reprise.0 = Some(s);
                suivant.set(Ecran::EnJeu);
            }
        }
        Action::RetourMenu => suivant.set(Ecran::Menu),
        Action::Quitter => {
            sortie.write(AppExit::Success);
        }
        Action::Pause => {
            if temps.is_paused() {
                temps.unpause();
            } else {
                temps.pause();
            }
        }
        Action::Cran(c) => {
            if convoi.cran == 0 && c > 0 {
                sons.jouer(Son::Sifflet);
            }
            convoi.cran = c;
        }
        Action::ChoisirUnite(e) => {
            if !touches.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
                // Un second clic centre la vue sur l'unité.
                if sel.unites == [e]
                    && let Ok((_, t, _)) = unites.get(e)
                {
                    vue.centre = plan(t.translation);
                }
                sel.unites.clear();
            }
            sel.unites.push(e);
            sel.wagon = None;
        }
        Action::ChoisirWagon(w) => {
            sel.wagon = Some(w);
            sel.unites.clear();
        }
        Action::Donner(consigne) => commands.trigger(Commander { consigne, unites: vec![] }),
        Action::Rappel => {
            let unites = unites.iter().filter(|u| u.2.lieu == Lieu::Sol).map(|u| u.0).collect::<Vec<_>>();
            if !unites.is_empty() {
                commands.trigger(Commander { consigne: Consigne::MonterAuPlusPres, unites });
            }
        }
        Action::Atteler(g) => {
            if !arrete {
                annonce.alerter("Arrêtez le train pour atteler un wagon");
            } else if n >= WAGONS_MAX {
                annonce.alerter("Le convoi est déjà au maximum");
            } else if partie.payer(g.prix()) {
                atteler(&mut commands, &mats, &modeles, g, n);
                annonce.dire(format!("Wagon attelé : {}", g.nom()));
                sons.jouer(Son::Butin);
            } else {
                annonce.dire("Pas assez de ferraille");
            }
        }
        Action::Bruler(d) => {
            let n = foyer.bruler(&mut partie, d, PELLETEE);
            if n < 0.5 {
                annonce.dire(if foyer.energie > 95.0 { "La chaudière est pleine" } else { "Plus rien de ce côté" });
            } else if d == Denree::Munitions
                && let Some((_, mut w)) = wagons.iter_mut().find(|w| w.1.genre == Genre::Loco)
            {
                w.pv -= 18.0;
                annonce.alerter("Les cartouches éclatent dans le foyer : locomotive abîmée");
            }
        }
        Action::Poser(a) => {
            if let Some((e, mut w)) = sel.wagon.and_then(|w| wagons.get_mut(w).ok()) {
                let place = w.genre.affuts().len() > w.affuts.iter().flatten().count();
                if !place {
                    annonce.dire("Plus d'emplacement sur ce toit");
                } else if partie.payer(a.prix()) {
                    poser_affut(&mut commands, &mats, &modeles, e, &mut w, a);
                    annonce.dire(format!("Tourelle posée : {}", a.nom().to_lowercase()));
                    sons.jouer(Son::Butin);
                } else {
                    annonce.dire("Pas assez de ferraille");
                }
            }
        }
        Action::Expulser(e) => {
            if let Ok((_, _, u)) = unites.get(e) {
                annonce.alerter(format!("{} est débarqué au bord de la voie", u.nom));
                commands.entity(e).despawn();
                sel.unites.clear();
            }
        }
        Action::Accueillir(qui) | Action::Refuser(qui) => {
            commands.trigger(Verdict { qui, accepte: demande.0 == Action::Accueillir(qui) });
        }
        Action::Abriter => {
            let unites = unites.iter().map(|u| u.0).collect();
            commands.trigger(Commander { consigne: Consigne::Abri, unites });
        }
        Action::Ouvrir => vue.bascule = !vue.bascule,
        Action::Reparer => {
            if let Some((_, mut w)) = sel.wagon.and_then(|w| wagons.get_mut(w).ok())
                && w.pv < w.pv_max
                && partie.payer(PRIX_REPARATION)
            {
                let pv = w.pv_max * 0.3;
                w.soigner(pv);
                sons.jouer(Son::Butin);
            }
        }
        Action::Avancer | Action::Reculer => {
            let Some((rang, _)) = choisi.filter(|c| c.0 > 0) else { return };
            let autre = if demande.0 == Action::Avancer { rang - 1 } else { rang + 1 };
            if !arrete {
                annonce.alerter("Arrêtez le train pour déplacer un wagon");
            } else if autre > 0 && autre < n {
                for (_, mut w) in &mut wagons {
                    if w.rang == rang {
                        w.rang = autre;
                    } else if w.rang == autre {
                        w.rang = rang;
                    }
                }
            }
        }
        Action::Detacher => {
            let Some((rang, genre)) = choisi.filter(|c| c.0 > 0) else { return };
            if !arrete {
                annonce.alerter("Arrêtez le train pour détacher un wagon");
                return;
            }
            if let Some(e) = sel.wagon.take() {
                commands.entity(e).despawn();
            }
            for (_, mut w) in &mut wagons {
                if w.rang > rang {
                    w.rang -= 1;
                }
            }
            let recupere = (genre.prix() * 0.5).round();
            partie.ranger(Denree::Ferraille, recupere);
            // Planches et meubles partent au feu.
            let bois = partie.ranger(Denree::Bois, 45.0);
            annonce.dire(format!("{} démonté : +{recupere:.0} ferraille, +{bois:.0} bois à brûler", genre.nom()));
        }
    }
}
