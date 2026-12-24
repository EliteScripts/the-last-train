//! Biomes traversés : couleurs, décor, ciel, météo et effets sur la partie.

use crate::{modeles::Cle, monde::relief, partie::*, regles::Hasard, train::Convoi};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(usize)]
pub enum Biome {
    Desert,
    Cendres,
    Marais,
    Hiver,
    Rouille,
    Irradie,
}

/// Ce qui flotte dans l'air par temps calme.
#[derive(Clone, Copy)]
pub struct Air {
    pub nombre: f32,
    pub couleur: [f32; 4],
    pub taille: f32,
    /// Déplacement en m/s : est, altitude, sud.
    pub vent: [f32; 3],
    pub lumineux: bool,
}

pub struct Fiche {
    pub nom: &'static str,
    pub effet: &'static str,
    /// Creux et crêtes du sol, en couleurs linéaires.
    pub sol: [[f32; 3]; 2],
    /// Teinte appliquée au décor et aux ruines.
    pub decor: u32,
    pub lumiere: Vec3,
    pub tempete: &'static str,
    /// Couleur linéaire des nuées de la tempête.
    pub brume: [f32; 3],
    pub nuage: [f32; 3],
    pub air: Air,
    /// Points de vie perdus par seconde à pied, hors du train.
    pub dehors: f32,
    pub fatigue: f32,
    pub charbon: f32,
    /// Poids des attaques : zombies, hyènes, raid motorisé, embuscade.
    pub vagues: [usize; 4],
    pub butin: Option<Denree>,
    /// Rudesse des collines (0 = plat).
    pub relief: f32,
}

const fn air(nombre: f32, couleur: [f32; 4], taille: f32, vent: [f32; 3], lumineux: bool) -> Air {
    Air { nombre, couleur, taille, vent, lumineux }
}

static FICHES: [Fiche; 6] = [
    Fiche {
        nom: "Désert",
        effet: "pillards et tempêtes de sable",
        sol: [[0.50, 0.285, 0.125], [0.65, 0.41, 0.21]],
        decor: 0xffffff,
        lumiere: Vec3::new(1.0, 1.0, 1.0),
        tempete: "Tempête de sable",
        brume: [0.62, 0.40, 0.20],
        nuage: [0.95, 0.88, 0.78],
        air: air(50.0, [0.8, 0.6, 0.38, 0.35], 0.35, [-7.0, 0.0, 1.0], false),
        dehors: 0.0,
        fatigue: 1.0,
        charbon: 1.0,
        vagues: [1, 1, 1, 1],
        butin: None,
        relief: 0.85,
    },
    Fiche {
        nom: "Terres brûlées",
        effet: "la chaleur épuise l'équipage",
        sol: [[0.026, 0.023, 0.023], [0.088, 0.077, 0.073]],
        decor: 0x8a7a72,
        lumiere: Vec3::new(1.0, 0.80, 0.66),
        tempete: "Tempête de cendres",
        brume: [0.13, 0.105, 0.095],
        nuage: [0.20, 0.17, 0.16],
        air: air(230.0, [7.0, 1.8, 0.3, 1.0], 0.55, [-2.0, 2.6, 0.8], true),
        dehors: 0.0,
        fatigue: 1.6,
        charbon: 0.85,
        vagues: [1, 3, 2, 1],
        butin: Some(Denree::Charbon),
        relief: 1.25,
    },
    Fiche {
        nom: "Marais toxique",
        effet: "l'air empoisonne ceux qui sont à pied",
        sol: [[0.040, 0.042, 0.022], [0.118, 0.108, 0.058]],
        decor: 0xa9b48c,
        lumiere: Vec3::new(0.92, 0.98, 0.78),
        tempete: "Nappe toxique",
        brume: [0.24, 0.34, 0.09],
        nuage: [0.50, 0.58, 0.36],
        air: air(70.0, [0.30, 0.42, 0.12, 0.13], 9.0, [-1.4, 0.0, 0.5], false),
        dehors: 0.35,
        fatigue: 1.1,
        charbon: 1.0,
        vagues: [4, 1, 0, 1],
        butin: Some(Denree::Bois),
        relief: 0.35,
    },
    Fiche {
        nom: "Hiver nucléaire",
        effet: "le froid consomme plus de charbon",
        sol: [[0.43, 0.49, 0.57], [0.66, 0.70, 0.76]],
        decor: 0xc4d2e4,
        lumiere: Vec3::new(0.80, 0.90, 1.08),
        tempete: "Blizzard",
        brume: [0.66, 0.73, 0.82],
        nuage: [0.72, 0.77, 0.84],
        air: air(700.0, [1.0, 1.0, 1.0, 1.0], 0.62, [-3.5, -4.0, 1.6], false),
        dehors: 0.15,
        fatigue: 1.35,
        charbon: 1.45,
        vagues: [2, 3, 1, 1],
        butin: Some(Denree::Munitions),
        relief: 1.20,
    },
    Fiche {
        nom: "Cimetière de rouille",
        effet: "ferraille abondante, territoire des pillards",
        sol: [[0.085, 0.036, 0.026], [0.185, 0.080, 0.052]],
        decor: 0xe0a890,
        lumiere: Vec3::new(1.0, 0.86, 0.76),
        tempete: "Tempête de limaille",
        brume: [0.36, 0.17, 0.09],
        nuage: [0.52, 0.40, 0.34],
        air: air(80.0, [0.42, 0.19, 0.09, 0.75], 0.45, [-9.0, -0.4, 2.0], false),
        dehors: 0.0,
        fatigue: 1.0,
        charbon: 1.0,
        vagues: [1, 0, 4, 3],
        butin: Some(Denree::Ferraille),
        relief: 0.75,
    },
    Fiche {
        nom: "Zone irradiée",
        effet: "les radiations rongent ceux qui sont à pied",
        sol: [[0.145, 0.140, 0.105], [0.285, 0.275, 0.190]],
        decor: 0xc8ccb4,
        lumiere: Vec3::new(0.88, 1.0, 0.90),
        tempete: "Orage radioactif",
        brume: [0.20, 0.27, 0.22],
        nuage: [0.36, 0.42, 0.37],
        air: air(130.0, [0.6, 4.6, 1.9, 1.0], 0.50, [-0.8, 0.9, 0.4], true),
        dehors: 0.6,
        fatigue: 1.2,
        charbon: 1.0,
        vagues: [4, 2, 1, 0],
        butin: None,
        relief: 1.0,
    },
];

impl Biome {
    pub const TOUS: [Self; 6] =
        [Self::Desert, Self::Cendres, Self::Marais, Self::Hiver, Self::Rouille, Self::Irradie];

    pub fn fiche(self) -> &'static Fiche {
        &FICHES[self as usize]
    }

    /// Petit décor, tiré au hasard dans cette liste.
    pub fn decor(self, h: &mut Hasard) -> Cle {
        use Cle::*;
        let i = h.indice(3);
        let choix: &[Cle] = match self {
            Self::Desert => &[Rocher(i), Rocher(i), Cactus, Cactus, Palmier(i), Palmier(i), Voiture(i), Ossements],
            Self::Cendres => &[ArbreMort(i), ArbreMort(i), ArbreMort(i), Fissure(i), Fissure(i), Rocher(i), Voiture(i), Ossements],
            Self::Marais => &[Flaque(i), Flaque(i), Flaque(i), ArbreMort(i), ArbreMort(i), Baril, Roseaux, Roseaux, Voiture(i)],
            Self::Hiver => &[Sapin(i), Sapin(i), Sapin(i), Congere, Congere, Rocher(i), ArbreMort(i), Voiture(i)],
            Self::Rouille => &[Conteneur(i), Conteneur(i), Voiture(i), Voiture(i), Voiture(i), Pylone, Baril, Rocher(i)],
            Self::Irradie => &[Cristal(i), Cristal(i), Baril, ArbreMort(i), ArbreMort(i), Flaque(i), Rocher(i), Voiture(i)],
        };
        choix[h.indice(choix.len())]
    }
}

/// Longueur d'un biome et largeur du fondu, en mètres vers l'est.
pub const ETENDUE: f32 = 1300.0;
const FONDU: f32 = 80.0;

/// Suite des biomes d'une partie, tirée au départ : jamais deux fois le même d'affilée.
#[derive(Resource)]
pub struct Contrees(Vec<Biome>);

impl FromWorld for Contrees {
    fn from_world(world: &mut World) -> Self {
        Self::tirer(&mut world.resource_mut::<Hasard>())
    }
}

impl Contrees {
    pub fn tirer(h: &mut Hasard) -> Self {
        #[cfg(feature = "demo")]
        if let Some(b) = std::env::var("TRAIN_DEMO_BIOME").ok().and_then(|v| Biome::TOUS.get(v.parse::<usize>().ok()?)) {
            return Self(vec![*b]);
        }
        let mut suite = vec![Biome::Desert];
        // Paquets mélangés : tous les biomes passent avant qu'un seul ne revienne.
        while suite.len() < 600 {
            let mut paquet = Biome::TOUS.to_vec();
            if suite.len() == 1 {
                paquet.remove(0);
            }
            while !paquet.is_empty() {
                let i = h.indice(paquet.len());
                if suite.last() == Some(&paquet[i]) && paquet.len() > 1 {
                    continue;
                }
                suite.push(paquet.remove(i));
            }
        }
        suite.dedup();
        Self(suite)
    }
    fn numero(&self, n: i32) -> Biome {
        self.0[n.max(0) as usize % self.0.len()]
    }
    pub fn rudesses(&self) -> Vec<f32> {
        self.0.iter().map(|b| b.fiche().relief).collect()
    }
    pub fn en(&self, x: f32) -> Biome {
        self.numero((x / ETENDUE).floor() as i32)
    }
    /// Biomes de part et d'autre de la frontière la plus proche et part du second.
    pub fn melange(&self, x: f32) -> (Biome, Biome, f32) {
        let n = (x / ETENDUE).round();
        let t = ((x - n * ETENDUE) / FONDU + 0.5).clamp(0.0, 1.0);
        (self.numero(n as i32 - 1), self.numero(n as i32), t * t * (3.0 - 2.0 * t))
    }
    pub fn couleur_sol(&self, p: Vec2, r: f32) -> [f32; 4] {
        // Frontière sinueuse plutôt que rectiligne.
        let (a, b, t) = self.melange(p.x + relief(p.yx() * 0.6) * 16.0);
        let c = (0.5 + r * 0.17).clamp(0.0, 1.0);
        let teinte = |b: Biome| {
            let [bas, haut] = b.fiche().sol.map(Vec3::from);
            bas.lerp(haut, c)
        };
        teinte(a).lerp(teinte(b), t).extend(1.0).to_array()
    }
}

/// Biome où se trouve le train, avec le fondu vers le voisin.
#[derive(Resource)]
pub struct Climat {
    pub biome: Biome,
    pub a: Biome,
    pub b: Biome,
    pub part: f32,
}

impl Default for Climat {
    fn default() -> Self {
        Self { biome: Biome::Desert, a: Biome::Desert, b: Biome::Desert, part: 0.0 }
    }
}

impl Climat {
    pub fn fiche(&self) -> &'static Fiche {
        self.biome.fiche()
    }
    pub fn mixe(&self, f: impl Fn(&Fiche) -> Vec3) -> Vec3 {
        f(self.a.fiche()).lerp(f(self.b.fiche()), self.part)
    }
}

pub fn situer(
    convoi: Res<Convoi>,
    contrees: Res<Contrees>,
    ecran: Res<State<Ecran>>,
    mut climat: ResMut<Climat>,
    mut annonce: ResMut<Annonce>,
) {
    if convoi.wagons.is_empty() {
        return;
    }
    let x = convoi.wagons[0].rect.centre.x;
    (climat.a, climat.b, climat.part) = contrees.melange(x);
    let ici = contrees.en(x);
    if ici != climat.biome {
        climat.biome = ici;
        if *ecran.get() == Ecran::EnJeu {
            annonce.dire(format!("{} : {}", ici.fiche().nom, ici.fiche().effet));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_biomes_changent_et_passent_tous() {
        for g in 1..60 {
            let c = Contrees::tirer(&mut Hasard::graine(g * 977));
            assert_eq!(c.en(0.0), Biome::Desert);
            assert!(c.0.windows(2).all(|w| w[0] != w[1]));
            assert!(Biome::TOUS.iter().all(|b| c.0[..6].contains(b)));
        }
    }

    #[test]
    fn le_fondu_est_continu() {
        let c = Contrees::tirer(&mut Hasard::graine(5));
        let teinte = |x: f32| Vec4::from(c.couleur_sol(Vec2::new(x, 0.0), 0.0));
        for i in 0..12_000 {
            let x = i as f32;
            assert!((teinte(x) - teinte(x + 1.0)).length() < 0.06, "saut à {x} m");
        }
        let (a, b, t) = c.melange(ETENDUE + FONDU);
        assert!(t == 1.0 && a == c.en(ETENDUE - 1.0) && b == c.en(ETENDUE + 1.0));
    }
}
