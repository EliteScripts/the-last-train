//! Menu et écran de fin.

use super::*;

const AIDE: [(Icone, &str, &str); 14] = [
    (Icone::Equipage, "Clic gauche", "Choisir, ou encadrer un groupe"),
    (Icone::Tenir, "Clic droit", "Aller, attaquer, récupérer, monter à bord"),
    (Icone::Compteur, "A / E", "Ralentir, accélérer le train"),
    (Icone::Pause, "Espace", "Pause tactique, les ordres restent possibles"),
    (Icone::Rappel, "R", "Rappel général à bord"),
    (Icone::Dedans, "C", "Tout le monde à l'intérieur"),
    (Icone::Toit, "T", "La sélection monte sur le toit"),
    (Icone::Oeil, "V", "Ouvrir ou fermer les wagons"),
    (Icone::Escorter, "G", "Escorter le train"),
    (Icone::Monter, "B / X", "Monter au plus près, tenir la position"),
    (Icone::Combat, "Ctrl + 1 à 9", "Former un groupe, 1 à 9 pour le rappeler"),
    (Icone::Infirmerie, "Tab", "Choisir tout le monde"),
    (Icone::Monde, "Z Q S D", "Déplacer la vue, molette pour zoomer"),
    (Icone::Locomotive, "F", "Suivre ou lâcher le train"),
];

const ACCENT: [Color; 2] = [SABLE, Color::srgb(1.0, 0.88, 0.62)];

fn chiffre(p: &mut ChildSpawnerCommands, style: &Style, i: Icone, texte: String, taille: f32, c: Color) {
    p.spawn(ligne(10.0)).with_children(|p| {
        p.spawn(style.icone(i, taille * 1.1, c));
        p.spawn(style.texte(texte, taille, c));
    });
}

pub fn ouvrir_menu(mut commands: Commands, style: Style, record: Res<Record>) {
    commands
        .spawn((
            DespawnOnExit(Ecran::Menu),
            Node { width: px(720), height: percent(100), justify_content: JustifyContent::Center, padding: UiRect::left(px(54)), ..colonne(5.0) },
            BackgroundGradient::from(LinearGradient::to_right(vec![
                ColorStop::new(NUIT.with_alpha(0.93), percent(0)),
                ColorStop::new(NUIT.with_alpha(0.84), percent(66)),
                ColorStop::new(NUIT.with_alpha(0.0), percent(100)),
            ])),
        ))
        .with_children(|p| {
            p.spawn(style.texte("THE LAST TRAIN", 80.0, SABLE));
            p.spawn(style.texte("La horde suit la voie. Nourrissez la chaudière, survivez.", 22.0, CLAIR));
            if record.secondes > 0.0 {
                chiffre(p, &style, Icone::Record, format!("Record de survie : {}", duree(record.secondes)), 20.0, SABLE);
            }
            p.spawn(Node { height: px(14), ..default() });
            p.spawn(ligne(12.0)).with_children(|p| {
                if crate::sauvegarde::charger().is_some() {
                    etiquette(p, &style, Action::Continuer, 28.0, NUIT, ACCENT);
                }
                etiquette(p, &style, Action::Jouer, 28.0, NUIT, ACCENT);
                etiquette(p, &style, Action::Quitter, 22.0, CLAIR, [CASE, SURVOL]);
            });
            p.spawn(Node { height: px(14), ..default() });
            for (icone, touche, effet) in AIDE {
                p.spawn(ligne(10.0)).with_children(|p| {
                    p.spawn(style.icone(icone, 19.0, ETEINT));
                    p.spawn((
                        encadre(Node { width: px(96), justify_content: JustifyContent::Center, ..default() }, 4.0),
                        BackgroundColor(CASE),
                        BorderColor::all(LISERE),
                    ))
                    .with_child(style.texte(touche, 16.0, SABLE));
                    p.spawn(style.texte(effet, 18.0, CLAIR));
                });
            }
        });
}

pub fn ouvrir_fin(mut commands: Commands, style: Style, partie: Res<Partie>, convoi: Res<Convoi>, semis: Res<Semis>, record: Res<Record>) {
    let villes = partie.villes_passees as usize + semis.villes.iter().filter(|v| v.0 < convoi.s).count();
    commands
        .spawn((
            DespawnOnExit(Ecran::Fin),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            GlobalZIndex(30),
            BackgroundColor(NUIT.with_alpha(0.65)),
        ))
        .with_children(|p| {
            p.spawn(panneau(Node { padding: UiRect::axes(px(38), px(28)), ..colonne(9.0) })).with_children(|p| {
                p.spawn(style.texte("PLUS PERSONNE À BORD", 52.0, ROUILLE));
                chiffre(p, &style, Icone::Horloge, format!("Vous avez tenu {}", duree(partie.survie)), 34.0, SABLE);
                let (bilan, teinte) = if record.battu {
                    ("Nouveau record !".into(), VERT)
                } else {
                    (format!("Record : {}", duree(record.secondes)), ETEINT)
                };
                chiffre(p, &style, Icone::Record, bilan, 21.0, teinte);
                chiffre(p, &style, Icone::Route, format!("{:.1} km parcourus", partie.distance(convoi.s) / 1000.0), 21.0, CLAIR);
                chiffre(p, &style, Icone::Ville, format!("{villes} villes traversées"), 21.0, CLAIR);
                chiffre(p, &style, Icone::Sniper, format!("{} ennemis abattus", partie.elimines), 21.0, CLAIR);
                p.spawn(Node { height: px(6), ..default() });
                p.spawn(ligne(0.0)).with_children(|p| etiquette(p, &style, Action::RetourMenu, 24.0, NUIT, ACCENT));
            });
        });
}
