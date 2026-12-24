//! État global : stocks, horloge, annonces, écrans.

use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Ecran {
    #[default]
    Menu,
    EnJeu,
    Fin,
}

/// Tout ce qui disparaît quand une partie recommence.
#[derive(Component)]
pub struct EntiteDePartie;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Denree {
    Charbon,
    Bois,
    Munitions,
    Vivres,
    Ferraille,
}

impl Denree {
    pub const TOUTES: [Self; 5] = [Self::Charbon, Self::Bois, Self::Munitions, Self::Vivres, Self::Ferraille];
    pub fn nom(self) -> &'static str {
        ["Charbon", "Bois", "Munitions", "Vivres", "Ferraille"][self as usize]
    }
}

#[derive(Resource)]
pub struct Partie {
    stock: [f32; 5],
    /// Capacité totale, donnée par les wagons intacts.
    pub capacite: f32,
    pub elimines: u32,
    pub heure: f32,
    pub secousse: f32,
    /// Secondes tenues depuis le départ.
    pub survie: f32,
    /// Mètres faits avant la carte actuelle (partie reprise).
    pub parcouru: f32,
    /// Villes traversées avant la carte actuelle.
    pub villes_passees: u32,
    /// Secondes de jeu depuis la dernière sauvegarde automatique.
    pub depuis_sauvegarde: f32,
}

impl Default for Partie {
    fn default() -> Self {
        Self {
            stock: [90.0, 60.0, 130.0, 80.0, 90.0],
            capacite: 500.0,
            elimines: 0,
            heure: 8.0,
            secousse: 0.0,
            survie: 0.0,
            parcouru: 0.0,
            villes_passees: 0,
            depuis_sauvegarde: 0.0,
        }
    }
}

impl Partie {
    pub fn a(&self, d: Denree) -> f32 {
        self.stock[d as usize]
    }
    /// Distance affichée : abscisse sur la carte actuelle, plus ce qui précède.
    pub fn distance(&self, s: f32) -> f32 {
        s + self.parcouru
    }
    pub fn remettre_stocks(&mut self, stock: [f32; 5]) {
        self.stock = stock;
    }
    pub fn total(&self) -> f32 {
        self.stock.iter().sum()
    }
    /// Range ce qui tient dans les wagons et renvoie la quantité acceptée.
    pub fn ranger(&mut self, d: Denree, n: f32) -> f32 {
        let pris = n.min(self.capacite - self.total()).max(0.0);
        self.stock[d as usize] += pris;
        pris
    }
    /// Consomme jusqu'à `n` ; renvoie vrai s'il y avait assez.
    pub fn user(&mut self, d: Denree, n: f32) -> bool {
        let s = &mut self.stock[d as usize];
        let assez = *s >= n;
        *s = (*s - n).max(0.0);
        assez
    }
    pub fn payer(&mut self, prix: f32) -> bool {
        self.a(Denree::Ferraille) >= prix && self.user(Denree::Ferraille, prix)
    }
}

#[derive(Resource, Default)]
pub struct Annonce {
    pub texte: String,
    pub reste: f32,
    pub alerte: bool,
}

impl Annonce {
    pub fn dire(&mut self, texte: impl Into<String>) {
        *self = Self { texte: texte.into(), reste: 4.0, alerte: false };
    }
    pub fn alerter(&mut self, texte: impl Into<String>) {
        *self = Self { texte: texte.into(), reste: 5.0, alerte: true };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_stockage_est_borne_et_partage() {
        let mut p = Partie::default();
        let libre = p.capacite - p.total();
        assert_eq!(p.ranger(Denree::Vivres, 1000.0), libre);
        assert_eq!(p.ranger(Denree::Charbon, 5.0), 0.0);
        assert!(!p.payer(10_000.0));
        assert!(p.payer(10.0));
        assert_eq!(p.ranger(Denree::Charbon, 50.0), 10.0);
    }
}
