# The Last Train

Jeu de stratégie en temps réel (Rust, Bevy 0.20) : un convoi traverse un monde dévasté sans fin,
de ville en ruine en ville en ruine. Vue isométrique lointaine, petites unités, aucune arrivée.

## Lancer

```sh
cargo run
```

La compilation se fait en mémoire, dans `/dev/shm/the-last-train` (environ 3 Go, vidés au
redémarrage) ; le réglage est dans `.cargo/config.toml`.

## Biomes

Ils se succèdent tous les 1 300 m, dans un ordre tiré à chaque partie. Le premier est le désert.

| Biome | Effet | Tempête |
|---|---|---|
| Désert | Aucun | Sable |
| Terres brûlées | Fatigue plus rapide, charbon plus fréquent | Cendres |
| Marais toxique | Poison à pied, surtout des zombies | Nappe toxique |
| Hiver nucléaire | 45 % de charbon en plus, froid à pied | Blizzard |
| Cimetière de rouille | Ferraille plus fréquente, surtout des pillards | Limaille |
| Zone irradiée | Radiations à pied, surtout des zombies | Orage radioactif |

## Le jeu

But : survivre le plus longtemps possible. La carte (voie, collines, villes, biomes) est tirée au
hasard à chaque partie. Le meilleur temps est gardé dans `~/.local/share/the-last-train/record.txt`.
La partie en cours est sauvegardée toutes les 30 s et à la fermeture (`partie.txt`, même dossier) ;
« Continuer » la reprend au menu, sur une carte neuve. Elle est effacée quand la partie se termine.

- **Horde** : elle suit la voie, de plus en plus vite. S'arrêter ou traîner, c'est la laisser
  rattraper la queue du train.
- **Conduite** : quatre crans (arrêt, au pas, croisière, rapide). La vitesse dépend aussi du foyer et
  de la pente ; un virage pris trop vite abîme les wagons.
- **Énergie** : le foyer brûle charbon et bois. En urgence, on y jette aussi munitions ou vivres.
- **Train** : obstacle plein, on le contourne par l'avant ou par la queue. L'équipage circule de
  wagon en wagon par l'intérieur, se poste à l'abri ou sur le toit. De près, les intérieurs s'ouvrent.
- **Tourelles** : mitrailleuse, canon ou lance-flammes, posés sur le toit contre de la ferraille.
- **Survivants** : ils attendent au bord de la voie, à accueillir ou refuser, s'il reste un lit.
  Certains sont infectés ; un médecin les repère et les guérit à l'infirmerie. Sans soin, ils se
  transforment en zombie et mordent leurs voisins.
- **Wagons** (à atteler à l'arrêt) : dortoir, stockage, combat, infirmerie, atelier, tourelle.
- **Dangers** : zombies, hyènes, pillards, motos, technicals, camions de guerre, tempêtes.
  La partie s'arrête quand tout l'équipage est mort.

## Interface

Les boutons sont des icônes : le raccourci est en haut à gauche, le prix en ferraille dessous, et le
survol affiche le nom et l'effet. Les icônes sont dessinées en vectoriel dans `src/icones.rs`, sans
fichier image. Pour en ajouter une : une ligne dans `icones!`, puis `Action::fiche` dans
`src/interface/mod.rs`.

## Commandes (AZERTY)

| Touche | Effet |
|---|---|
| Clic gauche / glisser | Choisir une unité / un groupe |
| Clic droit | Aller, attaquer, récupérer, monter (aussi sur la carte d'un wagon) |
| A / E | Ralentir / accélérer |
| Espace | Pause tactique, les ordres restent possibles |
| R | Rappel général à bord |
| G / B / X | Escorter / monter / tenir |
| C / T | S'abriter dans les wagons / monter sur le toit |
| V | Ouvrir ou fermer les intérieurs |
| Tab, Ctrl+1 à 9 | Tout choisir, former un groupe (1 à 9 le rappelle) |
| ZQSD, clic molette, molette | Déplacer la vue, zoomer |
| F | Suivre ou lâcher le train |

## Vérifier

```sh
cargo test
TRAIN_DEMO_DIR=/tmp/captures TRAIN_DEMO_VITESSE=4 cargo run --features demo   # partie automatique
ICONES_PLANCHE=/tmp/icones.pgm cargo test planche   # planche de toutes les icônes
```

Police : Barlow Condensed (SIL OFL, `assets/polices/OFL.txt`).
