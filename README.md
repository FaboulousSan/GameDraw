<div align="center">
  <img src="assets/gamedraw-logo.svg" alt="GameDraw" width="150" />

# 🎲 GameDraw 1.1.0 — Crystal Evolution

**Tu as des jeux. Beaucoup de jeux. GameDraw t'aide à choisir lequel lancer.**

*Windows · Français / English · Local-first · sans compte obligatoire*

Créé par **Faboulous Sensei**.

**Langues de la documentation :** 🇫🇷 Français (ce fichier) · 🇬🇧 [English — README.en.md](README.en.md).
</div>

> Candidate interne P21. Ne pas publier. Tests de migration reportés à la 1.1.1.

## 🔄 Mises à jour GitHub

Dans **Options → Mises à jour**, choisis si GameDraw doit vérifier les nouvelles versions au démarrage. Le dépôt officiel [FaboulousSan/GameDraw](https://github.com/FaboulousSan/GameDraw/releases) est préconfiguré, sans jeton GitHub. Stable exclut les préversions ; Bêta les inclut. Une notification animée signale une nouvelle version ; la recherche manuelle reste disponible. Le téléchargement affiche une progression réelle et enregistre le fichier dans Téléchargements après contrôle SHA-256.

Pour activer le téléchargement automatique, ouvre **Options avancées**, vérifie ton édition Windows (NSIS, MSI ou Portable) et active **Télécharger automatiquement les nouvelles versions (sans installation)**. La vérification au démarrage doit aussi être active. L’accord est désactivé par défaut, lié au chemin de l’EXE et à l’édition, et révoqué lors d’un changement de canal. Un fichier compatible unique, doté d’une empreinte SHA-256 et d’une taille valide, est nécessaire. Un fichier déjà vérifié peut être réutilisé. Un déplacement de l’EXE peut nécessiter un nouvel accord.

L’installation est manuelle dans la version standard 1.1.0. Les outils de qualification signée ne constituent pas un updater de production. Sauvegarde tes données, ferme GameDraw et lance l’installateur correspondant ; en portable, conserve l’ancien EXE et lance le nouveau. Ne mélange pas les éditions. Voir [l’audit des mises à jour](docs/UPDATE-AUDIT-1.1.0.md).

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
| 🧙 **Installateur Windows** | `GameDraw_1.1.0_x64-setup.exe` | Installation classique et simple |
| 🏢 **MSI** | `GameDraw_1.1.0_x64_fr-FR.msi` | Installation administrée / Windows Installer |
| 🧳 **Portable** | `Portable\GameDraw-PortableV1.1.0.exe` | Lancer GameDraw sans installation |

### 🧙 Installateur classique

1. Lance `GameDraw_1.1.0_x64-setup.exe`.
2. Suis l'assistant Windows.
3. Lance **GameDraw**.
4. Essaie de ne pas passer 25 minutes à choisir ton thème avant ton premier tirage.

### 🧳 Mode portable

Aucune installation :

```text
Portable\GameDraw-PortableV1.1.0.exe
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

Pour sauvegarder ou restaurer tes données, utilise les fonctions prévues dans **Options → Données**. Une sauvegarde globale est distincte d’un export ZIP de bibliothèque. Le mode portable partage le profil utilisateur Windows : tester la 1.1.0 dans un compte ou une VM isolée, sans toucher à la version de production. Si une récupération est en attente, ne supprime pas ses marqueurs à la main.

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

**GameDraw 1.1.0**  
Créateur : **Faboulous Sensei**  
© 2026 Faboulous Sensei. Tous droits réservés.

---

<div align="center">

### 🎲 Bon jeu !

**GameDraw choisit le jeu. Pour les excuses du genre « finalement je vais juste regarder YouTube », il ne peut encore rien faire.**

</div>

## Commandes de bibliothèque et intégration Windows

### Clic droit de la Bibliothèque
Utilise le menu contextuel pour gérer un ou plusieurs jeux, les notes et les statuts. Confirme les opérations destructives.

### Atelier SteamGridDB et autres sources de jaquettes
Dans une fiche, clique sur **Modifier**, puis ouvre l’atelier pour chercher des jaquettes Steam, SteamGridDB ou IGDB, ou importer un fichier local ou une URL HTTPS directe. Les images sont conservées sur le PC. Les recherches via l’API SteamGridDB exigent une clé personnelle ; la navigation publique reste possible sans clé. IGDB utilise un Client ID Twitch et un jeton de session, sans secret intégré. Voir [la configuration IGDB](docs/IGDB.md).

### Démarrage Windows et ambiance de Noël
Dans **Options → Apparence**, configure le démarrage Windows facultatif et la zone de notification. Le mode Noël propose des réglages indépendants de neige, guirlande et Père Noël, ainsi qu’une icône de tray saisonnière distincte. L’ambiance saisonnière ne nécessite pas d’activer le lancement automatique.

### Performances et accessibilité
Dans **Options → Tirage**, choisis Classic, Éco, Équilibré, Premium ou Ultra. Les réglages de mouvement réduit et de contraste forcé restent prioritaires. Le mode manuel permet d’arrêter ou d’annuler le tirage ; le mode au démarrage est distinct du choix temporaire de l’accueil.

## Développement et assistance

Utilise [DEV-HUB V2](docs/GameDraw-DEV-HUB-V2.md) pour importer les sources, Sync, Doctor, Validate et Release. Lance `npm.cmd run check` avant la compilation. Le diagnostic de préparation Windows s’obtient avec `node tools/release-readiness.mjs`. La [roadmap 1.1.0](docs/ROADMAP-DEVHUB-v1.1.0.md) indique l’état de qualification. Pour signaler un problème, joins le journal DEV-HUB dans les [Issues GitHub](https://github.com/FaboulousSan/GameDraw/issues).

[Notes de version](CHANGELOG.md) · [Journal de développement](JOURNAL-DEV.md)
