//! Rescapés au bord de la voie, et infection qui couve à bord.

use crate::{ennemis::*, kit::*, modeles::*, monde::*, partie::*, regles::*, sons::*, train::*, unites::*};
use bevy::prelude::*;

/// Quelqu'un qui demande à monter. Certains cachent une morsure.
#[derive(Component, Clone)]
pub struct Rescape {
    pub classe: Classe,
    pub infecte: bool,
    /// Ce que l'on remarque en l'observant.
    pub signe: &'static str,
}

const LOUCHES: [&str; 5] =
    ["tousse sans arrêt", "cache son avant-bras", "a le regard vitreux", "transpire à grosses gouttes", "a la manche tachée de sang"];
const SAINS: [&str; 4] = ["semble en forme", "est affamé mais alerte", "marche d'un bon pas", "vous fait de grands signes"];

pub fn rescape(commands: &mut Commands, mats: &Matieres, modeles: &Modeles, h: &mut Hasard, p: Vec2) {
    let infecte = h.chance(0.34) || cfg!(feature = "demo") && std::env::var_os("TRAIN_DEMO_INFECTES").is_some();
    // Les apparences trompent parfois, dans les deux sens.
    let louche = h.chance(if infecte { 0.7 } else { 0.15 });
    let signe = if louche { LOUCHES[h.indice(5)] } else { SAINS[h.indice(4)] };
    commands
        .spawn((
            EntiteDePartie,
            Decor,
            Rescape { classe: Classe::TOUTES[h.indice(6)], infecte, signe },
            modeles.get(Cle::Survivant),
            MeshMaterial3d(mats.peint.clone()),
            Transform::from_translation(sol(p)).with_rotation(cap(h.entre(0.0, 6.3))),
        ))
        .with_child((
            Mesh3d(mats.sphere.clone()),
            MeshMaterial3d(mats.appel.clone()),
            Transform::from_xyz(0.0, 3.4, 0.0).with_scale(Vec3::splat(0.6)),
        ));
}

/// À portée de voix du train ou d'une unité à pied.
pub fn a_portee(p: Vec2, convoi: &Convoi, unites: impl Iterator<Item = Vec2>) -> bool {
    convoi.plus_proche(p).is_some_and(|w| w.1 < 45.0) || { unites }.any(|q| q.distance(p) < 14.0)
}

/// Décision du joueur sur un rescapé.
#[derive(Event)]
pub struct Verdict {
    pub qui: Entity,
    pub accepte: bool,
}

pub fn trancher(
    verdict: On<Verdict>,
    mut commands: Commands,
    mats: Res<Matieres>,
    modeles: Res<Modeles>,
    convoi: Res<Convoi>,
    mut registre: ResMut<Registre>,
    mut annonce: ResMut<Annonce>,
    mut sons: ResMut<Sons>,
    rescapes: Query<(&Rescape, &Transform)>,
    unites: Query<&Unite>,
) {
    let Ok((r, t)) = rescapes.get(verdict.qui) else { return };
    let p = plan(t.translation);
    if verdict.accepte {
        let equipage = unites.iter().len();
        if equipage >= convoi.lits() {
            annonce.alerter("Pas de lit libre : attelez un dortoir");
            return;
        }
        let occ = Occupation::relever(unites.iter());
        let ordre = wagon_libre(&convoi, &occ, p).map_or(Ordre::Tenir, Ordre::Embarquer);
        let infection = if r.infecte { 0.01 } else { 0.0 };
        let (_, nom) = enroler(&mut commands, &mats, &modeles, &mut registre, r.classe, Lieu::Sol, ordre, p, infection);
        annonce.dire(format!("{nom} vous rejoint ({})", r.classe.nom()));
        sons.jouer(Son::Butin);
    } else {
        annonce.dire("Refusé : il s'éloigne dans le désert");
    }
    commands.entity(verdict.qui).despawn();
}

/// Secondes entre la morsure et la transformation, sans soin.
const INCUBATION: f32 = 130.0;

/// L'infection couve, se soigne à l'infirmerie avec un médecin, ou transforme le malade.
pub fn incuber(
    mut commands: Commands,
    time: Res<Time>,
    mats: Res<Matieres>,
    modeles: Res<Modeles>,
    convoi: Res<Convoi>,
    mut h: ResMut<Hasard>,
    mut annonce: ResMut<Annonce>,
    mut sons: ResMut<Sons>,
    mut unites: Query<(Entity, &Transform, &mut Unite)>,
) {
    let dt = time.delta_secs();
    let a_l_infirmerie = |u: &Unite| {
        matches!(u.lieu, Lieu::ABord { wagon, .. } if u.repos()
            && convoi.info(wagon).is_some_and(|w| w.genre == Genre::Infirmerie && !w.epave))
    };
    let medecin = unites.iter().any(|(_, _, u)| u.classe == Classe::Medecin && u.infection == 0.0 && a_l_infirmerie(u));
    let mut transformes: Vec<(Lieu, Vec2)> = vec![];
    for (e, t, mut u) in &mut unites {
        if u.infection <= 0.0 {
            continue;
        }
        let avant = u.infection;
        let soigne = a_l_infirmerie(&u);
        u.infection += dt * match (soigne, medecin) {
            (true, true) => -1.0 / 35.0,
            (true, false) => 0.0,
            _ => 1.0 / INCUBATION,
        };
        if u.infection <= 0.0 {
            u.infection = 0.0;
            annonce.dire(format!("{} est guéri", u.nom));
        } else if avant < FIEVRE && u.infection >= FIEVRE {
            annonce.alerter(format!("{} a de la fièvre : infirmerie ou expulsion", u.nom));
            sons.jouer(Son::Alerte);
        } else if u.infection >= 1.0 {
            annonce.alerter(format!("{} s'est transformé !", u.nom));
            sons.jouer(Son::Blessure);
            transformes.push((u.lieu, plan(t.translation)));
            commands.entity(e).despawn();
            // Déjà retiré : ne doit pas compter parmi les victimes ci-dessous.
            u.pv = 0.0;
        }
    }
    for (lieu, p) in transformes {
        let cote = convoi.plus_proche(p).map_or(Vec2::Y, |w| Vec2::from_angle(w.0.rect.cap).perp());
        creer(&mut commands, &mats, &modeles, &mut h, Espece::Zombie, p + cote * 3.5, 1.0, false);
        // Il mord ses voisins de wagon avant d'être jeté dehors.
        if let Lieu::ABord { wagon, .. } = lieu {
            for (_, _, mut u) in &mut unites {
                if matches!(u.lieu, Lieu::ABord { wagon: w, .. } if w == wagon) && u.pv > 0.0 {
                    u.pv = (u.pv - h.entre(20.0, 50.0)).max(1.0);
                    if u.infection == 0.0 && h.chance(0.4) {
                        u.infection = 0.01;
                    }
                }
            }
        }
    }
}
