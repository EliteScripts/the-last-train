//! Sauvegarde et reprise de la partie en cours, dans un fichier texte versionné.
//! Le monde (carte, ennemis, butins, rescapés) n'est pas gardé : il est retiré au hasard.

use crate::{kit::*, modeles::*, monde::*, partie::*, survie::*, train::*, unites::*};
use bevy::{ecs::system::SystemParam, prelude::*};
use std::{collections::HashSet, fmt::Write as _, io::Write as _, path::{Path, PathBuf}};

const ENTETE: &str = "the-last-train 1";
/// Secondes de jeu entre deux sauvegardes automatiques.
const PERIODE: f32 = 30.0;
/// Au-delà, le fichier n'est pas le nôtre.
const TAILLE_MAX: u64 = 64 * 1024;
const EQUIPIERS_MAX: usize = 200;

#[derive(Clone, PartialEq, Debug)]
pub struct Sauvegarde {
    stocks: [f32; 5],
    elimines: u32,
    heure: f32,
    survie: f32,
    parcouru: f32,
    villes: u32,
    foyer: f32,
    /// Distance de la horde à la queue du train.
    retard: f32,
    registre: u32,
    /// Du premier au dernier : le rang est l'indice.
    wagons: Vec<WagonSauve>,
    equipiers: Vec<Equipier>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct WagonSauve {
    genre: Genre,
    pv: f32,
    epave: bool,
    affuts: [Option<Affut>; 2],
}

#[derive(Clone, PartialEq, Debug)]
struct Equipier {
    classe: Classe,
    pv: f32,
    energie: f32,
    infection: f32,
    /// Rang du wagon et place ; `None` : à terre.
    place: Option<(usize, usize)>,
    /// Rang du wagon à regagner au réveil.
    poste: Option<usize>,
    nom: String,
}

/// Partie à reprendre au prochain départ.
#[derive(Resource, Default)]
pub struct Reprise(pub Option<Sauvegarde>);

// ------------------------------------------------------------------------ Format

/// Nombre fini ramené dans ses bornes.
fn reel(mot: Option<&str>, min: f32, max: f32) -> Option<f32> {
    mot?.parse::<f32>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(min, max))
}

fn entier(mot: Option<&str>) -> Option<usize> {
    mot?.parse().ok()
}

/// `-` : absent.
fn option(mot: Option<&str>) -> Option<Option<usize>> {
    match mot? {
        "-" => Some(None),
        m => m.parse().ok().map(Some),
    }
}

fn ou_tiret(v: Option<usize>) -> String {
    v.map_or_else(|| "-".into(), |v| v.to_string())
}

impl Sauvegarde {
    pub fn ecrire(&self) -> String {
        let s = &self.stocks;
        let mut t = format!("{ENTETE}\nstocks {} {} {} {} {}\n", s[0], s[1], s[2], s[3], s[4]);
        // Écrire dans une chaîne ne peut pas échouer.
        let _ = writeln!(t, "partie {} {} {} {} {}", self.elimines, self.heure, self.survie, self.parcouru, self.villes);
        let _ = writeln!(t, "train {} {} {}", self.foyer, self.retard, self.registre);
        for (rang, w) in self.wagons.iter().enumerate() {
            let genre = Genre::TOUS.iter().position(|g| *g == w.genre).unwrap_or(0);
            let [a, b] = w.affuts.map(|a| ou_tiret(a.and_then(|a| Affut::TOUS.iter().position(|x| *x == a))));
            let _ = writeln!(t, "wagon {genre} {rang} {} {} {a} {b}", w.pv, u8::from(w.epave));
        }
        for u in &self.equipiers {
            let classe = Classe::TOUTES.iter().position(|c| *c == u.classe).unwrap_or(0);
            let (rang, place) = (ou_tiret(u.place.map(|p| p.0)), ou_tiret(u.place.map(|p| p.1)));
            let _ = writeln!(t, "equipier {classe} {} {} {} {rang} {place} {} {}", u.pv, u.energie, u.infection, ou_tiret(u.poste), u.nom);
        }
        t.push_str("fin\n");
        t
    }

    /// `None` si le texte est tronqué, d'une autre version ou incohérent.
    pub fn lire(texte: &str) -> Option<Self> {
        let corps = texte.strip_prefix(ENTETE)?.strip_prefix('\n')?.strip_suffix("\nfin\n")?;
        let mut lignes = corps.lines();
        let mut section = |nom: &str| {
            let mut mots = lignes.next()?.split(' ');
            (mots.next()? == nom).then_some(mots)
        };

        let mut m = section("stocks")?;
        let mut stocks = [0.0; 5];
        for s in &mut stocks {
            *s = reel(m.next(), 0.0, 100_000.0)?;
        }
        let mut m = section("partie")?;
        let elimines = m.next()?.parse().ok()?;
        let heure = reel(m.next(), 0.0, 24.0)?;
        let survie = reel(m.next(), 0.0, 1e7)?;
        let parcouru = reel(m.next(), 0.0, 1e7)?;
        let villes = m.next()?.parse::<u32>().ok()?.min(100_000);
        let mut m = section("train")?;
        let foyer = reel(m.next(), 0.0, 100.0)?;
        let retard = reel(m.next(), 12.0, 1100.0)?;
        let registre = m.next()?.parse::<u32>().ok()?.min(1_000_000);

        let (mut wagons, mut equipiers) = (Vec::<WagonSauve>::new(), Vec::<Equipier>::new());
        let mut prises = HashSet::new();
        for ligne in lignes {
            let mut m = ligne.split(' ');
            match m.next()? {
                // Tous les wagons précèdent l'équipage.
                "wagon" if wagons.len() < WAGONS_MAX && equipiers.is_empty() => {
                    let genre = *Genre::TOUS.get(entier(m.next())?)?;
                    let rang = entier(m.next())?;
                    // Une locomotive, et une seule, en tête.
                    if rang != wagons.len() || (genre == Genre::Loco) != (rang == 0) {
                        return None;
                    }
                    let pv = reel(m.next(), 0.0, genre.pv())?;
                    let epave = match m.next()? {
                        "0" => false,
                        "1" => true,
                        _ => return None,
                    };
                    let mut affuts = [None; 2];
                    for (i, a) in affuts.iter_mut().enumerate() {
                        if let Some(k) = option(m.next())? {
                            if i >= genre.affuts().len() {
                                return None;
                            }
                            *a = Some(*Affut::TOUS.get(k)?);
                        }
                    }
                    wagons.push(WagonSauve { genre, pv, epave, affuts });
                }
                "equipier" if equipiers.len() < EQUIPIERS_MAX => {
                    let classe = *Classe::TOUTES.get(entier(m.next())?)?;
                    let pv = reel(m.next(), 1.0, PV_MAX)?;
                    let energie = reel(m.next(), 0.0, 100.0)?;
                    let infection = reel(m.next(), 0.0, 1.0)?;
                    let (rang, place) = (option(m.next())?, option(m.next())?);
                    let poste = option(m.next())?.filter(|r| *r < wagons.len());
                    let nom = m.collect::<Vec<_>>().join(" ");
                    if nom.is_empty() || nom.chars().count() > 32 {
                        return None;
                    }
                    // Une place impossible ou déjà prise vaut « à terre ».
                    let place = rang.zip(place).filter(|&(r, p)| {
                        wagons.get(r).is_some_and(|w| p < w.genre.places().nombre()) && prises.insert((r, p))
                    });
                    equipiers.push(Equipier { classe, pv, energie, infection, place, poste, nom });
                }
                _ => return None,
            }
        }
        if wagons.is_empty() || equipiers.is_empty() {
            return None;
        }
        Some(Self { stocks, elimines, heure, survie, parcouru, villes, foyer, retard, registre, wagons, equipiers })
    }

    /// Remet à bord ceux qui étaient à terre, tant qu'il reste de la place.
    fn embarquer(&mut self) {
        let mut prises: HashSet<(usize, usize)> = self.equipiers.iter().filter_map(|u| u.place).collect();
        for u in self.equipiers.iter_mut().filter(|u| u.place.is_none()) {
            u.place = self
                .wagons
                .iter()
                .enumerate()
                .filter(|(_, w)| !w.epave || w.genre == Genre::Loco)
                .flat_map(|(r, w)| (0..w.genre.places().nombre()).map(move |p| (r, p)))
                .find(|place| !prises.contains(place));
            prises.extend(u.place);
        }
    }

    /// Crée le train, l'équipage et les ressources de la partie reprise.
    pub fn restaurer(mut self, commands: &mut Commands, mats: &Matieres, modeles: &Modeles) {
        self.embarquer();
        let mut partie = Partie::default();
        partie.remettre_stocks(self.stocks);
        (partie.elimines, partie.heure, partie.survie) = (self.elimines, self.heure, self.survie);
        (partie.parcouru, partie.villes_passees) = (self.parcouru, self.villes);
        info!(
            "partie reprise : {:.0} m, survie {:.0} s, {} wagons, {} équipiers",
            partie.distance(Convoi::default().s),
            self.survie,
            self.wagons.len(),
            self.equipiers.len()
        );
        let queue = Convoi::default().s - self.wagons.len() as f32 * PAS_WAGON;
        commands.insert_resource(partie);
        commands.insert_resource(Foyer { energie: self.foyer, ..default() });
        commands.insert_resource(Horde::reprise(queue - self.retard, self.survie));

        let mut entites = vec![];
        for (rang, w) in self.wagons.iter().enumerate() {
            let e = atteler(commands, mats, modeles, w.genre, rang);
            let mut wagon = Wagon { genre: w.genre, rang, pv: w.pv, pv_max: w.genre.pv(), epave: w.epave, affuts: [None; 2] };
            for a in w.affuts.into_iter().flatten() {
                poser_affut(commands, mats, modeles, e, &mut wagon, a);
            }
            commands.entity(e).insert(wagon);
            if w.epave {
                commands.entity(e).insert(modeles.get(Cle::Wagon(w.genre, true)));
            }
            entites.push(e);
        }

        let mut registre = Registre::default();
        for (i, u) in self.equipiers.into_iter().enumerate() {
            let lieu = u.place.map_or(Lieu::Sol, |(r, place)| Lieu::ABord { wagon: entites[r], place });
            let cote = if i % 2 == 0 { 5.0 } else { -5.0 };
            let p = Vec2::new(96.0 - (i % 30) as f32 * 3.0, cote);
            let (e, _) = enroler(commands, mats, modeles, &mut registre, u.classe, lieu, Ordre::Tenir, p, u.infection);
            let poste = u.poste.map(|r| entites[r]);
            // Le wagon à regagner : son poste, sinon celui qu'il occupe hors du dortoir.
            let attache = poste.or_else(|| u.place.filter(|p| self.wagons[p.0].genre != Genre::Dortoir).map(|p| entites[p.0]));
            commands.entity(e).entry::<Unite>().and_modify(move |mut unite| {
                (unite.pv, unite.energie, unite.nom) = (u.pv, u.energie, u.nom);
                unite.reprendre_poste(poste, attache);
            });
        }
        commands.insert_resource(Registre::depuis(self.registre.max(registre.compte())));
    }
}

// ----------------------------------------------------------------------- Fichier

/// En mode démo, rien sans chemin explicite : le dossier du joueur reste intact.
fn chemin() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("THE_LAST_TRAIN_SAUVEGARDE") {
        return Some(p.into());
    }
    if cfg!(feature = "demo") {
        return None;
    }
    Some(dossier()?.join("partie.txt"))
}

fn charger_depuis(f: &Path) -> Option<Sauvegarde> {
    let meta = std::fs::metadata(f).ok()?;
    if !meta.is_file() || meta.len() > TAILLE_MAX {
        return None;
    }
    Sauvegarde::lire(&std::fs::read_to_string(f).ok()?)
}

/// La sauvegarde, si elle existe et se lit.
pub fn charger() -> Option<Sauvegarde> {
    charger_depuis(&chemin()?)
}

/// Écriture atomique : fichier temporaire puis renommage.
fn ecrire_vers(f: &Path, texte: &str) -> std::io::Result<()> {
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d)?;
    }
    let temporaire = f.with_extension("tmp");
    let mut sortie = std::fs::File::create(&temporaire)?;
    sortie.write_all(texte.as_bytes())?;
    sortie.sync_all()?;
    std::fs::rename(&temporaire, f)
}

/// Tout ce qu'il faut lire pour sauvegarder.
#[derive(SystemParam)]
pub struct Releve<'w, 's> {
    foyer: Res<'w, Foyer>,
    horde: Res<'w, Horde>,
    convoi: Res<'w, Convoi>,
    registre: Res<'w, Registre>,
    semis: Res<'w, Semis>,
    wagons: Query<'w, 's, (Entity, &'static Wagon)>,
    unites: Query<'w, 's, &'static Unite>,
}

impl Releve<'_, '_> {
    fn enregistrer(&self, partie: &Partie) {
        let Some(f) = chemin() else { return };
        let mut wagons: Vec<(Entity, &Wagon)> = self.wagons.iter().collect();
        wagons.sort_by_key(|w| w.1.rang);
        let rang = |e: Entity| wagons.iter().position(|w| w.0 == e);
        let mut unites: Vec<&Unite> = self.unites.iter().filter(|u| u.pv > 0.0).collect();
        // Plus personne : la partie est finie, rien à garder.
        if unites.is_empty() || wagons.is_empty() {
            return;
        }
        unites.sort_by_key(|u| u.rang);
        let depart = Convoi::default().s;
        let s = Sauvegarde {
            stocks: Denree::TOUTES.map(|d| partie.a(d)),
            elimines: partie.elimines,
            heure: partie.heure,
            survie: partie.survie,
            parcouru: partie.distance(self.convoi.s) - depart,
            villes: partie.villes_passees + self.semis.villes.iter().filter(|v| v.0 < self.convoi.s).count() as u32,
            foyer: self.foyer.energie,
            retard: self.convoi.s - wagons.len() as f32 * PAS_WAGON - self.horde.s,
            registre: self.registre.compte(),
            wagons: wagons.iter().map(|(_, w)| WagonSauve { genre: w.genre, pv: w.pv, epave: w.epave, affuts: w.affuts }).collect(),
            equipiers: unites
                .iter()
                .map(|u| Equipier {
                    classe: u.classe,
                    pv: u.pv,
                    energie: u.energie,
                    infection: u.infection,
                    place: match u.lieu {
                        Lieu::ABord { wagon, place } => rang(wagon).map(|r| (r, place)),
                        Lieu::Sol => None,
                    },
                    poste: u.poste().and_then(rang),
                    nom: u.nom.clone(),
                })
                .collect(),
        };
        match ecrire_vers(&f, &s.ecrire()) {
            Ok(()) => info!(
                "partie enregistrée dans {} : {:.0} m, survie {:.0} s, {} wagons, {} équipiers",
                f.display(),
                partie.distance(self.convoi.s),
                s.survie,
                s.wagons.len(),
                s.equipiers.len()
            ),
            Err(e) => warn!("partie non enregistrée dans {} : {e}", f.display()),
        }
    }
}

/// Sauvegarde régulière, au rythme du temps de jeu.
pub fn automatique(time: Res<Time>, mut partie: ResMut<Partie>, releve: Releve) {
    partie.depuis_sauvegarde += time.delta_secs();
    if partie.depuis_sauvegarde >= PERIODE {
        partie.depuis_sauvegarde = 0.0;
        releve.enregistrer(&partie);
    }
}

/// Dernière sauvegarde quand le jeu se ferme.
pub fn a_la_fermeture(partie: Res<Partie>, releve: Releve) {
    releve.enregistrer(&partie);
}

/// Partie terminée : plus rien à reprendre.
pub fn effacer() {
    let Some(f) = chemin() else { return };
    match std::fs::remove_file(&f) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => warn!("sauvegarde non effacée ({}) : {e}", f.display()),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exemple() -> Sauvegarde {
        let wagon = |genre: Genre, affuts| WagonSauve { genre, pv: 123.456, epave: false, affuts };
        let equipier = |place, poste, nom: &str| Equipier {
            classe: Classe::Sniper, pv: 42.5, energie: 0.1, infection: 0.3, place, poste, nom: nom.into(),
        };
        Sauvegarde {
            stocks: [90.0, 0.1, 1.0 / 3.0, 80.0, 0.0],
            elimines: 17,
            heure: 23.99,
            survie: 754.3,
            parcouru: 5321.7,
            villes: 4,
            foyer: 66.6,
            retard: 250.25,
            registre: 9,
            wagons: vec![
                wagon(Genre::Loco, [Some(Affut::Canon), None]),
                wagon(Genre::Dortoir, [None; 2]),
                WagonSauve { genre: Genre::Combat, pv: 0.0, epave: true, affuts: [Some(Affut::Mitrailleuse), Some(Affut::LanceFlammes)] },
            ],
            equipiers: vec![equipier(Some((0, 0)), None, "Mara"), equipier(Some((1, 3)), Some(2), "Inès"), equipier(None, None, "Théo")],
        }
    }

    #[test]
    fn aller_retour_identique() {
        let s = exemple();
        assert_eq!(Sauvegarde::lire(&s.ecrire()), Some(s));
    }

    #[test]
    fn aller_retour_par_fichier() {
        let dossier = std::env::temp_dir().join(format!("tlt-essai-{}", std::process::id()));
        let f = dossier.join("partie.txt");
        assert_eq!(charger_depuis(&f), None);
        ecrire_vers(&f, &exemple().ecrire()).unwrap();
        assert_eq!(charger_depuis(&f), Some(exemple()));
        assert!(!f.with_extension("tmp").exists());
        std::fs::remove_dir_all(dossier).unwrap();
    }

    #[test]
    fn refuse_les_fichiers_abimes() {
        let bon = exemple().ecrire();
        for n in (0..bon.len()).filter(|n| bon.is_char_boundary(*n)) {
            assert_eq!(Sauvegarde::lire(&bon[..n]), None, "tronqué à {n}");
        }
        for (avant, apres) in [
            ("the-last-train 1", "the-last-train 2"),
            ("stocks 90", "stocks NaN"),
            ("stocks 90", "stocks x"),
            ("partie 17", "partie -1"),
            ("wagon 0 0", "wagon 99 0"),
            ("wagon 0 0", "wagon 1 0"),
            ("wagon 1 1", "wagon 0 1"),
            ("wagon 1 1", "wagon 1 7"),
            ("equipier 2", "equipier 9"),
            ("fin\n", "autre\nfin\n"),
        ] {
            let abime = bon.replacen(avant, apres, 1);
            assert_ne!(abime, bon, "{avant} absent");
            assert_eq!(Sauvegarde::lire(&abime), None, "{apres}");
        }
    }

    #[test]
    fn borne_les_valeurs_et_les_places() {
        let mut s = exemple();
        (s.foyer, s.stocks[0], s.equipiers[0].pv) = (1e30, -5.0, 1e9);
        s.equipiers[1].place = Some((0, 0));
        s.equipiers[2].place = Some((8, 99));
        let lu = Sauvegarde::lire(&s.ecrire()).unwrap();
        assert_eq!((lu.foyer, lu.stocks[0], lu.equipiers[0].pv), (100.0, 0.0, PV_MAX));
        assert_eq!((lu.equipiers[1].place, lu.equipiers[2].place), (None, None));
    }

    #[test]
    fn ceux_a_terre_remontent() {
        let mut s = exemple();
        s.embarquer();
        let places: HashSet<_> = s.equipiers.iter().filter_map(|u| u.place).collect();
        assert_eq!(places.len(), s.equipiers.len());
    }
}
