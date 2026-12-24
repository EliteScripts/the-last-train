//! Interface : palette, boutons à icône, infobulles. Les écrans sont dans les sous-modules.

mod actions;
mod ecrans;
mod reperes;
mod tableau;

pub use actions::executer;
pub use ecrans::{ouvrir_fin, ouvrir_menu};
pub use reperes::dessiner;
pub use tableau::{actualiser, composer, monter_tableau};

use crate::{icones::*, kit::*, monde::*, partie::*, regles::*, survie::*, train::*, unites::*};
use actions::PRIX_REPARATION;
use bevy::{
    ecs::system::SystemParam,
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::{Activate, Button},
};

pub const SABLE: Color = Color::srgb(0.95, 0.77, 0.47);
const ROUILLE: Color = Color::srgb(0.93, 0.45, 0.24);
const CLAIR: Color = Color::srgb(0.95, 0.92, 0.86);
const ETEINT: Color = Color::srgb(0.70, 0.66, 0.60);
const NUIT: Color = Color::srgb(0.075, 0.07, 0.065);
const VERT: Color = Color::srgb(0.60, 0.72, 0.38);
const BLEU: Color = Color::srgb(0.45, 0.66, 0.80);
const FOND: Color = Color::srgba(0.075, 0.07, 0.065, 0.88);
const CASE: Color = Color::srgba(1.0, 0.95, 0.85, 0.07);
const SURVOL: Color = Color::srgba(1.0, 0.9, 0.7, 0.22);
const LISERE: Color = Color::srgba(1.0, 0.86, 0.62, 0.16);
const OMBRE: TextShadow = TextShadow { offset: Vec2::splat(1.5), color: Color::srgba(0.04, 0.03, 0.02, 0.85) };

#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Jouer,
    Continuer,
    Quitter,
    RetourMenu,
    Pause,
    Cran(usize),
    ChoisirUnite(Entity),
    ChoisirWagon(Entity),
    Donner(Consigne),
    Rappel,
    Atteler(Genre),
    Reparer,
    Avancer,
    Reculer,
    Detacher,
    /// Jeter au feu.
    Bruler(Denree),
    Poser(Affut),
    Expulser(Entity),
    Accueillir(Entity),
    Refuser(Entity),
    Abriter,
    Ouvrir,
}

/// Tout ce qu'un bouton à icône doit dire de lui-même.
struct Fiche {
    icone: Icone,
    touche: &'static str,
    titre: String,
    detail: String,
    prix: Option<f32>,
}

impl Action {
    fn fiche(self) -> Fiche {
        let f = |icone, touche, titre: &str, detail: &str| Fiche { icone, touche, titre: titre.into(), detail: detail.into(), prix: None };
        match self {
            Self::Jouer => f(Icone::Jouer, "", "Partir", ""),
            Self::Continuer => f(Icone::Croisiere, "", "Continuer", ""),
            Self::Quitter => f(Icone::Quitter, "", "Quitter", ""),
            Self::RetourMenu => f(Icone::Locomotive, "", "Retour au menu", ""),
            Self::Pause => f(Icone::Pause, "␣", "Pause tactique", "Le temps s'arrête, les ordres restent possibles. [Espace]"),
            Self::Cran(c) => f(
                [Icone::Arret, Icone::AuPas, Icone::Croisiere, Icone::Rapide][c],
                "",
                NOMS_CRANS[c],
                [
                    "Atteler, réparer, fouiller. La horde avance toujours.",
                    "16 km/h : l'équipage peut descendre et remonter.",
                    "36 km/h : bon compromis entre énergie et distance.",
                    "61 km/h : brûle vite, attention aux virages.",
                ][c],
            ),
            Self::ChoisirUnite(_) | Self::ChoisirWagon(_) => f(Icone::Equipage, "", "Choisir", ""),
            Self::Donner(Consigne::MonterAuPlusPres) => f(Icone::Monter, "B", "Monter à bord", "Rejoindre la meilleure place libre."),
            Self::Donner(Consigne::Escorter) => f(Icone::Escorter, "G", "Escorter", "Marcher à côté du train, au pas."),
            Self::Donner(Consigne::Arreter) => f(Icone::Tenir, "X", "Tenir", "Rester sur place et tirer à portée."),
            Self::Donner(Consigne::Dormir) => f(Icone::Dormir, "", "Aux lits", "Récupérer au dortoir, puis reprendre son poste."),
            Self::Donner(Consigne::Abri) => f(Icone::Dedans, "", "Dedans", "À l'abri dans le wagon."),
            Self::Donner(Consigne::Toit) => f(Icone::Toit, "T", "Sur le toit", "Champ de tir dégagé, mais à découvert."),
            Self::Donner(_) => f(Icone::Jouer, "", "Ordre", ""),
            Self::Rappel => f(Icone::Rappel, "R", "Tous à bord", "Rappelle ceux qui sont à terre."),
            Self::Abriter => f(Icone::Dedans, "C", "Tous dedans", "Tout l'équipage s'abrite dans les wagons."),
            Self::Ouvrir => f(Icone::Oeil, "V", "Intérieurs", "Ouvrir ou fermer les wagons."),
            Self::Atteler(g) => Fiche {
                prix: Some(g.prix()),
                ..f(g.into(), "", &format!("Wagon : {}", g.nom().to_lowercase()), g.role())
            },
            Self::Reparer => Fiche {
                prix: Some(PRIX_REPARATION),
                ..f(Icone::Mecano, "", "Réparer", "Rend 30 % de sa solidité au wagon.")
            },
            Self::Avancer => f(Icone::Avant, "", "Vers l'avant", "Échange ce wagon avec le précédent."),
            Self::Reculer => f(Icone::Arriere, "", "Vers l'arrière", "Échange ce wagon avec le suivant."),
            Self::Detacher => f(Icone::Demonter, "", "Démonter", "Rend la moitié de la ferraille et du bois à brûler."),
            Self::Bruler(d) => {
                let gain = pouvoir(d).unwrap_or(0.0) * PELLETEE;
                let risque = if d == Denree::Munitions { " Abîme la locomotive." } else { "" };
                f(d.into(), "", &format!("Brûler : {}", d.nom().to_lowercase()), &format!("{PELLETEE:.0} au feu, +{gain:.0} % d'énergie.{risque}"))
            }
            Self::Poser(a) => Fiche {
                prix: Some(a.prix()),
                ..f(a.into(), "", &format!("Tourelle : {}", a.nom().to_lowercase()), a.role())
            },
            Self::Expulser(_) => f(Icone::Debarquer, "", "Débarquer", "Laissé au bord de la voie, pour de bon."),
            Self::Accueillir(_) => f(Icone::Oui, "", "Accueillir", "Il lui faut un lit."),
            Self::Refuser(_) => f(Icone::Non, "", "Refuser", ""),
        }
    }
}

/// Police et icônes, réunies pour les systèmes qui construisent l'interface.
#[derive(SystemParam)]
pub struct Style<'w> {
    police: Res<'w, Police>,
    icones: Res<'w, Icones>,
}

impl Style<'_> {
    fn texte(&self, s: impl Into<String>, taille: f32, couleur: Color) -> (Text, TextFont, TextColor) {
        (
            Text::new(s),
            TextFont { font: self.police.0.clone().into(), font_size: FontSize::Px(taille), ..default() },
            TextColor(couleur),
        )
    }
    fn icone(&self, i: Icone, taille: f32, couleur: Color) -> impl Bundle + use<> {
        (self.icones.image(i, couleur), Node { width: px(taille), height: px(taille), flex_shrink: 0.0, ..default() })
    }
}

/// Couleurs du fond : au repos, au survol.
#[derive(Component)]
pub struct Teintes(Color, Color);

/// Titre et explication affichés au survol.
#[derive(Component)]
pub struct Infobulle(String, String);

fn colonne(ecart: f32) -> Node {
    Node { flex_direction: FlexDirection::Column, row_gap: px(ecart), ..default() }
}
fn ligne(ecart: f32) -> Node {
    Node { column_gap: px(ecart), align_items: AlignItems::Center, ..default() }
}
fn a(n: Node, top: Val, bottom: Val, left: Val, right: Val) -> Node {
    Node { position_type: PositionType::Absolute, top, bottom, left, right, ..n }
}
fn encadre(n: Node, rayon: f32) -> Node {
    Node { border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(rayon)), ..n }
}

/// Panneau : fond sombre, liseré clair, ombre portée.
fn panneau(n: Node) -> impl Bundle {
    (
        Panneau,
        encadre(n, 7.0),
        BackgroundColor(FOND),
        BorderColor::all(LISERE),
        BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.45), px(0), px(3), px(0), px(10)),
    )
}

fn bouton(action: Action, repos: Color, survol: Color, n: Node) -> impl Bundle {
    (action, Button, Hovered::default(), Teintes(repos, survol), encadre(n, 5.0), BackgroundColor(repos), BorderColor::all(Color::NONE))
}

/// Bouton large avec icône et libellé.
fn etiquette(p: &mut ChildSpawnerCommands, style: &Style, action: Action, taille: f32, encre: Color, fonds: [Color; 2]) {
    let f = action.fiche();
    let n = Node { padding: UiRect::axes(px(taille * 0.75), px(taille * 0.3)), ..ligne(taille * 0.4) };
    p.spawn(bouton(action, fonds[0], fonds[1], n)).with_children(|p| {
        p.spawn(style.icone(f.icone, taille * 0.95, encre));
        p.spawn(style.texte(f.titre, taille, encre));
    });
}

/// Bouton carré à icône : raccourci en coin, prix dessous, explication au survol.
fn tuile<'a>(p: &'a mut ChildSpawnerCommands, style: &Style, action: Action, actif: bool, empechement: &str) -> EntityCommands<'a> {
    let f = action.fiche();
    let detail = if actif || empechement.is_empty() { f.detail } else { format!("{} {empechement}", f.detail) };
    let titre = match f.prix {
        Some(prix) => format!("{}, {prix:.0} ferraille", f.titre),
        None if f.touche.is_empty() || f.touche == "␣" => f.titre,
        None => format!("{} [{}]", f.titre, f.touche),
    };
    let n = Node {
        width: px(46),
        height: px(if f.prix.is_some() { 54 } else { 44 }),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..colonne(1.0)
    };
    let encre = if actif { CLAIR } else { ETEINT.with_alpha(0.38) };
    let mut carte = p.spawn((bouton(action, CASE, if actif { SURVOL } else { CASE }, n), Infobulle(titre, detail)));
    carte.with_children(|p| {
        p.spawn(style.icone(f.icone, 25.0, encre));
        if let Some(prix) = f.prix {
            p.spawn(style.texte(format!("{prix:.0}"), 14.0, if actif { SABLE } else { encre }));
        }
        if !f.touche.is_empty() && f.touche != "␣" {
            p.spawn((
                style.texte(f.touche, 12.0, if actif { SABLE } else { encre }),
                a(Node::default(), px(1), Val::Auto, px(4), Val::Auto),
            ));
        }
    });
    carte
}

fn rangee(p: &mut ChildSpawnerCommands, contenu: impl FnOnce(&mut ChildSpawnerCommands)) {
    p.spawn(Node { flex_wrap: FlexWrap::Wrap, column_gap: px(4), row_gap: px(4), ..default() }).with_children(contenu);
}

pub fn survoler(mut q: Query<(&Hovered, &Teintes, &mut BackgroundColor), Changed<Hovered>>) {
    for (s, t, mut fond) in &mut q {
        fond.0 = if s.get() { t.1 } else { t.0 };
    }
}

// --------------------------------------------------------------------- Infobulle

#[derive(Component)]
pub struct Bulle;
/// Vrai pour le titre, faux pour l'explication.
#[derive(Component)]
pub struct LigneBulle(bool);

fn poser_bulle(commands: &mut Commands, style: &Style) {
    let n = Node { max_width: px(290), padding: UiRect::axes(px(11), px(7)), display: Display::None, ..colonne(1.0) };
    commands
        .spawn((
            EntiteDePartie,
            Bulle,
            GlobalZIndex(20),
            Pickable::IGNORE,
            encadre(a(n, px(0), Val::Auto, px(0), Val::Auto), 5.0),
            BackgroundColor(NUIT.with_alpha(0.97)),
            BorderColor::all(SABLE.with_alpha(0.55)),
        ))
        .with_children(|p| {
            p.spawn((LigneBulle(true), style.texte("", 18.0, SABLE), Pickable::IGNORE));
            p.spawn((LigneBulle(false), style.texte("", 15.0, CLAIR), Pickable::IGNORE));
        });
}

pub fn montrer_bulle(
    fenetre: Single<&Window>,
    survoles: Query<(&Hovered, &Infobulle, &UiGlobalTransform, &ComputedNode), Without<Bulle>>,
    bulle: Single<(&mut Node, &ComputedNode), (With<Bulle>, Without<LigneBulle>)>,
    mut lignes: Query<(&LigneBulle, &mut Text, &mut Node)>,
) {
    let (mut noeud, calcul) = bulle.into_inner();
    let Some((_, b, place, porteur)) = survoles.iter().find(|s| s.0.get()) else {
        noeud.display = Display::None;
        return;
    };
    for (l, mut texte, mut n) in &mut lignes {
        let voulu = if l.0 { &b.0 } else { &b.1 };
        if texte.0 != *voulu {
            texte.0.clone_from(voulu);
        }
        n.display = if voulu.is_empty() { Display::None } else { Display::Flex };
    }
    let k = calcul.inverse_scale_factor();
    let coin = place_bulle(place.translation * k, porteur.size() * k, calcul.size() * k, fenetre.size());
    noeud.display = Display::Flex;
    (noeud.left, noeud.top) = (px(coin.x), px(coin.y));
}

/// Au-dessus du bouton si possible, sinon dessous ; toujours entière dans la fenêtre.
fn place_bulle(centre: Vec2, bouton: Vec2, taille: Vec2, fenetre: Vec2) -> Vec2 {
    let haut = centre.y - bouton.y / 2.0 - taille.y - 7.0;
    let y = if haut > 8.0 { haut } else { centre.y + bouton.y / 2.0 + 7.0 };
    let x = (centre.x - taille.x / 2.0).min(fenetre.x - taille.x - 8.0).max(8.0);
    Vec2::new(x, y)
}

// ----------------------------------------------------------------------- Entrées

#[derive(Event)]
pub struct Demande(pub Action);

pub fn sur_clic(clic: On<Activate>, actions: Query<&Action>, mut commands: Commands) {
    if let Ok(a) = actions.get(clic.entity) {
        commands.trigger(Demande(*a));
    }
}

pub fn raccourcis(touches: Res<ButtonInput<KeyCode>>, ecran: Res<State<Ecran>>, mut commands: Commands) {
    let entree = touches.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]);
    let action = match ecran.get() {
        Ecran::Menu if entree => Action::Jouer,
        Ecran::Fin if entree => Action::RetourMenu,
        Ecran::EnJeu if touches.just_pressed(KeyCode::Space) => Action::Pause,
        _ => return,
    };
    commands.trigger(Demande(action));
}

/// Clic droit sur la carte d'un wagon : y envoyer la sélection.
pub fn affecter_par_carte(
    souris: Res<ButtonInput<MouseButton>>,
    cartes: Query<(&Hovered, &Action)>,
    mut commands: Commands,
) {
    if !souris.just_pressed(MouseButton::Right) {
        return;
    }
    for (s, a) in &cartes {
        if let (true, Action::ChoisirWagon(w)) = (s.get(), a) {
            commands.trigger(Commander { consigne: Consigne::Monter(*w), unites: vec![] });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_bulle_reste_dans_la_fenetre() {
        let (taille, fenetre) = (Vec2::new(280.0, 70.0), Vec2::new(1440.0, 810.0));
        let bouton = Vec2::new(46.0, 44.0);
        for centre in [Vec2::new(23.0, 22.0), Vec2::new(1417.0, 22.0), Vec2::new(23.0, 788.0), Vec2::new(1417.0, 788.0), Vec2::new(700.0, 400.0)] {
            let c = place_bulle(centre, bouton, taille, fenetre);
            let recouvre = (c + taille / 2.0 - centre).abs().cmplt((taille + bouton) / 2.0).all();
            assert!(!recouvre, "la bulle cache son bouton en {centre}");
            assert!(c.x >= 0.0 && c.y >= 0.0 && c.x + taille.x <= fenetre.x && c.y + taille.y <= fenetre.y, "{centre} -> {c}");
        }
    }
}
