//! Unités du joueur : ordres, sélection, vie à bord, combat.

use crate::{biomes::Climat, combat::*, kit::*, modeles::*, monde::*, partie::*, regles::*, relief::altitude, sons::*, tempete::*, train::*, wagons::PLANCHER};
use bevy::{picking::hover::Hovered, prelude::*};
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Classe {
    Fusilier,
    Mitrailleur,
    Sniper,
    Medecin,
    Mecano,
    Roquette,
}

/// Encombrement, santé et allure d'un équipier.
pub const RAYON: f32 = 0.8;
pub const PV_MAX: f32 = 100.0;
const ALLURE: f32 = 5.4;

impl Classe {
    pub const TOUTES: [Self; 6] = [
        Self::Fusilier, Self::Mitrailleur, Self::Sniper, Self::Medecin, Self::Mecano, Self::Roquette,
    ];
    pub fn nom(self) -> &'static str {
        ["Fusilier", "Mitrailleur", "Sniper", "Médecin", "Mécano", "Roquettes"][self as usize]
    }
    pub fn arme(self) -> Arme {
        let a = |degats, delai, portee, dispersion, vitesse, plombs, souffle, cout, son| Arme {
            degats, delai, portee, dispersion, vitesse, plombs, souffle, cout, son,
        };
        match self {
            Self::Fusilier => a(10.0, 0.32, 48.0, 0.025, 95.0, 1, 0.0, 0.04, Son::Tir),
            Self::Mitrailleur => a(8.0, 0.12, 52.0, 0.045, 95.0, 1, 0.0, 0.03, Son::Tir),
            Self::Sniper => a(80.0, 1.6, 95.0, 0.004, 170.0, 1, 0.0, 0.15, Son::TirLourd),
            Self::Medecin => a(8.0, 0.4, 34.0, 0.03, 90.0, 1, 0.0, 0.03, Son::Tir),
            Self::Mecano => a(9.0, 0.95, 26.0, 0.09, 75.0, 6, 0.0, 0.1, Son::TirLourd),
            Self::Roquette => a(130.0, 3.6, 64.0, 0.015, 55.0, 1, 4.5, 1.0, Son::TirLourd),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lieu {
    Sol,
    ABord { wagon: Entity, place: usize },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ordre {
    Tenir,
    Aller(Vec2),
    Attaquer(Entity),
    Embarquer(Entity),
    /// Accompagne le train : retard sur le nez du convoi, écart latéral.
    Escorter { recul: f32, lateral: f32 },
    Recolter(Entity),
}

/// Seuil où l'infection devient visible.
pub const FIEVRE: f32 = 0.4;

#[derive(Component)]
pub struct Unite {
    pub nom: String,
    pub classe: Classe,
    pub pv: f32,
    pub energie: f32,
    pub ordre: Ordre,
    pub lieu: Lieu,
    pub vel: Vec2,
    pub rang: u32,
    recharge: f32,
    /// Poste quitté pour aller dormir, repris au réveil.
    poste: Option<Entity>,
    /// Dernier wagon occupé en service, regagné au rappel général.
    attache: Option<Entity>,
    /// À l'intérieur d'un wagon : hors d'atteinte.
    dedans: bool,
    /// Peut faire feu d'où il est.
    tire: bool,
    /// Position le long du train (mètres derrière le nez) ; négative à terre.
    rail: f32,
    /// Hauteur et écart latéral dans le wagon.
    coin: Vec2,
    /// 0 = sain, 1 = transformé.
    pub infection: f32,
    distance_dite: bool,
}

impl Unite {
    pub fn poste(&self) -> Option<Entity> {
        self.poste
    }
    pub fn reprendre_poste(&mut self, poste: Option<Entity>, attache: Option<Entity>) {
        (self.poste, self.attache) = (poste, attache);
    }
    pub fn expose(&self) -> bool {
        !self.dedans && self.pv > 0.0
    }
    pub fn repos(&self) -> bool {
        self.dedans
    }
    /// Part des dégâts réellement subie.
    pub fn protection(&self, convoi: &Convoi) -> f32 {
        match self.lieu {
            Lieu::ABord { wagon, .. } => match convoi.info(wagon).map(|w| w.genre) {
                Some(Genre::Combat) => 0.4,
                _ => 0.75,
            },
            Lieu::Sol => 1.0,
        }
    }
}

const NOMS: [&str; 28] = [
    "Boris", "Mara", "Inès", "Théo", "Naïma", "Kofi", "Lou", "Sacha", "Igor", "Zélie", "Marek", "Aïcha",
    "Bruno", "Yuna", "Oscar", "Selma", "Viktor", "Jade", "Ismaël", "Nora", "Pavel", "Rosa", "Dimitri",
    "Alma", "Hugo", "Lina", "Samir", "Greta",
];

#[derive(Resource, Default)]
pub struct Registre(u32);

impl Registre {
    pub fn depuis(n: u32) -> Self {
        Self(n)
    }
    /// Nombre d'équipiers enrôlés depuis le départ.
    pub fn compte(&self) -> u32 {
        self.0
    }
}

pub fn enroler(
    commands: &mut Commands,
    mats: &Matieres,
    modeles: &Modeles,
    registre: &mut Registre,
    classe: Classe,
    lieu: Lieu,
    ordre: Ordre,
    p: Vec2,
    infection: f32,
) -> (Entity, String) {
    let rang = registre.0;
    registre.0 += 1;
    let nom = NOMS[rang as usize % NOMS.len()].to_string();
    let entite = commands.spawn((
        EntiteDePartie,
        Unite {
            // Fatigue décalée, pour que l'équipage dorme par roulement et non tous ensemble.
            nom: nom.clone(), classe, pv: PV_MAX, energie: 100.0 - (rang % 6) as f32 * 11.0, ordre, lieu, vel: Vec2::ZERO, rang,
            recharge: 0.0, poste: None, attache: None, dedans: false, tire: true, rail: -1.0,
            coin: Vec2::ZERO, infection, distance_dite: false,
        },
        modeles.get(Cle::Unite(classe)),
        MeshMaterial3d(mats.peint.clone()),
        Transform::from_translation(sol(p)),
        Visibility::default(),
    )).id();
    (entite, nom)
}

/// Où s'installer dans un wagon.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cote {
    Libre,
    Dedans,
    Toit,
}

/// Places déjà prises dans les wagons.
#[derive(Default)]
pub struct Occupation(HashSet<(Entity, usize)>);

impl Occupation {
    pub fn relever<'a>(unites: impl Iterator<Item = &'a Unite>) -> Self {
        Self(
            unites
                .filter_map(|u| match u.lieu {
                    Lieu::ABord { wagon, place } => Some((wagon, place)),
                    Lieu::Sol => None,
                })
                .collect(),
        )
    }
    pub fn libre(&self, w: &InfoWagon, cote: Cote) -> Option<usize> {
        let p = w.genre.places();
        if w.epave && w.genre != Genre::Loco {
            return None;
        }
        let vide = |i: &usize| !self.0.contains(&(w.entite, *i));
        let (dedans, toit) = (0..p.dedans, p.dedans..p.nombre());
        // Sans précision : au poste de tir, sauf là où l'intérieur est l'intérêt du wagon.
        let abri = matches!(w.genre, Genre::Loco | Genre::Infirmerie | Genre::Atelier);
        match cote {
            Cote::Dedans => { dedans }.find(vide),
            Cote::Toit => { toit }.find(vide),
            Cote::Libre if abri => dedans.chain(toit).find(vide),
            Cote::Libre => toit.chain(dedans).find(vide),
        }
    }
    pub fn compte(&self, w: Entity) -> usize {
        self.0.iter().filter(|x| x.0 == w).count()
    }
    fn installer(&mut self, u: &mut Unite, w: &InfoWagon, cote: Cote) -> bool {
        let Some(place) = self.libre(w, cote) else { return false };
        if let Lieu::ABord { wagon, place } = u.lieu {
            self.0.remove(&(wagon, place));
        }
        self.0.insert((w.entite, place));
        u.lieu = Lieu::ABord { wagon: w.entite, place };
        if w.genre != Genre::Dortoir {
            u.attache = Some(w.entite);
        }
        u.ordre = Ordre::Tenir;
        u.vel = Vec2::ZERO;
        true
    }
}

// -------------------------------------------------------------------- Vie à bord

/// Fatigue, faim, soins et relève automatique vers les lits.
pub fn vivre(
    time: Res<Time>,
    convoi: Res<Convoi>,
    climat: Res<Climat>,
    mut partie: ResMut<Partie>,
    mut annonce: ResMut<Annonce>,
    mut unites: Query<(&Transform, &mut Unite)>,
) {
    let dt = time.delta_secs();
    let bouches = unites.iter().len();
    let nourris = partie.user(Denree::Vivres, bouches as f32 * 0.011 * dt);
    if !nourris && annonce.reste <= 0.0 && bouches > 0 {
        annonce.alerter("Plus de vivres : l'équipage s'affaiblit");
    }
    let medecins: Vec<Vec3> = unites
        .iter()
        .filter(|u| u.1.classe == Classe::Medecin)
        .map(|u| u.0.translation)
        .collect();
    let mut occupation = Occupation::relever(unites.iter().map(|u| u.1));

    for (t, mut u) in &mut unites {
        let genre = match u.lieu {
            Lieu::ABord { wagon, .. } => convoi.info(wagon).map(|w| w.genre),
            Lieu::Sol => None,
        };
        let mut soin = 0.0;
        if medecins.iter().any(|m| m.distance(t.translation) < 8.0) {
            soin += 3.0;
        }
        match genre {
            Some(Genre::Infirmerie) if u.dedans => soin += 5.0,
            Some(Genre::Dortoir) if u.dedans => soin += 0.6,
            _ => {}
        }
        if !nourris {
            soin -= 0.25;
        }
        if u.lieu == Lieu::Sol {
            soin -= climat.fiche().dehors;
        }
        u.pv = (u.pv + soin * dt).min(PV_MAX);
        let gain: f32 = match genre {
            Some(Genre::Dortoir) if u.dedans => 2.6,
            Some(Genre::Infirmerie) if u.dedans => 1.6,
            _ => -0.24 * climat.fiche().fatigue,
        };
        let bilan = if nourris { gain } else { gain.min(0.5) - 0.2 };
        u.energie = (u.energie + bilan * dt).clamp(0.0, 100.0);

        // Relève : les plus fatigués vont dormir, puis reprennent leur poste.
        let au_lit = u.dedans && genre == Some(Genre::Dortoir);
        if u.lieu != Lieu::Sol && !au_lit && u.energie < 14.0 {
            let Lieu::ABord { wagon, .. } = u.lieu else { continue };
            let lit = convoi.wagons.iter().find(|w| w.genre == Genre::Dortoir && occupation.libre(w, Cote::Dedans).is_some());
            if let Some(w) = lit {
                occupation.installer(&mut u, w, Cote::Dedans);
                u.poste = Some(wagon);
            }
        } else if u.energie > 96.0
            && au_lit
            && let Some(w) = u.poste.take().and_then(|p| convoi.info(p))
        {
            occupation.installer(&mut u, w, Cote::Libre);
        }
    }
}

/// Exécute les ordres de déplacement et place ceux qui sont à bord.
pub fn se_deplacer(
    mut commands: Commands,
    time: Res<Time>,
    convoi: Res<Convoi>,
    voie: Res<Voie>,
    obstacles: Res<Obstacles>,
    cibles: Res<Cibles>,
    mut partie: ResMut<Partie>,
    mut annonce: ResMut<Annonce>,
    mut sons: ResMut<Sons>,
    wagons: Query<&Transform, (With<Wagon>, Without<Unite>)>,
    mut butins: Query<(&Transform, &mut Butin), Without<Unite>>,
    mut unites: Query<(Entity, &mut Transform, &mut Unite)>,
) {
    let dt = time.delta_secs();
    let mut occupation = Occupation::relever(unites.iter().map(|u| u.2));
    let mut places: Vec<(Vec2, f32)> = vec![];
    let mut pris: Vec<Entity> = vec![];

    for (e, mut t, mut u) in &mut unites {
        if let Lieu::ABord { wagon, place } = u.lieu {
            if let Some(i) = convoi.wagons.iter().position(|w| w.entite == wagon) {
                let info = &convoi.wagons[i];
                let vise = info.genre.place(place);
                u.dedans = place < info.genre.places().dedans;
                u.tire = !u.dedans || info.genre == Genre::Combat;
                u.vel = convoi.vel(info);
                let but = 6.6 + i as f32 * PAS_WAGON - vise.x;
                if u.rail < 0.0 {
                    // Monte depuis le sol, à hauteur du plancher.
                    u.rail = but;
                    u.coin = Vec2::new(0.4, DEMI.y + 0.4);
                }
                // On marche d'un wagon à l'autre par l'intérieur, sans se téléporter.
                let ecart = but - u.rail;
                let marche = ecart.abs() > 0.05;
                u.rail += ecart.clamp(-4.5 * dt, 4.5 * dt);
                let coin = if ecart.abs() > 1.6 { Vec2::new(PLANCHER, 0.45) } else { Vec2::new(vise.y, vise.z) };
                let reste = coin - u.coin;
                u.coin += reste.clamp_length_max(4.0 * dt);
                let j = ((u.rail / PAS_WAGON) as usize).min(convoi.wagons.len() - 1);
                let Ok(w) = wagons.get(convoi.wagons[j].entite) else { continue };
                let pas = if marche { (time.elapsed_secs() * 12.0 + u.rang as f32).sin().abs() * 0.10 } else { 0.0 };
                t.translation = w.transform_point(Vec3::new(6.6 + j as f32 * PAS_WAGON - u.rail, u.coin.x + pas, u.coin.y));
                let pose = if marche {
                    cap(if ecart > 0.0 { std::f32::consts::PI } else { 0.0 })
                } else if info.genre.couche(place) {
                    // Allongé sur le dos, tête vers l'avant
                    cap(std::f32::consts::PI) * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)
                } else if u.dedans && !u.tire {
                    // Au travail : chauffeur face au foyer, mécano face à l'établi
                    cap(if info.genre == Genre::Loco { 0.0 } else { -std::f32::consts::FRAC_PI_2 })
                } else {
                    continue;
                };
                t.rotation = t.rotation.slerp(w.rotation * pose, (dt * 9.0).min(1.0));
                continue;
            }
            // Wagon détaché : l'unité se retrouve à terre.
            u.lieu = Lieu::Sol;
        }
        (u.dedans, u.tire, u.rail) = (false, true, -1.0);
        let p = plan(t.translation);
        let r = RAYON;
        let forme = if u.energie < 20.0 { 0.65 } else { 1.0 };
        let mut allure = ALLURE * forme;
        let mut but = None;
        let mut suivi = Vec2::ZERO;

        match u.ordre {
            Ordre::Tenir => {}
            Ordre::Aller(q) => {
                if p.distance(q) < 0.8 {
                    u.ordre = Ordre::Tenir;
                } else {
                    but = Some(q);
                }
            }
            Ordre::Attaquer(cible) => match cibles.0.iter().find(|c| c.entite == cible) {
                Some(c) => {
                    let q = plan(c.centre);
                    if p.distance(q) > u.classe.arme().portee * 0.85 || !obstacles.vue_libre(p, q) {
                        but = Some(q);
                    }
                }
                None => u.ordre = Ordre::Tenir,
            },
            Ordre::Embarquer(w) => match convoi.info(w) {
                Some(info) => {
                    allure *= 1.25;
                    if info.rect.distance(p) < r + 1.3
                        && convoi.vitesse < 7.5
                        && !occupation.installer(&mut u, info, Cote::Libre)
                    {
                        // Complet : on tente le wagon libre le plus proche.
                        u.ordre = wagon_libre(&convoi, &occupation, p).map_or(Ordre::Tenir, Ordre::Embarquer);
                    }
                    if u.lieu == Lieu::Sol {
                        suivi = convoi.vel(info);
                        but = Some(info.rect.plus_proche(p) + suivi * 0.5);
                    }
                }
                None => u.ordre = Ordre::Tenir,
            },
            Ordre::Escorter { recul, lateral } => {
                let q = voie.en(convoi.s - recul);
                let avant = Vec2::from_angle(q.cap);
                suivi = avant * convoi.vitesse;
                but = Some(q.p + avant.perp() * lateral + suivi * 0.3);
            }
            Ordre::Recolter(b) => match butins.get_mut(b) {
                Ok((bt, mut butin)) if !pris.contains(&b) => {
                    let q = plan(bt.translation);
                    if p.distance(q) > r + 1.6 {
                        but = Some(q);
                    } else {
                        butin.progres += dt * if u.classe == Classe::Mecano { 0.8 } else { 0.4 };
                        if butin.progres >= 1.0 {
                            u.ordre = Ordre::Tenir;
                            let d = butin.denree;
                            let n = partie.ranger(d, butin.quantite);
                            if n < 1.0 {
                                butin.progres = 0.0;
                                annonce.alerter("Stockage plein : attelez un wagon de stockage");
                                continue;
                            }
                            let texte = format!("+{n:.0} {}", d.nom().to_lowercase());
                            annonce.dire(texte);
                            sons.jouer(Son::Butin);
                            pris.push(b);
                            commands.entity(b).despawn();
                        }
                    }
                }
                _ => u.ordre = Ordre::Tenir,
            },
        }
        if u.lieu != Lieu::Sol {
            continue;
        }

        let voulu = but.map_or(Vec2::ZERO, |but| {
            // Le train est plein : on en fait le tour, on ne le traverse pas.
            let but = convoi.contourner(p, but, r).unwrap_or(but);
            let ecart = obstacles.contourner(p, but, r) - p;
            (ecart * 2.0 + suivi).clamp_length_max(allure)
        });
        u.vel = u.vel.lerp(voulu, (dt * 9.0).min(1.0));
        let mut q = obstacles.degager(p + u.vel * dt, r * 0.8);
        q = convoi.bloquer(q, r * 0.8);
        for (autre, ra) in &places {
            let (ecart, mini) = (q - *autre, r + ra);
            if ecart.length_squared() < mini * mini {
                q += ecart.normalize_or(Vec2::Y) * (mini - ecart.length()) * 0.3;
            }
        }
        places.push((q, r));
        if u.vel.length() > 0.6 {
            t.rotation = t.rotation.slerp(cap(u.vel.to_angle()), (dt * 7.0).min(1.0));
        }
        let pas = (time.elapsed_secs() * 13.0 + u.rang as f32).sin().abs() * u.vel.length() * 0.03;
        t.translation = sol(q) + Vec3::Y * pas;

        // Prévenir avant de perdre quelqu'un dans le désert.
        let d = convoi.plus_proche(q).map_or(0.0, |w| w.1);
        if d > 420.0 {
            annonce.alerter(format!("{} s'est perdu dans le désert", u.nom));
            commands.entity(e).despawn();
        } else if d > 170.0 && !u.distance_dite {
            u.distance_dite = true;
            annonce.alerter(format!("{} se fait distancer !", u.nom));
        } else if d < 100.0 {
            u.distance_dite = false;
        }
    }
}

pub fn wagon_libre(convoi: &Convoi, occ: &Occupation, p: Vec2) -> Option<Entity> {
    convoi
        .wagons
        .iter()
        .filter(|w| occ.libre(w, Cote::Libre).is_some())
        // Les postes d'abord : les lits servent au repos.
        .min_by_key(|w| (matches!(w.genre, Genre::Dortoir | Genre::Infirmerie), w.rect.distance(p) as i32))
        .map(|w| w.entite)
}

pub fn combattre(
    mut commands: Commands,
    time: Res<Time>,
    mats: Res<Matieres>,
    obstacles: Res<Obstacles>,
    cibles: Res<Cibles>,
    tempete: Res<Tempete>,
    mut partie: ResMut<Partie>,
    mut h: ResMut<Hasard>,
    mut sons: ResMut<Sons>,
    mut unites: Query<(&mut Transform, &mut Unite)>,
) {
    let dt = time.delta_secs();
    for (mut t, mut u) in &mut unites {
        u.recharge -= dt;
        if !u.tire || u.pv <= 0.0 {
            continue;
        }
        let mut arme = u.classe.arme();
        arme.portee *= 1.0 - 0.45 * tempete.intensite;
        if u.dedans {
            // Champ réduit derrière une meurtrière
            arme.portee *= 0.8;
        }
        let a_bord = u.lieu != Lieu::Sol;
        let o = t.translation + Vec3::Y * 1.4;
        let forcee = match u.ordre {
            Ordre::Attaquer(e) => cibles.0.iter().find(|c| {
                c.entite == e && c.centre.distance(o) < arme.portee && obstacles.vue_libre(plan(o), plan(c.centre))
            }),
            _ => None,
        };
        let Some(c) = forcee.or_else(|| cibles.meilleure(o, arme.portee, &obstacles)) else { continue };
        // Pas de roquette au contact : elle blesserait surtout les nôtres.
        if arme.souffle > 0.0 && c.centre.distance(o) < arme.souffle {
            continue;
        }
        let point = anticiper(o, c.centre, c.vel, arme.vitesse);
        if a_bord || u.vel.length() < 1.0 {
            t.rotation = t.rotation.slerp(cap(plan(point - o).to_angle()), (dt * 10.0).min(1.0));
        }
        if u.recharge > 0.0 {
            continue;
        }
        u.recharge = arme.delai * h.entre(0.9, 1.15) * if u.energie < 20.0 { 1.8 } else { 1.0 };
        if !partie.user(Denree::Munitions, arme.cout) {
            // Munitions de fortune : bien plus lent, et pas d'explosif.
            u.recharge *= 4.0;
            if arme.souffle > 0.0 {
                continue;
            }
        }
        if !a_bord && u.vel.length() > 2.0 {
            arme.dispersion *= 1.8;
        }
        u.energie = (u.energie - 0.02).max(0.0);
        tirer(&mut commands, &mats, &mut h, o, point, &arme, true);
        sons.jouer(arme.son);
    }
}

pub fn enterrer(
    mut commands: Commands,
    mats: Res<Matieres>,
    mut h: ResMut<Hasard>,
    mut annonce: ResMut<Annonce>,
    mut sons: ResMut<Sons>,
    mut suivant: ResMut<NextState<Ecran>>,
    unites: Query<(Entity, &Transform, &Unite)>,
) {
    let mut vivants = 0;
    for (e, t, u) in &unites {
        if u.pv > 0.0 {
            vivants += 1;
            continue;
        }
        tache(&mut commands, &mats, &mut h, &mats.sang, t.translation, 2.0, 60.0);
        annonce.alerter(format!("Perdu : {}", u.nom));
        sons.jouer(Son::Alerte);
        commands.entity(e).despawn();
    }
    // Le dernier équipier peut aussi avoir disparu transformé ou débarqué.
    if vivants == 0 {
        suivant.set(Ecran::Fin);
    }
}

// ------------------------------------------------------------- Sélection et ordres

#[derive(Resource, Default)]
pub struct Selection {
    pub unites: Vec<Entity>,
    pub wagon: Option<Entity>,
    /// Coin de départ du rectangle, en pixels.
    pub depart: Option<Vec2>,
    pub groupes: [Vec<Entity>; 9],
    dernier_clic: f32,
}

/// Ce qui se trouve sous le curseur.
#[derive(Resource, Default)]
pub struct Pointeur {
    pub ecran: Vec2,
    pub sol: Option<Vec2>,
    pub interface: bool,
    pub unite: Option<Entity>,
    pub wagon: Option<Entity>,
    pub ennemi: Option<Entity>,
    pub butin: Option<Entity>,
}

/// Panneau d'interface : bloque les clics vers le monde.
#[derive(Component)]
#[require(Hovered)]
pub struct Panneau;

pub fn pointer(
    fenetre: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    convoi: Res<Convoi>,
    cibles: Res<Cibles>,
    vue: Res<Vue>,
    mut pointeur: ResMut<Pointeur>,
    panneaux: Query<&Hovered, With<Panneau>>,
    unites: Query<(Entity, &Transform, &Unite)>,
    butins: Query<(Entity, &Transform), With<Butin>>,
) {
    *pointeur = Pointeur { ecran: pointeur.ecran, ..default() };
    let Some(c) = fenetre.cursor_position() else { return };
    pointeur.ecran = c;
    pointeur.interface = panneaux.iter().any(|h| h.get());
    let (camera, place) = *camera;
    let Ok(rayon) = camera.viewport_to_world(place, c) else { return };
    let niveau = |y: f32| rayon.plane_intersection_point(Vec3::Y * y, InfinitePlane3d::new(Vec3::Y)).map(plan);
    // Le rayon rencontre le relief : on affine l'altitude en quelques passes.
    let au_niveau = |haut: f32| {
        let mut p = niveau(altitude(convoi.centre()) + haut)?;
        for _ in 0..10 {
            p = p.lerp(niveau(altitude(p) + haut)?, 0.7);
        }
        Some(p)
    };
    pointeur.sol = au_niveau(0.0);
    if pointeur.interface {
        return;
    }
    // Distance à l'écran, avec une tolérance confortable même de très loin.
    let ecart = |p: Vec3| camera.world_to_viewport(place, p).map_or(f32::MAX, |v| v.distance(c));
    let proche = |it: &mut dyn Iterator<Item = (Entity, Vec3)>, max: f32| {
        it.map(|(e, p)| (ecart(p), e)).filter(|x| x.0 < max).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    };
    pointeur.unite = proche(
        &mut unites.iter().filter(|u| vue.coupe() || !u.2.repos()).map(|(e, t, _)| (e, t.translation + Vec3::Y)),
        16.0,
    );
    pointeur.ennemi = proche(&mut cibles.0.iter().map(|c| (c.entite, c.centre)), 20.0);
    pointeur.butin = proche(&mut butins.iter().map(|(e, t)| (e, t.translation + Vec3::Y)), 20.0);
    pointeur.wagon = au_niveau(2.0)
        .and_then(|p| convoi.plus_proche(p))
        .filter(|w| w.1 < 0.6)
        .map(|w| w.0.entite);
}

pub fn selectionner(
    time: Res<Time<Real>>,
    souris: Res<ButtonInput<MouseButton>>,
    touches: Res<ButtonInput<KeyCode>>,
    pointeur: Res<Pointeur>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut sel: ResMut<Selection>,
    unites: Query<(Entity, &Transform, &Unite)>,
) {
    sel.unites.retain(|e| unites.contains(*e));
    let ajout = touches.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let ctrl = touches.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    const CHIFFRES: [KeyCode; 9] = [
        KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5,
        KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9,
    ];
    for (i, k) in CHIFFRES.iter().enumerate() {
        if touches.just_pressed(*k) {
            if ctrl {
                sel.groupes[i] = sel.unites.clone();
            } else if !sel.groupes[i].is_empty() {
                sel.unites = sel.groupes[i].iter().copied().filter(|e| unites.contains(*e)).collect();
                sel.wagon = None;
            }
        }
    }
    if touches.just_pressed(KeyCode::Tab) {
        sel.unites = unites.iter().filter(|u| !u.2.repos()).map(|u| u.0).collect();
        sel.wagon = None;
    }
    if touches.just_pressed(KeyCode::Escape) {
        sel.unites.clear();
        sel.wagon = None;
    }

    if souris.just_pressed(MouseButton::Left) && !pointeur.interface {
        sel.depart = Some(pointeur.ecran);
    }
    if !souris.just_released(MouseButton::Left) {
        return;
    }
    let Some(depart) = sel.depart.take() else { return };
    if !ajout {
        sel.unites.clear();
    }
    sel.wagon = None;
    let (camera, place) = *camera;
    let choix: Vec<Entity> = if depart.distance(pointeur.ecran) > 6.0 {
        let zone = Rect::from_corners(depart, pointeur.ecran);
        unites
            .iter()
            .filter(|(_, t, u)| {
                !u.repos()
                    && camera.world_to_viewport(place, t.translation + Vec3::Y).is_ok_and(|v| zone.contains(v))
            })
            .map(|u| u.0)
            .collect()
    } else if let Some(e) = pointeur.unite {
        let maintenant = time.elapsed_secs();
        let double = maintenant - sel.dernier_clic < 0.35;
        sel.dernier_clic = maintenant;
        match unites.get(e) {
            // Double clic : toutes les unités de même classe.
            Ok((_, _, u)) if double => {
                unites.iter().filter(|a| a.2.classe == u.classe && !a.2.repos()).map(|a| a.0).collect()
            }
            _ => vec![e],
        }
    } else {
        sel.wagon = pointeur.wagon;
        vec![]
    };
    for e in choix {
        if !sel.unites.contains(&e) {
            sel.unites.push(e);
        }
    }
}

/// Consigne donnée à la sélection, par clic droit, touche ou bouton.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Consigne {
    Aller(Vec2),
    Attaquer(Entity),
    Recolter(Entity),
    Monter(Entity),
    /// Rejoindre la meilleure place libre.
    MonterAuPlusPres,
    Escorter,
    Arreter,
    Dormir,
    /// À l'intérieur, à l'abri des tirs et du sable.
    Abri,
    Toit,
}

#[derive(Event)]
pub struct Commander {
    pub consigne: Consigne,
    /// Vide : la sélection courante.
    pub unites: Vec<Entity>,
}

pub fn donner_ordres(
    mut commands: Commands,
    souris: Res<ButtonInput<MouseButton>>,
    touches: Res<ButtonInput<KeyCode>>,
    pointeur: Res<Pointeur>,
    sel: Res<Selection>,
    unites: Query<(Entity, &Unite)>,
) {
    let mut donner = |consigne, unites| commands.trigger(Commander { consigne, unites });
    if touches.just_pressed(KeyCode::KeyR) {
        // Rappel général : tous ceux qui sont à terre.
        let a_terre = unites.iter().filter(|(_, u)| u.lieu == Lieu::Sol);
        donner(Consigne::MonterAuPlusPres, a_terre.map(|u| u.0).collect());
    }
    if touches.just_pressed(KeyCode::KeyC) {
        // Tout le monde à l'abri, sélection ou non.
        donner(Consigne::Abri, unites.iter().map(|u| u.0).collect());
    }
    if sel.unites.is_empty() {
        return;
    }
    if touches.just_pressed(KeyCode::KeyT) {
        donner(Consigne::Toit, vec![]);
    }
    if touches.just_pressed(KeyCode::KeyG) {
        donner(Consigne::Escorter, vec![]);
    }
    if touches.just_pressed(KeyCode::KeyX) {
        donner(Consigne::Arreter, vec![]);
    }
    if touches.just_pressed(KeyCode::KeyB) {
        donner(Consigne::MonterAuPlusPres, vec![]);
    }
    if souris.just_pressed(MouseButton::Right) && !pointeur.interface {
        let p = &*pointeur;
        let consigne = match (p.ennemi, p.butin, p.wagon, p.sol) {
            (Some(e), ..) => Consigne::Attaquer(e),
            (_, Some(b), ..) => Consigne::Recolter(b),
            (_, _, Some(w), _) => Consigne::Monter(w),
            (_, _, _, Some(q)) => Consigne::Aller(q),
            _ => return,
        };
        donner(consigne, vec![]);
    }
}

pub fn appliquer_ordres(
    ordre: On<Commander>,
    convoi: Res<Convoi>,
    sel: Res<Selection>,
    mut annonce: ResMut<Annonce>,
    mut sons: ResMut<Sons>,
    butins: Query<(Entity, &Transform), (With<Butin>, Without<Unite>)>,
    mut unites: Query<(Entity, &mut Transform, &mut Unite)>,
) {
    let liste = if ordre.unites.is_empty() { &sel.unites } else { &ordre.unites };
    let mut occupation = Occupation::relever(unites.iter().map(|u| u.2));
    let membres: Vec<(Entity, Vec2)> =
        liste.iter().filter_map(|e| unites.get(*e).ok()).map(|(e, t, _)| (e, plan(t.translation))).collect();
    let n = membres.len();
    if n == 0 {
        return;
    }
    let depart = membres.iter().map(|m| m.1).sum::<Vec2>() / n as f32;
    // Plusieurs ramasseurs : chacun prend une caisse différente autour de la première.
    let mut caisses: Vec<Entity> = vec![];
    if let Consigne::Recolter(b) = ordre.consigne
        && let Ok((_, bt)) = butins.get(b)
    {
        let mut v: Vec<_> = butins
            .iter()
            .map(|(e, t)| (t.translation.distance(bt.translation), e))
            .filter(|x| x.0 < 40.0)
            .collect();
        v.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        caisses = v.into_iter().map(|x| x.1).collect();
    }
    let (mut refus, mut complet) = (false, false);
    for (i, (e, _)) in membres.iter().enumerate() {
        let Ok((_, mut t, mut u)) = unites.get_mut(*e) else { continue };
        u.poste = None;
        let a_terre = u.lieu == Lieu::Sol;
        let nouveau = match ordre.consigne {
            Consigne::Aller(q) => {
                let place = formation(n, 2.4, (q - depart).to_angle())[i];
                Ordre::Aller(q + place)
            }
            Consigne::Attaquer(c) => Ordre::Attaquer(c),
            Consigne::Recolter(_) => {
                if caisses.is_empty() {
                    continue;
                }
                Ordre::Recolter(caisses[i % caisses.len()])
            }
            Consigne::Arreter => Ordre::Tenir,
            Consigne::Escorter => Ordre::Escorter {
                recul: 4.0 + (i / 2) as f32 * 3.0,
                lateral: if i % 2 == 0 { 8.0 } else { -8.0 },
            },
            Consigne::Monter(_) | Consigne::MonterAuPlusPres | Consigne::Dormir | Consigne::Abri | Consigne::Toit => {
                let cote = match ordre.consigne {
                    Consigne::Abri | Consigne::Dormir => Cote::Dedans,
                    Consigne::Toit => Cote::Toit,
                    _ => Cote::Libre,
                };
                if u.dedans && ordre.consigne == Consigne::Abri {
                    continue;
                }
                let p = plan(t.translation);
                let voulu = match ordre.consigne {
                    Consigne::Monter(w) => {
                        convoi.info(w).filter(|w| occupation.libre(w, cote).is_some()).map(|w| w.entite)
                    }
                    Consigne::Dormir => convoi
                        .wagons
                        .iter()
                        .find(|w| w.genre == Genre::Dortoir && occupation.libre(w, cote).is_some())
                        .map(|w| w.entite),
                    Consigne::Abri | Consigne::Toit if !a_terre => {
                        // Son propre wagon d'abord, sinon le plus proche.
                        let libres = convoi.wagons.iter().filter(|w| occupation.libre(w, cote).is_some());
                        libres.min_by_key(|w| w.rect.distance(p) as i32).map(|w| w.entite)
                    }
                    // Au rappel, chacun regagne le wagon qu'il a quitté.
                    _ if a_terre => u
                        .attache
                        .and_then(|a| convoi.info(a))
                        .filter(|w| occupation.libre(w, cote).is_some())
                        .map(|w| w.entite),
                    _ => None,
                };
                let cible = voulu.or_else(|| {
                    complet |= ordre.consigne != Consigne::MonterAuPlusPres;
                    a_terre.then(|| wagon_libre(&convoi, &occupation, p)).flatten()
                });
                match cible.and_then(|c| convoi.info(c)) {
                    // On circule d'un wagon à l'autre par l'intérieur du train.
                    Some(w) if !a_terre => {
                        occupation.installer(&mut u, w, cote);
                        continue;
                    }
                    Some(w) => Ordre::Embarquer(w.entite),
                    None => {
                        complet = true;
                        continue;
                    }
                }
            }
        };
        // Tenir et attaquer se font aussi depuis le train ; le reste oblige à descendre.
        let descendre = !matches!(nouveau, Ordre::Tenir | Ordre::Attaquer(_));
        if let (Lieu::ABord { wagon, .. }, true) = (u.lieu, descendre) {
            if convoi.vitesse > 6.0 {
                refus = true;
                continue;
            }
            if let Some(w) = convoi.info(wagon) {
                let but = match nouveau {
                    Ordre::Aller(q) => q,
                    Ordre::Recolter(b) => butins.get(b).map_or(depart, |b| plan(b.1.translation)),
                    Ordre::Escorter { lateral, .. } => {
                        w.rect.centre + Vec2::from_angle(w.rect.cap).perp() * lateral
                    }
                    _ => depart,
                };
                let l = w.rect.local(but);
                let cote = if l.y < 0.0 { -1.0 } else { 1.0 };
                let x = (i as f32 * 1.7).rem_euclid(9.0) - 4.5;
                let bord = Vec2::new(x, cote * (DEMI.y + RAYON + 0.8));
                t.translation = sol(w.rect.centre + Vec2::from_angle(w.rect.cap).rotate(bord));
            }
            u.lieu = Lieu::Sol;
        }
        u.ordre = nouveau;
    }
    if refus {
        annonce.alerter("Trop rapide pour descendre : passez au pas [A]");
    } else if complet {
        annonce.dire("Plus de place dans ce wagon");
    }
    sons.jouer(Son::Clic);
}
