//! Ce qui pousse à avancer : la chaudière à nourrir, la horde qui suit et le temps survécu.

use crate::{biomes::Climat, ennemis::*, kit::*, modeles::*, monde::*, particules::particule, partie::*, regles::*, sons::*, train::*, unites::*};
use bevy::prelude::*;
use std::path::PathBuf;

/// Énergie rendue par unité brûlée ; `None` : ne brûle pas.
pub fn pouvoir(d: Denree) -> Option<f32> {
    match d {
        Denree::Charbon => Some(1.6),
        Denree::Bois => Some(1.0),
        Denree::Munitions => Some(1.3),
        Denree::Vivres => Some(0.6),
        Denree::Ferraille => None,
    }
}

/// Quantité jetée au feu à chaque clic.
pub const PELLETEE: f32 = 10.0;

#[derive(Resource)]
pub struct Foyer {
    /// De 0 à 100.
    pub energie: f32,
    /// Un membre d'équipage nourrit le feu depuis la cabine.
    pub chauffeur: bool,
}

impl Default for Foyer {
    fn default() -> Self {
        Self { energie: 85.0, chauffeur: false }
    }
}

impl Foyer {
    /// Part de la vitesse demandée que la chaudière peut fournir.
    pub fn puissance(&self) -> f32 {
        (0.12 + self.energie / 28.0).min(1.0)
    }
    /// Jette une pelletée au feu ; rend ce qui a brûlé.
    pub fn bruler(&mut self, partie: &mut Partie, d: Denree, voulu: f32) -> f32 {
        let Some(p) = pouvoir(d) else { return 0.0 };
        let n = voulu.min(partie.a(d)).min((100.0 - self.energie) / p).max(0.0);
        if n > 0.0 && partie.user(d, n) {
            self.energie += n * p;
            return n;
        }
        0.0
    }
}

pub fn chauffer(
    time: Res<Time>,
    convoi: Res<Convoi>,
    climat: Res<Climat>,
    mut foyer: ResMut<Foyer>,
    mut partie: ResMut<Partie>,
    mut annonce: ResMut<Annonce>,
    unites: Query<&Unite>,
) {
    let dt = time.delta_secs();
    partie.survie += dt;
    let montee = 1.0 + (convoi.pente * 14.0).clamp(-0.6, 1.4);
    let marche = if convoi.vitesse > 0.3 { consommation(convoi.cran, convoi.wagons.len()) * montee } else { 0.0 };
    let avant = foyer.energie;
    foyer.energie = (avant - (0.05 + marche * 2.3) * climat.fiche().charbon * dt).max(0.0);
    let loco = convoi.wagons.first().map(|w| w.entite);
    foyer.chauffeur = unites
        .iter()
        .any(|u| matches!(u.lieu, Lieu::ABord { wagon, .. } if Some(wagon) == loco));
    if foyer.chauffeur && foyer.energie < 72.0 {
        // Le bois d'abord : le charbon tient mieux et se garde pour les urgences.
        let d = if partie.a(Denree::Bois) >= 1.0 { Denree::Bois } else { Denree::Charbon };
        foyer.bruler(&mut partie, d, 2.5 * dt);
    }
    for (seuil, texte) in [(30.0, "Le feu baisse : brûlez quelque chose"), (8.0, "Chaudière presque éteinte !")] {
        if avant >= seuil && foyer.energie < seuil {
            annonce.alerter(texte);
        }
    }
}

/// La horde remonte la voie derrière le train et accélère sans cesse.
#[derive(Resource)]
pub struct Horde {
    pub s: f32,
    pub allure: f32,
    delai: f32,
    proche: bool,
}

impl Default for Horde {
    fn default() -> Self {
        Self { s: -480.0, allure: 2.4, delai: 0.0, proche: false }
    }
}

impl Horde {
    /// La horde d'une partie reprise, `s` sur la carte neuve.
    pub fn reprise(s: f32, survie: f32) -> Self {
        Self { s, allure: allure_horde(survie), ..default() }
    }
    /// Distance jusqu'à la queue du train.
    pub fn retard(&self, convoi: &Convoi) -> f32 {
        convoi.s - convoi.wagons.len() as f32 * PAS_WAGON - self.s
    }
}

/// Allure de la horde après `t` secondes de survie.
pub fn allure_horde(t: f32) -> f32 {
    (2.4 + t / 60.0 * 0.32).min(9.0)
}

pub fn poursuivre(
    mut commands: Commands,
    time: Res<Time>,
    mats: Res<Matieres>,
    modeles: Res<Modeles>,
    convoi: Res<Convoi>,
    voie: Res<Voie>,
    partie: Res<Partie>,
    mut horde: ResMut<Horde>,
    mut annonce: ResMut<Annonce>,
    mut sons: ResMut<Sons>,
    mut h: ResMut<Hasard>,
    ennemis: Query<&Ennemi>,
) {
    let dt = time.delta_secs();
    horde.allure = allure_horde(partie.survie);
    horde.s += horde.allure * dt;
    let retard = horde.retard(&convoi);
    // Jamais semée pour de bon, jamais devant la queue du train.
    horde.s += (retard - 1100.0).max(0.0) + (retard - 12.0).min(0.0);
    let retard = horde.retard(&convoi);
    if retard < 220.0 && !horde.proche {
        horde.proche = true;
        annonce.alerter("La horde arrive derrière nous !");
        sons.jouer(Son::Alerte);
    } else if retard > 320.0 {
        horde.proche = false;
    }
    if retard > 420.0 {
        return;
    }
    let q = voie.en(horde.s.max(voie.debut()));
    let travers = Vec2::from_angle(q.cap).perp();
    if h.chance(dt * 22.0) {
        // Le nuage soulevé par la masse se voit de loin.
        let p = q.p + travers * h.entre(-55.0, 55.0) - Vec2::from_angle(q.cap) * h.entre(0.0, 30.0);
        let taille = h.entre(6.0, 11.0);
        particule(&mut commands, &mats, &mats.poussiere, sol(p) + Vec3::Y * 2.0, Vec3::new(1.5, 1.2, 0.0), taille, 5.0, true);
    }
    horde.delai -= dt;
    if retard < 110.0 && horde.delai <= 0.0 {
        horde.delai = 0.8;
        if ennemis.iter().filter(|e| !e.dormant).count() < POPULATION_MAX {
            for _ in 0..3 {
                let p = q.p + travers * h.entre(-34.0, 34.0);
                creer(&mut commands, &mats, &modeles, &mut h, Espece::Zombie, p, menace(partie.distance(convoi.s)), false);
            }
        }
    }
}

// ----------------------------------------------------------------------- Record

/// Meilleur temps de survie, gardé d'une partie à l'autre.
#[derive(Resource, Default)]
pub struct Record {
    pub secondes: f32,
    pub battu: bool,
}

/// Dossier des données du joueur.
pub fn dossier() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
    Some(base.join("the-last-train"))
}

fn fichier() -> Option<PathBuf> {
    Some(dossier()?.join("record.txt"))
}

pub fn lire_record(mut record: ResMut<Record>) {
    let lu = fichier().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| t.trim().parse::<f32>().ok());
    record.secondes = lu.filter(|s| s.is_finite() && *s > 0.0).unwrap_or(0.0);
}

pub fn noter_record(partie: Res<Partie>, mut record: ResMut<Record>) {
    record.battu = partie.survie > record.secondes;
    // Les parties automatiques ne comptent pas.
    if !record.battu || cfg!(feature = "demo") {
        return;
    }
    record.secondes = partie.survie;
    if let Some(f) = fichier() {
        let ecrit = f.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(&f, format!("{:.0}\n", partie.survie)));
        if let Err(e) = ecrit {
            warn!("record non enregistré dans {} : {e}", f.display());
        }
    }
}

/// `754.0` devient `12:34`.
pub fn duree(s: f32) -> String {
    let s = s as u32;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{:02}:{:02}", s / 60, s % 60) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_foyer_brule_sans_depasser() {
        let (mut f, mut p) = (Foyer { energie: 95.0, chauffeur: false }, Partie::default());
        let avant = p.a(Denree::Charbon);
        let n = f.bruler(&mut p, Denree::Charbon, PELLETEE);
        assert!((f.energie - 100.0).abs() < 1e-3 && (avant - n - p.a(Denree::Charbon)).abs() < 1e-3);
        assert_eq!(f.bruler(&mut p, Denree::Ferraille, PELLETEE), 0.0);
        f.energie = 0.0;
        assert!(f.puissance() > 0.0 && f.puissance() < 0.2);
    }

    #[test]
    fn la_horde_finit_par_talonner_la_croisiere() {
        assert!(allure_horde(0.0) < CRANS[1]);
        assert!(allure_horde(900.0) > CRANS[1]);
        assert!(allure_horde(1e6) < CRANS[2]);
        assert_eq!(duree(754.0), "12:34");
    }
}
