//! Moteur de particules : fumées, feux, nuages, tempêtes et air des biomes.
//!
//! Toutes les particules tiennent dans deux maillages reconstruits à chaque image
//! (voiles et lueurs), donc deux appels de dessin quel que soit leur nombre.

use crate::{biomes::*, kit::*, monde::*, regles::Hasard, relief::altitude, tempete::Tempete};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

#[derive(Clone, Copy)]
pub struct Grain {
    pub pos: Vec3,
    pub vel: Vec3,
    /// Diamètre à la naissance.
    pub taille: f32,
    /// Part de grossissement sur toute la vie (négatif : rétrécit).
    pub gonfle: f32,
    pub vie: f32,
    pub duree: f32,
    pub couleur: Vec4,
    pub poids: f32,
    pub lumineux: bool,
}

/// Particules vivantes et éclairage du moment.
#[derive(Resource)]
pub struct Nuees {
    grains: Vec<Grain>,
    pub jour: Vec3,
}

impl Default for Nuees {
    fn default() -> Self {
        Self { grains: vec![], jour: Vec3::ONE }
    }
}

const MAXIMUM: usize = 6000;

impl Nuees {
    pub fn ajouter(&mut self, g: Grain) {
        if self.grains.len() < MAXIMUM {
            self.grains.push(g);
        }
    }
    #[cfg(feature = "demo")]
    pub fn compte(&self) -> usize {
        self.grains.len()
    }
}

/// Maillage en construction : des carrés tournés vers la caméra.
#[derive(Default)]
struct Toile {
    pos: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    col: Vec<[f32; 4]>,
    idx: Vec<u32>,
}

impl Toile {
    fn carre(&mut self, centre: Vec3, u: Vec3, v: Vec3, couleur: Vec4, tuile: u32) {
        let base = self.pos.len() as u32;
        let (tu, tv) = ((tuile % 2) as f32 * 0.5, (tuile / 2 % 2) as f32 * 0.5);
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0f32)] {
            self.pos.push((centre + u * a + v * b).into());
            self.uv.push([tu + 0.25 + a * 0.248, tv + 0.25 - b * 0.248]);
            self.col.push(couleur.into());
        }
        self.idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    fn mesh(mut self) -> Mesh {
        if self.pos.is_empty() {
            self.carre(Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, Vec4::ZERO, 0);
        }
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.col)
            .with_inserted_indices(Indices::U32(self.idx))
    }
}

/// Voile éclairé (faux) ou lueur additive (vrai).
#[derive(Component)]
pub struct Couche(bool);

/// Quatre volutes de fumée différentes : bruit fractal, bord fondu, dessus plus clair.
fn texture_volutes() -> Image {
    const N: usize = 256;
    const M: usize = N / 2;
    let mut octets = vec![0u8; N * N * 4];
    for tuile in 0..4 {
        let mut h = Hasard::graine(911 + tuile as u32 * 77);
        let grille: Vec<f32> = (0..33 * 33).map(|_| h.f()).collect();
        let bruit = |x: f32, y: f32| {
            let (i, j) = (x as usize, y as usize);
            let lisse = |t: f32| t * t * (3.0 - 2.0 * t);
            let (a, b) = (lisse(x.fract()), lisse(y.fract()));
            let g = |i: usize, j: usize| grille[(j % 33) * 33 + i % 33];
            let l = |p: f32, q: f32, t: f32| p + (q - p) * t;
            l(l(g(i, j), g(i + 1, j), a), l(g(i, j + 1), g(i + 1, j + 1), a), b)
        };
        for y in 0..M {
            for x in 0..M {
                let (u, v) = (x as f32 / M as f32, y as f32 / M as f32);
                let fbm: f32 =
                    (0..4).map(|o| bruit(u * 4.0 * (1 << o) as f32, v * 4.0 * (1 << o) as f32) / (2 << o) as f32).sum();
                let r = Vec2::new(u - 0.5, v - 0.5).length() * 2.0;
                let a = ((1.0 - r) * 1.5 + (fbm - 0.47) * 1.7 * (1.0 - r * 0.5)).clamp(0.0, 1.0);
                let a = a * a * (3.0 - 2.0 * a) * ((1.0 - r) * 5.0).clamp(0.0, 1.0);
                let clair = (0.80 + (0.5 - v) * 0.34 + (fbm - 0.47) * 0.5).clamp(0.0, 1.0);
                let k = ((tuile / 2 * M + y) * N + tuile % 2 * M + x) * 4;
                let c = (clair * 255.0) as u8;
                octets[k..k + 4].copy_from_slice(&[c, c, c, (a * 255.0) as u8]);
            }
        }
    }
    let taille = Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: 1 };
    Image::new(taille, TextureDimension::D2, octets, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
}

pub fn installer(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut matieres: ResMut<Assets<StandardMaterial>>,
) {
    let volutes = images.add(texture_volutes());
    for lumineux in [false, true] {
        let m = matieres.add(StandardMaterial {
            base_color_texture: Some(volutes.clone()),
            alpha_mode: if lumineux { AlphaMode::Add } else { AlphaMode::Blend },
            unlit: true,
            cull_mode: None,
            ..default()
        });
        commands.spawn((
            Couche(lumineux),
            Mesh3d(meshes.add(Toile::default().mesh())),
            MeshMaterial3d(m),
            Transform::default(),
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}

pub fn animer(time: Res<Time>, mut nuees: ResMut<Nuees>) {
    let dt = time.delta_secs();
    nuees.grains.retain_mut(|g| {
        g.vie -= dt;
        g.vel.y -= g.poids * dt;
        g.vel *= 1.0 - (0.5 * dt).min(1.0);
        g.pos += g.vel * dt;
        if g.poids > 0.0 {
            // Les débris s'arrêtent au sol.
            let bas = altitude(plan(g.pos)) + 0.05;
            if g.pos.y < bas {
                g.pos.y = bas;
                g.vel = Vec3::ZERO;
            }
        }
        g.vie > 0.0
    });
}

/// Hasard sans état : même (i, k), même valeur entre 0 et 1.
fn tirage(i: i32, k: i32) -> f32 {
    let mut x = (i as u32).wrapping_mul(0x9e37_79b9) ^ (k as u32).wrapping_mul(0x85eb_ca6b);
    x = (x ^ (x >> 15)).wrapping_mul(0x2c1b_3c6d);
    x = (x ^ (x >> 12)).wrapping_mul(0x297a_2d39);
    ((x ^ (x >> 15)) >> 8) as f32 / (1 << 24) as f32
}

/// Maille des nuages d'altitude, en mètres.
const MAILLE: f32 = 150.0;

pub fn peindre(
    time: Res<Time>,
    nuees: Res<Nuees>,
    climat: Res<Climat>,
    tempete: Res<Tempete>,
    vue: Res<Vue>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut couches: Query<(&Couche, &Mesh3d, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    let vers = direction_camera();
    let droite = Vec3::Y.cross(vers).normalize();
    let haut = vers.cross(droite);
    let jour = nuees.jour;
    // La projection est orthographique : avancer vers la caméra ne déplace rien à l'écran,
    // mais évite que les volutes soient tranchées par le sol.
    let ancre_sol = altitude(vue.centre);
    let ancre = sol(vue.centre) + vers * 90.0;
    let (mut voiles, mut lueurs) = (Toile::default(), Toile::default());
    let eclaire = |c: Vec3, a: f32| (c * jour).extend(a);
    let s = tempete.intensite;
    let echelle = vue.hauteur / 95.0;

    // Nuages d'altitude : ombres au sol d'abord, volutes ensuite.
    let vent = Vec2::new(-5.0, 1.6) * t;
    let centre = ((vue.centre - vent) / MAILLE).floor().as_ivec2();
    let rayon = (vue.hauteur * 1.5 / MAILLE).ceil() as i32 + 1;
    let teinte = climat.mixe(|f| f.nuage.into());
    // De près, les nuages s'effacent pour ne pas cacher les combats.
    let voile = ((vue.hauteur - 50.0) / 90.0).clamp(0.0, 1.0) * 0.30;
    let mut volutes = vec![];
    for i in -rayon..=rayon {
        for j in -rayon..=rayon {
            let c = centre + IVec2::new(i, j);
            let g = c.x.wrapping_mul(7919) ^ c.y.wrapping_mul(104_729);
            if tirage(g, 0) > 0.42 {
                continue;
            }
            let foyer = (c.as_vec2() + Vec2::new(tirage(g, 1), tirage(g, 2))) * MAILLE + vent;
            let ampleur = 0.7 + tirage(g, 3) * 0.7;
            for k in 0..22 {
                let q = |n: i32| tirage(g, 10 + k * 5 + n);
                let r = q(0).sqrt();
                let a = q(1) * std::f32::consts::TAU + t * 0.012;
                let p = foyer + Vec2::new(a.cos() * 34.0, a.sin() * 17.0) * r * ampleur;
                let taille = (17.0 - 8.0 * r + q(2) * 5.0) * ampleur;
                let bord = 1.0 - r * 0.45;
                voiles.carre(
                    a_plat(p) + Vec3::Y * ancre_sol + vers * 45.0 - ancre,
                    Vec3::X * taille,
                    Vec3::NEG_Z * taille,
                    Vec4::new(0.0, 0.0, 0.0, 0.10 * bord * (1.0 - s * 0.7)),
                    k as u32,
                );
                volutes.push((a_plat(p) + Vec3::Y * ancre_sol + Vec3::new(18.0, 42.0 + q(3) * 6.0, -14.0), taille, voile * bord, k as u32));
            }
        }
    }

    for g in &nuees.grains {
        let k = g.vie / g.duree;
        let r = (g.taille * (1.0 + g.gonfle * (1.0 - k)) * 0.5).max(0.02);
        let alpha = g.couleur.w * (k * 2.0).min(1.0) * ((1.0 - k) * 14.0 + 0.25).min(1.0);
        let tuile = (g.duree * 977.0) as u32;
        let angle = (g.duree * 41.0).sin() * 0.7 + (1.0 - k) * 0.5;
        let (sin, cos) = angle.sin_cos();
        let (u, v) = ((droite * cos + haut * sin) * r, (haut * cos - droite * sin) * r);
        let p = g.pos + vers * (r * 1.4) - ancre;
        let c = g.couleur.truncate();
        if g.lumineux {
            lueurs.carre(p, u, v, c.extend(alpha), tuile);
        } else {
            voiles.carre(p, u, v, eclaire(c, alpha), tuile);
        }
    }

    // Particules recyclées dans une boîte qui suit la vue : air du biome, puis tempête.
    let cote = vue.hauteur * 2.7;
    let base = sol(vue.centre);
    let boite = |i: i32, k: i32, vit: Vec3, sommet: f32| {
        let plie = |o: f32, v: f32, c: f32| (o * cote + t * v - c).rem_euclid(cote) - cote * 0.5;
        let y = (tirage(i, k + 2) * sommet + t * vit.y).rem_euclid(sommet);
        let x = plie(tirage(i, k), vit.x, vue.centre.x);
        let z = plie(tirage(i, k + 1), vit.z, vue.centre.y);
        // Fondu aux bords de la boîte et du plafond : aucune apparition brusque.
        let fondu = ((0.5 - x.abs().max(z.abs()) / cote) * 12.0).clamp(0.0, 1.0)
            * (y.min(sommet - y) / sommet * 8.0).clamp(0.0, 1.0);
        (base + Vec3::new(x, y, z), fondu)
    };
    for (b, part) in [(climat.a, 1.0 - climat.part), (climat.b, climat.part)] {
        let air = b.fiche().air;
        let couleur = Vec4::from(air.couleur);
        for i in 0..(air.nombre * part * (1.0 - 0.5 * s)) as i32 {
            let allure = 0.7 + tirage(i, 60) * 0.6;
            let (mut p, fondu) = boite(i, 50, Vec3::from(air.vent) * allure, 26.0);
            if air.taille > 4.0 {
                p.y = altitude(plan(p)) + 1.5;
            }
            p += droite * (t * 0.9 * allure + i as f32).sin() * 0.8;
            let r = air.taille * (0.6 + tirage(i, 61) * 0.8) * 0.5 * echelle.max(0.6).sqrt();
            let scintille = if air.lumineux { 0.55 + 0.45 * (t * 3.0 + i as f32 * 1.7).sin() } else { 1.0 };
            let alpha = couleur.w * scintille * if air.taille > 4.0 { (fondu * 1.5).clamp(0.5, 1.0) } else { fondu };
            let ou = p + vers * (r * 1.4) - ancre;
            let toile = if air.lumineux { &mut lueurs } else { &mut voiles };
            let c = if air.lumineux { couleur.truncate().extend(alpha) } else { eclaire(couleur.truncate(), alpha) };
            toile.carre(ou, droite * r, haut * r, c, i as u32);
        }
    }
    if s > 0.01 {
        let brume = climat.mixe(|f| f.brume.into());
        // Nuées roulantes, par trois épaisseurs, puis filets portés par le vent.
        for i in 0..620 {
            let couche = i % 3;
            let vit = Vec3::new(-17.0 - 9.0 * couche as f32 - tirage(i, 70) * 6.0, 0.0, 4.0 + 2.0 * tirage(i, 71));
            let (p, _) = boite(i, 72, vit, 10.0);
            let d = plan(p) - vue.centre;
            let fondu = ((0.5 - d.abs().max_element() / cote) * 10.0).clamp(0.0, 1.0);
            let r = (5.0 + tirage(i, 75) * 8.0) * echelle.max(0.7) * (1.0 + 0.15 * (t * 0.8 + i as f32).sin());
            let a = (t * 0.35 + i as f32).sin() * 0.5;
            let (u, v) = ((droite * a.cos() + haut * a.sin()) * r * 1.35, (haut * a.cos() - droite * a.sin()) * r * 0.8);
            let clair = 0.82 + 0.36 * tirage(i, 76);
            let alpha = s * fondu * (0.11 + 0.12 * tirage(i, 77));
            voiles.carre(p + vers * r - ancre, u, v, eclaire(brume * clair, alpha), i as u32);
        }
        for i in 0..420 {
            let vit = Vec3::new(-48.0 - 26.0 * tirage(i, 80), 0.0, 9.0);
            let (p, fondu) = boite(i, 82, vit, 14.0);
            let sens = Vec3::new(droite.dot(vit), haut.dot(vit), 0.0).normalize();
            let (u, v) = (droite * sens.x + haut * sens.y, haut * sens.x - droite * sens.y);
            let l = 2.0 + 3.0 * tirage(i, 86);
            voiles.carre(p + vers * 3.0 - ancre, u * l, v * 0.12 * echelle, eclaire(brume * 1.7, s * fondu * 0.55), i as u32);
        }
    }
    for (p, taille, alpha, tuile) in volutes {
        if alpha > 0.005 {
            voiles.carre(p - ancre, droite * taille * 1.15, haut * taille * 0.8, eclaire(teinte, alpha), tuile);
        }
    }

    let mut toiles = [Some(voiles), Some(lueurs)];
    for (c, m, mut place) in &mut couches {
        // Les lueurs passent après les voiles dans le tri des transparences.
        let avance = if c.0 { 1.0 } else { 0.0 };
        let toile = toiles[c.0 as usize].take().unwrap_or_default();
        place.translation = ancre + vers * avance;
        let _ = meshes.insert(m.0.id(), toile.mesh());
    }
}

/// Fumée, flamme, sang ou poussière : la matière choisit la teinte et la lumière.
pub fn particule(
    commands: &mut Commands,
    mats: &Matieres,
    matiere: &Handle<StandardMaterial>,
    pos: Vec3,
    vel: Vec3,
    taille: f32,
    duree: f32,
    fumee: bool,
) {
    let (couleur, lumineux) = if *matiere == mats.fumee {
        (Vec4::new(0.52, 0.49, 0.45, 0.62), false)
    } else if *matiere == mats.fumee_noire {
        (Vec4::new(0.035, 0.028, 0.024, 0.75), false)
    } else if *matiere == mats.poussiere {
        (Vec4::new(-1.0, 0.0, 0.0, 0.45), false)
    } else if *matiere == mats.feu {
        (Vec4::new(7.0, 2.4, 0.5, 1.0), true)
    } else if *matiere == mats.sang {
        (Vec4::new(0.20, 0.012, 0.008, 1.0), false)
    } else {
        (Vec4::new(0.03, 0.022, 0.016, 1.0), false)
    };
    commands.queue(move |monde: &mut World| {
        let mut couleur = couleur;
        if couleur.x < 0.0 {
            // La poussière prend la couleur du sol traversé.
            let c = monde.resource::<Climat>().mixe(|f| Vec3::from(f.sol[1]));
            couleur = c.extend(couleur.w);
        }
        monde.resource_mut::<Nuees>().ajouter(Grain {
            pos, vel, couleur, lumineux, duree,
            vie: duree,
            taille: taille * if fumee { 1.5 } else { 2.0 },
            gonfle: if fumee { 2.6 } else { -0.6 },
            poids: if fumee { 0.0 } else { 16.0 },
        });
    });
}
