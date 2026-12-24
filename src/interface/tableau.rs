//! Tableau de bord : unités, convoi, stocks, régulateur, panneau de contexte.

use super::*;
use crate::{biomes::Climat, survivants::*, tempete::*};

/// Conteneur dont le contenu est refait quand sa signature change.
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Zone {
    Unites,
    Convoi,
    Contexte,
    Rescapes,
}

#[derive(Component, Clone, Copy)]
pub enum Champ {
    Stock(Denree),
    Capacite,
    Vitesse,
    Limite,
    Ville,
    Heure,
    Distance,
    Biome,
    Energie,
    Horde,
    Annonce,
    Consigne,
}

#[derive(Component)]
pub struct Regulateur;
/// Entité mesurée ; vrai pour l'énergie, faux pour la santé.
#[derive(Component)]
pub struct Jauge(Entity, bool);
#[derive(Component)]
pub struct Cadre(Entity);
#[derive(Component)]
pub struct JaugeFoyer;
#[derive(Component)]
pub struct Lasso;
#[derive(Component)]
pub struct VoileSable;

const CREUX: Color = Color::srgba(1.0, 1.0, 1.0, 0.12);
const CARTE: Color = Color::srgba(0.28, 0.24, 0.18, 0.92);

fn teinte(d: Denree) -> Color {
    rgb([0xb9bcc2, 0xc98f55, 0xe8c04c, 0x9fbf62, 0x9db4c4][d as usize])
}

/// Icône suivie d'une valeur tenue à jour.
fn mesure(p: &mut ChildSpawnerCommands, style: &Style, i: Icone, c: Color, champ: Champ, taille: f32, bulle: (&str, &str)) {
    p.spawn((ligne(6.0), Hovered::default(), Infobulle(bulle.0.into(), bulle.1.into()))).with_children(|p| {
        p.spawn(style.icone(i, taille * 1.05, c));
        p.spawn((champ, style.texte("", taille, CLAIR), TextLayout::no_wrap()));
    });
}

pub fn monter_tableau(mut commands: Commands, style: Style) {
    commands.spawn((
        EntiteDePartie,
        VoileSable,
        a(Node { width: percent(100), height: percent(100), ..default() }, px(0), Val::Auto, px(0), Val::Auto),
        BackgroundColor(Color::NONE),
        Pickable::IGNORE,
    ));
    commands.spawn((
        EntiteDePartie,
        Lasso,
        Node { position_type: PositionType::Absolute, border: UiRect::all(px(1)), display: Display::None, ..default() },
        BorderColor::all(SABLE),
        BackgroundColor(SABLE.with_alpha(0.10)),
        Pickable::IGNORE,
    ));
    // Unités, en haut à gauche
    commands.spawn((
        EntiteDePartie,
        Panneau,
        Zone::Unites,
        a(Node { flex_wrap: FlexWrap::Wrap, max_width: px(380), column_gap: px(4), row_gap: px(4), ..default() }, px(10), Val::Auto, px(10), Val::Auto),
    ));
    // Annonces, au centre
    commands
        .spawn((
            EntiteDePartie,
            a(Node { width: percent(100), align_items: AlignItems::Center, ..colonne(3.0) }, px(64), Val::Auto, px(0), Val::Auto),
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((Champ::Annonce, style.texte("", 28.0, SABLE), OMBRE, Pickable::IGNORE));
            p.spawn((Champ::Consigne, style.texte("", 21.0, ROUILLE), OMBRE, Pickable::IGNORE));
            p.spawn((Panneau, Zone::Rescapes, colonne(6.0)));
        });
    // Stocks et voyage, en haut à droite
    commands
        .spawn((
            EntiteDePartie,
            panneau(a(Node { padding: UiRect::axes(px(14), px(7)), ..colonne(3.0) }, px(10), Val::Auto, Val::Auto, px(10))),
        ))
        .with_children(|p| {
            p.spawn(ligne(16.0)).with_children(|p| {
                for d in Denree::TOUTES {
                    let usage = match d {
                        Denree::Charbon | Denree::Bois => "Nourrit la chaudière.",
                        Denree::Munitions => "Usées par l'équipage et les tourelles.",
                        Denree::Vivres => "Mangés en continu par l'équipage.",
                        Denree::Ferraille => "Paie wagons, tourelles et réparations.",
                    };
                    mesure(p, &style, d.into(), teinte(d), Champ::Stock(d), 21.0, (d.nom(), usage));
                }
                mesure(p, &style, Icone::Stockage, ETEINT, Champ::Capacite, 17.0, ("Stockage", "Place utilisée. Un wagon de stockage en ajoute 300."));
            });
            p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..ligne(16.0) }).with_children(|p| {
                mesure(p, &style, Icone::Horloge, SABLE, Champ::Heure, 16.0, ("Survie", "Temps tenu depuis le départ."));
                mesure(p, &style, Icone::Route, SABLE, Champ::Distance, 16.0, ("Distance", "Le danger augmente avec les kilomètres."));
                mesure(p, &style, Icone::Monde, SABLE, Champ::Biome, 16.0, ("Région", "Chaque région a son climat et ses dangers."));
                mesure(p, &style, Icone::Ville, SABLE, Champ::Ville, 16.0, ("Prochaine ville", "Caisses à fouiller, survivants, zombies."));
            });
        });
    // Contexte, en bas à gauche
    commands.spawn((
        EntiteDePartie,
        Zone::Contexte,
        panneau(a(Node { width: px(326), padding: UiRect::all(px(11)), ..colonne(6.0) }, Val::Auto, px(10), px(10), Val::Auto)),
    ));
    // Convoi, en bas au centre
    commands
        .spawn((
            EntiteDePartie,
            a(Node { justify_content: JustifyContent::Center, ..default() }, Val::Auto, px(10), px(346), px(234)),
            Pickable::IGNORE,
        ))
        .with_child((
            Panneau,
            Zone::Convoi,
            Node { flex_wrap: FlexWrap::WrapReverse, justify_content: JustifyContent::Center, column_gap: px(4), row_gap: px(4), ..default() },
        ));
    // Conduite, en bas à droite
    commands
        .spawn((
            EntiteDePartie,
            panneau(a(Node { width: px(220), padding: UiRect::all(px(11)), ..colonne(6.0) }, Val::Auto, px(10), Val::Auto, px(10))),
        ))
        .with_children(|p| {
            mesure(p, &style, Icone::Compteur, SABLE, Champ::Vitesse, 33.0, ("Vitesse", "Dépend de l'allure, de l'énergie et de la pente. [A] [E]"));
            mesure(p, &style, Icone::Virage, ETEINT, Champ::Limite, 17.0, ("Voie devant", "Au-delà de cette vitesse, le virage abîme les wagons."));
            mesure(p, &style, Icone::Horde, ETEINT, Champ::Horde, 17.0, ("La horde", "Elle suit la voie et accélère avec le temps."));
            rangee(p, |p| {
                for i in 0..CRANS.len() {
                    tuile(p, &style, Action::Cran(i), true, "").insert(Regulateur);
                }
            });
            mesure(p, &style, Icone::Flamme, ROUILLE, Champ::Energie, 17.0, ("Énergie", "Un équipier en cabine nourrit le feu tout seul."));
            p.spawn((
                Node { width: percent(100), height: px(8), border_radius: BorderRadius::all(px(4)), overflow: Overflow::clip(), ..default() },
                BackgroundColor(CREUX),
            ))
            .with_child((
                JaugeFoyer,
                Node { width: percent(100), height: percent(100), border_radius: BorderRadius::all(px(4)), ..default() },
                BackgroundColor(ROUILLE),
            ));
            rangee(p, |p| {
                for d in Denree::TOUTES.into_iter().filter(|d| pouvoir(*d).is_some()) {
                    tuile(p, &style, Action::Bruler(d), true, "");
                }
            });
            p.spawn((Node { width: percent(100), height: px(1), ..default() }, BackgroundColor(LISERE)));
            rangee(p, |p| {
                for action in [Action::Pause, Action::Rappel, Action::Abriter, Action::Ouvrir] {
                    tuile(p, &style, action, true, "");
                }
            });
        });
    poser_bulle(&mut commands, &style);
}

// ---------------------------------------------------------------- Contenu variable

fn jauge(p: &mut ChildSpawnerCommands, cible: Entity, energie: bool) {
    let n = |l: Val| Node { width: l, height: px(4), border_radius: BorderRadius::all(px(2)), ..default() };
    p.spawn((n(percent(100)), BackgroundColor(CREUX))).with_child((
        Jauge(cible, energie),
        n(percent(100)),
        BackgroundColor(if energie { BLEU } else { VERT }),
    ));
}

fn lieu(u: &Unite, convoi: &Convoi) -> &'static str {
    if u.infection >= FIEVRE {
        return "FIÈVRE";
    }
    match u.lieu {
        Lieu::ABord { wagon, .. } => convoi.info(wagon).map_or("", |w| w.genre.nom()),
        Lieu::Sol => match u.ordre {
            Ordre::Escorter { .. } => "Escorte",
            Ordre::Embarquer(_) => "Embarque",
            Ordre::Recolter(_) => "Récupère",
            Ordre::Attaquer(_) => "Attaque",
            Ordre::Aller(_) => "En marche",
            Ordre::Tenir => "Au sol",
        },
    }
}

pub fn composer(
    mut commands: Commands,
    style: Style,
    convoi: Res<Convoi>,
    partie: Res<Partie>,
    sel: Res<Selection>,
    zones: Query<(Entity, &Zone)>,
    unites: Query<(Entity, &Unite)>,
    wagons: Query<&Wagon>,
    rescapes: Query<(Entity, &Transform, &Rescape)>,
    places: Query<(&Transform, &Unite)>,
    mut memoire: Local<[(Option<Entity>, String); 4]>,
) {
    let mut liste: Vec<_> = unites.iter().collect();
    liste.sort_unstable_by_key(|u| u.1.rang);
    let occupation = Occupation::relever(liste.iter().map(|u| u.1));
    let arrete = convoi.vitesse < 0.5;
    let ferraille = partie.a(Denree::Ferraille);
    let choisies: Vec<_> = liste.iter().filter(|u| sel.unites.contains(&u.0)).collect();
    let a_pied = || places.iter().filter(|u| u.1.lieu == Lieu::Sol).map(|u| plan(u.0.translation));
    let demandes: Vec<_> = rescapes.iter().filter(|r| a_portee(plan(r.1.translation), &convoi, a_pied())).take(2).collect();
    let medecin = liste.iter().any(|u| u.1.classe == Classe::Medecin && u.1.infection < FIEVRE);
    let etat_convoi = || {
        let un = |w: &InfoWagon| {
            let affuts = wagons.get(w.entite).map(|x| x.affuts).unwrap_or_default();
            format!("{}{}{}{affuts:?}", w.entite, w.epave, occupation.compte(w.entite))
        };
        convoi.wagons.iter().map(un).collect::<String>()
    };
    // Seul compte ce que la ferraille permet d'acheter : pas de reconstruction à chaque caisse.
    let achats = || {
        let prix = Genre::TOUS.iter().map(|g| g.prix()).chain(Affut::TOUS.iter().map(|a| a.prix())).chain([PRIX_REPARATION]);
        prix.map(|x| if ferraille >= x { '1' } else { '0' }).collect::<String>()
    };

    for (zone, genre) in &zones {
        // La signature résume tout ce que la zone affiche, hors jauges.
        let signature = match genre {
            Zone::Unites => liste.iter().map(|(e, u)| format!("{e}{}", lieu(u, &convoi))).collect::<String>(),
            Zone::Convoi => etat_convoi(),
            Zone::Rescapes => demandes.iter().map(|r| format!("{}{medecin}", r.0)).collect(),
            Zone::Contexte => format!(
                "{:?}{:?}{arrete}{}{}{}",
                sel.unites, sel.wagon, achats(),
                choisies.iter().map(|u| lieu(u.1, &convoi)).collect::<String>(),
                etat_convoi(),
            ),
        };
        let m = &mut memoire[*genre as usize];
        if m.0 == Some(zone) && m.1 == signature {
            continue;
        }
        *m = (Some(zone), signature);
        commands.entity(zone).despawn_related::<Children>().with_children(|p| match genre {
            Zone::Unites => {
                for (e, u) in &liste {
                    carte_unite(p, &style, &convoi, *e, u);
                }
            }
            Zone::Convoi => {
                for w in convoi.wagons.iter().rev() {
                    let affuts = wagons.get(w.entite).map(|x| x.affuts).unwrap_or_default();
                    carte_wagon(p, &style, w, occupation.compte(w.entite), affuts);
                }
            }
            Zone::Rescapes => {
                for (e, _, r) in &demandes {
                    p.spawn(panneau(Node { padding: UiRect::axes(px(16), px(9)), align_items: AlignItems::Center, ..colonne(6.0) })).with_children(|p| {
                        p.spawn(ligne(9.0)).with_children(|p| {
                            p.spawn(style.icone(r.classe.into(), 25.0, SABLE));
                            p.spawn(style.texte(format!("Un survivant demande à monter : {}", r.classe.nom().to_lowercase()), 20.0, SABLE));
                        });
                        p.spawn(style.texte(format!("Il {}.", r.signe), 17.0, CLAIR));
                        let (i, avis, c) = match (medecin, r.infecte) {
                            (true, true) => (Icone::Infection, "Le médecin est formel : il est infecté.", ROUILLE),
                            (true, false) => (Icone::Medecin, "Le médecin l'a examiné : il est sain.", VERT),
                            (false, _) => (Icone::Infection, "Sans médecin, impossible d'être sûr.", ETEINT),
                        };
                        p.spawn(ligne(7.0)).with_children(|p| {
                            p.spawn(style.icone(i, 17.0, c));
                            p.spawn(style.texte(avis, 16.0, c));
                        });
                        p.spawn(ligne(8.0)).with_children(|p| {
                            etiquette(p, &style, Action::Accueillir(*e), 18.0, CLAIR, [CASE, SURVOL]);
                            etiquette(p, &style, Action::Refuser(*e), 18.0, CLAIR, [CASE, SURVOL]);
                        });
                    });
                }
            }
            Zone::Contexte => {
                if !choisies.is_empty() {
                    contexte_unites(p, &style, &convoi, &choisies);
                } else if let Some((e, w)) = sel.wagon.and_then(|e| wagons.get(e).ok().map(|w| (e, w))) {
                    let a_bord: Vec<_> = liste
                        .iter()
                        .filter(|u| matches!(u.1.lieu, Lieu::ABord { wagon, .. } if wagon == e))
                        .collect();
                    contexte_wagon(p, &style, w, &a_bord, arrete, ferraille);
                } else {
                    contexte_convoi(p, &style, &convoi, &liste, arrete, ferraille);
                }
            }
        });
    }
}

fn carte_unite(p: &mut ChildSpawnerCommands, style: &Style, convoi: &Convoi, e: Entity, u: &Unite) {
    let malade = u.infection >= FIEVRE;
    let n = Node { width: px(59), padding: UiRect::axes(px(6), px(4)), align_items: AlignItems::Center, ..colonne(2.0) };
    let arme = u.classe.arme();
    let detail = format!("{}. Portée {:.0} m, {:.0} dégâts/s.", lieu(u, convoi), arme.portee, arme.degats * arme.plombs as f32 / arme.delai);
    p.spawn((
        Cadre(e),
        bouton(Action::ChoisirUnite(e), FOND, CARTE, n),
        Infobulle(format!("{}, {}", u.nom, u.classe.nom().to_lowercase()), detail),
    ))
    .with_children(|p| {
        p.spawn(style.icone(u.classe.into(), 24.0, if malade { ROUILLE } else { CLAIR }));
        p.spawn((style.texte(lieu(u, convoi), 11.0, if malade { ROUILLE } else { ETEINT }), TextLayout::no_wrap()));
        jauge(p, e, false);
        jauge(p, e, true);
        if malade {
            p.spawn((
                a(Node::default(), px(2), Val::Auto, Val::Auto, px(3)),
            ))
            .with_child(style.icone(Icone::Infection, 14.0, ROUILLE));
        }
    });
}

fn carte_wagon(p: &mut ChildSpawnerCommands, style: &Style, w: &InfoWagon, a_bord: usize, affuts: [Option<Affut>; 2]) {
    let n = Node { width: px(98), padding: UiRect::axes(px(7), px(4)), ..colonne(2.0) };
    let encre = if w.epave { ROUILLE } else { CLAIR };
    let detail = if w.epave { "Hors service : à réparer." } else { w.genre.role() };
    p.spawn((
        Cadre(w.entite),
        bouton(Action::ChoisirWagon(w.entite), FOND, CARTE, n),
        Infobulle(w.genre.nom().into(), format!("{detail} Clic droit : y envoyer la sélection.")),
    ))
    .with_children(|p| {
        p.spawn(ligne(3.0)).with_children(|p| {
            p.spawn(style.icone(w.genre.into(), 22.0, encre));
            p.spawn(style.texte(format!("{a_bord}/{}", w.genre.places().nombre()), 15.0, ETEINT));
            for t in affuts.into_iter().flatten() {
                p.spawn(style.icone(t.into(), 12.0, SABLE));
            }
        });
        p.spawn((style.texte(w.genre.nom(), 13.0, encre), TextLayout::no_wrap()));
        jauge(p, w.entite, false);
    });
}

fn titre(p: &mut ChildSpawnerCommands, style: &Style, i: Icone, texte: String, detail: String) {
    p.spawn(ligne(10.0)).with_children(|p| {
        p.spawn(style.icone(i, 32.0, SABLE));
        p.spawn(colonne(0.0)).with_children(|p| {
            p.spawn(style.texte(texte, 22.0, SABLE));
            p.spawn((style.texte(detail, 15.0, ETEINT), Node { max_width: px(256), ..default() }));
        });
    });
}

fn contexte_unites(p: &mut ChildSpawnerCommands, style: &Style, convoi: &Convoi, choisies: &[&(Entity, &Unite)]) {
    if let [(_, u)] = choisies {
        let arme = u.classe.arme();
        let detail = format!("{}, portée {:.0} m, {:.0} dégâts/s", lieu(u, convoi), arme.portee, arme.degats * arme.plombs as f32 / arme.delai);
        titre(p, style, u.classe.into(), format!("{}, {}", u.nom, u.classe.nom().to_lowercase()), detail);
        if u.infection >= FIEVRE {
            p.spawn(ligne(7.0)).with_children(|p| {
                p.spawn(style.icone(Icone::Infection, 18.0, ROUILLE));
                p.spawn(style.texte("Infecté : à soigner vite ou à débarquer", 16.0, ROUILLE));
            });
        }
    } else {
        titre(p, style, Icone::Equipage, format!("{} équipiers", choisies.len()), "Clic droit : aller, attaquer, récupérer".into());
        p.spawn(ligne(12.0)).with_children(|p| {
            for c in Classe::TOUTES {
                let n = choisies.iter().filter(|u| u.1.classe == c).count();
                if n > 0 {
                    p.spawn(ligne(4.0)).with_children(|p| {
                        p.spawn(style.icone(c.into(), 19.0, CLAIR));
                        p.spawn(style.texte(n.to_string(), 17.0, CLAIR));
                    });
                }
            }
        });
    }
    rangee(p, |p| {
        for c in [Consigne::MonterAuPlusPres, Consigne::Escorter, Consigne::Arreter, Consigne::Toit, Consigne::Abri, Consigne::Dormir] {
            tuile(p, style, Action::Donner(c), true, "");
        }
        if let [(e, _)] = choisies {
            tuile(p, style, Action::Expulser(*e), true, "");
        }
    });
}

const SANS_LE_SOU: &str = "Pas assez de ferraille.";
const EN_MARCHE: &str = "Train à l'arrêt seulement.";

fn contexte_wagon(p: &mut ChildSpawnerCommands, style: &Style, w: &Wagon, a_bord: &[&(Entity, &Unite)], arrete: bool, ferraille: f32) {
    let nom = format!("{}{}", w.genre.nom(), if w.epave { ", hors service" } else { "" });
    titre(p, style, w.genre.into(), nom, w.genre.role().into());
    if !a_bord.is_empty() {
        rangee(p, |p| {
            for (e, u) in a_bord {
                let n = Node { padding: UiRect::axes(px(7), px(3)), ..ligne(5.0) };
                p.spawn(bouton(Action::ChoisirUnite(*e), CASE, SURVOL, n)).with_children(|p| {
                    p.spawn(style.icone(u.classe.into(), 17.0, CLAIR));
                    p.spawn(style.texte(u.nom.clone(), 15.0, CLAIR));
                });
            }
        });
    }
    rangee(p, |p| {
        tuile(p, style, Action::Reparer, ferraille >= PRIX_REPARATION, SANS_LE_SOU);
        for t in Affut::TOUS.into_iter().filter(|_| w.genre.affuts().len() > w.affuts.iter().flatten().count()) {
            tuile(p, style, Action::Poser(t), ferraille >= t.prix(), SANS_LE_SOU);
        }
    });
    if w.rang > 0 {
        rangee(p, |p| {
            for action in [Action::Reculer, Action::Avancer, Action::Detacher] {
                tuile(p, style, action, arrete, EN_MARCHE);
            }
        });
    }
}

fn contexte_convoi(p: &mut ChildSpawnerCommands, style: &Style, convoi: &Convoi, liste: &[(Entity, &Unite)], arrete: bool, ferraille: f32) {
    let a_terre = liste.iter().filter(|u| u.1.lieu == Lieu::Sol).count();
    let detail = if arrete { "Atteler un wagon, prix en ferraille" } else { "Atteler un wagon : train à l'arrêt" };
    titre(p, style, Icone::Locomotive, "Convoi".into(), detail.into());
    p.spawn(ligne(14.0)).with_children(|p| {
        let bilan = [
            (Icone::Equipage, format!("{}", liste.len())),
            (Icone::Dortoir, format!("{}", convoi.lits())),
            (Icone::Debarquer, format!("{a_terre}")),
            (Icone::Locomotive, format!("{} / {WAGONS_MAX}", convoi.wagons.len())),
        ];
        let sens = ["Équipage", "Lits", "À terre", "Wagons"];
        for ((i, n), s) in bilan.into_iter().zip(sens) {
            p.spawn((ligne(5.0), Hovered::default(), Infobulle(s.into(), String::new()))).with_children(|p| {
                p.spawn(style.icone(i, 18.0, ETEINT));
                p.spawn(style.texte(n, 17.0, CLAIR));
            });
        }
    });
    rangee(p, |p| {
        for g in Genre::TOUS.into_iter().skip(1) {
            tuile(p, style, Action::Atteler(g), arrete && ferraille >= g.prix(), if arrete { SANS_LE_SOU } else { EN_MARCHE });
        }
    });
}

pub fn actualiser(
    time: Res<Time<Real>>,
    temps: Res<Time<Virtual>>,
    (partie, tempete, climat, convoi, voie, semis, sel, pointeur, foyer, horde): (
        Res<Partie>,
        Res<Tempete>,
        Res<Climat>,
        Res<Convoi>,
        Res<Voie>,
        Res<Semis>,
        Res<Selection>,
        Res<Pointeur>,
        Res<Foyer>,
        Res<Horde>,
    ),
    mut braise: Single<(&mut Node, &mut BackgroundColor), (With<JaugeFoyer>, Without<Jauge>, Without<Regulateur>, Without<VoileSable>, Without<Lasso>)>,
    mut annonce: ResMut<Annonce>,
    mut champs: Query<(&Champ, &mut Text, &mut TextColor)>,
    mut jauges: Query<(&Jauge, &mut Node, &mut BackgroundColor), Without<Lasso>>,
    mut crans: Query<(&Action, &Hovered, &mut BackgroundColor), (With<Regulateur>, Without<Jauge>)>,
    mut cadres: Query<(&Cadre, &mut BorderColor)>,
    mut voile: Single<&mut BackgroundColor, (With<VoileSable>, Without<Jauge>, Without<Regulateur>)>,
    mut lasso: Single<&mut Node, With<Lasso>>,
    unites: Query<&Unite>,
    wagons: Query<&Wagon>,
) {
    if !temps.is_paused() {
        annonce.reste -= time.delta_secs();
    }
    let virage = voie.prochain_virage(convoi.s, CRANS[3], 260.0);
    for (champ, mut texte, mut couleur) in &mut champs {
        let (t, c) = match champ {
            Champ::Stock(d) => (format!("{:.0}", partie.a(*d)), if partie.a(*d) < 20.0 { ROUILLE } else { CLAIR }),
            Champ::Capacite => {
                let plein = partie.total() > partie.capacite - 1.0;
                (format!("{:.0} / {:.0}", partie.total(), partie.capacite), if plein { ROUILLE } else { ETEINT })
            }
            Champ::Heure => (duree(partie.survie), CLAIR),
            Champ::Distance => (format!("{:.1} km", partie.distance(convoi.s) / 1000.0), CLAIR),
            Champ::Energie => (
                format!("{:.0} %{}", foyer.energie, if foyer.chauffeur { "" } else { "  sans chauffeur" }),
                if foyer.energie < 30.0 { ROUILLE } else { CLAIR },
            ),
            Champ::Horde => {
                let d = horde.retard(&convoi);
                (format!("{d:.0} m, {:.0} km/h", horde.allure * 3.6), if d < 250.0 { ROUILLE } else { ETEINT })
            }
            Champ::Biome => (climat.fiche().nom.into(), SABLE),
            Champ::Vitesse => (
                if convoi.en_panne { "En panne".into() } else { format!("{:.0} km/h", convoi.vitesse * 3.6) },
                if convoi.en_panne { ROUILLE } else { CLAIR },
            ),
            Champ::Limite => match virage {
                Some((d, l)) => {
                    let danger = convoi.vitesse > l && d < 90.0;
                    let ou = if d < 5.0 { "ici".into() } else { format!("{d:.0} m") };
                    (format!("{ou}, {:.0} km/h", l * 3.6), if danger { ROUILLE } else { SABLE })
                }
                None if convoi.pente.abs() > 0.015 => {
                    let sens = if convoi.pente > 0.0 { "Montée" } else { "Descente" };
                    (format!("{sens} {:.0} %", convoi.pente.abs() * 100.0), if convoi.pente > 0.03 { SABLE } else { ETEINT })
                }
                None => ("Voie droite".into(), ETEINT),
            },
            Champ::Ville => {
                let suivante = semis.villes.iter().find(|v| v.0 + 120.0 > convoi.s);
                (
                    suivante.map_or(String::new(), |(s, nom)| {
                        if (s - convoi.s).abs() < 125.0 { nom.clone() } else { format!("{nom} à {:.0} m", s - convoi.s) }
                    }),
                    CLAIR,
                )
            }
            Champ::Annonce => {
                let alpha = (annonce.reste * 1.5).clamp(0.0, 1.0);
                // Vidé une fois éteint, sinon son ombre resterait visible.
                let t = if alpha > 0.0 { annonce.texte.clone() } else { String::new() };
                (t, if annonce.alerte { ROUILLE } else { SABLE }.with_alpha(alpha))
            }
            Champ::Consigne => (
                if temps.is_paused() {
                    "PAUSE TACTIQUE [Espace]"
                } else if tempete.etat == Etat::Active && convoi.vitesse > CRANS[2] + 0.5 {
                    "Tempête : ralentir [A]"
                } else if tempete.etat == Etat::Active && unites.iter().any(|u| u.lieu == Lieu::Sol) {
                    "La tempête blesse ceux qui sont dehors [R]"
                } else {
                    ""
                }
                .into(),
                ROUILLE,
            ),
        };
        if texte.0 != t {
            texte.0 = t;
        }
        couleur.set_if_neq(TextColor(c));
    }
    for (j, mut noeud, mut fond) in &mut jauges {
        let part = match (unites.get(j.0), wagons.get(j.0)) {
            (Ok(u), _) if j.1 => u.energie / 100.0,
            (Ok(u), _) => u.pv / PV_MAX,
            (_, Ok(w)) => w.pv / w.pv_max,
            _ => 0.0,
        }
        .clamp(0.0, 1.0);
        noeud.width = percent(part * 100.0);
        if !j.1 {
            fond.0 = if part > 0.6 { VERT } else if part > 0.3 { SABLE } else { ROUILLE };
        }
    }
    for (action, survol, mut fond) in &mut crans {
        fond.0 = if *action == Action::Cran(convoi.cran) { ROUILLE.with_alpha(0.75) } else if survol.get() { SURVOL } else { CASE };
    }
    for (c, mut bord) in &mut cadres {
        let actif = sel.unites.contains(&c.0) || sel.wagon == Some(c.0);
        bord.set_if_neq(BorderColor::all(if actif { SABLE } else { LISERE }));
    }
    braise.0.width = percent(foyer.energie);
    braise.1.0 = if foyer.energie < 30.0 { ROUILLE } else { SABLE };
    let brume = climat.mixe(|f| f.brume.into());
    voile.0 = Color::linear_rgba(brume.x, brume.y, brume.z, 0.16 * tempete.intensite);
    match sel.depart.filter(|d| d.distance(pointeur.ecran) > 6.0) {
        Some(d) => {
            let (min, max) = (d.min(pointeur.ecran), d.max(pointeur.ecran));
            lasso.display = Display::Flex;
            (lasso.left, lasso.top) = (px(min.x), px(min.y));
            (lasso.width, lasso.height) = (px(max.x - min.x), px(max.y - min.y));
        }
        None => lasso.display = Display::None,
    }
}
