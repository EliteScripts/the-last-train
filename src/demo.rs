//! Pilote automatique de vérification (`--features demo`) : joue seul et prend des captures.
//!
//! `TRAIN_DEMO_DIR` : dossier des captures ; `TRAIN_DEMO_VITESSE` : accélération du temps ;
//! `TRAIN_DEMO_KM` : abscisse de départ en mètres ; `TRAIN_DEMO_FERRAILLE` : ferraille offerte ;
//! `TRAIN_DEMO_TEMPETE=1` : tempête permanente ; `TRAIN_DEMO_BIOME=0..5` : biome unique ;
//! `TRAIN_DEMO_SURVIE` : secondes déjà écoulées ; `TRAIN_DEMO_VUE` : hauteur de vue ;
//! `TRAIN_DEMO_ARRET` : secondes avant de couper la vapeur ; `TRAIN_DEMO_INFECTES=1` : rescapés tous infectés ;
//! `TRAIN_DEMO_BULLE=1` : montre une infobulle par capture ; `TRAIN_DEMO_CONTINUER=1` : reprend la
//! partie sauvegardée (chemin donné par `THE_LAST_TRAIN_SAUVEGARDE`, sinon rien n'est lu ni écrit).

use crate::{biomes::*, particules::Nuees, survie::*, survivants::Rescape, ennemis::*, interface::*, monde::*, partie::*, regles::*, tempete::*, train::*, unites::*};
use bevy::{
    picking::hover::Hovered,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};

pub fn brancher(app: &mut App) {
    app.add_systems(Update, piloter.before(montrer_bulle));
}

#[derive(Default)]
struct Etape {
    ecran: Option<Ecran>,
    depuis: f32,
    photo: f32,
    n: u32,
    images: u32,
    pire: f32,
    halte: f32,
    faite: usize,
    pauses: u32,
    achats: usize,
    depart: f32,
}

fn env(nom: &str, defaut: f32) -> f32 {
    std::env::var(nom).ok().and_then(|v| v.parse().ok()).unwrap_or(defaut)
}

fn piloter(
    mut commands: Commands,
    reel: Res<Time<Real>>,
    mut temps: ResMut<Time<Virtual>>,
    ecran: Res<State<Ecran>>,
    (voie, semis, mut partie, mut tempete, climat, nuees, foyer, mut horde): (Res<Voie>, Res<Semis>, ResMut<Partie>, ResMut<Tempete>, Res<Climat>, Res<Nuees>, Res<Foyer>, ResMut<Horde>),
    mut convoi: ResMut<Convoi>,
    mut sel: ResMut<Selection>,
    mut vue: ResMut<Vue>,
    ennemis: Query<&Ennemi>,
    unites: Query<(Entity, &Unite)>,
    wagons: Query<&Wagon>,
    butins: Query<(Entity, &Transform), With<Butin>>,
    rescapes: Query<(Entity, &Transform, &Rescape)>,
    survolables: Query<Entity, With<Infobulle>>,
    mut sortie: MessageWriter<AppExit>,
    mut e: Local<Etape>,
) {
    let dt = reel.delta_secs();
    let ici = *ecran.get();
    e.images += 1;
    e.pire = e.pire.max(dt);
    e.depuis += dt;
    e.photo -= dt;
    if e.ecran != Some(ici) {
        println!("[demo] écran {ici:?} à {:.0} m", convoi.s);
        *e = Etape { ecran: Some(ici), n: e.n, photo: 2.5, ..default() };
        if ici == Ecran::EnJeu {
            convoi.s += env("TRAIN_DEMO_KM", 0.0);
            e.depart = convoi.s;
            horde.s += env("TRAIN_DEMO_KM", 0.0);
            partie.survie = env("TRAIN_DEMO_SURVIE", partie.survie);
            if env("TRAIN_DEMO_TEMPETE", 0.0) > 0.0 {
                (tempete.etat, tempete.reste) = (Etat::Active, 600.0);
            }
            partie.ranger(Denree::Ferraille, env("TRAIN_DEMO_FERRAILLE", 0.0));
        }
    }
    if ici == Ecran::EnJeu {
        temps.set_relative_speed(env("TRAIN_DEMO_VITESSE", 1.0));
    }
    if e.photo <= 0.0 {
        e.photo = 5.0;
        e.n += 1;
        let n = e.n;
        let suite = |i: &mut dyn Iterator<Item = f32>| i.map(|v| format!("{v:.0}")).collect::<Vec<_>>().join("/");
        println!(
            "[demo] #{n:02} {:.0} m à {:.0} m/s, stocks {}, sur {:.0}, tués {}, ennemis {} dont {} éveillés, {:?}, pv {}, énergie {}, au sol {}, wagons {}, {:.0} i/s, pire image {:.0} ms, {}, {} particules, énergie du foyer {:.0}, horde {:.0} m, pente {:.1} %, infectés {}",
            convoi.s, convoi.vitesse, suite(&mut Denree::TOUTES.iter().map(|d| partie.a(*d))), partie.capacite,
            partie.elimines, ennemis.iter().len(), ennemis.iter().filter(|n| !n.dormant).count(), tempete.etat,
            suite(&mut unites.iter().map(|u| u.1.pv)), suite(&mut unites.iter().map(|u| u.1.energie)),
            unites.iter().filter(|u| u.1.lieu == Lieu::Sol).count(), suite(&mut wagons.iter().map(|w| w.pv)),
            e.images as f32 / 5.0, e.pire * 1000.0, climat.fiche().nom, nuees.compte(),
            foyer.energie, horde.retard(&convoi), convoi.pente * 100.0, unites.iter().filter(|u| u.1.infection > 0.0).count(),
        );
        (e.images, e.pire) = (0, 0.0);
        if let Ok(dossier) = std::env::var("TRAIN_DEMO_DIR") {
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{dossier}/{n:02}.png")));
        }
    }
    match ici {
        Ecran::Menu if e.depuis > 4.0 => {
            let reprendre = env("TRAIN_DEMO_CONTINUER", 0.0) > 0.0;
            commands.trigger(Demande(if reprendre { Action::Continuer } else { Action::Jouer }));
        }
        Ecran::Fin if e.depuis > 3.0 => {
            println!("[demo] fin à {:.0} m, {} tués", convoi.s, partie.elimines);
            sortie.write(AppExit::Success);
        }
        Ecran::EnJeu => {
            // Teste la pause tactique une fois.
            if e.pauses == 0 && e.depuis > 1.5 || e.pauses == 1 && e.depuis > 2.0 {
                e.pauses += 1;
                commands.trigger(Demande(Action::Pause));
            }
            // Accueille tout le monde, même les infectés, pour éprouver l'infection.
            if let Some((qui, ..)) = rescapes.iter().find(|r| convoi.plus_proche(plan(r.1.translation)).is_some_and(|w| w.1 < 25.0)) {
                commands.trigger(Demande(Action::Accueillir(qui)));
            }
            if foyer.energie < 30.0 && e.images.is_multiple_of(60) {
                commands.trigger(Demande(Action::Bruler(Denree::Vivres)));
            }
            if e.pauses == 2 && e.depuis > 3.0 {
                e.pauses = 3;
                sel.wagon = convoi.wagons.get(1).map(|w| w.entite);
                commands.trigger(Demande(Action::Poser(Affut::Mitrailleuse)));
            }
            // S'arrête dans chaque ville, envoie l'équipage fouiller, rappelle, repart.
            let ville = semis.villes.iter().enumerate().find(|(i, v)| *i >= e.faite && v.0 > e.depart && convoi.s > v.0 + 20.0);
            if e.halte > 0.0 {
                e.halte -= temps.delta_secs();
                if convoi.vitesse < 0.5 {
                    let libres: Vec<Entity> = unites
                        .iter()
                        .filter(|(_, u)| !matches!(u.ordre, Ordre::Recolter(_)) && u.pv > 45.0 && !u.repos())
                        .map(|u| u.0)
                        .collect();
                    let caisse = butins
                        .iter()
                        .map(|(b, t)| (plan(t.translation).distance(convoi.centre()), b))
                        .filter(|x| x.0 < 90.0)
                        .min_by(|a, b| a.0.total_cmp(&b.0));
                    if e.halte > 12.0
                        && let Some((_, b)) = caisse
                        && libres.len() > 3
                    {
                        sel.unites = libres.clone();
                        commands.trigger(Commander { consigne: Consigne::Recolter(b), unites: libres });
                    } else if e.halte <= 12.0 && e.halte + temps.delta_secs() > 12.0 || caisse.is_none() && e.halte > 12.0 {
                        e.halte = e.halte.min(12.0) - 0.01;
                        commands.trigger(Demande(Action::Rappel));
                        let achats = [Action::Atteler(Genre::Stockage), Action::Atteler(Genre::Tourelle), Action::Atteler(Genre::Dortoir), Action::Atteler(Genre::Combat)];
                        let a = achats[e.achats % achats.len()];
                        e.achats += 1;
                        println!("[demo] achat {a:?} avec {:.0} ferraille", partie.a(Denree::Ferraille));
                        commands.trigger(Demande(a));
                    }
                }
                if e.halte <= 0.0 {
                    convoi.cran = 1;
                }
            } else if let Some((i, v)) = ville {
                println!("[demo] halte à {}", v.1);
                e.faite = i + 1;
                e.halte = 55.0;
                convoi.cran = 0;
            } else {
                let limite = voie.prochain_virage(convoi.s, CRANS[3], 90.0).map_or(f32::MAX, |v| v.1);
                let au_sol = unites.iter().any(|u| u.1.lieu == Lieu::Sol);
                convoi.cran = if au_sol || limite < CRANS[2] { 1 } else { 2 };
            }
            if env("TRAIN_DEMO_ARRET", 0.0) > 0.0 && e.depuis > env("TRAIN_DEMO_ARRET", 0.0) {
                convoi.cran = 0;
            }
            // Survole un bouton par capture, sans toucher à la vraie souris.
            if env("TRAIN_DEMO_BULLE", 0.0) > 0.0 && let Some(b) = survolables.iter().nth(e.n as usize * 7) {
                commands.entity(b).insert(Hovered(true));
            }
            let fixe = env("TRAIN_DEMO_VUE", 0.0);
            vue.hauteur = if fixe > 0.0 { fixe } else { [95.0, 34.0, 62.0, 170.0][e.n as usize % 4] };
        }
        _ => {}
    }
}
