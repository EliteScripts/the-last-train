//! Le convoi : marche sur la voie, wagons, places, réparations.

use crate::{combat::*, kit::*, modeles::*, monde::*, particules::particule, partie::*, regles::*, sons::*, survie::Foyer, unites::*, wagons::{PLANCHER, TOIT}};
use bevy::{light::NotShadowCaster, prelude::*};

pub const PAS_WAGON: f32 = 13.2;
pub const DEMI: Vec2 = Vec2::new(6.0, 1.65);
pub const WAGONS_MAX: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Genre {
    Loco,
    Dortoir,
    Stockage,
    Combat,
    Infirmerie,
    Atelier,
    Tourelle,
}

/// Tourelles à poser sur les toits.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Affut {
    Mitrailleuse,
    Canon,
    LanceFlammes,
}

impl Affut {
    pub const TOUS: [Self; 3] = [Self::Mitrailleuse, Self::Canon, Self::LanceFlammes];
    pub fn nom(self) -> &'static str {
        ["Mitrailleuse", "Canon", "Lance-flammes"][self as usize]
    }
    pub fn prix(self) -> f32 {
        [45.0, 85.0, 60.0][self as usize]
    }
    pub fn role(self) -> &'static str {
        ["Tir rapide, portée 60 m.", "Obus explosif, portée 78 m, lent.", "Brûle les groupes au contact, portée 17 m."][self as usize]
    }
    fn arme(self) -> Arme {
        let base = Classe::Mitrailleur.arme();
        match self {
            Self::Mitrailleuse => Arme { degats: 12.0, delai: 0.17, portee: 60.0, dispersion: 0.03, cout: 0.05, ..base },
            Self::Canon => Arme {
                degats: 110.0, delai: 3.2, portee: 78.0, dispersion: 0.012, vitesse: 85.0, souffle: 4.2, cout: 1.0,
                son: Son::TirLourd, ..base
            },
            Self::LanceFlammes => Arme { degats: 7.0, delai: 0.06, portee: 17.0, dispersion: 0.12, vitesse: 26.0, cout: 0.03, ..base },
        }
    }
}

/// Ce qu'un wagon peut accueillir : d'abord les places à l'intérieur, puis celles du toit.
pub struct Places {
    pub dedans: usize,
    pub toit: usize,
}

impl Places {
    pub fn nombre(&self) -> usize {
        self.dedans + self.toit
    }
}

impl Genre {
    pub const TOUS: [Self; 7] = [
        Self::Loco, Self::Dortoir, Self::Stockage, Self::Combat, Self::Infirmerie, Self::Atelier,
        Self::Tourelle,
    ];
    pub fn nom(self) -> &'static str {
        match self {
            Self::Loco => "Locomotive",
            Self::Dortoir => "Dortoir",
            Self::Stockage => "Stockage",
            Self::Combat => "Combat",
            Self::Infirmerie => "Infirmerie",
            Self::Atelier => "Atelier",
            Self::Tourelle => "Tourelle",
        }
    }
    /// Nom complet, pour les annonces.
    fn designation(self) -> String {
        match self {
            Self::Loco => self.nom().into(),
            _ => format!("Wagon {}", self.nom().to_lowercase()),
        }
    }
    pub fn role(self) -> &'static str {
        match self {
            Self::Loco => "Un équipier en cabine nourrit la chaudière.",
            Self::Dortoir => "8 lits. Il faut un lit par personne.",
            Self::Stockage => "+300 de stockage.",
            Self::Combat => "Meurtrières : on tire aussi depuis l'intérieur.",
            Self::Infirmerie => "Soigne. Avec un médecin, guérit l'infection.",
            Self::Atelier => "Un mécano à bord répare le train.",
            Self::Tourelle => "Mitrailleuse lourde automatique.",
        }
    }
    pub fn prix(self) -> f32 {
        match self {
            Self::Loco => 0.0,
            Self::Stockage | Self::Dortoir => 45.0,
            Self::Infirmerie | Self::Combat => 60.0,
            Self::Atelier => 70.0,
            Self::Tourelle => 95.0,
        }
    }
    pub fn places(self) -> Places {
        let (dedans, toit) = match self {
            Self::Loco => (2, 1),
            Self::Dortoir => (8, 2),
            Self::Stockage => (2, 3),
            Self::Combat => (4, 5),
            Self::Infirmerie => (5, 1),
            Self::Atelier => (3, 2),
            Self::Tourelle => (2, 2),
        };
        Places { dedans, toit }
    }
    /// Emplacements de tourelle, sur l'axe du wagon.
    pub fn affuts(self) -> &'static [Vec3] {
        const BOUTS: [Vec3; 2] = [Vec3::new(4.9, TOIT, -0.45), Vec3::new(-4.9, TOIT, -0.45)];
        const CABINE: [Vec3; 1] = [Vec3::new(-2.1, 4.2, -0.6)];
        match self {
            Self::Loco => &CABINE,
            _ => &BOUTS,
        }
    }
    fn stockage(self) -> f32 {
        match self {
            Self::Loco => 300.0,
            Self::Stockage => 300.0,
            _ => 0.0,
        }
    }
    pub fn pv(self) -> f32 {
        match self {
            Self::Loco => 700.0,
            Self::Combat | Self::Tourelle => 480.0,
            _ => 340.0,
        }
    }
    /// Position locale d'une place sur le wagon.
    pub fn place(self, i: usize) -> Vec3 {
        let p = self.places();
        let etale = |i: usize, n: usize, large: f32| ((i as f32 + 0.5) / n as f32 - 0.5) * large;
        if i >= p.dedans {
            let k = i - p.dedans;
            return match self {
                Self::Loco => Vec3::new(-4.8, 2.95, 0.3),
                // Le pivot de la tourelle occupe le milieu.
                Self::Tourelle => Vec3::new([3.0, -3.0][k.min(1)], TOIT, -0.55),
                _ => Vec3::new(etale(k, p.toit, 8.4), TOIT, -0.55),
            };
        }
        match self {
            Self::Loco => Vec3::new([-1.8, -2.9][i.min(1)], 1.60, [0.55, -0.5][i.min(1)]),
            // Couchettes doubles : bas puis haut
            Self::Dortoir => Vec3::new(-3.2 + (i % 4) as f32 * 2.8, PLANCHER + if i < 4 { 0.62 } else { 1.62 }, -0.98),
            Self::Infirmerie if i < 4 => Vec3::new(-3.2 + i as f32 * 2.8, PLANCHER + 0.72, -0.80),
            Self::Infirmerie => Vec3::new(2.0, PLANCHER, 0.7),
            Self::Combat => Vec3::new(etale(i, 4, 9.2), PLANCHER, 0.55),
            _ => Vec3::new(etale(i, p.dedans, 7.0), PLANCHER, 0.55),
        }
    }
    /// Place couchée : on y dort ou on s'y fait soigner.
    pub fn couche(self, i: usize) -> bool {
        self == Self::Dortoir && i < 8 || self == Self::Infirmerie && i < 4
    }
}

#[derive(Component)]
pub struct Wagon {
    pub genre: Genre,
    pub rang: usize,
    pub pv: f32,
    pub pv_max: f32,
    pub epave: bool,
    /// Tourelles posées, une par emplacement.
    pub affuts: [Option<Affut>; 2],
}

impl Wagon {
    pub fn soigner(&mut self, n: f32) {
        self.pv = (self.pv + n).min(self.pv_max);
    }
}

#[derive(Component)]
pub struct Canon {
    sorte: Affut,
    recharge: f32,
}

/// Moitié amovible d'un wagon.
#[derive(Component)]
pub struct Capot;

/// Pièce animée par la marche : essieu (rayon) ou bielle.
#[derive(Component)]
pub enum Rouage {
    Essieu(f32),
    Bielle,
}

/// Vue d'ensemble du convoi, recalculée à chaque image et lue par les autres systèmes.
#[derive(Resource)]
pub struct Convoi {
    /// Abscisse du nez de la locomotive sur la voie.
    pub s: f32,
    pub vitesse: f32,
    pub cran: usize,
    pub en_panne: bool,
    /// Pente moyenne sous le train (positive en montée).
    pub pente: f32,
    /// Trié du premier au dernier wagon.
    pub wagons: Vec<InfoWagon>,
}

#[derive(Clone, Copy)]
pub struct InfoWagon {
    pub entite: Entity,
    pub genre: Genre,
    pub epave: bool,
    pub rect: Emprise,
}

impl Default for Convoi {
    fn default() -> Self {
        Self { s: 120.0, vitesse: 0.0, cran: 0, en_panne: false, pente: 0.0, wagons: vec![] }
    }
}

impl Convoi {
    pub fn centre(&self) -> Vec2 {
        let n = self.wagons.len().max(1) as f32;
        self.wagons.iter().map(|w| w.rect.centre).sum::<Vec2>() / n
    }
    pub fn info(&self, e: Entity) -> Option<&InfoWagon> {
        self.wagons.iter().find(|w| w.entite == e)
    }
    /// Vecteur vitesse d'un wagon.
    pub fn vel(&self, w: &InfoWagon) -> Vec2 {
        Vec2::from_angle(w.rect.cap) * self.vitesse
    }
    pub fn lits(&self) -> usize {
        self.wagons.iter().filter(|w| w.genre == Genre::Dortoir).count() * 8
    }
    /// Garde un disque hors du train, joints compris : on ne passe pas à travers.
    pub fn bloquer(&self, mut p: Vec2, rayon: f32) -> Vec2 {
        for w in &self.wagons {
            let l = w.rect.local(p);
            let y = w.rect.demi.y + rayon;
            if l.x.abs() < w.rect.demi.x + 0.8 && l.y.abs() < y {
                let l = Vec2::new(l.x, if l.y < 0.0 { -y } else { y });
                p = w.rect.centre + Vec2::from_angle(w.rect.cap).rotate(l);
            }
        }
        p
    }
    /// Prochain point pour faire le tour du train, s'il barre la route.
    pub fn contourner(&self, p: Vec2, but: Vec2, rayon: f32) -> Option<Vec2> {
        if self.wagons.is_empty() || self.plus_proche(p).is_none_or(|w| w.1 > 90.0) {
            return None;
        }
        let rects: Vec<Emprise> = self.wagons.iter().map(|w| w.rect).collect();
        contourner_train(&rects, p, but, rayon)
    }
    pub fn plus_proche(&self, p: Vec2) -> Option<(&InfoWagon, f32)> {
        self.wagons.iter().map(|w| (w, w.rect.distance(p))).min_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// Wagon visé par les assaillants : ils délaissent les épaves, ce qui laisse le temps de réparer.
    pub fn proie(&self, p: Vec2) -> Option<(&InfoWagon, f32)> {
        let debout = self.wagons.iter().filter(|w| !w.epave).map(|w| (w, w.rect.distance(p)));
        debout.min_by(|a, b| a.1.total_cmp(&b.1)).or_else(|| self.plus_proche(p))
    }
}

pub fn atteler(commands: &mut Commands, mats: &Matieres, modeles: &Modeles, genre: Genre, rang: usize) -> Entity {
    let mut e = commands.spawn((
        EntiteDePartie,
        Wagon { genre, rang, pv: genre.pv(), pv_max: genre.pv(), epave: false, affuts: [None; 2] },
        modeles.get(Cle::Wagon(genre, false)),
        MeshMaterial3d(mats.peint.clone()),
        Transform::default(),
    ));
    let peint = || MeshMaterial3d(mats.peint.clone());
    e.with_children(|p| {
        p.spawn((Capot, modeles.get(Cle::Capot(genre, false)), peint(), Transform::default()));
        p.spawn((modeles.get(Cle::Lampes(genre)), MeshMaterial3d(mats.lampe.clone()), NotShadowCaster, Transform::default()));
        let mut essieu = |cle: Cle, r: f32, x: f32| {
            p.spawn((Rouage::Essieu(r), modeles.get(cle), peint(), Transform::from_xyz(x, r, 0.0)));
        };
        if genre == Genre::Loco {
            for x in [-0.6, 1.3, 3.2] {
                essieu(Cle::Motrice, 0.875, x);
            }
            for x in [4.9, -3.9, -5.4] {
                essieu(Cle::Essieu, 0.5, x);
            }
            p.spawn((Rouage::Bielle, modeles.get(Cle::Bielle), peint(), Transform::default()));
            p.spawn((
                SpotLight {
                    color: rgb(0xffdca0),
                    intensity: 16_000_000.0,
                    range: 90.0,
                    outer_angle: 0.45,
                    inner_angle: 0.2,
                    ..default()
                },
                Transform::from_xyz(6.2, 4.4, 0.0).looking_at(Vec3::new(40.0, 0.0, 0.0), Vec3::Y),
            ));
        } else {
            for x in [-4.75, -3.25, 3.25, 4.75] {
                essieu(Cle::Essieu, 0.5, x);
            }
        }
        // Lueur du foyer en cabine, lampes à huile ailleurs
        let (couleur, x) = if genre == Genre::Loco { (0xff7a30, -1.8) } else { (0xffc070, 0.0) };
        p.spawn((
            PointLight { color: rgb(couleur), intensity: 150_000.0, range: 9.0, ..default() },
            Transform::from_xyz(x, 2.9, 0.4),
        ));
        if genre == Genre::Tourelle {
            p.spawn(piece(mats, modeles, Affut::Mitrailleuse, Vec3::new(0.0, 4.03, -0.30), 1.35));
        }
    });
    e.id()
}

fn piece(mats: &Matieres, modeles: &Modeles, sorte: Affut, ou: Vec3, taille: f32) -> impl Bundle {
    (
        Canon { sorte, recharge: 0.0 },
        modeles.get(Cle::Affut(sorte)),
        MeshMaterial3d(mats.peint.clone()),
        Transform::from_translation(ou).with_scale(Vec3::splat(taille)),
    )
}

/// Pose une tourelle sur le premier emplacement libre. Faux si le toit est complet.
pub fn poser_affut(commands: &mut Commands, mats: &Matieres, modeles: &Modeles, e: Entity, w: &mut Wagon, a: Affut) -> bool {
    let libre = w.genre.affuts().iter().enumerate().find(|(i, _)| w.affuts[*i].is_none());
    let Some((i, ou)) = libre else { return false };
    w.affuts[i] = Some(a);
    commands.entity(e).with_child(piece(mats, modeles, a, *ou, 1.0));
    true
}

/// Fait tourner roues et bielles, retire ou remet les capots.
pub fn habiller(
    convoi: Res<Convoi>,
    vue: Res<Vue>,
    modeles: Res<Modeles>,
    wagons: Query<&Wagon>,
    mut rouages: Query<(&Rouage, &mut Transform)>,
    mut capots: Query<(&ChildOf, &mut Mesh3d, &mut Visibility), With<Capot>>,
) {
    for (r, mut t) in &mut rouages {
        match r {
            Rouage::Essieu(rayon) => t.rotation = Quat::from_rotation_z(-(convoi.s / rayon).rem_euclid(std::f32::consts::TAU)),
            Rouage::Bielle => {
                let a = -convoi.s / 0.875;
                t.translation = Vec3::new(1.3 + a.cos() * 0.42, 0.875 + a.sin() * 0.42, 0.0);
            }
        }
    }
    let voulu = if vue.coupe() { Visibility::Hidden } else { Visibility::Inherited };
    for (parent, mut mesh, mut vis) in &mut capots {
        vis.set_if_neq(voulu);
        if let Ok(w) = wagons.get(parent.parent()) {
            let bon = modeles.get(Cle::Capot(w.genre, w.epave));
            if mesh.0 != bon.0 {
                *mesh = bon;
            }
        }
    }
}

pub fn regler(touches: Res<ButtonInput<KeyCode>>, mut convoi: ResMut<Convoi>, mut sons: ResMut<Sons>) {
    // Position physique : « E » et « A » sur un clavier AZERTY.
    let plus = touches.any_just_pressed([KeyCode::KeyE, KeyCode::NumpadAdd]);
    let moins = touches.any_just_pressed([KeyCode::KeyQ, KeyCode::NumpadSubtract]);
    let cran = (convoi.cran + plus as usize).saturating_sub(moins as usize).min(CRANS.len() - 1);
    if cran != convoi.cran {
        if convoi.cran == 0 {
            sons.jouer(Son::Sifflet);
        }
        convoi.cran = cran;
    }
}

pub fn rouler(
    time: Res<Time>,
    voie: Res<Voie>,
    ecran: Res<State<Ecran>>,
    foyer: Res<Foyer>,
    mut convoi: ResMut<Convoi>,
    mut partie: ResMut<Partie>,
    mut annonce: ResMut<Annonce>,
    mut wagons: Query<(Entity, &mut Transform, &mut Wagon)>,
) {
    let dt = time.delta_secs();
    let mut liste: Vec<_> = wagons.iter_mut().collect();
    liste.sort_by_key(|w| w.2.rang);
    let n = liste.len();
    convoi.en_panne = liste.iter().any(|w| w.2.genre == Genre::Loco && w.2.epave);

    let mut visee = CRANS[convoi.cran];
    // La chaudière limite l'allure, la pente la freine ou la pousse.
    if *ecran.get() == Ecran::EnJeu {
        visee *= foyer.puissance() * (1.0 - convoi.pente * 5.0).clamp(0.45, 1.25);
    }
    if convoi.en_panne {
        visee = 0.0;
    }
    // Un convoi long met plus de temps à partir et à s'arrêter.
    let inertie = 1.0 / (0.75 + n as f32 * 0.05);
    let ecart = visee - convoi.vitesse;
    convoi.vitesse += ecart.clamp(-2.4 * inertie * dt, 1.5 * inertie * dt);
    convoi.s += convoi.vitesse * dt;

    let mut infos = vec![];
    let mut denivele = 0.0;
    let mut souffrance: f32 = 0.0;
    for (i, (e, t, w)) in liste.iter_mut().enumerate() {
        let s = convoi.s - 6.6 - i as f32 * PAS_WAGON;
        let (a, b) = (voie.en(s + 4.0), voie.en(s - 4.0));
        let centre = (a.p + b.p) / 2.0;
        let angle = (a.p - b.p).to_angle();
        let (av, ar) = (sol(a.p), sol(b.p));
        let pente = (av.y - ar.y) / a.p.distance(b.p).max(0.1);
        denivele += pente;
        let degats = degats_virage(convoi.vitesse, voie.en(s).courbure);
        souffrance = souffrance.max(degats);
        w.pv -= degats * dt;
        // Le wagon penche vers l'extérieur du virage.
        let roulis = (voie.en(s).courbure * convoi.vitesse * convoi.vitesse * 0.035).clamp(-0.12, 0.12);
        **t = Transform::from_translation((av + ar) / 2.0 + Vec3::Y * 0.42)
            .with_rotation(cap(angle) * Quat::from_rotation_z(pente.atan()) * Quat::from_rotation_x(roulis));
        infos.push(InfoWagon { entite: *e, genre: w.genre, epave: w.epave, rect: Emprise { centre, demi: DEMI, cap: angle } });
    }
    convoi.wagons = infos;
    convoi.pente = denivele / n.max(1) as f32;
    if souffrance > 0.5 {
        partie.secousse = partie.secousse.max(0.35);
        if annonce.reste <= 0.0 {
            annonce.alerter("Virage trop rapide ! Les wagons encaissent");
        }
    }
    partie.capacite = convoi.wagons.iter().filter(|w| !w.epave).map(|w| w.genre.stockage()).sum::<f32>().max(150.0);
}

/// Réparations par les mécanos à bord, épaves, remise en marche.
pub fn entretenir(
    mut commands: Commands,
    time: Res<Time>,
    mats: Res<Matieres>,
    modeles: Res<Modeles>,
    unites: Query<&Unite>,
    mut partie: ResMut<Partie>,
    mut annonce: ResMut<Annonce>,
    mut sons: ResMut<Sons>,
    mut h: ResMut<Hasard>,
    mut wagons: Query<(Entity, &Transform, &mut Wagon)>,
) {
    let dt = time.delta_secs();
    // Un mécano répare depuis l'atelier (tout le train) ou depuis la locomotive (elle seule).
    let (mut atelier, mut loco) = (0.0, 0.0);
    for u in unites.iter().filter(|u| u.classe == Classe::Mecano) {
        if let Lieu::ABord { wagon, .. } = u.lieu
            && let Ok((_, _, w)) = wagons.get(wagon)
        {
            match w.genre {
                Genre::Atelier if !w.epave => atelier += 4.0,
                Genre::Loco => loco += 5.0,
                _ => {}
            }
        }
    }
    let pire = wagons
        .iter()
        .filter(|w| w.2.pv < w.2.pv_max)
        .min_by(|a, b| (a.2.pv / a.2.pv_max).total_cmp(&(b.2.pv / b.2.pv_max)))
        .map(|w| w.0);
    for (e, t, mut w) in &mut wagons {
        if w.epave {
            // Une épave n'accumule pas de dégâts, sinon elle deviendrait irréparable.
            w.pv = w.pv.max(0.0);
        }
        let mut soin = if Some(e) == pire { atelier } else { 0.0 };
        if w.genre == Genre::Loco {
            // Même sans mécano, l'équipage finit par relancer la machine.
            soin += loco + if w.epave { 3.0 } else { 0.0 };
        }
        if soin > 0.0 && w.pv < w.pv_max && partie.user(Denree::Ferraille, soin * dt * 0.03) {
            w.soigner(soin * dt);
        } else if soin > 0.0 && w.epave && w.genre == Genre::Loco {
            w.soigner(1.5 * dt);
        }
        if !w.epave && w.pv <= 0.0 {
            w.epave = true;
            w.pv = 0.0;
            explosion(&mut commands, &mats, &mut h, t.translation + Vec3::Y * 2.5, 3.0);
            sons.jouer(Son::Explosion);
            partie.secousse = 1.0;
            annonce.alerter(format!("{} hors service", w.genre.designation()));
            commands.entity(e).insert(modeles.get(Cle::Wagon(w.genre, true)));
        } else if w.epave && w.pv > w.pv_max * 0.25 {
            w.epave = false;
            annonce.dire(format!("{} de nouveau en état", w.genre.designation()));
            commands.entity(e).insert(modeles.get(Cle::Wagon(w.genre, false)));
        }
    }
}

pub fn tourelles(
    mut commands: Commands,
    time: Res<Time>,
    mats: Res<Matieres>,
    obstacles: Res<Obstacles>,
    mut partie: ResMut<Partie>,
    mut h: ResMut<Hasard>,
    mut sons: ResMut<Sons>,
    cibles: Res<Cibles>,
    wagons: Query<(&Transform, &Wagon), Without<Canon>>,
    mut canons: Query<(&mut Canon, &mut Transform, &ChildOf)>,
) {
    for (mut c, mut t, parent) in &mut canons {
        let arme = c.sorte.arme();
        c.recharge -= time.delta_secs();
        let Ok((place, w)) = wagons.get(parent.parent()) else { continue };
        let origine = place.transform_point(t.translation + Vec3::Y * 0.9);
        let Some(cible) = cibles.meilleure(origine, arme.portee, &obstacles).filter(|_| !w.epave) else { continue };
        let point = anticiper(origine, cible.centre, cible.vel, arme.vitesse);
        let d = plan(point - origine);
        t.rotation = place.rotation.inverse() * cap(d.to_angle());
        if c.recharge <= 0.0 && partie.user(Denree::Munitions, arme.cout) {
            c.recharge = arme.delai;
            tirer(&mut commands, &mats, &mut h, origine, point, &arme, true);
            if c.sorte == Affut::LanceFlammes {
                let vel = (point - origine).normalize_or_zero() * 19.0 + h.vecteur() * 2.0;
                particule(&mut commands, &mats, &mats.feu, origine + vel * 0.08, vel, 0.8, 0.7, true);
            }
            sons.jouer(arme.son);
        }
    }
}

pub fn fumer(
    mut commands: Commands,
    time: Res<Time>,
    mats: Res<Matieres>,
    convoi: Res<Convoi>,
    foyer: Res<Foyer>,
    mut h: ResMut<Hasard>,
    wagons: Query<(&Transform, &Wagon)>,
    mut minuteur: Local<f32>,
) {
    *minuteur -= time.delta_secs() * (0.35 + convoi.vitesse / 10.0);
    if *minuteur > 0.0 {
        return;
    }
    *minuteur = 0.10;
    for (t, w) in &wagons {
        let (ou, matiere) = match w.genre {
            Genre::Loco if !w.epave => (Vec3::new(4.95, 5.6, 0.0), if foyer.energie > 35.0 { &mats.fumee_noire } else { &mats.fumee }),
            _ if w.epave || (w.pv < w.pv_max * 0.35 && h.chance(0.3)) => {
                (Vec3::new(h.entre(-4.0, 4.0), 3.6, 0.0), &mats.fumee_noire)
            }
            _ => continue,
        };
        let vel = Vec3::new(h.entre(-0.6, 0.6), h.entre(2.4, 3.6), h.entre(-0.6, 0.6));
        let taille = h.entre(0.9, 1.4);
        particule(&mut commands, &mats, matiere, t.transform_point(ou), vel, taille, 3.2, true);
    }
}
