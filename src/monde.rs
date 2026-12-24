//! Désert sans fin : sol, voie, villes en ruine, lumière et caméra isométrique.

use crate::{biomes::*, ennemis::*, kit::*, modeles::*, particules::Nuees, partie::*, regles::*, relief::{self, altitude, crete, normale}, survivants::rescape, tempete::Tempete, train::Convoi};
use bevy::{
    asset::RenderAssetUsages,
    camera::{Hdr, ScalingMode},
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    mesh::{Indices, PrimitiveTopology},
    anti_alias::smaa::Smaa,
    pbr::ScreenSpaceAmbientOcclusion,
    post_process::{bloom::Bloom, effect_stack::Vignette},
    render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection},
    prelude::*,
};
use std::collections::HashMap;

const DALLE: f32 = 60.0;

/// Point du terrain, à son altitude.
pub fn sol(p: Vec2) -> Vec3 {
    Vec3::new(p.x, altitude(p), p.y)
}
/// Vecteur horizontal (vitesse, décalage).
pub fn a_plat(v: Vec2) -> Vec3 {
    Vec3::new(v.x, 0.0, v.y)
}
/// Oriente un modèle selon un cap, couché sur la pente.
pub fn cap_pente(p: Vec2, a: f32) -> Quat {
    Quat::from_rotation_arc(Vec3::Y, normale(p)) * cap(a)
}
pub fn plan(v: Vec3) -> Vec2 {
    Vec2::new(v.x, v.z)
}
/// Oriente un modèle (tourné vers +X) selon un cap au sol.
pub fn cap(a: f32) -> Quat {
    Quat::from_rotation_y(-a)
}

/// Élément de décor, retiré loin derrière le train.
#[derive(Component)]
pub struct Decor;

#[derive(Component)]
pub struct Obstacle(Emprise);

/// Emprise des bâtiments : arrête les déplacements, la vue et les balles.
#[derive(Resource, Default)]
pub struct Obstacles(pub Vec<Emprise>);

impl Obstacles {
    /// Aucun bâtiment sur le trajet.
    pub fn passage_libre(&self, a: Vec2, b: Vec2) -> bool {
        !self.0.iter().any(|r| r.coupe(a, b))
    }
    /// Ni bâtiment ni crête entre deux points.
    pub fn vue_libre(&self, a: Vec2, b: Vec2) -> bool {
        self.passage_libre(a, b) && !crete(a, b)
    }
    pub fn degager(&self, mut p: Vec2, rayon: f32) -> Vec2 {
        for r in &self.0 {
            if let Some(q) = r.repousser(p, rayon) {
                p = q;
            }
        }
        p
    }
    /// Prochain point à rejoindre pour contourner le premier bâtiment gênant.
    pub fn contourner(&self, p: Vec2, but: Vec2, rayon: f32) -> Vec2 {
        let Some(r) = self
            .0
            .iter()
            .filter(|r| r.distance(but) > rayon)
            .filter(|r| Emprise { demi: r.demi + rayon * 0.8, ..**r }.coupe(p, but))
            .min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))
        else {
            return but;
        };
        let d = r.demi + rayon + 0.6;
        [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
            .into_iter()
            .map(|(x, y)| r.centre + Vec2::from_angle(r.cap).rotate(d * Vec2::new(x, y)))
            .filter(|c| c.distance(p) > 0.8 && !Emprise { demi: r.demi * 0.98, ..*r }.coupe(p, *c))
            .min_by(|a, b| (a.distance(p) + a.distance(but)).total_cmp(&(b.distance(p) + b.distance(but))))
            .unwrap_or(but)
    }
}

/// Ravitaillement à récupérer à pied.
#[derive(Component)]
pub struct Butin {
    pub denree: Denree,
    pub quantite: f32,
    pub progres: f32,
}

#[derive(Resource)]
pub struct Semis {
    rails: f32,
    decor: f32,
    prochaine_ville: f32,
    aplanie: bool,
    prochain_rescape: f32,
    /// Dernière grande ruine posée, pour les espacer.
    monument: Vec2,
    pub villes: Vec<(f32, String)>,
    dalles: HashMap<IVec2, Entity>,
}

impl Default for Semis {
    fn default() -> Self {
        Self { rails: 0.0, decor: 30.0, prochaine_ville: 430.0, aplanie: false, prochain_rescape: 260.0, monument: Vec2::ZERO, villes: vec![], dalles: HashMap::new() }
    }
}

#[derive(Resource)]
pub struct Vue {
    pub centre: Vec2,
    /// Hauteur visible en mètres.
    pub hauteur: f32,
    pub suivre: bool,
    /// Inverse le choix automatique d'ouvrir les wagons.
    pub bascule: bool,
    dernier_train: Vec2,
}

impl Default for Vue {
    fn default() -> Self {
        Self { centre: Vec2::ZERO, hauteur: 95.0, suivre: true, bascule: false, dernier_train: Vec2::ZERO }
    }
}

impl Vue {
    /// Vrai : parois et demi-toits retirés, pour voir l'intérieur du train.
    pub fn coupe(&self) -> bool {
        (self.hauteur < 72.0) != self.bascule
    }
}

#[derive(Component)]
pub struct Soleil;

const RECUL: f32 = 210.0;
/// Position de la caméra autour du point visé : vue isométrique à 38°.
pub fn direction_camera() -> Vec3 {
    let (s, c) = 38f32.to_radians().sin_cos();
    Vec3::new(-c * 0.707, s, c * 0.707)
}
/// Axes de l'écran ramenés au sol : droite, haut.
fn axes_ecran() -> (Vec2, Vec2) {
    (Vec2::new(0.707, 0.707), Vec2::new(0.707, -0.707))
}

pub fn installer(mut commands: Commands) {
    commands.insert_resource(DirectionalLightShadowMap { size: 4096 });
    commands.spawn((
        Camera3d::default(),
        Hdr,
        Bloom::NATURAL,
        // Ombres douces dans les creux ; l'occlusion interdit le MSAA, SMAA le remplace.
        ScreenSpaceAmbientOcclusion { radius: 2.2, ..default() },
        Msaa::Off,
        Smaa::default(),
        Vignette { intensity: 0.32, radius: 0.95, ..default() },
        ColorGrading {
            global: ColorGradingGlobal { exposure: 0.15, post_saturation: 1.0, ..default() },
            shadows: ColorGradingSection { contrast: 1.0, ..default() },
            midtones: ColorGradingSection { contrast: 1.03, ..default() },
            highlights: ColorGradingSection::default(),
        },
        Projection::Orthographic(OrthographicProjection {
            near: -60.0,
            far: 560.0,
            scaling_mode: ScalingMode::FixedVertical { viewport_height: 95.0 },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_translation(direction_camera() * RECUL).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Soleil,
        DirectionalLight { shadow_maps_enabled: true, shadow_normal_bias: 1.2, ..default() },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: 30.0,
            maximum_distance: 390.0,
            ..default()
        }
        .build(),
        Transform::default(),
    ));
}

pub fn piloter_camera(
    time: Res<Time<Real>>,
    ecran: Res<State<Ecran>>,
    touches: Res<ButtonInput<KeyCode>>,
    souris: Res<ButtonInput<MouseButton>>,
    molette: Res<AccumulatedMouseScroll>,
    glisse: Res<AccumulatedMouseMotion>,
    fenetre: Single<&Window>,
    convoi: Res<Convoi>,
    mut partie: ResMut<Partie>,
    mut h: ResMut<Hasard>,
    mut vue: ResMut<Vue>,
    mut camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
) {
    let dt = time.delta_secs();
    let train = convoi.centre();
    let (droite, haut) = axes_ecran();
    if *ecran.get() == Ecran::Menu {
        vue.centre = train - droite * 22.0;
        vue.hauteur = 62.0;
    } else {
        if touches.just_pressed(KeyCode::KeyV) {
            vue.bascule = !vue.bascule;
        }
        if touches.just_pressed(KeyCode::KeyF) {
            vue.suivre = !vue.suivre;
            if vue.suivre {
                vue.centre = train;
            }
        }
        if vue.suivre {
            // Garde le décalage choisi par le joueur pendant la marche.
            let ecart = train - vue.dernier_train;
            vue.centre += ecart;
        }
        let axe = |p: [KeyCode; 2], m: [KeyCode; 2]| {
            touches.any_pressed(p) as i8 as f32 - touches.any_pressed(m) as i8 as f32
        };
        let x = axe([KeyCode::KeyD, KeyCode::ArrowRight], [KeyCode::KeyA, KeyCode::ArrowLeft]);
        let y = axe([KeyCode::KeyW, KeyCode::ArrowUp], [KeyCode::KeyS, KeyCode::ArrowDown]);
        let allure = vue.hauteur * 0.9 * dt;
        vue.centre += (droite * x + haut * y) * allure;
        if souris.pressed(MouseButton::Middle) {
            let par_pixel = vue.hauteur / fenetre.height();
            vue.centre -= (droite * glisse.delta.x - haut * glisse.delta.y * 1.6) * par_pixel;
        }
        if molette.delta.y != 0.0 {
            vue.hauteur = (vue.hauteur * (1.0 - molette.delta.y.signum() * 0.1)).clamp(20.0, 190.0);
        }
    }
    vue.dernier_train = train;
    partie.secousse = (partie.secousse - dt * 1.6).max(0.0);
    let cible = sol(vue.centre) + h.vecteur() * partie.secousse * 0.7;
    let (place, projection) = &mut *camera;
    **place = Transform::from_translation(cible + direction_camera() * RECUL).looking_at(cible, Vec3::Y);
    if let Projection::Orthographic(o) = &mut **projection {
        o.scaling_mode = ScalingMode::FixedVertical { viewport_height: vue.hauteur };
    }
}

/// Rides de surface : seules la teinte et la normale ondulent.
pub fn relief(p: Vec2) -> f32 {
    let (x, z) = (p.x, p.y);
    (x * 0.031 + (z * 0.023).sin() * 1.7).sin() * 1.5
        + (z * 0.047 - x * 0.018 + 1.3 * (x * 0.013).cos()).sin() * 1.2
        + (x * 0.11 + z * 0.07).sin() * 0.25
}

/// Petite pointe à quatre faces : caillou trapu ou brin d'herbe sèche.
fn pointe(m: &mut (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 4]>, Vec<[f32; 2]>, Vec<u32>), pied: Vec3, base: f32, sommet: Vec3, tour: f32, c: Vec3) {
    let coin = |k: usize| pied + a_plat(Vec2::from_angle(tour - k as f32 * std::f32::consts::FRAC_PI_2) * base);
    for k in 0..4 {
        let (a, b, s) = (coin(k), coin(k + 1), pied + sommet);
        let n = (b - a).cross(s - a).normalize_or(Vec3::Y);
        let premier = m.0.len() as u32;
        for p in [a, b, s] {
            m.0.push(p.to_array());
            m.1.push(n.to_array());
            m.2.push(c.extend(1.0).to_array());
            m.3.push([0.0, 0.0]);
        }
        m.4.extend([premier, premier + 1, premier + 2]);
    }
}

fn dalle(i: IVec2, contrees: &Contrees, voie: &Voie) -> Mesh {
    const N: usize = 20;
    let pas = DALLE / N as f32;
    let (mut pos, mut nor, mut col, mut uv, mut idx) = (vec![], vec![], vec![], vec![], vec![]);
    // Altitudes avec une rangée de marge, pour des normales sans couture entre dalles.
    let origine = i.as_vec2() * DALLE;
    let large = N + 3;
    let hauteurs: Vec<f32> = (0..large * large)
        .map(|n| altitude(origine + Vec2::new((n % large) as f32 - 1.0, (n / large) as f32 - 1.0) * pas))
        .collect();
    for j in 0..=N {
        for k in 0..=N {
            let l = Vec2::new(k as f32, j as f32) * pas;
            let p = origine + l;
            let r = relief(p);
            let h = |dk: usize, dj: usize| hauteurs[(j + dj) * large + k + dk];
            let (px, pz) = ((h(2, 1) - h(0, 1)) / (2.0 * pas), (h(1, 2) - h(1, 0)) / (2.0 * pas));
            let gx = relief(p + Vec2::X * 2.0) - r;
            let gz = relief(p + Vec2::Y * 2.0) - r;
            pos.push([l.x, h(1, 1), l.y]);
            nor.push(Vec3::new(-px - gx * 0.35, 1.0, -pz - gz * 0.35).normalize().to_array());
            // Les pentes raides laissent paraître la roche.
            let roche = ((Vec2::new(px, pz).length() - 0.22) * 2.2).clamp(0.0, 0.55);
            // Crêtes plus claires, creux plus sombres : le relief se lit même vu de haut.
            let voisines = (h(0, 0) + h(2, 0) + h(0, 2) + h(2, 2)) / 4.0;
            let arete = 1.0 + ((h(1, 1) - voisines) * 0.30).clamp(-0.25, 0.25);
            let c = Vec4::from(contrees.couleur_sol(p, r));
            col.push((c.truncate() * (1.0 - roche) * arete).extend(1.0).to_array());
            uv.push((p / 32.0).to_array());
        }
    }
    let l = N as u32 + 1;
    for j in 0..N as u32 {
        for k in 0..N as u32 {
            let a = j * l + k;
            idx.extend([a, a + l, a + 1, a + 1, a + l, a + l + 1]);
        }
    }
    // Cailloux et touffes, dans le même maillage : le détail ne coûte aucun objet de plus.
    let mut h = Hasard::graine((i.x as u32).wrapping_mul(73_856_093) ^ (i.y as u32).wrapping_mul(19_349_663));
    let mut m = (pos, nor, col, uv, idx);
    for n in 0..46 {
        let l = Vec2::new(h.f(), h.f()) * DALLE;
        let p = origine + l;
        if voie.distance(p) < 3.4 {
            continue;
        }
        let sol = Vec4::from(contrees.couleur_sol(p, relief(p))).truncate();
        let pied = Vec3::new(l.x, altitude(p) - 0.05, l.y);
        if n % 3 == 0 {
            let c = sol * Vec3::new(0.62, 0.70, 0.36);
            for _ in 0..6 {
                let ecart = a_plat(Vec2::new(h.entre(-0.4, 0.4), h.entre(-0.4, 0.4)));
                let sommet = ecart * 0.9 + Vec3::Y * h.entre(0.45, 1.0);
                pointe(&mut m, pied + ecart, 0.07, sommet, h.entre(0.0, 1.5), c * h.entre(0.8, 1.25));
            }
        } else {
            let t = h.entre(0.14, 0.55);
            let sommet = Vec3::new(h.entre(-0.4, 0.4), h.entre(0.6, 1.1), h.entre(-0.4, 0.4)) * t;
            pointe(&mut m, pied, t, sommet, h.entre(0.0, 1.5), sol * h.entre(0.55, 0.95));
        }
    }
    let (pos, nor, col, uv, idx) = m;
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_indices(Indices::U32(idx))
}

/// Pose les dalles de sable autour de la vue et retire les lointaines.
pub fn paver(
    mut commands: Commands,
    vue: Res<Vue>,
    voie: Res<Voie>,
    contrees: Res<Contrees>,
    mats: Res<Matieres>,
    mut semis: ResMut<Semis>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let centre = (vue.centre / DALLE).floor().as_ivec2();
    let rayon = (vue.hauteur * 1.45 / DALLE).ceil() as i32 + 1;
    semis.dalles.retain(|i, e| {
        let garder = (*i - centre).abs().max_element() <= rayon + 2;
        if !garder {
            commands.entity(*e).despawn();
        }
        garder
    });
    let mut absentes: Vec<IVec2> = (-rayon..=rayon)
        .flat_map(|x| (-rayon..=rayon).map(move |y| centre + IVec2::new(x, y)))
        .filter(|i| !semis.dalles.contains_key(i))
        .collect();
    // Quelques dalles par image, les plus proches d'abord : pas d'à-coup en roulant.
    if !semis.dalles.is_empty() {
        absentes.sort_unstable_by_key(|i| (*i - centre).length_squared());
        absentes.truncate(2);
    }
    for i in absentes {
        let e = commands.spawn((
            EntiteDePartie,
            Mesh3d(meshes.add(dalle(i, &contrees, &voie))),
            MeshMaterial3d(mats.sable.clone()),
            Transform::from_translation(a_plat(i.as_vec2() * DALLE)),
        ));
        semis.dalles.insert(i, e.id());
    }
}

const NOMS: [&str; 16] = [
    "Port-Poussière", "Vieille-Forge", "Sainte-Rouille", "Mille-Tombes", "Puits-Sec", "Karak-Bas",
    "La Fonderie", "Croix-Blanche", "Dernier-Quai", "Os-Blancs", "Mirador", "Les Citernes",
    "Halte 47", "Sel-Amer", "Vent-Debout", "Cendrane",
];

/// Prolonge la voie devant le train et peuple ses abords.
pub fn semer(
    mut commands: Commands,
    convoi: Res<Convoi>,
    mats: Res<Matieres>,
    modeles: Res<Modeles>,
    mut voie: ResMut<Voie>,
    contrees: Res<Contrees>,
    partie: Res<Partie>,
    mut semis: ResMut<Semis>,
    mut h: ResMut<Hasard>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let fin = voie.fin();
    voie.prolonger(convoi.s + 1200.0, &mut h);
    voie.oublier(convoi.s - 1500.0);
    if voie.fin() > fin {
        relief::tracer_voie(voie.jalons(4));
        relief::oublier_avant(convoi.centre().x - 900.0);
    }
    // Le terrain d'une ville est aplani bien avant d'entrer dans la vue.
    if !semis.aplanie && voie.fin() > semis.prochaine_ville + 121.0 {
        semis.aplanie = true;
        relief::aplanir(voie.en(semis.prochaine_ville + 120.0).p, 165.0);
    }
    while semis.rails < convoi.s + 640.0 {
        let s = semis.rails;
        semis.rails += 20.0;
        let o = voie.en(s + 10.0).p;
        let mut m = Modele::default();
        for i in 0..10 {
            let q = voie.en(s + i as f32 * 2.0 + 1.0);
            let (av, ar) = (sol(voie.en(s + i as f32 * 2.0 + 2.0).p), sol(voie.en(s + i as f32 * 2.0).p));
            let pente = (av.y - ar.y).atan2(2.0);
            m.repere = Transform::from_translation((av + ar) / 2.0 - sol(o))
                .with_rotation(cap(q.cap) * Quat::from_rotation_z(pente));
            m.bloc(0x6e6355, [0.0, -0.36, 0.0], [2.16, 1.0, 4.4]);
            for x in [-0.66, 0.0, 0.66] {
                m.bloc(0x4a3422, [x, 0.17, 0.0], [0.34, 0.14, 2.9]);
            }
            for z in [-0.8, 0.8] {
                m.bloc(0x8d8a84, [0.0, 0.31, z], [2.08, 0.16, 0.13]);
            }
        }
        commands.spawn((
            EntiteDePartie,
            Decor,
            Mesh3d(meshes.add(m.mesh())),
            MeshMaterial3d(mats.peint.clone()),
            Transform::from_translation(sol(o)),
        ));
    }

    while semis.decor < convoi.s + 560.0 {
        let s = semis.decor;
        if s >= semis.prochaine_ville {
            let n = semis.villes.len();
            let nom = match n / NOMS.len() {
                0 => NOMS[n].to_string(),
                tour => format!("{} {}", NOMS[n % NOMS.len()], tour + 1),
            };
            semis.villes.push((s + 120.0, nom));
            let ici = contrees.en(voie.en(s + 120.0).p.x);
            ville(&mut commands, &mats, &modeles, &voie, &mut h, ici, s, menace(partie.distance(s)));
            semis.prochaine_ville = s + h.entre(850.0, 1200.0);
            semis.aplanie = false;
            semis.decor += 250.0;
            continue;
        }
        semis.decor += 9.0;
        let q = voie.en(s);
        let ici = contrees.en(q.p.x);
        let normale = Vec2::from_angle(q.cap).perp();
        let mut poser = |cle: Cle, marge: f32, h: &mut Hasard| {
            let p = q.p + normale * h.signe() * h.entre(marge, 125.0);
            if voie.distance(p) > marge {
                let t = Transform::from_translation(sol(p))
                    .with_rotation(cap(h.entre(0.0, 6.3)))
                    .with_scale(Vec3::splat(h.entre(0.8, 1.3)));
                objet(&mut commands, &mats, &modeles, cle, ici, t);
            }
        };
        for _ in 0..3 {
            let cle = ici.decor(&mut h);
            poser(cle, 9.0, &mut h);
        }
        if (s / 9.0) as i32 % 4 == 0 {
            let t = Transform::from_translation(sol(q.p + normale * 6.5)).with_rotation(cap(q.cap));
            objet(&mut commands, &mats, &modeles, Cle::Poteau, ici, t);
        }
        if s > semis.prochain_rescape {
            semis.prochain_rescape = s + h.entre(260.0, 620.0);
            let p = q.p + normale * h.signe() * h.entre(9.0, 17.0);
            rescape(&mut commands, &mats, &modeles, &mut h, p);
        }
        // Grande ruine du biome, visible de loin
        if s > 260.0 && h.chance(0.035) {
            let cle = Cle::Monument(ici as usize);
            let p = q.p + normale * h.signe() * h.entre(38.0, 80.0);
            let marge = modeles.emprises[&cle].0.length() + 9.0;
            if voie.distance(p) > marge && p.distance(semis.monument) > 160.0 {
                semis.monument = p;
                relief::aplanir(p, marge * 0.9);
                batiment(&mut commands, &mats, &modeles, cle, ici, p, h.entre(0.0, 3.1));
                butin(&mut commands, &mats, &modeles, &mut h, ici, p + (q.p - p).normalize_or_zero() * marge);
            }
        }
        // Ferme isolée, parfois habitée
        if s > 150.0 && h.chance(0.05) {
            let p = q.p + normale * h.signe() * h.entre(26.0, 60.0);
            if voie.distance(p) > 20.0 {
                relief::aplanir(p, 14.0);
                batiment(&mut commands, &mats, &modeles, Cle::Maison(h.indice(MAISONS)), ici, p, h.entre(0.0, 3.1));
                butin(&mut commands, &mats, &modeles, &mut h, ici, p + Vec2::new(9.0, 9.0));
                for _ in 0..h.indice(4) {
                    let ou = p + Vec2::new(h.entre(-14.0, 14.0), h.entre(9.0, 14.0));
                    creer(&mut commands, &mats, &modeles, &mut h, Espece::Zombie, ou, menace(partie.distance(s)), true);
                }
            }
        }
    }
}

fn objet(commands: &mut Commands, mats: &Matieres, modeles: &Modeles, cle: Cle, b: Biome, t: Transform) {
    commands.spawn((EntiteDePartie, Decor, modeles.get(cle), MeshMaterial3d(mats.decor(cle, b)), t));
}

fn batiment(commands: &mut Commands, mats: &Matieres, modeles: &Modeles, cle: Cle, b: Biome, p: Vec2, angle: f32) {
    let (demi, _) = modeles.emprises[&cle];
    commands.spawn((
        EntiteDePartie,
        Decor,
        Obstacle(Emprise { centre: p, demi, cap: angle }),
        modeles.get(cle),
        MeshMaterial3d(mats.decor(cle, b)),
        Transform::from_translation(sol(p)).with_rotation(cap(angle)),
    ));
}

fn butin(commands: &mut Commands, mats: &Matieres, modeles: &Modeles, h: &mut Hasard, b: Biome, p: Vec2) {
    let locale = b.fiche().butin.filter(|_| h.chance(0.35));
    let denree = locale.unwrap_or_else(|| Denree::TOUTES[h.indice(5)]);
    let cle = Cle::Caisse(denree as usize);
    commands
        .spawn((
            EntiteDePartie,
            Decor,
            Butin { denree, quantite: h.entre(25.0, 48.0).round(), progres: 0.0 },
            modeles.get(cle),
            MeshMaterial3d(mats.peint.clone()),
            Transform::from_translation(sol(p)).with_rotation(cap(h.entre(0.0, 6.3))),
        ))
        .with_child((
            Mesh3d(mats.sphere.clone()),
            MeshMaterial3d(mats.balise.clone()),
            Transform::from_xyz(0.0, 3.4, 0.0).with_scale(Vec3::splat(0.55)),
        ));
}

fn ville(commands: &mut Commands, mats: &Matieres, modeles: &Modeles, voie: &Voie, h: &mut Hasard, b: Biome, s: f32, danger: f32) {
    let milieu = voie.en(s + 120.0);
    let u = Vec2::from_angle(milieu.cap);
    let v = u.perp();
    let mut places: Vec<Emprise> = vec![];
    for i in -4..=4 {
        for rang in [-3.0, -2.0, -1.0, 1.0, 2.0, 3.0f32] {
            let p = milieu.p
                + u * (i as f32 * 29.0 + h.entre(-3.0, 3.0))
                + v * (rang * 27.0 + rang.signum() * 2.0 + h.entre(-3.0, 3.0));
            let cle = match h.indice(10) {
                0..=3 => Cle::Immeuble(h.indice(IMMEUBLES)),
                4..=7 => Cle::Maison(h.indice(MAISONS)),
                _ => {
                    for _ in 0..3 {
                        let q = p + Vec2::new(h.entre(-9.0, 9.0), h.entre(-9.0, 9.0));
                        if voie.distance(q) > 9.0 {
                            let cle = if h.chance(0.6) { b.decor(h) } else { Cle::Voiture(h.indice(3)) };
                            let t = Transform::from_translation(sol(q)).with_rotation(cap(h.entre(0.0, 6.0)));
                            objet(commands, mats, modeles, cle, b, t);
                        }
                    }
                    continue;
                }
            };
            let (demi, _) = modeles.emprises[&cle];
            if voie.distance(p) < demi.length() + 9.0 {
                continue;
            }
            let angle = milieu.cap + if h.chance(0.35) { std::f32::consts::FRAC_PI_2 } else { 0.0 } + h.entre(-0.05, 0.05);
            batiment(commands, mats, modeles, cle, b, p, angle);
            places.push(Emprise { centre: p, demi, cap: angle });
        }
    }
    let libre = |h: &mut Hasard, marge: f32| {
        (0..20).find_map(|_| {
            let p = milieu.p + u * h.entre(-120.0, 120.0) + v * h.entre(-85.0, 85.0);
            (voie.distance(p) > marge && places.iter().all(|r| r.distance(p) > 2.0)).then_some(p)
        })
    };
    for _ in 0..10 + h.indice(4) {
        if let Some(p) = libre(h, 10.0) {
            butin(commands, mats, modeles, h, b, p);
        }
    }
    for _ in 0..1 + h.indice(2) {
        if let Some(p) = libre(h, 8.0) {
            rescape(commands, mats, modeles, h, p);
        }
    }
    for _ in 0..(9.0 + 7.0 * danger).min(55.0) as usize {
        if let Some(p) = libre(h, 14.0) {
            creer(commands, mats, modeles, h, Espece::Zombie, p, danger, true);
        }
    }
    if h.chance(0.55)
        && let Some(camp) = libre(h, 30.0)
    {
        for _ in 0..(3.0 + 1.5 * danger).min(14.0) as usize {
            let p = camp + Vec2::new(h.entre(-7.0, 7.0), h.entre(-7.0, 7.0));
            creer(commands, mats, modeles, h, Espece::Pillard, p, danger, true);
        }
    }
}

/// Oublie ce que le train a laissé loin derrière et tient à jour les obstacles.
pub fn nettoyer(
    mut commands: Commands,
    convoi: Res<Convoi>,
    mut obstacles: ResMut<Obstacles>,
    decors: Query<(Entity, &Transform, Option<&Obstacle>), With<Decor>>,
) {
    obstacles.0.clear();
    let limite = convoi.centre().x - 480.0;
    for (e, t, o) in &decors {
        if t.translation.x < limite {
            commands.entity(e).despawn();
        } else if let Some(o) = o {
            obstacles.0.push(o.0);
        }
    }
}

/// Une journée dure douze minutes.
pub fn eclairer(
    time: Res<Time>,
    tempete: Res<Tempete>,
    climat: Res<Climat>,
    mut nuees: ResMut<Nuees>,
    mut partie: ResMut<Partie>,
    mut ambiante: ResMut<GlobalAmbientLight>,
    mut fond: ResMut<ClearColor>,
    soleil: Single<(&mut DirectionalLight, &mut Transform), With<Soleil>>,
) {
    partie.heure = (partie.heure + time.delta_secs() / 30.0).rem_euclid(24.0);
    let heure = partie.heure;
    let rampe = |a: f32, b: f32| ((heure - a) / (b - a)).clamp(0.0, 1.0);
    let jour = rampe(5.0, 7.5) * (1.0 - rampe(18.0, 20.5));
    let soir = 1.0 - (jour * 2.0 - 1.0).abs();
    let s = tempete.intensite;
    let nuit = Vec3::new(0.42, 0.56, 1.0);
    let teinte = nuit.lerp(Vec3::new(1.0, 0.87, 0.68), jour).lerp(Vec3::new(1.0, 0.48, 0.22), soir * 0.7);
    let teinte = teinte * climat.mixe(|f| f.lumiere);
    nuees.jour = teinte.lerp(Vec3::ONE, 0.35) * (0.16 + 0.84 * jour);
    let (mut l, mut t) = soleil.into_inner();
    l.color = Color::linear_rgb(teinte.x, teinte.y, teinte.z);
    l.illuminance = (1500.0 + 9000.0 * jour) * (1.0 - 0.72 * s);
    // Lumière toujours oblique : ce sont les ombres qui donnent le volume.
    let azimut = -2.3 + 1.5 * rampe(5.0, 20.5);
    *t = Transform::from_xyz(azimut.cos(), 0.85, azimut.sin()).looking_at(Vec3::ZERO, Vec3::Y);
    ambiante.color = Color::linear_rgb(0.72, 0.80, 1.0);
    ambiante.brightness = 330.0 + 260.0 * jour + 250.0 * s;
    fond.0 = Color::linear_rgb(0.42 * jour, 0.25 * jour, 0.12 * jour);
}
