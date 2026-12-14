<div align="center">
  <img src="assets/gamedraw-logo.svg" alt="GameDraw" width="150" />

# 🎲 GameDraw 1.0.9 — Crystal Evolution

**Tu as des jeux. Beaucoup de jeux. GameDraw t'aide à choisir lequel lancer.**

*Windows · Français / English · Local-first · sans compte obligatoire*

Créé par **Faboulous San**.

**Langues de la documentation :** 🇫🇷 Français (ce fichier) · 🇬🇧 [English — README.en.md](README.en.md).
</div>

> **Statut :** version 1.0.9 en développement (Q87), non publiable. Les fonctionnalités décrites correspondent au code disponible ; qualification Windows à réaliser.

**Q87 :** génération en lecture seule des références SHA-256 des preuves de recette. [Guide Q87](docs/DEVHUB-FINALISATION-Q87.md).

**Q86 :** contrôle des versions des outils npm installés contre le verrou. [Guide Q86](docs/DEVHUB-FINALISATION-Q86.md).

**Q85 :** préflight npm réel et prise en compte du réglage Rust MSVC local. Sauvegarde Cargo.lock Q84 conservée. [Guide Q85](docs/DEVHUB-FINALISATION-Q85.md).

**Q83 :** une requête de recherche ou galerie à la fois par atelier ; réponse obsolète ignorée, reprise du contrôle du démarrage Windows au retour du focus.

**Q82 :** fiche de jeu adaptative, commandes de notation et défis plus accessibles, édition plus claire, URL protégée au clavier.

**Q81 :** libération du Canvas et des observateurs lors d’un échec d’initialisation, régression à concurrence bornée.

**Q80 :** Démarrage Windows facultatif et contrôlé dans Options → Apparence ; icône de Noël du tray conservée. [Roadmap 1.1.0](docs/ROADMAP-DEVHUB-v1.1.0.md).

**Q79 :** lien exact de la jaquette SteamGridDB conservé et accessible depuis la fiche ; référence effacée lors d’un remplacement sans source connue. Ancien profil compatible, qualification Windows à réaliser.

**Q78 :** galerie adaptative, colonnes selon le format, titres lisibles et défilement unique en fenêtre basse.

**Q77 :** atelier de jaquettes allégé, imports manuels repliables, protection des opérations presse-papiers et URL, reprise de connexion IGDB.

**Q76 :** ouverture maximisée, raccourci thème discret, choix de tirage temporaire et préférence de lancement indépendante, recherche IGDB dans l’atelier partagé. [Configuration IGDB](docs/IGDB-Q87.md).

**Q75 :** double inventaire stable des données et jaquettes avant/après mise à jour ; écritures temporaires refusées en recette stricte.

**Q74 :** confirmation de retrait liée à la jaquette exacte, protection des opérations concurrentes et conservation de la saisie URL ; qualification Windows encore nécessaire.

**Q73 :** la fiche invalide les recherches de jaquettes obsolètes même après retour au titre initial ; qualification Windows encore nécessaire.

**Q71 :** contrôle portrait Steam avant écriture (JPEG, PNG, WebP), imports manuels inchangés. Revue des retours et qualification Windows à réaliser.

**Jaquettes :** aperçus Steam portrait avec repli séquentiel, résultats invalidés à chaque modification de recherche et accès public SteamGridDB protégé contre les doubles ouvertures. IGDB est intégré à l’atelier avec Client ID et jeton personnel conservés en mémoire pendant la session ; import manuel disponible. Les fournisseurs doivent être testés sous Windows.

[Roadmap 1.0.9](docs/ROADMAP-DEVHUB-v1.0.9.md) · [Guide DEV-HUB](docs/GameDraw-DEV-HUB-V2.md) · [Recette Windows](docs/RECETTE-WINDOWS-Q87.md) · [Protocole de performance](docs/PERFORMANCE-BASELINE-1.0.9.md).

**Interface :** bonnet Noël intégré au logo, navigation harmonisée, icônes fixes et Mises à jour/Connexion sur la largeur disponible. Les clés API sont masquées à l’écran ; un bouton permet de les afficher.

**Q68 :** portrait Steam, retrait de jaquette, renommage, import simplifié, choix initial du thème, palier de collection, NSIS Program Files et lien de feedback. [Retours détaillés](docs/RETOURS-COLLEGUE-Q87.md).

**Mises à jour :** version, recherche et préférence au démarrage en premier plan ; options avancées, diagnostic et notes de version repliés. Le téléchargement reste séparé de l’installation.

**Tirage manuel :** choisis Manuel sur l’accueil, lance la loterie, puis clique sur Arrêter le tirage au moment voulu. Le choix sur l’accueil est temporaire ; le mode au démarrage se règle dans Options → Tirage (automatique par défaut). Le hasard reste fixé au lancement ; l’arrêt révèle et enregistre le résultat. Automatique conserve les 20 styles existants.

**Annulation :** pendant le tirage manuel, clique sur Annuler le tirage ou Échap pour abandonner sans enregistrer le résultat. Le bouton principal reste réservé à la révélation.

Avant le packaging, DEV-HUB isole les anciens binaires de la même version. La collecte SHA-256 refuse les fichiers différents déjà présents ; archiver Livrables avant une nouvelle release.

DEV-HUB vérifie les empreintes des verrous npm et de Node avant de réutiliser les dépendances. Une première réinstallation après import Q63 est normale. [Parcours de finalisation](docs/DEVHUB-FINALISATION-Q87.md).

La qualification vérifie à nouveau les reçus de build après les contrôles individuels et en paire ; aucun accord de publication automatique.

La régression utilise des chemins relatifs pour limiter la longueur de commande Windows. Le contrôle final des pièces manuelles suit la revérification de la paire de build ; il ne constitue pas une attestation.

La neige saisonnière couvre aussi la barre de titre et la navigation, sans intercepter les clics. Les deux interrupteurs de neige sont indépendants du ruban ; le mode Statique reste prioritaire.

Le contrôle local de recette indique les statuts par édition/mode et les métadonnées manquantes, puis revérifie intégralement les preuves de build. Il ne certifie pas la publication.

Les statistiques affichent le nombre de jeux restant à noter ou à tirer dans le cycle et les succès restant à débloquer (masqués inclus). Les pourcentages n’atteignent 100 % qu’à la fin ; les jauges utilisent la proportion réelle. La frise indexe uniquement les jeux correspondant aux tirages visibles.

La fiche de jeu affiche les défis terminés, restants et leur pourcentage (100 % uniquement lorsque tous sont terminés). Un temps de jeu renseigné à zéro reste visible en consultation. La saisie par composition IME ne valide pas prématurément un nouveau défi.

Dans la bibliothèque, le Backlog et la recherche globale, les titres sont recherchés sans distinction de casse ou d’accents latins, avec respect des signes distinctifs des autres écritures (par exemple カ et ガ). Les deux recherches locales disposent d’une commande d’effacement qui rend le focus au champ sans changer les autres filtres.

Sur l’accueil, lorsque les filtres de tirage sont actifs et le panneau fermé, le bouton affiche le nombre de jeux éligibles sur le total de la plateforme. L’indicateur est masqué pendant le chargement d’une plateforme. Les huit noms décoratifs d’une animation sont échantillonnés sans mélanger toute la bibliothèque ; le choix du gagnant reste indépendant.

Le décor de Noël comprend un sapin SVG à reliefs, des reflets groupés sur les boules et des cristaux de neige à dégradé adaptatif. Le nombre de particules et les protections de mouvement restent bornés.

Dans les menus Crystal, tape plusieurs lettres rapidement pour atteindre un choix (sans accents). Répète une initiale pour parcourir les correspondances ; après 700 ms sans frappe, la recherche repart de zéro. Entrée ou Espace valide le choix, Échap ferme le menu. Le déplacement du focus ne modifie aucun réglage.

Dans les Options, le Theme Studio permet de rechercher un thème par nom ou identifiant, sans distinction de casse ni d’accents. Le compteur indique les résultats, le thème actif reste affiché même hors filtre et la commande d’effacement rend le focus au champ. La recherche ne change aucun réglage.


[Journal des modifications (fichier séparé)](CHANGELOG.md)

---

**Studio FX :** recherche bilingue par termes, brouillons séparés pour tirage et révélation, retour à un aperçu prêt lors du changement de mode ou du rétablissement du réglage actif.

**Recherche globale :** progression par bibliothèque, annulation et saisie IME avec recherche à la validation du texte.

**Jaquettes locales :** lectures de secours mutualisées, concurrence bornée, annulations et remplacement des demandes obsolètes, sans cache Base64 permanent.

**Confirmation des réglages :** bandeau commun, quatre états de persistance et animation courte après confirmation effective ; aucun mouvement permanent, studio FX statique et réessai en cas d’erreur.

**Finitions Crystal :** valeur active, écart en points, rétablissement individuel, compteur des réglages modifiés et relevé des quatre valeurs réellement affichées dans l’aperçu. Trois profils rapides, comparaison avec les réglages actifs, aperçu indépendant du matériau global et curseurs précis à 1 %. Seule la commande Appliquer modifie les finitions actives.

**Recherche globale :** progression réelle des bibliothèques actives, indication de la plateforme en cours et annulation de la recherche. Les résultats obsolètes sont ignorés.

**Changement de thème :** reflet bref respectant la visibilité et les préférences d’accessibilité.


**Navigation et diagnostic :** le bouton Remonter limite ses consultations de géométrie, le reflet du bandeau s’arrête à la destruction et le diagnostic vérifie la visibilité avant sa première collecte.


**Menus et dialogues :** navigation clavier, retour du focus et nettoyage des écouteurs renforcés ; un geste annulé ne ferme pas un dialogue d’import.


**Jaquettes :** récupération native protégée contre les erreurs répétées et les anciennes réponses ; le chargement différé des cartes et le ratio original sont conservés.


**Suivi du transfert :** la progression représente les octets reçus ; la vérification SHA-256 et la disponibilité du fichier sont distinctes. En cas d’échec, l’étape concernée reste indiquée. Aucun lancement automatique.


**Moteur de révélation :** arrêt et remplacement sécurisés pendant le dessin ; Vent lit une seule fois la couleur du thème à son initialisation. Automne et Spirale disposent de silhouettes affinées en Premium/Ultra ; les autres profils gardent leur rendu.


**Bibliothèque et Backlog :** sélectionner une page ou tous les résultats sans effacer les jeux déjà cochés hors filtre ; le compteur signale les jeux sélectionnés hors filtre, inclus dans les actions groupées. Une suppression confirmée reste limitée aux jeux et à la plateforme approuvés. Le Backlog possède une recherche par titre, combinable avec la note et le statut, un bouton de remise à zéro en cas de résultat vide et un compteur des tags supplémentaires. Les six tris et la pagination de 60 jeux restent disponibles.

Les états vides distinguent une bibliothèque sans jeux, une recherche sans résultat et les jeux masqués. Les actions de remise à zéro, d’import ou d’affichage de tous les jeux sont proposées selon le contexte. Les textes de réussite et d’avertissement ciblés utilisent des couleurs adaptées au contraste du thème.


GameDraw permet de choisir un jeu, organiser ses collections PC et Switch, suivre sa progression et personnaliser son expérience. La version 1.0.9 associe une interface Crystal à des profils d’effets réglables, sans compte GameDraw obligatoire.


Les matières Liquid Glass et Frosted utilisent des dégradés statiques affinés. Les menus limitent leurs recalculs de position lors du redimensionnement et les titres longs du résultat restent lisibles.

## 🔄 Mises à jour GitHub

**Au premier lancement**, juste après le choix de la langue, GameDraw demande : **« Souhaites-tu vérifier automatiquement les mises à jour au démarrage ? »** Tu peux répondre **Oui** ou **Non**, sans télécharger ni installer quoi que ce soit. Avant cette réponse, GameDraw ne vérifie pas GitHub. Le choix est sauvegardé et peut être modifié dans **Options → Mises à jour**. Les utilisateurs ayant déjà une configuration conservent leur choix existant.

Tu peux rechercher les nouvelles versions **directement dans GameDraw**. Dans **Options → Mises à jour** :

1. Le dépôt **[FaboulousSan/GameDraw](https://github.com/FaboulousSan/GameDraw/)** est déjà configuré. Aucun token n'est requis pour consulter ses releases publiques.
2. Sélectionne **Stable** (releases finales) ou **Bêta** (inclut les préversions).
3. Clique sur **Rechercher une mise à jour** pour consulter la version, les nouveautés et les installateurs Windows publiés.
4. Sélectionne un `.exe`/`.msi` GameDraw et clique sur **Télécharger dans Windows**. Confirme : une **barre de progression réelle** indique le pourcentage et le volume téléchargé ; le fichier arrive dans **Téléchargements** sans écraser un téléchargement existant.
5. Installe-le **manuellement** après contrôle de sa provenance. GameDraw ne lance pas automatiquement l'installateur.

### Détection automatique désactivable

Sur une **nouvelle installation**, la recherche au démarrage dépend du consentement explicite. Tu peux modifier ce choix dans Options → Mises à jour. Les préférences enregistrées lors d'une mise à jour de GameDraw sont **préservées** (un ancien réglage « désactivé » reste désactivé). Une seule requête GitHub est effectuée au lancement si l'option est active.

Lorsqu'une version plus récente existe, GameDraw présente une **notification animée** montrant `version actuelle → nouvelle version`, une synthèse des nouveautés, et les choix **« Découvrir la mise à jour » / « Plus tard »**. Les animations respectent le réglage système « Réduire les animations ». Utilise **« Tester la notification animée »** dans Options → Mises à jour pour voir son rendu immédiatement, même si aucune nouvelle version GitHub n'est disponible ; cet aperçu est explicitement marqué comme démonstration. Si les notifications Windows sont déjà autorisées, une notification système peut aussi s'afficher, sans redemander d'autorisation.

La détection **n'entraîne jamais de téléchargement ni d'installation silencieuse**. Désactive-la pour ne plus contacter GitHub au démarrage ; la recherche manuelle demeure disponible. GameDraw ne propose jamais une version antérieure à celle déjà installée.

L'**installation réellement intégrée et signée** demande la configuration des clés de signature officielles Tauri et de la chaîne de publication GitHub. L’overlay signé de qualification utilise une clé de test et n’est pas destiné à la distribution. Voir le [guide d'intégration bêta](docs/IMPORT-BETA-UPDATER-1.0.5.md) et la [procédure de mise à jour](docs/MAJ-GITHUB-1.0.5-FR.md).

La Bibliothèque et le Backlog proposent six tris avant pagination : A–Z (par défaut), Z–A, notes croissantes/décroissantes, coups de cœur et envies de jouer. Chaque vue conserve son choix pendant la session, y compris après navigation. Les accents, la casse et les nombres sont pris en compte par un tri naturel ; les données et les jaquettes ne sont pas déplacées.

## 👀 Aperçu

Captures illustratives : certains éléments visuels peuvent différer du candidat actuel.

### 📚 Ta bibliothèque

<p align="center">
  <img src="docs/screenshots/gamedraw-bibliotheque.png" alt="GameDraw - Bibliothèque" width="880" />
</p>

GameDraw centralise tes jeux, leurs statuts, tes notes, tes tags, ta progression et quelques autres petites choses qui rendent un backlog beaucoup trop sérieux.

### 🌱 Au tout début

<p align="center">
  <img src="docs/screenshots/gamedraw-bibliotheque-vide.png" alt="GameDraw - Bibliothèque vide" width="760" />
</p>

Bibliothèque vide ? Aucun souci. GameDraw te laisse importer tes jeux ou commencer tranquillement à la main. Il ne juge pas les 287 jeux que tu ajouteras ensuite.

---

# 📥 Importer sa bibliothèque sans y passer la nuit

Tu peux évidemment ajouter les jeux un par un. Tu peux aussi choisir de garder une vie sociale. **Bibliothèque → Importer des jeux** propose plusieurs chemins :

<p align="center">
  <img src="docs/screenshots/gamedraw-import-menu.png" alt="GameDraw - menu Importer : Steam, liste TXT/CSV et archive ZIP" width="880" />
</p>

| Méthode | Ce qu'elle fait | Quand l'utiliser |
|---|---|---|
| 🎮 **Depuis Steam** | Récupère la bibliothèque du compte Steam configuré | Tu as déjà une bibliothèque Steam et zéro envie de tout retaper |
| 📝 **Liste / TXT** | Un nom de jeu par ligne | Tu as une liste simple, un vieux fichier texte, ou un bloc-notes héroïque |
| 📊 **CSV** | Importe le nom et, si présents, statut/tags/description/commentaire | Tu veux arriver organisé dès la première minute |
| 📦 **Archive `.zip` GameDraw** | Réimporte une bibliothèque exportée par GameDraw, avec ses jaquettes | Migration, transfert, sauvegarde ou retour triomphal après réinstallation |

> **Les doublons sont ignorés.** GameDraw essaie de gérer ta bibliothèque, pas de créer *Skyrim — Special Special Definitive Re-Re-Edition* en six exemplaires.

## 🎮 Importer depuis Steam

Dans **Bibliothèque → Importer → Depuis Steam**, GameDraw peut récupérer les jeux possédés par le compte configuré dans **Options → Connexion**. Une **clé API Steam** et un **SteamID64** sont nécessaires pour cet import.

<p align="center">
  <img src="docs/screenshots/gamedraw-import-steam.png" alt="GameDraw - aperçu de l'import d'une bibliothèque Steam" width="880" />
</p>

Le principe est simple :

1. configure Steam dans **Options → Connexion** ;
2. clique sur **Récupérer la bibliothèque Steam** ;
3. garde cochés les jeux que tu veux importer ;
4. clique sur **Importer la sélection** ;
5. contemple ton backlog prendre de la masse musculaire.

Si Steam ne retourne aucun jeu, vérifie notamment les informations du compte et la visibilité du profil/bibliothèque.

## 📝 Importer un fichier `.txt` — le tutoriel pas à pas

**Pas besoin d'une clé Steam ni de connaissances techniques.** Tu as simplement besoin d'une liste avec **un nom de jeu par ligne**.

### 1. Prépare ton fichier avec le Bloc-notes

Ouvre **Bloc-notes** sur Windows, puis écris ou colle par exemple :

```text
Hades
Celeste
Baldur's Gate 3
Dave the Diver
Stardew Valley
```

Enregistre-le avec **Fichier → Enregistrer sous** :

- **Nom :** `mes-jeux-pc.txt` (ou `mes-jeux-switch.txt`).
- **Type :** *Tous les fichiers*, si Windows ajoute une extension inattendue.
- **Encodage :** *UTF-8*, pour conserver les accents.
- **Emplacement :** le Bureau ou ton dossier Téléchargements, pour le retrouver facilement.

> Vérifie que le fichier s'appelle bien `mes-jeux-pc.txt`, et non `mes-jeux-pc.txt.txt`. Windows adore parfois rajouter son petit grain de sel.

Tu peux aussi télécharger notre [`exemple-jeux.txt`](docs/examples/exemple-jeux.txt) ou une des [listes Switch/PC déjà préparées](docs/examples/listes-jeux/README.md).

### 2. Ouvre le bon menu dans GameDraw

**Parcours exact :** `Bibliothèque` → sélectionne **PC** ou **Switch** → **Importer** → **Liste / CSV**.

<p align="center">
  <img src="docs/screenshots/gamedraw-import-menu.png" alt="Menu Importer de GameDraw, avec l'entrée Liste / CSV" width="820" />
</p>

Le choix **PC / Switch est important** : le fichier est ajouté à la bibliothèque de la plateforme sélectionnée. Si tu possèdes les deux consoles Nintendo Switch, utilise l'onglet **Switch** et, pour les distinguer, les [listes CSV avec tags Switch 1 / Switch 2](docs/examples/listes-jeux/README.md).

### 3. Sélectionne ton fichier `.txt`

Dans la fenêtre **Importer une liste**, tu as deux possibilités :

1. **Clique sur « Glisse un fichier ici »**, puis sélectionne `mes-jeux-pc.txt` dans l'explorateur Windows ; tu peux aussi **glisser-déposer** le fichier dans cette zone.
2. Ou **colle tes lignes** dans la zone de texte, puis clique sur **Importer le texte collé**. Aucun fichier nécessaire dans ce cas.

<p align="center">
  <img src="docs/screenshots/gamedraw-import-liste-txt-csv.png" alt="Fenêtre d'import GameDraw : zone de texte et sélection de fichier TXT ou CSV" width="820" />
</p>

### 4. Retrouve les jeux dans ta bibliothèque

GameDraw lit le fichier et importe directement les noms, puis affiche une confirmation. **Les jeux déjà présents sous le même nom sont ignorés**, afin d'éviter de collectionner trois fois *Hades* au lieu d'y jouer une fois.

Les jeux importés apparaissent dans la bibliothèque **PC** ou **Switch** choisie. Tu peux ensuite enrichir leurs fiches, ajouter des jaquettes et les inclure dans un tirage.

**Petites réponses aux problèmes fréquents :**

- **Aucun jeu n'apparaît ?** Regarde d'abord si tu es dans la bonne plateforme PC/Switch et vérifie les filtres/recherches actifs.
- **Le fichier est refusé ?** Utilise un vrai `.txt` avec un titre par ligne, sans en-tête CSV, et enregistre-le en UTF-8.
- **Tu as des noms répétés ?** Les doublons exacts (sans tenir compte de la casse) sont ignorés.
- **Tu veux aussi importer des tags et des statuts ?** Passe au format CSV ci-dessous.

> Cinq minutes pour importer un backlog. Quatre ans pour le terminer. Les mathématiques du joueur restent un mystère.

👉 [**Guide détaillé d'import TXT/CSV avec captures**](docs/GUIDE-IMPORT-TXT-CSV.md)

## 📊 Importer un fichier `.csv`

Le CSV suit **le même chemin que le TXT** : `Bibliothèque → PC / Switch → Importer → Liste / CSV`, puis sélection du fichier `.csv`. Il est pratique pour importer plus que le nom du jeu. La colonne **`Nom` est obligatoire** ; les colonnes suivantes sont optionnelles :

- `Statut` ;
- `Tags` ;
- `Description` ;
- `Commentaire`.

Exemple :

```csv
Nom,Statut,Tags,Description,Commentaire
Hadès,Terminé,"roguelike,action","Évasion des Enfers","À refaire en difficulté supérieure"
Celeste,En cours,"plateforme,indé","Ascension du mont Celeste","Chapitre 7 en cours"
Baldur's Gate 3,Non commencé,"RPG,coop","RPG narratif","Un jour. Probablement."
```

👉 Exemple complet : [`docs/examples/exemple-jeux.csv`](docs/examples/exemple-jeux.csv)

Les statuts intégrés reconnus par défaut sont notamment **Non commencé**, **En cours**, **En pause**, **Terminé** et **Abandonné**. Les colonnes absentes ne bloquent pas l'import. **Virgules ou points-virgules acceptés :** GameDraw reconnaît aussi les CSV exportés par Excel en français (avec éventuel BOM UTF-8).

### CSV d’Excel en français

Tu as exporté un fichier depuis Excel et toutes tes colonnes sont séparées par des `;` ? Bonne nouvelle : **GameDraw reconnaît automatiquement `;` ou `,`**. Les guillemets sont pris en charge, même lorsque le nom ou les tags contiennent des séparateurs.

```csv
Nom;Statut;Tags
"Super Mario Odyssey";En cours;"Switch 1, Mario"
"Celeste";Non commencé;"plateforme;indé"
```

Le parcours ne change pas : **Bibliothèque → PC/Switch → Importer → Liste / CSV**.

Les images de jaquettes continuent de se gérer depuis la fiche d'un jeu : **Modifier → Choisir un fichier**, ou via Steam/RAWG/SteamGridDB. En cas d'image introuvable, une vignette de remplacement s'affiche au lieu d'une image cassée.

## 🎁 Packs de jeux prêts à importer

Tu viens d'installer GameDraw et la bibliothèque te regarde comme un frigo vide un dimanche soir ? Le package fournit des listes prêtes à l'emploi :

| Pack | TXT | CSV avec tag | Jeux |
|---|---|---|---:|
| 🟥 **Nintendo Switch** | [`jeux-switch-1.txt`](docs/examples/listes-jeux/jeux-switch-1.txt) | [`jeux-switch-1.csv`](docs/examples/listes-jeux/jeux-switch-1.csv) | 60 |
| 🟦 **Nintendo Switch 2** | [`jeux-switch-2.txt`](docs/examples/listes-jeux/jeux-switch-2.txt) | [`jeux-switch-2.csv`](docs/examples/listes-jeux/jeux-switch-2.csv) | 40 |
| 🎮 **Switch 1 + 2** | [`jeux-switch-1-et-2.txt`](docs/examples/listes-jeux/jeux-switch-1-et-2.txt) | [`jeux-switch-1-et-2.csv`](docs/examples/listes-jeux/jeux-switch-1-et-2.csv) | 100 |
| 🖥️ **PC** | [`jeux-pc.txt`](docs/examples/listes-jeux/jeux-pc.txt) | [`jeux-pc.csv`](docs/examples/listes-jeux/jeux-pc.csv) | 60 |

Les fichiers **TXT** contiennent simplement un titre par ligne. Les fichiers **CSV** ajoutent en plus un tag `Switch 1`, `Switch 2` ou `PC`. C'est particulièrement utile pour la Switch : GameDraw garde actuellement une bibliothèque Switch commune, donc les tags permettent de distinguer les deux générations sans transformer l'application en musée Nintendo à douze étages.

> Ces listes sont des **sélections de départ non exhaustives**. Supprime ce que tu n'as pas, ajoute ce qui manque, et personne ne viendra vérifier ton backlog avec un clipboard.

👉 Mode d'emploi détaillé : [`docs/examples/listes-jeux/README.md`](docs/examples/listes-jeux/README.md)

## 📦 Réimporter une archive GameDraw

Une bibliothèque exportée depuis GameDraw peut être réimportée avec **Bibliothèque → Importer → Archive `.zip`**. L'archive de bibliothèque contient les jeux de la plateforme exportée et les jaquettes associées.

C'est particulièrement pratique pour :

- transférer une bibliothèque ;
- conserver une copie avant une grosse réorganisation ;
- restaurer une plateforme sans refaire tout le travail ;
- prouver à ton futur toi que oui, tu avais vraiment ajouté autant de jeux.

> Pour une sauvegarde globale de GameDraw — réglages, plateformes, bibliothèques, jaquettes, historique, etc. — utilise plutôt **Options → Données → Sauvegarde**. L'export de Bibliothèque concerne une plateforme, pas toute l'application.

---

# 🚀 Installer ou lancer GameDraw

GameDraw prévoit trois éditions Windows x64. WebView2 est requis, même en mode portable. Les noms ci-dessous décrivent les livrables attendus ; ce ZIP de développement contient les sources, pas des installateurs qualifiés.

| Version | Fichier | Idéal pour |
|---|---|---|
| 🧙 **Installateur Windows** | `GameDraw_1.0.9_x64-setup.exe` | Installation classique et simple |
| 🏢 **MSI** | `GameDraw_1.0.9_x64_en-US.msi` | Installation administrée / Windows Installer |
| 🧳 **Portable** | `Portable\GameDraw-PortableV1.0.9.exe` | Lancer GameDraw sans installation |

### 🧙 Installateur classique

1. Lance `GameDraw_1.0.9_x64-setup.exe`.
2. Suis l'assistant Windows.
3. Lance **GameDraw**.
4. Essaie de ne pas passer 25 minutes à choisir ton thème avant ton premier tirage.

### 🧳 Mode portable

Aucune installation :

```text
Portable\GameDraw-PortableV1.0.9.exe
```

Tu peux conserver ce dossier où tu veux et lancer directement l'application.

> Le mode portable concerne **l'exécutable**. Les données utilisateur restent gérées localement par GameDraw dans le profil Windows afin d'éviter de semer des fichiers de configuration partout comme des miettes de chips.

---

# 🌍 Premier lancement

Lors du premier démarrage, GameDraw détecte la langue du système et te propose :

- 🇫🇷 **Français** ;
- 🇬🇧 **English**.

La langue détectée n'est qu'une suggestion : tu gardes le dernier mot.

Tu pourras la modifier ensuite dans :

```text
Options → À propos
Settings → About
```

---

# 🎯 Ce que GameDraw sait faire

## 🎲 Tirer un jeu

Le cœur de l'application : sélectionner un jeu de ta bibliothèque selon tes critères.

Tu peux notamment profiter de :

- filtres de tirage ;
- tirage simple ou multiple ;
- anti-répétition ;
- roulette russe ;
- **20 animations** de tirage ;
- **45 effets** de révélation ;
- plusieurs styles de chrono pour tes sessions.

Le hasard n'a jamais eu autant de réglages.

## 📚 Gérer ta bibliothèque

Pour chaque jeu, tu peux notamment suivre :

- son statut ;
- ta note ;
- tes tags ;
- ton commentaire personnel ;
- ton temps de jeu ;
- tes défis ;
- ton coup de cœur ;
- ton envie d'y jouer ;
- sa progression et son type de fin ;
- son état **100 %**.

## 🧾 Backlog

GameDraw t'aide aussi à voir les jeux qui attendent encore leur heure de gloire — ou leur suppression discrète de la liste.

## 📊 Statistiques

Retrouve notamment :

- historique des tirages ;
- statistiques par plateforme ;
- progression ;
- heatmap globale sur 28, 91 ou 182 jours, avec total, jours actifs et record quotidien ;
- couverture des notes ;
- régularité de tes tirages.

## 🏆 Succès

GameDraw propose 143 succès intégrés. Recherche par nom, description, catégorie ou palier et filtres Tous / Débloqués / Verrouillés, avec compteur des résultats. Les succès masqués restent comptés dans la progression. Parce qu'il était apparemment nécessaire de gamifier le fait de choisir à quel jeu vidéo jouer.

---

# 🔎 Ajouter un jeu autrement

Pas besoin d'importer une armée entière à chaque fois. Pour ajouter quelques titres, GameDraw propose aussi :

- **Ajout manuel** : tu connais le nom, tu le tapes, affaire classée ;
- **Depuis RAWG** : recherche assistée via le service RAWG ;
- **Depuis Steam** : recherche d'un jeu côté Steam ;
- **Catalogues prédéfinis** : pratique pour amorcer rapidement une plateforme.

L’import d’une bibliothèque Steam nécessite une clé API Steam et un SteamID64 ; la recherche de jaquette Steam fonctionne sans clé. RAWG et SteamGridDB nécessitent chacun leur propre clé API pour les recherches intégrées.

👉 Guide : [`docs/GameDraw-Cles-API.md`](docs/GameDraw-Cles-API.md)

Le fonctionnement principal de GameDraw reste disponible **sans compte GameDraw et sans cloud obligatoire**. Internet intervient uniquement lorsque tu demandes une fonction qui en a réellement besoin.

---

# 💾 Où sont mes données ?

GameDraw est conçu en **local-first**.

Les données utilisateur sont stockées localement dans le profil Windows :

```text
%APPDATA%\com.sensei.gamedraw\
```

GameDraw n'exige pas de compte utilisateur pour fonctionner.

Pour sauvegarder ou restaurer tes données, utilise les fonctions prévues dans **Options → Données**. Une sauvegarde globale est distincte d’un export ZIP de bibliothèque. Le mode portable partage le profil utilisateur Windows : tester la 1.0.9 dans un compte ou une VM isolée, sans toucher à la 1.0.8 de production. Si une récupération est en attente, ne supprime pas ses marqueurs à la main.

> Conseil qui semble évident jusqu'au jour où il ne l'est plus : fais une sauvegarde avant une grosse manipulation ou un changement de machine.

---

# ⌨️ Quelques raccourcis

| Touche | Action |
|---|---|
| `Espace` | Lancer un tirage |
| `1` à `6` | Changer de vue |
| `Échap` | Fermer certaines fenêtres/fiches |
| Clic droit | Ouvrir les menus contextuels disponibles |

---

# 🎨 Personnalisation

GameDraw permet de personnaliser notamment :

- 24 thèmes ;
- animations ;
- effets ;
- sons ;
- transitions ;
- densité des espacements (Compact, Normal, Confortable, Spacieux) ;
- matériaux des surfaces principales dans Options → Apparence : Classic 1.0.8, Liquid Glass, Crystal 2.0, Satin 2.0, Titanium, Obsidian, Frosted, Soft Touch, Velvet, Pearl Glass et Ember ;
- certains comportements de l'application.

Dans **Options → Tirage → Studio de tirage et révélation**, choisis l’onglet Révélation, filtre les sept familles ou recherche un nom en français/anglais. Sélectionne une vignette puis **Tester la sélection** : la scène se place à l’écran et joue l’effet sans changer la préférence ni lancer de vrai tirage. Tu peux arrêter, rejouer, revenir à l’effet actif ou cliquer sur **Appliquer cet effet** pour enregistrer. La durée configurée est affichée. Le plafond FPS concerne uniquement le Canvas de révélation (ce n’est pas une mesure réelle) ; les styles DOM suivent la cadence du navigateur. Le catalogue Tirage suit la même logique : 20 styles, cinq familles, recherche bilingue et test sans modifier la préférence. Applique le style explicitement. Les deux catalogues ont des filtres et sélections indépendants. Les 45 révélations et les 20 styles de tirage possèdent chacun un pictogramme SVG statique, repris dans la scène de test. Le contraste forcé et le mouvement réduit désactivent les animations décoratives des deux moteurs.

Le bouton **Grand format** élargit la scène de test dans les Options, sans ouvrir de fenêtre supplémentaire. Les flèches permettent de parcourir les effets filtrés, avec position dans le catalogue. Le changement de format arrête le test courant ; relance-le manuellement. Réduire réaffiche le catalogue. Le choix reste temporaire jusqu’à Appliquer.

Les deux studios indiquent si les réglages sont actifs, en cours d’enregistrement, enregistrés ou non enregistrés, avec un bouton de réessai en cas d’échec. La confirmation visuelle est brève et respecte les préférences système. Arc-en-ciel, Vagues concentriques et Kaléidoscope ont des finitions distinctes en Premium/Ultra.

Chaque groupe de surfaces indique le nombre de zones personnalisées. La commande « Rétablir l’héritage » réinitialise uniquement ce groupe, sans changer le matériau global, les autres groupes ni les finitions.

Le Material Studio guide le réglage en trois étapes : matériau global, zones (Jeux et progression, Interface et commandes, Options et services), puis finitions. Les onze sélecteurs sont regroupés et leurs aperçus compacts s’adaptent à la fenêtre. Les listes suivent le thème clair/sombre et la hauteur des contrôles est adaptée au clavier et à la souris. Hériter indique le matériau global ; une bordure distingue les zones personnalisées.

Le matériau est indépendant du thème et du profil FX Canvas. Classic conserve le matériau historique ; les sept autres styles utilisent des dégradés et reliefs statiques, sans flou dynamique.

Le Crystal Material Studio affiche les onze aperçus et permet de choisir indépendamment les surfaces du tirage, les cartes et barres de bibliothèque, les cartes et filtres Backlog, la barre supérieure/navigation, les sélecteurs/menus déroulants MotionDropdown, la fiche de jeu, les statistiques/succès et les notifications/mises à jour (toast, popup et cartes du panneau). Les menus, la fiche, les statistiques/succès et les notifications/mises à jour héritent du matériau global indépendamment des surcharges des autres zones.

Les médailles non Classic disposent de facettes SVG statiques ; sur grand écran, activité et historique s’affichent côte à côte lorsqu’un historique existe. Pour les matériaux non Classic, la fiche utilise un fond statique sans copie photographique floutée ; la jaquette originale reste intégrale. Chaque zone peut hériter du matériau global ou utiliser Classic ou un autre matériau. La réinitialisation globale ne modifie pas les autres préférences. Les cartes, la barre latérale et l’en-tête des Options ainsi que les dialogues courants (confirmations, langue, consentement aux mises à jour, imports, tags, restauration/suppression et atelier de jaquettes) disposent de deux zones supplémentaires indépendantes.

Les Finitions Crystal proposent quatre réglages statiques globaux pour les surfaces non Classic : reflets, intensité des ombres, liserés décoratifs et halo (désactivé par défaut). Aperçu local puis Appliquer ; annulation ou retour aux valeurs d’origine (100/100/100/0). Classic et les contours de focus restent inchangés. Ces réglages ne pilotent pas les animations.

Une onzième zone, Commandes, personnalise les boutons principaux partagés et les interrupteurs, indépendamment des autres surfaces ; elle peut hériter du matériau global ou forcer Classic. Les couleurs d’accent, les glyphes et les états fonctionnels sont conservés. Soft Touch désactive le reflet animé des boutons principaux. Les réglages fins par zone ne sont pas disponibles ; les finitions globales ne pilotent pas les commandes. Les boutons secondaires d’aperçu FX/sons et les actions SteamGridDB des Options utilisent également le matériau Commandes. En mode LED statique, le Backlog ne crée pas les observateurs du halo animé.

La zone principale suit la largeur réelle de la fenêtre, y compris lors de l’agrandissement ; la densité ne limite plus sa largeur. Les grilles et le panneau de tirage s’adaptent à l’espace disponible. Cette mise en page est validée en Chromium isolé ; la maximisation native et les changements de DPI restent à qualifier sous Windows.

---

# 🛟 En cas de problème

Quelques réflexes utiles :

1. ferme puis relance GameDraw ;
2. vérifie que tu utilises bien la dernière version fournie ;
3. si une fonction Internet échoue, vérifie ta connexion et les éventuelles clés API ;
4. évite de supprimer manuellement les fichiers de `%APPDATA%\com.sensei.gamedraw\` sans sauvegarde ;
5. garde une copie de tes données avant toute opération importante.

Si GameDraw démarre mais qu'une fonction particulière pose problème, note ce que tu étais en train de faire : les bugs détestent les témoins précis.

---

# 🔐 Vie privée

GameDraw fonctionne principalement avec des données stockées localement.

Les connexions réseau sont utilisées pour les services externes que tu sollicites (import Steam, recherche de jeu ou de jaquette), ainsi que pour la vérification GitHub au démarrage si tu l’as autorisée. Tu peux désactiver cette vérification dans Options → Mises à jour.

Pas besoin de créer un compte GameDraw pour choisir entre « finir ce RPG de 120 heures » et « relancer Mario cinq minutes ».

---

# 👤 À propos

**GameDraw 1.0.9**  
Créateur : **Faboulous San**  
© 2026 Faboulous San. Tous droits réservés.

---

<div align="center">

### 🎲 Bon jeu !

**GameDraw choisit le jeu. Pour les excuses du genre « finalement je vais juste regarder YouTube », il ne peut encore rien faire.**

</div>

## 🎨 Une icône qui ne se cache plus derrière son fond

GameDraw utilise une **icône blanche transparente** pour l'exécutable, le Bureau, la barre des tâches et les raccourcis Windows. Le bleu néon est là ; la grosse tuile de fond, non. Elle est partie jouer à cache-cache.

Tu préfères le côté obscur de la manette ? Dans **Options → Apparence**, choisis **Sombre / Noir** : l'icône de fenêtre, de barre des tâches et, le cas échéant, de barre système change immédiatement.

Pour un **raccourci du Bureau**, clic droit → **Propriétés → Changer d’icône → Parcourir** et choisis `GameDraw-Dark.ico`. Les deux fichiers `.ico` sont livrés avec les ressources de GameDraw et copiés dans `Livrables/Icones-Windows` après une Release. Pour un raccourci épinglé, retire-le puis épingle-le de nouveau si Windows conserve l’ancienne image en cache.

### 🔍 Pourquoi une icône est-elle parfois différente après mise à jour ?

Windows met les icônes en cache, notamment dans la barre des tâches. Si tu vois encore l'ancienne image après installation d'une nouvelle version, **ferme GameDraw**, retire l'ancien raccourci épinglé si nécessaire et épingle le nouveau. Cela n'affecte ni ta bibliothèque ni tes sauvegardes.

L’icône GameDraw privilégie **la lisibilité** : dessin plus simple en 16/20/24/32 px pour la barre des tâches, rendu détaillé en 48/64/128/256 px pour les grandes icônes. Une icône 4K miniature n'a pas de super-pouvoirs : chaque pixel doit avoir une utilité.

### 🔍 Atelier SteamGridDB

Le bouton **Atelier SteamGridDB · rechercher des images** est accessible dans **Bibliothèque → ouvrir un jeu → Modifier (crayon)**. Une **vraie boîte de dialogue au premier plan** s'ouvre, à la taille de la fenêtre, avec une croix toujours accessible et la touche **Échap**. Le contenu défile même sur un petit écran ou avec un zoom Windows à 125/150 %.

**Avec une clé API SteamGridDB :**

1. Dans **Options → Connexion**, active SteamGridDB, colle ta **clé API SteamGridDB personnelle** (pas une clé Steam Web API) et clique sur **Tester la connexion SteamGridDB**. La clé se masque par défaut.
2. Ouvre la fiche du jeu, puis **Modifier → Atelier SteamGridDB**.
3. Saisis ou corrige le titre, clique sur **Rechercher** et choisis le bon jeu dans la liste (les titres, éditions et variantes peuvent différer).
4. Explore les illustrations par **Portrait / Paysage / Carré** ; utilise **Suivant** ou **Précédent** pour les autres images.
5. Clique sur **Utiliser** sous l'image souhaitée. La version d'origine est téléchargée et vérifiée, puis copiée dans le stockage local GameDraw. Le changement doit apparaître dans la fiche et dans la bibliothèque, y compris au prochain lancement.

**Sans clé API :** l'atelier reste utilisable. Clique sur **Parcourir SteamGridDB dans GameDraw** : la page publique s'ouvre dans une **fenêtre WebView2 gérée par GameDraw**, sans quitter le logiciel. Cherche ton jeu et repère la jaquette souhaitée sur le site. Sur l'image, utilise **Copier l'adresse de l'image** (puis colle son URL HTTPS directe dans l'atelier et clique sur **Appliquer**) ou **Enregistrer l'image** (puis **Choisir une image locale**). Le bouton **Navigateur externe** reste disponible si le site bloque sa consultation dans WebView2. L'image sélectionnée est enregistrée localement et retrouvée dans ta Bibliothèque après fermeture de l'atelier. Une URL de **page HTML** ne peut pas être importée comme image. La navigation publique est possible sans clé ; **l'accès automatisé aux résultats de l'API SteamGridDB exige une clé**. Il n'y a ni scraping du site ni accès dissimulé à l'API.

**Erreurs expliquées :** `401` = clé manquante/refusée ; `403` = accès interdit ; `429` = limite de requêtes ; timeout = connexion interrompue. Tu peux toujours revenir à l'import manuel. Aucune nouvelle clé ni résultat ne sont écrits dans les journaux ; les clés restent gérées par les paramètres existants.

**Bon à savoir :** une bannière paysage ou un carré peuvent être appliqués à une jaquette, mais le cadrage de la Bibliothèque reste principalement vertical : privilégie les formats Portrait pour un rendu homogène.

### 🖼️ Une jaquette refuse de s'afficher ?

Dans **Bibliothèque → sélectionne le jeu → Modifier (crayon)**, tu peux :

- cliquer sur **Choisir un fichier** pour utiliser une image JPEG, PNG, WEBP ou GIF ;
- chercher une jaquette avec **Steam** (sans clé), **RAWG** ou **SteamGridDB** (clé API requise selon le service) ;
- coller l'adresse directe d'une image puis cliquer sur **Appliquer**.

GameDraw enregistre la jaquette **sur ton PC** : tu n'as pas à retrouver le fichier à chaque lancement.
Si un service renvoie un code 401 ou une page à la place d'une image, l'application l'explique au lieu d'afficher une mystérieuse icône cassée. Et si le fichier local n'existe plus, elle montre une vignette de remplacement.

### Fenêtre GameDraw intégrée (Windows)

GameDraw utilise un en-tête unifié à la place du bandeau Windows séparé : logo, onglets, thème et contrôles de fenêtre partagent le même style. Tu peux déplacer la fenêtre en attrapant son logo ou la zone libre de l'en-tête. Les boutons **—**, **□** et **×** permettent de réduire, agrandir/restaurer et fermer. Une session chronométrée active conserve sa confirmation avant fermeture.

Les raccourcis Windows (dont `Alt+F4`) restent disponibles. Le comportement du redimensionnement et de l'accrochage aux bords doit être confirmé sur Windows après compilation.

### Dépannage DEV-HUB — Auto-test code 76

Si l'Auto-test s'arrête immédiatement sur un « manifeste invalide », exécute le contrôle du manifeste (compatible LF/CRLF et BOM UTF-8) :

```powershell
node .\tools\devhub-manifest-check.mjs
.\DEV-AUTO.bat --devhub-selftest
```

Les erreurs `[MANIFEST][ERREUR]` indiquent le champ en cause. Les jeux et les
jaquettes existants ne doivent pas être supprimés. Voir `docs/WikiJS/09-Diagnostic-Depannage.md`.

## Commandes de bibliothèque et intégration Windows

### Icônes Windows haute définition
L’icône blanche reste celle de l’exécutable, de l’installateur et des nouveaux raccourcis. La variante noire est fournie pour un raccourci personnalisé. Chaque ICO intègre **11 rendus PNG transparents**, de 16 à 256 px. Pour les **petites tailles (16/20/24/32 px)**, GameDraw utilise désormais un pictogramme de manette simplifié, plutôt qu’une réduction floue du logo détaillé. Les grandes tailles reprennent l’illustration HD avec ses cartes.

Windows décide de la taille physique des icônes de la barre des tâches : une application ne peut pas forcer une icône plus grande. Pour vérifier la nouvelle icône sur un raccourci déjà épinglé, ferme GameDraw, désépingle-le et épingle le nouvel exécutable. Sur le Bureau, tu peux utiliser **clic droit → Propriétés → Changer d’icône** puis sélectionner `GameDraw-Light.ico` ou `GameDraw-Dark.ico` depuis les livrables.

### Clic droit de la Bibliothèque
Sur une carte de jeu, clic droit : **Ouvrir/Modifier**, **Dupliquer**, **changer le statut**, **favoris**, **envie de faire**, **100 %**, **inclure/exclure du cycle de tirage**, **ajouter des tags** et **supprimer** après confirmation. Un menu long reste dans l’écran et peut défiler. Les flèches du clavier et Échap fonctionnent également.

Pour plusieurs jeux : clique sur **Sélectionner**, coche les jeux, puis fais clic droit sur **un jeu déjà sélectionné** pour appliquer le statut ou les marqueurs à tous. Le menu ne modifie pas les autres jeux. Les tags sont ajoutés sans effacer les anciens et les doublons sont ignorés. La barre de sélection propose aussi des actions rapides.

### Suppression totale : sécurité et redémarrage
Dans **Options → Données → Supprimer toutes les données**, GameDraw ouvre une vraie confirmation avec un message humoristique. Il faut taper `SUPPRIMER` avant de valider. Après succès, l’application affiche un message de fin et le bouton **Fermer GameDraw maintenant**. **Il faut fermer complètement et rouvrir GameDraw** après cette opération : éviter de modifier la configuration tant que l’ancienne session est ouverte. Une sauvegarde avant suppression reste fortement recommandée.

### Interface améliorée
Les Options et la page Mises à jour ont un style harmonisé : boutons, cases et champs colorés selon le thème GameDraw, espacement et retours visuels cohérents. Les animations sont réduites si Windows demande une réduction des mouvements.

## Listes de jeux embarquées

L’application Windows embarque directement les listes CSV de découverte du projet, même en version portable, NSIS ou MSI. Dans **Bibliothèque → Importer → Listes fournies (complètes)**, choisis **PC (60)**, **Switch 1 (60)**, **Switch 2 (40)**, **Switch 1+2 (100)** ou **PC + Switch (160)** pour ajouter les deux plateformes en une opération. Tu disposes d’un aperçu et d’une confirmation. Les doublons sont ignorés, les jaquettes et fiches existantes sont préservées et les tags Switch 1/Switch 2 sont conservés. Ces listes sont des sélections de départ, **pas la liste exhaustive de tous les jeux sortis**. Tu peux toujours importer tes propres TXT/CSV.

### Netteté de l’icône de la barre des tâches

GameDraw conserve son ICO RGBA Windows à 11 tailles pour l’EXE et les raccourcis, et applique une **image de fenêtre 256 px** au démarrage. Le contenu optique a été recentré/agrandi dans les grandes tailles, tout en conservant les pictogrammes dessinés pour les petites tailles. **Windows contrôle la hauteur et la taille réelle** de la barre des tâches : GameDraw ne modifie pas ses paramètres. Si seule l’icône GameDraw paraît petite après une mise à jour, désépingle l’ancien raccourci puis épingle le nouvel exécutable.

### SteamGridDB public : une jaquette sans clé API

Dans la fiche d'un jeu, ouvrez **Atelier SteamGridDB → Parcourir SteamGridDB dans GameDraw**. Dans la fenêtre du site public, trouvez une jaquette, faites **clic droit sur l'image → Copier l'adresse de l'image** (menu natif du navigateur), puis revenez dans l'atelier et cliquez sur **Importer l'image copiée**. Si WebView2 refuse la lecture du presse-papiers, utilisez **Ctrl+V** dans le champ URL puis **Appliquer**, ou enregistrez l'image et choisissez son fichier. La sélection via l'API avec plusieurs vignettes continue de nécessiter une clé API. L'application n'injecte aucune commande privilégiée dans le site public.

**Fenêtre d'édition :** la fiche utilise un dialogue natif adapté à la fenêtre Windows ; ses commandes restent accessibles par défilement, notamment en fenêtre courte. Échap ferme la fiche.

**Mises à jour au lancement :** la question Oui/Non s'affiche après la langue lors d'une première installation. Pour une configuration conservée d'une version antérieure sans réponse enregistrée, elle est posée une seule fois au démarrage. Votre choix est conservé.

## Options et fenêtres adaptatives

Connexion, Statuts et Données disposent de panneaux adaptatifs ; la création de statut est distincte et sauvegarde/restauration peuvent être côte à côte. Le centre de notifications répartit les modes rapides et la matrice des alertes en deux panneaux lorsque la largeur le permet.

Les huit catégories des Options adaptent leur navigation et leurs formulaires à la largeur disponible. Elles sont organisées en trois groupes : Expérience (Tirage, Apparence, Statuts), Services (Notifications, Connexion) et Maintenance (Données, Mises à jour, À propos). Dans Tirage, performances et studio d’animation sont distincts, les raccourcis sont en fin de vue et les cartes secondaires utilisent deux colonnes sur grand écran. L’aperçu de révélation affiche un résultat fictif et s’arrête quand on quitte la catégorie. Sur grand écran (dès 1450 × 720 px logiques), la scène d’aperçu reste à côté des galeries, avec un résumé des sélections ; en petite fenêtre, la disposition redevient verticale. Huit signatures optiques réutilisent le même reflet fini. Le résultat réel reprend le matériau de la zone Tirage ; les nouveaux matériaux disposent d’un reflet fini, Soft Touch et Velvet le désactivent et Classic conserve le rendu historique. Les cartes de Connexion, Apparence et À propos se répartissent sur deux colonnes à grande largeur, les studios gardent une surface pleine largeur ; les statuts et champs se réorganisent. Les dialogues se bornent au viewport et conservent leurs commandes accessibles par défilement. La fiche de jeu et l’atelier de jaquettes utilisent davantage d’espace sur grand écran. La maximisation, les DPI et les opérations Windows restent à qualifier.

### Ambiance de Noël

Dans **Options → Apparence**, choisis le mode automatique (décembre), permanent ou désactivé. Neige, sapin/cadeaux, guirlande et Père Noël se règlent séparément. La neige, la guirlande et le Père Noël ont chacun un réglage de durée continue, actif par défaut ; le sapin suit le mode général. Le mode statique, Éco, la fenêtre masquée et le mouvement réduit arrêtent la guirlande. Six programmes mémorisés : alternance douce (par défaut), respiration, chenillard par paires, vague aller-retour, scintillement doux et multifonction. Le bandeau hors écran est également mis au repos. Les groupes SVG restent stables lors des bascules de visibilité ; les ampoules ont une forme de verre effilée et des reflets statiques. La guirlande propose cinq palettes (multicolore, blanc chaud, blanc glacé, rouge et or, forêt enchantée), trois vitesses (lente, normale, dynamique) et trois intensités (tamisée, équilibrée, lumineuse). Les valeurs par défaut sont multicolore/normale/lumineuse. Le ruban utilise toute la largeur disponible, avec 4 à 72 ampoules selon la largeur (8 à 320 px de zone utile, 46 à 1 800 px), sans étirer leurs formes. Les choix sont indépendants et mémorisés ; l’aperçu SVG des huit ampoules dans Options reste statique et reflète la palette et l’intensité. La restauration ciblée remet le programme, la palette, la vitesse et l’intensité par défaut sans modifier les interrupteurs saisonniers. Le cycle configuré est affiché en secondes. Les protections Éco, statique, mouvement réduit et visibilité restent prioritaires. Pour voir la neige sur toute la fenêtre, active « Neige dans toute l’interface » et « Neige en continu », même sans guirlande. En désactivant la neige continue, elle s’arrête après deux cycles. Dans Tirage, sélectionne Père Noël, Cadeaux de Noël ou Noël (neige, Père Noël et cadeaux). La révélation saisonnière automatique est facultative et ne remplace pas l’effet enregistré.

Le ruban attend la confirmation de visibilité avant de s’animer ; son observateur est arrêté en mode statique, Éco, fenêtre masquée, mouvement réduit ou contraste forcé. La neige d’interface est également retirée en mouvement réduit et contraste forcé. En Premium/Ultra, les révélations Neige et Noël utilisent la teinte cristalline du thème, et Neige dessine une partie des flocons sous forme de cristaux à six branches. Les profils Classic, Éco et Équilibré conservent leurs formes et couleurs. La révélation Neige utilise une trajectoire temporelle dans les cinq profils : 55 flocons, accumulation progressive et fondu final. Sa durée cible (600 à 9 600 ms, 1 200 ms par défaut) est indiquée dans le studio. Sakura (40 pétales) et Automne (34 feuilles) utilisent également une trajectoire temporelle, une sortie échelonnée et un fondu final avec la même plage de durée cible. Les 42 autres révélations gardent leur durée naturelle et leur ralenti historique. La neige décorative de l’interface est indépendante.

Dans le bandeau, choisis Père Noël seul, Père Noël et traîneau avec deux rennes, ou désactivé. Les passages continus suivent un cycle de 34 secondes, dont une pause hors écran ; le mode court réalise une arrivée de 6 secondes puis garde le personnage immobile. Les révélations de tirage conservent leurs effets existants. L’étoile et les boules respectent le mode choisi ; la guirlande a son réglage indépendant ; les ampoules gardent leurs proportions au redimensionnement. La neige répartit ses flocons sur la largeur sans augmenter leur nombre ; les halos se resserrent si les ampoules sont très proches. Les réglages sont regroupés en deux panneaux adaptatifs. Trois options indépendantes et désactivées par défaut gèrent les icônes de fenêtre/barre des tâches, de zone de notification et du raccourci Bureau dédié. Ce dernier suit la saison au démarrage ou au retour dans l’application ; les autres raccourcis, épingles et l’EXE ne sont pas modifiés. Les opérations natives Windows restent à qualifier.

### Surfaces, chronomètres et lisibilité

Les cartes de Bibliothèque et Backlog utilisent des liserés statiques propres à leur matériau sans recadrer les jaquettes. Les fiches, menus, dialogues, onglets, statistiques et succès suivent leurs matériaux indépendants. Les champs consultatifs s’affichent en cartes et les chronomètres reprennent le matériau du tirage sans modifier le temps ni les couleurs de phase. Soft Touch supprime le balayage décoratif du chrono défilant ; Classic conserve son rendu. Les curseurs à piste bicolore des Finitions Crystal disposent d’un aperçu local et d’une validation explicite. Le reflet du header est fini et ses abonnements temporaires sont libérés après l’effet.

## Performance des effets FX

Dans **Options → Tirage**, le profil de performance FX contrôle la cadence maximale de dessin des particules et la résolution du tampon Canvas. Classic conserve le rendu historique ; Éco (30 FPS, 250 000 pixels), Équilibré (45 FPS, 500 000 pixels), Premium (60 FPS, 750 000 pixels) et Ultra (60 FPS, 1 million de pixels) sont des choix réversibles. Les profils non Classic annulent les effets hors écran si le navigateur prend en charge IntersectionObserver. Les effets respectent le mouvement réduit, le contraste forcé et le masquage de la page. Éco et Équilibré séparent le pas de simulation de la cadence de dessin, afin de conserver une durée proche de Classic en conditions normales. Après un blocage, le rattrapage est borné. Le chronomètre de session reste indépendant. Les budgets ne sont pas des mesures CPU/GPU. Les profils concernent uniquement les FX Canvas à ce stade.

Les sept familles FX disposent de motifs distincts dans le studio. Premium et Ultra proposent des finitions optiques propres à Onde de choc, Éclats de verre, Éclat prismatique, Bulles, Laser, Supernova, Pluie de météores, Feuilles mortes, Pluie, Trou noir, Éclairs en chaîne, Sakura, Confettis, Étoiles filantes, Bulles de savon, Poussière d’étoiles, Braises et Onde gravitationnelle. Les profils plus légers conservent leurs recettes ; ces finitions ne changent pas le résultat du tirage.

## Compilation et distribution

Importer les sources dans DEV-HUB puis utiliser Sync, Doctor strict, Validate, Test et Build. Le projet utilise Tauri, Rust, Svelte et TypeScript. Les livrables Portable, MSI et NSIS doivent être qualifiés sous Windows avant publication. WebView2 est nécessaire, y compris en mode portable. Les clés privées, fichiers de configuration personnels et journaux locaux ne doivent pas être publiés.

### Présentation du tirage sur grand écran

Lorsque la fenêtre dispose d’au moins 1 250 × 540 pixels logiques et que la jaquette est activée, le résultat présente la jaquette à côté du titre, des alternatives et du chronomètre. En fenêtre compacte ou sans jaquette, les éléments restent empilés. La jaquette originale reste intégralement visible. Le réglage **Afficher la jaquette du jeu tiré** se trouve uniquement dans Options → Apparence ; le résultat garde uniquement l’action Ouvrir la fiche. Si aucune image n’est enregistrée, ouvre la fiche pour en ajouter une. Le bouton flottant **Remonter** ramène en haut de la page après défilement, sans animation si le mouvement réduit est activé.

Les tirages multiples affichent les alternatives encore présentes dans la bibliothèque sous forme de cartes numérotées. Les noms suivent les modifications des fiches ; un jeu supprimé disparaît, sans modifier l’ordre du tirage. Le compteur indique les alternatives disponibles. Ouvrir une alternative ne change pas la session principale. Les alternatives restent propres au lot en mémoire, non restauré au redémarrage.

## Diagnostic des performances

Dans **Options → Tirage → Crystal Performance Monitor**, déplie le panneau et lance **Mesurer 5 s**. Tu peux lancer un aperçu FX pendant le test. Le panneau affiche le CPU et le working set du processus hôte Rust si les compteurs Windows répondent, la cadence des callbacks RAF, leur intervalle maximal et le budget FX actif. Les callbacks RAF ne sont pas les FPS réellement présentés, et le processus Rust ne comprend pas WebView2. GPU et arbre complet : utilise le [script Windows de qualification](tools/Measure-GameDrawPerformance.ps1) ou le Gestionnaire des tâches. Le diagnostic n’effectue aucune collecte automatique, s’arrête au repli/à la fermeture/au masquage du document, y compris pendant l’attente du dernier relevé natif et ne transmet ni n’enregistre aucune donnée. La compilation et le comportement Windows des nouveaux compteurs restent à qualifier. Les champs indisponibles restent « — ».
