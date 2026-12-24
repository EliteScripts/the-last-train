//! The Last Train : gérer un convoi et ses unités dans un désert sans fin.

// Les systèmes Bevy reçoivent leurs dépendances en paramètres.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod biomes;
mod combat;
#[cfg(feature = "demo")]
mod demo;
mod ennemis;
mod icones;
mod interface;
mod kit;
mod modeles;
mod monde;
mod particules;
mod partie;
mod regles;
mod relief;
mod ruines;
mod sauvegarde;
mod sons;
mod survie;
mod survivants;
mod tempete;
mod train;
mod unites;
mod wagons;

use bevy::prelude::*;
use partie::*;
use unites::{Classe, Lieu, Ordre};

fn main() -> AppExit {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "The Last Train".into(),
            resolution: (1440, 810).into(),
            ..default()
        }),
        ..default()
    }))
    .init_state::<Ecran>()
    .init_resource::<kit::Matieres>()
    .init_resource::<kit::Police>()
    .init_resource::<icones::Icones>()
    .init_resource::<modeles::Modeles>()
    .init_resource::<sons::Sonotheque>()
    .init_resource::<sons::Sons>()
    .init_resource::<regles::Hasard>()
    .init_resource::<regles::Voie>()
    .init_resource::<biomes::Contrees>()
    .init_resource::<biomes::Climat>()
    .init_resource::<particules::Nuees>()
    .init_resource::<Partie>()
    .init_resource::<Annonce>()
    .init_resource::<monde::Semis>()
    .init_resource::<monde::Vue>()
    .init_resource::<monde::Obstacles>()
    .init_resource::<tempete::Tempete>()
    .init_resource::<train::Convoi>()
    .init_resource::<ennemis::Directeur>()
    .init_resource::<survie::Foyer>()
    .init_resource::<survie::Horde>()
    .init_resource::<survie::Record>()
    .init_resource::<sauvegarde::Reprise>()
    .init_resource::<combat::Cibles>()
    .init_resource::<unites::Selection>()
    .init_resource::<unites::Pointeur>()
    .init_resource::<unites::Registre>()
    .add_observer(interface::sur_clic)
    .add_observer(interface::executer)
    .add_observer(unites::appliquer_ordres)
    .add_observer(survivants::trancher)
    .add_systems(Startup, (monde::installer, particules::installer, survie::lire_record, sons::installer_boucles))
    .add_systems(OnEnter(Ecran::Menu), (preparer_partie, interface::ouvrir_menu).chain())
    .add_systems(OnExit(Ecran::Menu), (preparer_partie, interface::monter_tableau).chain())
    .add_systems(OnEnter(Ecran::Fin), (survie::noter_record, sauvegarde::effacer, interface::ouvrir_fin).chain())
    .add_systems(
        Update,
        (
            // Entrées : actives même en pause tactique.
            (
                interface::raccourcis,
                (
                    unites::pointer,
                    unites::selectionner,
                    unites::donner_ordres,
                    interface::affecter_par_carte,
                    train::regler,
                )
                    .chain()
                    .run_if(in_state(Ecran::EnJeu)),
            )
                .chain(),
            // Monde : la voie, le convoi et le décor, y compris derrière le menu.
            (monde::semer, train::rouler, biomes::situer, unites::se_deplacer, monde::paver, monde::nettoyer, combat::relever_cibles)
                .chain()
                .run_if(not(in_state(Ecran::Fin)).and_then(en_marche)),
            (
                tempete::evoluer,
                ennemis::diriger,
                survie::chauffer,
                survie::poursuivre,
                unites::vivre,
                survivants::incuber,
                ennemis::agir,
                unites::combattre,
                train::tourelles,
                combat::deplacer_projectiles,
                ennemis::ramasser_morts,
                unites::enterrer,
                train::entretenir,
                sauvegarde::automatique,
            )
                .chain()
                .run_if(in_state(Ecran::EnJeu).and_then(en_marche)),
            (train::fumer, combat::estomper, particules::animer).run_if(en_marche),
            (monde::piloter_camera, monde::eclairer, train::habiller, particules::peindre).chain(),
            (
                interface::survoler,
                (interface::composer, interface::actualiser, interface::montrer_bulle, interface::dessiner).run_if(in_state(Ecran::EnJeu)),
                sons::regler_boucles,
                sons::emettre,
            ),
        )
            .chain(),
    )
    .add_systems(Last, sauvegarde::a_la_fermeture.run_if(in_state(Ecran::EnJeu).and_then(on_message::<AppExit>)));
    #[cfg(feature = "demo")]
    app.add_plugins(demo::brancher);
    app.run()
}

fn en_marche(temps: Res<Time<Virtual>>) -> bool {
    !temps.is_paused()
}

/// Repart de zéro : nettoyage, ressources neuves, convoi et équipage de départ
/// (ou ceux de la partie reprise).
fn preparer_partie(
    mut commands: Commands,
    mats: Res<kit::Matieres>,
    modeles: Res<modeles::Modeles>,
    ecran: Res<State<Ecran>>,
    mut temps: ResMut<Time<Virtual>>,
    mut h: ResMut<regles::Hasard>,
    mut reprise: ResMut<sauvegarde::Reprise>,
    anciennes: Query<Entity, (With<EntiteDePartie>, Without<ChildOf>)>,
) {
    use train::Genre::*;
    temps.unpause();
    for e in &anciennes {
        commands.entity(e).despawn();
    }
    commands.insert_resource(Partie::default());
    commands.insert_resource(Annonce::default());
    commands.insert_resource(regles::Voie::default());
    let contrees = biomes::Contrees::tirer(&mut h);
    let graine = (h.f() * 4e9) as u32;
    relief::nouvelle_carte(graine, contrees.rudesses(), biomes::ETENDUE);
    relief::tracer_voie(vec![Vec2::new(-400.0, 0.0), Vec2::ZERO]);
    commands.insert_resource(contrees);
    commands.insert_resource(survie::Foyer::default());
    commands.insert_resource(survie::Horde::default());
    commands.insert_resource(biomes::Climat::default());
    commands.insert_resource(particules::Nuees::default());
    commands.insert_resource(monde::Semis::default());
    commands.insert_resource(monde::Vue::default());
    commands.insert_resource(monde::Obstacles::default());
    commands.insert_resource(tempete::Tempete::default());
    commands.insert_resource(ennemis::Directeur::default());
    commands.insert_resource(unites::Selection::default());
    // Le train du menu roule déjà.
    let cran = if *ecran.get() == Ecran::Menu { 2 } else { 1 };
    commands.insert_resource(train::Convoi { cran, ..default() });

    if let Some(s) = reprise.0.take() {
        s.restaurer(&mut commands, &mats, &modeles);
        return;
    }
    let genres = [Loco, Combat, Dortoir, Stockage, Atelier, Infirmerie, Tourelle];
    for (rang, genre) in genres.into_iter().enumerate() {
        train::atteler(&mut commands, &mats, &modeles, genre, rang);
    }
    let mut registre = unites::Registre::default();
    let equipage = [
        Classe::Fusilier, Classe::Fusilier, Classe::Mitrailleur, Classe::Sniper, Classe::Medecin,
        Classe::Mecano, Classe::Roquette,
    ];
    for (i, classe) in equipage.into_iter().enumerate() {
        let cote = if i % 2 == 0 { 5.0 } else { -5.0 };
        let p = Vec2::new(96.0 - i as f32 * 3.0, cote);
        unites::enroler(&mut commands, &mats, &modeles, &mut registre, classe, Lieu::Sol, Ordre::Tenir, p, 0.0);
    }
    commands.insert_resource(registre);
    commands.queue(embarquer_equipage);
}

/// Place l'équipage de départ à ses postes, une fois les wagons créés.
fn embarquer_equipage(world: &mut World) {
    let mut q = world.query::<(Entity, &train::Wagon)>();
    let wagon = |world: &World, q: &mut QueryState<(Entity, &train::Wagon)>, genre| q.iter(world).find(|(_, w)| w.genre == genre).map(|w| w.0);
    use train::Genre;
    // (classe, wagon, places à prendre) : le mécano en cabine tient aussi la chaudière.
    let plan = [
        (Classe::Mecano, Genre::Loco, vec![0]),
        (Classe::Medecin, Genre::Infirmerie, vec![4]),
        (Classe::Fusilier, Genre::Combat, vec![1, 2]),
        (Classe::Mitrailleur, Genre::Combat, vec![4]),
        (Classe::Sniper, Genre::Combat, vec![6]),
        (Classe::Roquette, Genre::Combat, vec![8]),
    ];
    let mut postes: Vec<(Classe, Lieu)> = vec![];
    for (classe, genre, places) in plan {
        if let Some(wagon) = wagon(world, &mut q, genre) {
            postes.extend(places.into_iter().map(|place| (classe, Lieu::ABord { wagon, place })));
        }
    }
    let mut u = world.query::<&mut unites::Unite>();
    for mut u in u.iter_mut(world) {
        if let Some(i) = postes.iter().position(|p| p.0 == u.classe) {
            u.lieu = postes.remove(i).1;
        }
    }
}
