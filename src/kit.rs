//! Sculpture de modèles en un seul maillage coloré, matériaux et police.

use crate::{biomes::Biome, modeles::Cle, regles::Hasard};
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

pub fn rgb(hex: u32) -> Color {
    Color::srgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Assemble boîtes et cylindres en un maillage unique : un objet = une entité.
#[derive(Default)]
pub struct Modele {
    positions: Vec<[f32; 3]>,
    normales: Vec<[f32; 3]>,
    couleurs: Vec<[f32; 4]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
    pub repere: Transform,
}

impl Modele {
    pub fn face(&mut self, hex: u32, coins: &[Vec3], normale: Vec3) {
        let base = self.positions.len() as u32;
        let c = rgb(hex).to_linear().to_f32_array();
        for p in coins {
            self.positions.push(self.repere.transform_point(*p).into());
            self.normales.push((self.repere.rotation * normale).into());
            self.couleurs.push(c);
            self.uvs.push([0.0, 0.0]);
        }
        for i in 1..coins.len() as u32 - 1 {
            self.indices.extend([base, base + i, base + i + 1]);
        }
    }
    pub fn bloc(&mut self, hex: u32, pos: [f32; 3], taille: [f32; 3]) -> &mut Self {
        self.bloc_tourne(hex, pos, taille, Quat::IDENTITY)
    }
    pub fn bloc_tourne(&mut self, hex: u32, pos: [f32; 3], taille: [f32; 3], q: Quat) -> &mut Self {
        let (o, d) = (Vec3::from(pos), Vec3::from(taille) / 2.0);
        for n in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z] {
            let u = if n.y != 0.0 { Vec3::X } else { Vec3::Y };
            let v = n.cross(u);
            let coin = |a: f32, b: f32| o + q * ((n + u * a + v * b) * d);
            self.face(hex, &[coin(-1.0, -1.0), coin(1.0, -1.0), coin(1.0, 1.0), coin(-1.0, 1.0)], q * n);
        }
        self
    }
    /// Cylindre (ou cône tronqué) d'axe quelconque.
    pub fn tube(&mut self, hex: u32, pos: [f32; 3], axe: Vec3, diametre: f32, longueur: f32, bout: f32) -> &mut Self {
        const N: usize = 10;
        let (o, q) = (Vec3::from(pos), Quat::from_rotation_arc(Vec3::Y, axe.normalize()));
        let cercle = |i: usize, haut: bool| {
            let a = i as f32 / N as f32 * std::f32::consts::TAU;
            let r = diametre / 2.0 * if haut { bout } else { 1.0 };
            o + q * Vec3::new(a.cos() * r, if haut { longueur / 2.0 } else { -longueur / 2.0 }, a.sin() * r)
        };
        for i in 0..N {
            let a = (i as f32 + 0.5) / N as f32 * std::f32::consts::TAU;
            self.face(
                hex,
                &[cercle(i, false), cercle(i, true), cercle(i + 1, true), cercle(i + 1, false)],
                q * Vec3::new(a.cos(), 0.0, a.sin()),
            );
        }
        let haut: Vec<Vec3> = (0..N).rev().map(|i| cercle(i, true)).collect();
        let bas: Vec<Vec3> = (0..N).map(|i| cercle(i, false)).collect();
        self.face(hex, &haut, q * Vec3::Y);
        self.face(hex, &bas, q * Vec3::NEG_Y);
        self
    }
    pub fn roue(&mut self, x: f32, z: f32, diametre: f32, epaisseur: f32) -> &mut Self {
        self.tube(0x1b1a19, [x, diametre / 2.0, z], Vec3::Z, diametre, epaisseur, 1.0)
            .tube(0x6d675e, [x, diametre / 2.0, z], Vec3::Z, diametre * 0.45, epaisseur + 0.06, 1.0)
    }
    pub fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normales)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.couleurs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// Matières partagées. Les modèles portent leurs couleurs dans leurs sommets.
#[derive(Resource)]
pub struct Matieres {
    pub peint: Handle<StandardMaterial>,
    /// Décor teinté selon le biome.
    teintes: [Handle<StandardMaterial>; 6],
    lave: Handle<StandardMaterial>,
    acide: Handle<StandardMaterial>,
    cristal: Handle<StandardMaterial>,
    pub sable: Handle<StandardMaterial>,
    pub traceur: Handle<StandardMaterial>,
    pub traceur_ennemi: Handle<StandardMaterial>,
    pub feu: Handle<StandardMaterial>,
    pub fumee: Handle<StandardMaterial>,
    pub fumee_noire: Handle<StandardMaterial>,
    pub poussiere: Handle<StandardMaterial>,
    pub sang: Handle<StandardMaterial>,
    pub brulure: Handle<StandardMaterial>,
    pub balise: Handle<StandardMaterial>,
    /// Au-dessus des rescapés.
    pub appel: Handle<StandardMaterial>,
    pub lampe: Handle<StandardMaterial>,
    pub cube: Handle<Mesh>,
    pub sphere: Handle<Mesh>,
    pub disque: Handle<Mesh>,
}

impl Matieres {
    /// Matière d'un élément de décor dans un biome.
    pub fn decor(&self, cle: Cle, b: Biome) -> Handle<StandardMaterial> {
        match cle {
            Cle::Fissure(_) => &self.lave,
            Cle::Flaque(_) => &self.acide,
            Cle::Cristal(_) => &self.cristal,
            Cle::Congere | Cle::Sapin(_) => &self.peint,
            _ => &self.teintes[b as usize],
        }
        .clone()
    }
}

/// Grain et rides de sable, répétés sans couture.
fn texture_sable() -> Image {
    const N: usize = 256;
    let mut h = Hasard::graine(4242);
    let grain: Vec<f32> = (0..N * N).map(|_| h.f()).collect();
    let tau = std::f32::consts::TAU;
    let mut octets = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let (u, v) = (x as f32 / N as f32 * tau, y as f32 / N as f32 * tau);
            let doux = |r: usize| {
                let mut s = 0.0;
                for j in 0..r {
                    for i in 0..r {
                        s += grain[((y + j) % N) * N + (x + i) % N];
                    }
                }
                s / (r * r) as f32 - 0.5
            };
            let rides = (u * 14.0 + v * 5.0 + 2.2 * (v * 3.0).sin() + 1.4 * (u * 2.0).sin()).sin();
            let l = 0.86 + rides * 0.035 + doux(2) * 0.11 + doux(6) * 0.45;
            let o = (l.clamp(0.0, 1.0) * 255.0) as u8;
            octets.extend([o, o, o, 255]);
        }
    }
    let taille = Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: 1 };
    let mut image = Image::new(
        taille,
        TextureDimension::D2,
        octets,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

impl FromWorld for Matieres {
    fn from_world(world: &mut World) -> Self {
        let sable = world.resource_mut::<Assets<Image>>().add(texture_sable());
        let mut m = world.resource_mut::<Assets<StandardMaterial>>();
        let mat = |couleur: Color| StandardMaterial {
            base_color: couleur,
            perceptual_roughness: 0.95,
            reflectance: 0.12,
            ..default()
        };
        let voile = |hex: u32, a: f32| StandardMaterial {
            alpha_mode: AlphaMode::Blend,
            ..mat(rgb(hex).with_alpha(a))
        };
        let lueur = |hex: u32, force: f32| StandardMaterial {
            unlit: true,
            ..mat((rgb(hex).to_linear() * force).into())
        };
        let (peint, sable) = (
            m.add(mat(Color::WHITE)),
            m.add(StandardMaterial { base_color_texture: Some(sable), ..mat(Color::WHITE) }),
        );
        let teintes = Biome::TOUS.map(|b| m.add(mat(rgb(b.fiche().decor))));
        let (lave, acide, cristal) =
            (m.add(lueur(0xff5a18, 3.2)), m.add(StandardMaterial {
                base_color: rgb(0x3f5220),
                perceptual_roughness: 0.12,
                reflectance: 0.6,
                emissive: rgb(0x7f9a1c).to_linear() * 0.06,
                ..default()
            }), m.add(lueur(0x3fe39a, 1.5)));
        let (appel, lampe) = (m.add(lueur(0xffb020, 2.2)), m.add(lueur(0xffc070, 2.4)));
        let (traceur, traceur_ennemi, feu, balise) = (
            m.add(lueur(0xffd060, 7.0)),
            m.add(lueur(0xff5030, 7.0)),
            m.add(lueur(0xff9a30, 6.0)),
            m.add(lueur(0x40e0d0, 1.4)),
        );
        let (fumee, fumee_noire, poussiere) =
            (m.add(voile(0xb8b0a6, 0.4)), m.add(voile(0x2e2723, 0.6)), m.add(voile(0xd0a870, 0.35)));
        let (sang, brulure) = (m.add(mat(rgb(0x6d1a14))), m.add(voile(0x1c130d, 0.6)));
        let mut g = world.resource_mut::<Assets<Mesh>>();
        Self {
            peint, teintes, lave, acide, cristal, sable, traceur, traceur_ennemi, feu, fumee, fumee_noire, poussiere, sang, brulure, balise, appel, lampe,
            cube: g.add(Cuboid::new(1.0, 1.0, 1.0)),
            sphere: g.add(Sphere::new(0.5).mesh().ico(2).expect("subdivision valide")),
            disque: g.add(Cylinder::new(0.5, 0.02).mesh().resolution(18)),
        }
    }
}

/// Police embarquée : celle de Bevy ne contient pas les accents français.
#[derive(Resource)]
pub struct Police(pub Handle<Font>);

impl FromWorld for Police {
    fn from_world(world: &mut World) -> Self {
        let octets = include_bytes!("../assets/polices/BarlowCondensed-SemiBold.ttf").to_vec();
        Self(world.resource_mut::<Assets<Font>>().add(Font::from_bytes(octets)))
    }
}
