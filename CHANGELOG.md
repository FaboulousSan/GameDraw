## 1.0.8 T8V — Windows Qualification & Corrections (08/12/2026)

Correction des déplacements et transitions du header en contraste forcé, focus et état désactivé lisibles, survol réservé aux pointeurs fins. 419 tests Node ; qualification Windows restante.

## 1.0.8 T8U — Windows RC Readiness (08/12/2026)

Dossier de recette Windows local lié aux sources et à la paire de builds, 36 contrôles sans certification automatique ; 416 tests Node, Windows restant à qualifier.

## 1.0.8 T8T — Native Release Gate (08/12/2026)

Correction du test de qualification en copie isolée et vérification de la paire liée aux sources courantes ; 409 tests Node sur les deux périmètres, Windows restant à qualifier.

## 1.0.8 T8S — Crystal Final Gate (08/12/2026)

Dialogue natif des tags, validation de saisie et garde de plateforme ; 404 tests Node et 192 configurations Chromium, Windows restant à qualifier.

## 1.0.8 T8R — Crystal Final Polish (08/12/2026)

Surfaces Crystal satinées sans flou hérité, grille adaptative de bibliothèque, tags et défilement accessible. 400 tests Node, 192 configurations T8R et 96 historiques T8Q ; qualification Windows restante.

## 1.0.8 T8Q — Crystal Signature (08/12/2026)

Theme Studio : tuiles satinées, rail actif et reflets adaptés au focus clavier. 397 tests Node, 96 configurations T8Q et 672 historiques ; qualification Windows restante.

## 1.0.8 T8P — Crystal Harmony (08/12/2026)

Options Crystal Harmony : récapitulatif, chronos, icônes Windows et statuts ; contrôles accessibles et relief satiné. 394 Node / 192 isolated Chromium configurations; Windows qualification pending.

## 1.0.8 T8O — Crystal Motion Studio (08/12/2026)

Studio Motion : 11 familles satinées, sélection SVG, scène en relief, état d’erreur explicite et commandes adaptatives. 391 tests Node, 576 configurations Chromium isolées ; Windows à qualifier.

## 1.0.8 T8N — Crystal Draw & Session (07/12/2026)

Scène de tirage, plateforme active, résultat et sept chronos : surfaces satinées, médaillons, phases explicites et effets finis. 388 tests Node, 1152 configurations Chromium isolées ; Windows à qualifier.

## 1.0.8 T8M — Crystal Motion & Notifications (07/12/2026)

Notifications et mises à jour : relief satiné, orbite SVG, halos finis, commandes et étapes de transfert harmonisées. 385 tests Node, 1152 cas Chromium isolés ; Windows à qualifier.

## 1.0.8 T8L — Premium Surface Refinement (07/12/2026)

Quatre fenêtres existantes : surfaces satinées, médaillons, choix accessibles, atelier de jaquettes et champs en relief. Suppression des flous superflus. 382 tests Node et 768 cas Chromium isolés ; Windows à qualifier.

## 1.0.8 T8K — Crystal Collection & Context (07/12/2026)

Bibliothèque et Backlog : cadres cristallins, puces de statut et notes, sélection contrastée, menus satinés. 379 tests Node, 384 configurations Chromium isolées ; Windows à qualifier.

## 1.0.8 T8J — Crystal Metrics & Medals (07/12/2026)

Statistiques et succès : relief satiné, médailles SVG à rotation finie, grille équilibrée, jauges et contraste forcé. 376 tests Node, 192 configurations Chromium isolées ; Windows à qualifier.

## 1.0.8 T8I — Release Qualification & Regression Gate (07/12/2026)

Qualification : régression historique intégrée aux tests DEV-HUB et CI, preuve de build base obligatoire, identité T8I. 373 tests Node, 768 configurations Chromium isolées rejouées. Windows à qualifier.

## 1.0.8 T8H — Crystal & Satin Final Controls (07/12/2026)

Matériaux Crystal/Satin, interrupteurs harmonisés, curseur natif de volume, jauges et orbite SVG finie. 368 tests Node, 384 cas Chromium isolés ; Windows à qualifier.

## 1.0.8 T8G — Crystal Filters & Glossy Controls (07/12/2026)

Boutons Glossy : relief, état désactivé lisible, reflet tactile neutralisé et focus clavier conservé ; filtres de tirage satinés, SVG, sélection accessible. 366 tests Node, 384 cas Chromium isolés ; Windows à qualifier.

## 1.0.8 T8F — Crystal Search & Navigation (07/12/2026)

Recherche globale : orbite SVG, états satinés, réessai, pagination avec jauge, transitions interrompues à l’interaction et en contraste élevé. 362 tests Node, 768 cas Chromium isolés ; Windows à qualifier.

## 1.0.8 T8E — Crystal Catalogue Search & Durable Add (07/12/2026)

Recherche catalogue Steam/RAWG : dialogues natifs satinés, recherche unique, ajout durable, retour de jaquette non confirmé, anneau SVG 420 ms. 357 tests Node et 768 cas Chromium isolés ; Windows à qualifier.

## 1.0.8 T8D — Crystal Notification Refinement & Session Integrity (07/12/2026)

Base T8C vérifiée SHA-256 (`247eb3cf3cbbe3cc3ae5f1dc00d4ba70466fbfc5fa1bf83712c27a38fa531076`). APP_VERSION=1.0.8, APP_BUILD=T8D, PROJECT_ID=gamedraw. Reprendre `docs/TRANSITION-1.0.8-T8D.md`. Aucun nouveau chantier métier. Le résultat de session est rattaché à sa plateforme : les identifiants de jeux identiques sur deux plateformes ne peuvent plus afficher la mauvaise fiche ou le mauvais nom dans une notification. Le titre utilise la bibliothèque de la session si elle est ouverte, sinon l'entrée exacte du tirage dans l'historique (platformId, gameId et drawnAt). Sans correspondance, pas de titre inventé ; le message garde le libellé de fin et la plateforme disponible. Aucun nouveau chargement disque et aucune mutation de l'historique. Le chrono absolu et sa politique historique (fin expirée au démarrage) restent inchangés.

Le test Windows et le retrait d'identité provoquent une relecture du diagnostic après leur traitement, même en cas d'échec et si l'identité est inchangée ; après destruction aucune réponse tardive ne modifie l'interface. Retour visuel satiné, états explicites (demande transmise, identité retirée, envoi ou lecture impossible), SVG avec anneau de confirmation WAAPI 420 ms seulement après transmission, arrêt au repos, mouvement réduit, contraste forcé ou masquage via l'action existante. Demande transmise ne signifie pas bandeau effectivement reçu. Les quatre modes rapides, six préférences indépendantes et absence de repli forcé vers l'interne sont conservés. Aucun changement de WinRT, Rust, dépendances, schéma, fichiers de jaquettes, ni nouvel envoi automatique. 24 thèmes, 20 animations, 42 effets, 7 chronos, 143 succès, miroir 1400 ms et pagination 60 conservés.

350/350 tests Node cumulés (5 nouveaux), CLI 7/7, T4A historique 20/20, audit DEV-HUB PASS ; TypeScript strict ciblé session.ts PASS. Chromium isolé : 576 cas (24 thèmes × 4 largeurs × 2 langues × 3 retours), anneau réel WAAPI 420 ms, mouvement réduit et contraste forcé PASS. HTML synthétique, CSS et anneau SVG issus des sources, pas de Svelte compilé ni de Windows réel. Le harnais historique T7K déclare la révision du diagnostic sans supprimer ses assertions. npm ci --offline --ignore-scripts : ENOTCACHED zimmerframe ; Cargo indisponible, Cargo.lock absent. T2B/T2C non rejouées durant cette phase. T7J dernière version confirmée fonctionnelle. P0 : compiler T8D, qualifier les notifications Portable/MSI/NSIS dans les 4 modes, sauvegarde/restauration sur données de test, mises à jour/relance, migrations et jaquettes. P1 : corriger uniquement les anomalies mesurées et profiler WebView2, converger RC, pas de nouveau chantier métier. Pas de publication ni activation automatique silencieuse.

## 1.0.8 T8C — Crystal Data & Update Studio (07/12/2026)

Base T8B vérifiée SHA-256 (`7134050b1f6bc85fcab1c52ea03035afc49f830560d8ede146a23c4a2e22718a`). APP_VERSION=1.0.8, APP_BUILD=T8C, PROJECT_ID=gamedraw. Reprendre `docs/TRANSITION-1.0.8-T8C.md`. Pas de nouveau chantier métier. Les cartes de sauvegarde et restauration utilisent des médaillons, des surfaces satinées et des messages d'opération contextualisés avec statut accessible. La suppression totale et l'attente de restauration après consentement passent dans la top-layer native via dataModal. Escape est neutralisé pendant l'écriture et après succès ou erreur scellée ; seule l'annulation explicite avant suppression est permise. Pas de confirmation par clic extérieur. L'entrée SUPPRIMER reste obligatoire ; suppression et fermeture après récupération sont protégées contre les doubles demandes. Une erreur de restauration avec file scellée ne devient pas un succès : redémarrage nécessaire, opérations de données bloquées, conservation des fichiers de récupération. Une erreur non scellée reste réessayable. Le bouton de fermeture conserve la commande native existante et son contrôle ; en cas de refus, fermeture manuelle via Windows/Alt+F4 après vérification de l'état. Les contrôles natifs de ZIP, AES-256, staging, récupération et persistance sont inchangés. Le motif d'anneau SVG réutilise drawResultMotion, WAAPI 420 ms, arrêt au mouvement réduit, contraste forcé, masquage et destruction. Le transfert de mise à jour distingue réception, vérification SHA-256, fichier prêt, erreurs ; 100 % d'octets reçus ne vaut pas installation. Pas de changement des règles de signature, du consentement ou du moteur de téléchargement. Aucune dépendance, schéma, jaquette, Rust ou donnée utilisateur modifiés. Les 24 thèmes, 20 animations, 42 effets, 7 chronos, 143 succès, miroir 1400 ms, pagination 60 et six préférences indépendantes de notifications sont conservés. Aucun nouveau polling ni animation permanente.

345/345 tests Node cumulés (7 nouveaux : scripts extraits avec IPC/runes simulés, pas de Svelte compilé), CLI 7/7, audit DEV-HUB PASS. Chromium isolé : 576 cas (24 thèmes × 4 tailles × 2 langues × 3 interfaces), modalité, Escape, retour du focus, WAAPI 420 ms et contraste forcé PASS. Captures issues des véritables CSS, SVG décoratifs et action JS, données et HTML synthétiques. Le harnais historique T7G déclare les nouveaux états sans retirer d'assertion. npm ci --offline --ignore-scripts : ENOTCACHED zimmerframe ; Cargo indisponible ; Cargo.lock absent. T2B/T2C non rejouées dans cette phase. T7J dernière version confirmée fonctionnelle. P0 : compiler T8C, qualifier notifications Portable/MSI/NSIS dans les quatre modes, sauvegarde/restauration sur données de test, mises à jour/relance, migrations et jaquettes. P1 : corriger les défauts constatés et mesurer WebView2, converger RC, pas de nouveau chantier métier. Pas de publication ni activation automatique silencieuse.

## 1.0.8 T8B — Crystal Import Studio & Final Stabilisation (06/12/2026)

Base T8A vérifiée SHA-256 (`7006ff9702ea09efb54ea10aa3d53b0f97b439d12a5a343c217b216958d09ab0`). APP_VERSION=1.0.8, APP_BUILD=T8B, PROJECT_ID=gamedraw. Reprendre `docs/TRANSITION-1.0.8-T8B.md`. Aucun nouveau chantier métier. Les trois dialogues d'import existants (TXT/CSV, Steam, listes incluses) partagent une surface satinée opaque, un médaillon vectoriel, des boutons glossy, un focus contrasté et un backdrop sans flou. Jauge de sélection Steam, textes longs, libellés FR/EN, anneau SVG de confirmation WAAPI 420 ms (réutilise drawResultMotion, arrêt au mouvement réduit, contraste forcé, masquage et destruction). Pas d'animation d'entrée par ligne Steam. Menu d'import satiné, focus du déclencheur restauré sur Échap. Les imports TXT/CSV et Steam gardent leur confirmation visible jusqu'au bouton Terminer au lieu de se fermer après 700 ms. Le dialogue natif bloque l'arrière-plan ; Échap et clic extérieur passent par la politique de fermeture, écriture en cours protégée. L'ouverture du sélecteur TXT/CSV réserve l'opération avant l'await ; choix, glisser-déposer et collage concurrents sont bloqués. Annulation/erreur libèrent la réservation. Une réponse après destruction est ignorée. La plateforme est fixée à l'ouverture TXT/CSV et Steam, vérifiée dans la réservation composite avant écriture. Rafraîchissement Steam : effacement des résultats précédents avant requête, identifiants appid dédoublonnés, sélection verrouillée pendant lecture/commit, erreur explicite. Les listes fournies ne changent plus de choix pendant l'import. Import ZIP, sauvegardes natives, déduplication métier, schémas, jaquettes et dépendances inchangés. Les tests historiques T4A conservent les assertions de commit durable et de fermeture, avec le garde supplémentaire du sélecteur. Aucun polling ni animation permanente supplémentaire.

338/338 tests Node cumulés (6 nouveaux, scripts composants exécutés avec runes et IPC simulés, pas de Svelte compilé), CLI 7/7, audit DEV-HUB PASS. Chromium isolé : 576 combinaisons (24 thèmes × 4 tailles × 2 langues × 3 dialogues), focus natif, Échap imbriqué, verrou de fermeture, retour du focus, WAAPI 420 ms et contraste forcé PASS. Captures issues des véritables CSS, SVG décoratifs et action JS, données et HTML synthétiques. T2B/T2C1 PASS (20 contrôles simulés). npm ci --offline --ignore-scripts : ENOTCACHED zimmerframe ; Cargo indisponible. T7J dernière version confirmée fonctionnelle. Les 24 thèmes, 20 animations, 42 effets, 7 chronos, 143 succès, miroir 1400 ms, pagination 60 et six préférences indépendantes de notifications sont conservés. P0 : compiler T8B, tester imports natifs et notifications Portable/MSI/NSIS dans les 4 modes, mises à jour/relance, migrations et jaquettes. P1 : corriger défauts constatés et mesurer WebView2, converger RC, pas de nouveau chantier métier. Pas de publication ni activation automatique silencieuse.

## 1.0.8 T8A — Crystal Controls & Final Motion (06/12/2026)

Base T7Z vérifiée SHA-256 (`bf8fe69d3b39f9852aeff01e6bdf1e2af0dc5ec0b374fd70cabed8d6247fa7e4`). APP_VERSION=1.0.8, APP_BUILD=T8A, PROJECT_ID=gamedraw. Reprendre `docs/TRANSITION-1.0.8-T8A.md`. Aucun nouveau chantier métier. Les sélecteurs partagés du header et des Options utilisent les surfaces satinées du thème, un relief discret sur les échantillons, un rail de sélection, un contour actif et des transitions de bordure de 140 ms. Les durées historiques (180 ms pour le menu, 240 ms pour le reflet de changement de thème) restent inchangées. Le menu garde l'option ciblée au clavier visible après redimensionnement, sans défiler la page ; si aucune ligne ne peut tenir, retour du focus au déclencheur lorsque celui-ci reste visible. Protection des listes vides et des ouvertures lorsque le document est masqué. Le contraste forcé emploie les couleurs système pour les contours, la sélection et le focus ; les reflets globaux et glossy sont neutralisés, y compris si le mode change pendant un reflet actif. Pas de nouvelle animation permanente, ni nouveau polling, ni modification du moteur natif ou des dépendances.

332/332 tests Node cumulés (5 nouveaux), CLI 7/7, audit DEV-HUB PASS. Chromium isolé : 192 combinaisons (24 thèmes × 4 largeurs × 2 langues), maintien du focus et de la visibilité au redimensionnement, restauration du focus si place insuffisante, contraste forcé et arrêt du reflet actif ; ancienne recette de menu 14 contrôles PASS et recette de thème PASS. Captures issues des véritables CSS et actions JS, HTML synthétique, pas du runtime Svelte compilé. Syntaxe JS vérifiée. T2B et T2C1 PASS (20 contrôles simulés, sans compilation). npm ci offline ENOTCACHED zimmerframe ; Cargo indisponible. T7J dernière version confirmée fonctionnelle. Les 24 thèmes, 20 animations, 42 effets, 7 chronos, 143 succès, miroir 1400 ms, pagination 60, six préférences indépendantes de notifications, formats de données et jaquettes sont conservés. P0 : compiler T8A et qualifier Windows (Portable/MSI/NSIS, quatre modes de notifications, relance/mises à jour, données/jaquettes). P1 : corriger les défauts constatés et mesurer WebView2, converger RC, pas de nouveau chantier métier. Pas de publication ni activation automatique silencieuse.

## 1.0.8 T7Z — Final polish, Backlog & animation visibility (06/12/2026)

Base T7Y vérifiée SHA-256 (`67d298ef5036e683ad455eb81f346e9e0f217161889f6b40f0330a1bd55c7b39`). APP_VERSION=1.0.8, APP_BUILD=T7Z, PROJECT_ID=gamedraw. Reprendre `docs/TRANSITION-1.0.8-T7Z.md`. Aucun nouveau chantier métier. Backlog : barre de filtres satinée sans flou, médaillon vectoriel, compteur des jeux correspondant aux filtres (toute la sélection, pas seulement la page), commandes de note mieux dimensionnées, états aria-pressed et labels FR/EN, mouvement réduit et contraste forcé. Filtres, pagination 60, cadrage des jaquettes et reflet fini existants conservés. Une date historique non valide ne bloque plus le rendu : utilisation du formateur déjà utilisé dans les statistiques, libellé bilingue, aucune correction silencieuse des données.

La pulsation historique de la pastille « En cours » reste configurable et conserve son cycle de 1,4 s. Nouvelle action `visiblePulse` : un IntersectionObserver par grille, un MutationObserver limité aux mutations structurelles de la grille, aucun timer ni écouteur de scroll. Les halos hors écran restent cachés et leur animation CSS en pause ; seuls les badges intersectant la zone visible sont autorisés à pulser lorsque la préférence est activée. Arrêt au masquage du document, au mouvement réduit et au contraste forcé ; reprise selon la visibilité, nettoyage des observateurs et attributs à la destruction. En l’absence d’IntersectionObserver, repli sur pastilles statiques. Les animations en pause peuvent rester allouées par le moteur : aucune mesure de mémoire ou de CPU/GPU n'est déduite des comptes d'animations. Sur fixture Chromium de 60 cartes avec 30 pulsations configurées, 4 animaient initialement et 2 après défilement, aucune pendant masquage simulé. Les 24 thèmes, 20 animations, 42 effets, 7 chronos, 143 succès, miroir 1400 ms et six préférences indépendantes de notification restent conservés. Aucun changement de Rust, dépendances, schéma ou AppData.

327/327 contrôles Node cumulés (5 nouveaux), CLI 7/7, audit DEV-HUB PASS, TypeScript strict ciblé visible-pulse.ts PASS. Chromium isolé : 192 combinaisons (24 thèmes × 4 largeurs × 2 langues), défilement réel, remplacement de grille, arrêt/reprise, mouvement réduit, contraste forcé et nettoyage. Test historique T4A PASS (21 contrôles internes). Captures issues des véritables CSS et action TypeScript compilée, HTML, icônes et jaquettes synthétiques, pas du runtime Svelte compilé. npm ci offline ENOTCACHED zimmerframe ; Cargo indisponible. T2B PASS (10 recettes de préparation sur fixtures). T2C1 PASS (10 contrôles sur fixtures signées, sans compilation). T7J dernière version confirmée fonctionnelle. Aucune compilation Svelte/Rust complète ni réception réelle des notifications Windows ici. P0 : compiler T7Z, qualifier notifications Portable/MSI/NSIS dans les 4 modes, mises à jour/relance, migrations et jaquettes. P1 : corriger défauts constatés, profiler WebView2 et converger RC, pas de nouveau chantier métier. Pas de publication ni activation automatique silencieuse.

## 1.0.8 T7Y — Game Details & Form Refinement (06/12/2026)

Base T7X vérifiée SHA-256. APP_VERSION=1.0.8, APP_BUILD=T7Y, PROJECT_ID=gamedraw. Reprendre `docs/TRANSITION-1.0.8-T7Y.md`. Fiche : médaillon vectoriel, barre satinée avec état consultation/édition, commandes agrandies, champs et focus harmonisés, liste des défis et anneau SVG de progression. Animation WAAPI existante de 420 ms sur passage à 100 % (arrêt au masquage, contraste forcé, mouvement réduit et destruction). Suppression du flou du backdrop de fiche ; ratio naturel et fond de jaquette détaillée conservés. Champ URL et bouton partagent la largeur sans réservation 100 % du bouton. Labels bilingues des champs et défis, états aria-pressed, contraste forcé. Temps manuel : zéro, valeur décimale finie non négative ou null, rejet des valeurs invalides (y compris badInput), pas d'arrondi ; pas de migration des anciennes valeurs.

Persistance : callbacks de fiche explicitement ciblés (gameId + platformId), attente des quatre sauvegardes de jaquette conservée, propagation des rejets du parent avec journalisation ; écritures optimistes historiques et file native inchangées. Deux trackers indépendants jeu/préférences, état de la dernière demande, rejet obsolète ignoré, retour d'erreur visible et réessai explicite sur données courantes (patch vide pour jeu, config courante pour préférences), jamais de rejeu d'un ancien instantané. Le statut est celui des demandes de la fiche en cours, pas une preuve globale de durabilité ; fermeture conserve la garde composite et la file de fermeture de l'application. Escape utilise le cancel natif du dialogue, pas de raccourci fenêtre concurrent ; confirmation imbriquée testée dans Chromium, menu de jaquette et atelier gardés. Aucun changement de règles de suppression, de schéma, de Rust, de dépendances, de jaquettes ou de fichiers utilisateur. 24 thèmes, 20 animations, 42 effets, 7 chronos, 143 succès, miroir 1400 ms, pagination 60 et six réglages de notifications conservés.

322/322 tests Node cumulés (5 nouveaux), CLI 7/7, audit DEV-HUB PASS ; assertion T2C5 adaptée pour vérifier le chemin d'attente et la cible explicite via tracker, pas de test retiré. Chromium isolé : 384 combinaisons (24 thèmes × 4 tailles × 2 langues × 2 modes), Escape natif imbriqué, WAAPI 420 ms et arrêt au mouvement réduit, recette STAB-C4 5 ratios à 2 tailles, haut et bas intacts. TypeScript strict ciblé game-detail.ts/settings-save.ts et syntaxe scripts extraits PASS. Captures issues des véritables CSS et SVG avec HTML, icônes et jaquette synthétiques ; pas du runtime Svelte compilé. npm ci offline ENOTCACHED zimmerframe ; Cargo indisponible. Pas de compilation Svelte/Rust ni toast Windows réel, T2B/T2C non rejouées durant cette phase. T7J dernière version confirmée fonctionnelle. P0 : compiler T7Y, qualifier les notifications Portable/MSI/NSIS dans les 4 modes, mises à jour et relance, migrations et jaquettes. P1 : corriger les défauts constatés, mesurer WebView2, converger RC, pas de nouveau chantier métier. Pas de publication ni activation automatique silencieuse.

## 1.0.8 T7X — Crystal Header & Navigation Premium (06/12/2026)

Base T7W vérifiée SHA-256. APP_VERSION=1.0.8, APP_BUILD=T7X, PROJECT_ID=gamedraw. Reprendre `docs/TRANSITION-1.0.8-T7X.md`. Header : dégradé satiné local, relief statique, médaillon de marque avec facettes SVG, six pictogrammes de navigation décoratifs et libellés existants, rail de 3 px, contour actif et focus. Pas de nouveau mode ni de nouveau thème. Le sélecteur de thème utilise sa largeur intrinsèque plafonnée à 190 px plutôt qu'une réservation fixe, ce qui évite de tronquer inutilement les derniers onglets sur les grandes fenêtres. Sur fenêtre étroite, défilement horizontal de la navigation conservé et contrôles natifs accessibles. Le redimensionnement préserve l'onglet ayant le focus clavier si la sélection n'a pas changé ; une sélection effective reste prioritaire. Commandes de fenêtre et libellés accessibles désormais FR/EN, garde fermeture, maximisation coalescée, permissions, zones Tauri drag et comportement natif conservés. Le reflet historique de 720 ms est renforcé visuellement et ne se déclenche pas au toucher ; focus-visible uniquement au clavier, annulation lors du passage en contraste forcé/mouvement réduit, document masqué et destruction, nettoyage du callback de fin, pas de polling. Contraste forcé : sélection par Highlight/HighlightText, décorations masquées ; aucun changement des palettes ni du contraste de l'accent. Pas d'animation permanente ajoutée, pas de mesure CPU/GPU/RAM. Les 24 thèmes, 20 animations, 42 effets, 7 chronos, 143 succès, miroir 1400 ms, pagination 60 et six réglages de notifications restent inchangés. Aucun changement de Rust, dépendances, jaquettes, données ou schéma. Les quatre modes de notifications indépendants sont conservés sans repli forcé.

317/317 contrôles Node cumulés (4 nouveaux : reflet fini/toucher, annulation, nettoyage/callback obsolète, garde source traduction et fermeture), CLI 7/7, audit DEV-HUB PASS. Chromium isolé : 192 combinaisons (24 thèmes × 4 tailles × 2 langues), contrôle supplémentaire de visibilité complète des onglets à 1000/1440 px, clavier au redimensionnement, rail centré et activation, WAAPI 720 ms, toucher, contraste forcé, mouvement réduit et destruction ; anciennes recettes header et rail PASS, T2C6 7/7 contrôles source. TypeScript strict ciblé ui-motion.ts PASS. Captures issues de CSS réels, SVG de marque, action compilée TypeScript, icônes et HTML synthétiques, sans runtime Svelte compilé. npm ci offline ENOTCACHED zimmerframe ; Rust/Cargo absents. Aucune compilation Svelte/Rust complète ni réception réelle des notifications Windows ici ; T2B/T2C non rejouées durant cette phase. T7J dernière version confirmée fonctionnelle. P0 : compiler T7X, qualifier réception Windows Portable/MSI/NSIS dans les 4 modes, mises à jour/relance, migrations et jaquettes. P1 : corriger les défauts constatés, mesurer WebView2 et converger RC, pas de nouveau chantier métier. Pas de publication ni activation automatique silencieuse.

## 1.0.8 T7W — Statistics & Achievements Premium (06/12/2026)

Base T7V vérifiée SHA-256. APP_VERSION=1.0.8, APP_BUILD=T7W, PROJECT_ID=gamedraw. Reprendre `docs/TRANSITION-1.0.8-T7W.md`. Les statistiques conservent les indicateurs de notation, cycle, tirages et objectifs même lorsque la bibliothèque active est vide ; activité globale 182 jours et frise toutes plateformes restent visibles. Les objectifs de session cumulés restent approximatifs. Pourcentages visibles et barres accessibles, nouvelle présentation satinée. Le choix de plateforme expose l'attente et les erreurs courantes, sans modifier la protection asynchrone du parent. Les dates invalides affichent un libellé bilingue au lieu de faire échouer Intl.DateTimeFormat.

Succès : 143 définitions inchangées. Progression SVG globale et par catégorie fondée sur les identifiants connus uniques (masqués inclus), cartes avec médaillons SVG et statut verrouillé explicite, deux vrais boutons distincts pour ouvrir et masquer. Fiche native dialog showModal, Escape, clic extérieur, restitution du focus. Anneau WAAPI 420 ms pour la fiche débloquée, reflet délégué 360 ms (un seul sur toute la galerie), arrêt au masquage et au mouvement réduit via le moteur existant. Entrée groupée 180 ms, suppression des entrées individuelles. Les erreurs de sauvegarde de masquage sont traitées et peuvent être réessayées avec la configuration courante ; réponses obsolètes ignorées, pas de réécriture automatique. Pas de modification des règles de calcul ou de déblocage, des dates persistées, des formats de données, des jaquettes, du moteur Rust ou des dépendances. Quatre modes et six réglages de notifications indépendants préservés, pas de repli forcé. 24 thèmes, 20 animations, 42 effets, 7 chronos, miroir 1400 ms et pagination 60 inchangés.

313/313 contrôles Node cumulés (5 nouveaux : progression, date, sélection, persistance du masquage et garde source), 7/7 CLI, audit DEV-HUB PASS. Chromium isolé : 192 combinaisons (24 thèmes × 4 tailles × 2 vues), focus natif/Escape/clic extérieur, reflet unique 360 ms, arrêt et mouvement réduit ; recette T7F historique 96 combinaisons et contrastes PASS. TypeScript strict ciblé stats-presentation.ts et syntaxe du script Svelte extrait PASS. npm ci offline ENOTCACHED zimmerframe ; Rust/Cargo absents ; pas de compilation Svelte/Rust ni toast Windows réel, T2B/T2C non rejouées durant cette phase. Le gain CPU/GPU n'a pas été mesuré. T7J dernière version confirmée fonctionnelle. P0 : compiler T7W, qualifier réception Windows Portable/MSI/NSIS, mises à jour/relance, migrations et jaquettes. P1 : corriger les défauts constatés, mesurer WebView2 et converger RC, pas de nouveau chantier métier. Pas de publication ni activation automatique silencieuse.

## 1.0.8 T7V — Draw Studio Premium et fiabilité de la sélection (05/12/2026)

Base T7U SHA-256 vérifiée. APP_VERSION=1.0.8, APP_BUILD=T7V, PROJECT_ID=gamedraw. Reprendre `docs/TRANSITION-1.0.8-T7V.md`. Écran de tirage : en-tête de plateforme avec pictogramme, puces de sélection et focus, compteur de pool aligné avec son libellé, scène satinée et emblème SVG d'attente statique. Anneau vectoriel de confirmation animé par WAAPI 420 ms, uniquement lorsque justTire devient vrai après commit natif et tick, sans fill persistant, arrêt au masquage, aux couleurs forcées, au mouvement réduit, au reset et à la destruction. Pas de nouvelle animation permanente. Les 42 effets, 20 animations, 7 chronos, 24 thèmes et miroir 1400 ms restent inchangés. Aucun zoom de jaquette, cadre et ambiance photographique résultat conservés ; bouton Ouvrir la fiche disponible même lorsque la jaquette est masquée ou absente. Deux surfaces satinées (rail et scène) n'utilisent plus le flou d'arrière-plan ; gain CPU/GPU non mesuré.

Éligibilité du tirage commune au bouton, au raccourci Espace, à l'action contextuelle et à l'entrée du moteur : sélection, chargement de plateforme, opération en cours, roulette russe, bibliothèque vide et filtre excluant tous les jeux. Le filtre vide bloque le lancement et affiche un lien vers les filtres. La transaction continue de recalculer et contrôler le pool réel. La sélection depuis le rail bloque temporairement le tirage pendant la dernière lecture et affiche un avertissement uniquement pour une erreur courante. Une réponse obsolète ne remplace ni la plateforme ni l'état de chargement récent. Navigation : abandon de l'état de chargement du rail, sans modifier la logique de recherche T7N. Les gardes natives du commit, les sons et les règles de session sont inchangés. Notifications : quatre modes et six réglages indépendants préservés, pas de repli forcé vers l'interne. Aucun changement de Rust, dépendances, schéma, données ou fichiers de jaquettes. Pagination 60 conservée. Pas de nouvelle fonctionnalité métier.

308/308 tests Node cumulés (7 nouveaux : états d'éligibilité, courses asynchrones, erreurs, invalidation de navigation, cycle de vie SVG et garde source), 7/7 CLI, audit DEV-HUB PASS. Chromium isolé : 384 combinaisons (24 thèmes × 4 tailles × 4 états : attente, résultat avec jaquette, résultat sans jaquette, filtres vides), WAAPI réelle 420 ms et arrêt vérifiés, mouvement réduit et couleurs forcées. T5C historique : 9 contrôles Node, 42 recettes d'effets réels + 7 contrôles visuels/cycle de vie Chromium PASS. Captures issues des véritables CSS/palettes et SVG avec HTML, icônes Lucide représentatives et jaquette synthétiques, pas du runtime Svelte compilé. TypeScript strict ciblé draw-availability.ts et syntaxe du script App extrait PASS. npm ci offline ENOTCACHED zimmerframe ; Rust/Cargo absents ; pas de compilation Svelte/Rust ni toast Windows réel, T2B/T2C non rejouées durant cette phase. T7J dernière version confirmée fonctionnelle. P0 : compiler T7V, qualifier notification réelle Windows Portable/MSI/NSIS, reprise de mise à jour et intégrité des données. P1 : corriger les défauts constatés et mesurer ressources WebView2, pas de nouveau chantier métier avant RC. Pas de publication ni activation automatique silencieuse.

## 1.0.8 T7U — Options Premium et suivi des sauvegardes (05/12/2026)

Base T7T SHA-256 vérifiée. APP_VERSION=1.0.8, APP_BUILD=T7U, PROJECT_ID=gamedraw. Reprendre `docs/TRANSITION-1.0.8-T7U.md`. Les huit catégories historiques sont conservées et partagent maintenant une seule définition FR/EN pour navigation, icône et description. Navigation satinée, cadres d’icônes, chevron SVG, sélection accessible aria-current, boutons de 42 px minimum, disposition sur deux colonnes sous 600 px. En-tête spécifique avec motif SVG et transition WAAPI finie limitée à l’en-tête (200 ms glissement, 170 ms fondu, aucune si désactivé), pas de recréation du contenu ni transition sur les formulaires. Reflet délégué 340 ms, une animation maximum, annulation au changement de carte, masquage, contraste forcé, mouvement réduit et destruction. Aucun timer/polling permanent.

Suivi des demandes de sauvegarde des Options : état local, en cours, confirmé ou non confirmé. Les contrôles ordinaires interceptent les rejets ; les studios Thème et Notifications conservent leur retour d’erreur et le synchronisent après succès. Une réponse plus ancienne ne modifie pas l’état de la dernière demande ; destruction ignore les réponses tardives. Les échecs déjà connus de la file config sont relus à l’ouverture. Réenregistrement explicite de la configuration courante, jamais d'un ancien instantané. Le suivi porte sur les appels issus des Options, pas sur une mesure continue de l'ensemble des écritures de GameDraw. Le callback de persistance historique et les gardes de la file restent inchangés. Aucun réessai silencieux, aucun changement des formats de données, préférences, dépendances ou Rust. Les quatre modes rapides et six préférences de notification restent indépendants, pas de repli forcé vers l'interne. 24 thèmes, 20 animations, 42 effets, 7 chronos, miroir 1400 ms, pagination 60 et jaquettes conservés.

301/301 tests Node cumulés (6 nouveaux : suivi de sauvegarde, rejets, ordre de réponses, destruction, réenregistrement, mouvement et gardes source), 7/7 CLI, audit DEV-HUB PASS. Chromium isolé : 192 combinaisons (24 thèmes × 4 tailles × 2 langues) pour la navigation/en-tête et le bandeau d'échec, 16 sélections de catégorie dans le harnais, effet 340 ms fini, focus clavier, mouvement réduit et contraste forcé. Recette historique Options : 96 combinaisons, 24 dialogues courts et contrôle de contraste PASS. Captures issues des véritables CSS/palettes, avec pictogrammes et données synthétiques, pas du runtime Svelte compilé. TypeScript strict ciblé settings-save.ts et syntaxe des trois scripts Svelte extraits PASS. npm ci offline ENOTCACHED zimmerframe ; Rust/Cargo absents ; pas de compilation Svelte/Rust ni toast Windows réel, T2B/T2C non rejouées durant cette phase. T7J dernière version confirmée fonctionnelle. P0 : compiler T7U, qualifier notification réelle Windows Portable/MSI/NSIS, reprise de mise à jour et intégrité des données. P1 : corriger les défauts constatés et mesurer ressources WebView2, pas de nouveau chantier métier avant RC. Pas de publication ni activation automatique silencieuse.

## 1.0.8 T7T — Dialogues premium, menus et diagnostic Windows (05/12/2026)

Base T7S SHA-256 vérifiée. APP_VERSION=1.0.8, APP_BUILD=T7T, PROJECT_ID=gamedraw. Reprendre `docs/TRANSITION-1.0.8-T7T.md`. Confirmation native top-layer : titre et description accessibles, focus initial Annuler, garde de validation unique (clic/clavier/Escape), anneau SVG de 360 ms fini, surface satinée, boutons de 40 px minimum, empilement en dessous de 340 px. Menu contextuel : entrée fly 150 ms conservée, pas de sortie animée laissant les actions cliquables, garde d'activation unique par liste, restauration du focus avant l'action, cadres d'icônes et chevron SVG de secours, contraste élevé, hauteur dynamique et textes longs. Diagnostic Windows : révision de lecture après actualisation de l'identité même inchangée, nouvelle lecture au focus si identité disponible et aucune lecture en cours ; génération de diagnostic T7S conservée. Aucun changement de WinRT, Rust, dépendances, consentement, données ni schéma. Les six préférences indépendantes et les quatre modes rapides restent inchangés ; aucun repli forcé vers l'interne. 24 thèmes, 20 animations, 42 effets, 7 chronos, miroir 1400 ms, pagination 60 et jaquettes conservés.

295/295 contrôles Node cumulés (5 nouveaux : validation unique, menu, révision, focus et garde source), 7/7 CLI, audit DEV-HUB PASS. Chromium isolé : 192 combinaisons (24 thèmes × 4 tailles × 2 surfaces), anneau fini, focus initial Annuler, Escape natif, mouvement réduit, contraste élevé du menu, recette historique confirmation et deux tailles de menu PASS. Captures CSS/palettes réelles avec HTML synthétique, pas du runtime Svelte compilé. Syntaxe TypeScript des quatre scripts modifiés validée. npm ci offline ENOTCACHED zimmerframe ; Rust/Cargo absents ; pas de compilation Svelte/Rust ni toast Windows réel, T2B/T2C non rejouées dans cette phase. T7J dernière version confirmée fonctionnelle. P0 : compiler T7T, qualifier notification réelle sous Windows Portable/MSI/NSIS, reprise de mise à jour et intégrité des données. P1 : corriger les défauts constatés et mesurer ressources WebView2, pas de nouveau chantier métier avant RC. Pas de publication ni activation automatique silencieuse.

## 1.0.8 T7S — Notification Studio, SVG et diagnostic Windows (05/12/2026)

Base T7R SHA-256 vérifiée. APP_VERSION=1.0.8, APP_BUILD=T7S, PROJECT_ID=gamedraw. Reprendre `docs/TRANSITION-1.0.8-T7S.md`. Les quatre modes rapides et les six préférences indépendantes existantes restent inchangés : GameDraw, Windows, les deux, silencieux, ou personnalisation par événement. Routage SVG dérivé des préférences existantes (pas de nouvelle persistance ni de confirmation de livraison). Reflet de bordure délégué de 380 ms sur les modes rapides, au survol et au focus clavier, une animation active, arrêt au masquage, aux couleurs forcées, au mouvement réduit et à la destruction. Pas de boucle permanente. Panneau de diagnostic Windows intégré : identité et autorisation système distinctes, lecture de ToastNotifier.Setting pour l'AUMID exact, via la famille windows 0.61 déjà utilisée indirectement par Tauri ; lecture WinRT sur worker avec initialisation/désinitialisation équilibrées. Blocage système confirmé respecté avant envoi ; diagnostic indisponible ne constitue pas un blocage et le moteur d'envoi précédent reste utilisable. Accès aux paramètres par URI Windows fixe, sans écriture de stratégie ni changement des préférences de notification. Une réponse de diagnostic périmée ne peut pas écraser le statut courant. Aucun repli automatique vers un toast interne. FR/EN conservés. L'identité portable reste opt-in, sans droits administrateur. Les 24 thèmes, 20 animations de tirage, 42 effets de révélation, 7 styles de chrono, miroir 1400 ms, pagination 60, données et jaquettes restent préservés.

290/290 contrôles Node cumulés, dont 7 nouveaux T7S (diagnostic asynchrone simulé, contrôles de source et cycle de vie WAAPI). Audit DEV-HUB PASS. Chromium : 96 combinaisons (24 palettes × 4 tailles), contraste des textes des contrôles testés, reflet fini de 380 ms, clavier et réduction des mouvements. Captures issues des véritables CSS et palettes, données et HTML synthétiques, pas du runtime Svelte compilé. Syntaxe TypeScript des scripts modifiés validée. npm ci offline bloqué ENOTCACHED zimmerframe ; Rust, Cargo et PowerShell absents. Aucune compilation ou émission de toast Windows ici ; vérifier impérativement WinRT, le vrai nom de l'émetteur, l'identité portable, l'apparition dans le centre, les modes et la reprise de mise à jour sur Windows. T7J dernière version confirmée fonctionnelle par l'utilisateur. Ne pas publier ni activer l'installation automatique. P0 : compiler T7S, qualifier Portable/MSI/NSIS et notifications/mises à jour ; P1 : corriger défauts observés et mesurer ressources WebView2. Ne pas multiplier les fonctionnalités avant RC.

## 1.0.8 T7R — Cartes de jeux et jaquettes satinées (04/12/2026)

Base T7Q vérifiée SHA-256 ; APP_VERSION=1.0.8, APP_BUILD=T7R, PROJECT_ID=gamedraw. Reprendre `docs/TRANSITION-1.0.8-T7R.md`. Bibliothèque et Backlog : cartes satinées harmonisées, titres sur deux lignes et titre intégral au survol, contrastes dérivés des palettes, libellé de statut dans le Backlog, état de sélection aria-pressed en mode sélection. Reflet de bordure de 420 ms, hors jaquette, via le moteur WAAPI délégué partagé avec Theme Studio ; un reflet par grille, annulation au changement de carte, masquage, mouvement réduit, couleurs forcées et destruction. Survol tactile/contrôles désactivés ignorés. Pas de nouvelle animation permanente ; la pulsation de statut configurée reste intacte. Jaquettes : fond satiné thématique sur les cartes au lieu d'une seconde image floutée ; ambiance photographique conservée pour détail/résultat. Original centré object-fit:contain, aucun zoom/crop, ratio naturel de la fiche préservé, placeholder satiné accessible. Pas de modification des fichiers de jaquette ni de la logique de secours natif. Fiche : relief statique et transition de bordure au lieu d'ombre animée. Aucun changement de Rust, dépendances, schéma, AppData, 24 thèmes, 20 animations, 42 effets, 7 styles chrono, miroir 1400 ms, pagination 60 ou six préférences de notification. Aucun nouveau chantier métier.

283/283 contrôles Node cumulés (6 nouveaux : 3 cycle de vie simulés, 2 source, 1 contraste calculé), 96 combinaisons Chromium (24 thèmes × 4 largeurs, deux grilles), 4 groupes complémentaires (reflet fini, clavier/mouvement réduit, couleurs forcées, nombre d'images). Tests de cadrage 5 ratios × 4 coins sur deux tailles, et fiche 5 ratios sur deux tailles. Pagination 20/100/500 jeux ; page de 60 jaquettes synthétiques = 60 éléments img et 0 copie ambiante, contre 120 éléments avant pour les cartes avec jaquette. Cela ne mesure pas la RAM/CPU/GPU ni le nombre de décodages réels. T4A 20/20 (garde historique mise à jour pour conserver l'ambiance détail/résultat), CLI 7/7, T2B/T2C 20/20 simulés, T6W et T7P visuels PASS. Audit DEV-HUB PASS. Scripts Svelte TypeScript : syntaxe extraite PASS, pas de compilation Svelte. npm ci offline ENOTCACHED zimmerframe ; Rust/Cargo/PowerShell absents. T7J dernière version confirmée fonctionnelle. P0 : compiler T7R et qualifier notifications natives, mises à jour/relance et conservation des données pour Portable/MSI/NSIS. P1 : corriger défauts constatés et mesurer ressources WebView2 ; RC uniquement après preuves. Pas de publication ni activation automatique silencieuse.

## 1.0.8 T7Q — Chronomètres et Animation Studio Premium (04/12/2026)

Base T7P vérifiée SHA-256 ; APP_VERSION=1.0.8, APP_BUILD=T7Q, PROJECT_ID=gamedraw. Reprendre `docs/TRANSITION-1.0.8-T7Q.md`. Chronomètre : badge satiné, chiffres tabulaires, libellé bilingue Fin proche, jauges et pictogrammes bombe/sablier SVG ; sept styles historiques conservés. Une seule définition CSS par piste, transition de remplissage 350 ms, suppression des pulsations infinies et de l'animation d'ombre. Urgence : deux impulsions de 600 ms, puis indicateur statique ; rayures : trois cycles de 700 ms puis motif fixe. Explosion symbolique finie. Le dernier segment reste partiellement allumé jusqu'à zéro ; fonctions pures `remainingPercent` et `segmentPercent` bornent les valeurs de présentation. Aucun changement de date de fin, seuils, horloge, notifications ou logique du tirage. Pool restant : piste satinée et valeur accessible. Options : scène d'aperçu enrichie avec en-tête, état prêt/en cours et message d'attente ; sélecteurs chrono aria-pressed ; moteur d'aperçu et canvas conservés. Réduction des mouvements et couleurs forcées prises en compte. Les 24 palettes, six préférences notifications, 20 animations, 42 effets, 1400 ms miroir et pagination 60 restent inchangés. Aucun changement de Rust, dépendances, schéma ou AppData. Pas de nouvelle fonctionnalité métier.

277/277 contrôles Node cumulés (5 nouveaux : 3 comportementaux, 2 source), 96 combinaisons Chromium (24 thèmes × 4 largeurs), 3 groupes supplémentaires (arrêt des effets finis, mouvement réduit, couleurs forcées), T4A 20/20, CLI 7/7, T2B/T2C 20/20 sur fixtures. Audit DEV-HUB PASS. TypeScript strict ciblé session.ts, syntaxe scripts extraits App et Options, pas de compilation Svelte. npm ci offline ENOTCACHED zimmerframe ; Rust/Cargo/PowerShell absents. T7J dernière version confirmée fonctionnelle. P0 : compiler T7Q et qualifier notifications Windows pour les trois éditions, mises à jour/relance, migrations et conservation des jaquettes. P1 : corriger défauts constatés et mesurer ressources WebView2 ; RC uniquement après preuves. Pas de publication ni activation automatique silencieuse.

## 1.0.8 T7P — Theme Studio Premium et effets lumineux (04/12/2026)

Base T7O vérifiée SHA-256 ; APP_VERSION=1.0.8, APP_BUILD=T7P, PROJECT_ID=gamedraw. Reprendre `docs/TRANSITION-1.0.8-T7P.md`. Theme Studio : 24 aperçus enrichis, mini-interface (SVG dé, barre de fenêtre, surfaces satinées), quatre échantillons des couleurs réelles (fond, carte, champ, accent), bordure de sélection et focus. Reflet WAAPI délégué sur la grille (460 ms, un maximum), déclenché au survol ou au focus ; annulation au changement de carte, document masqué, mouvement réduit, couleurs forcées et destruction. Aucun timer/polling permanent. Le sélecteur d'en-tête intercepte une erreur de sauvegarde et avertit seulement si le thème demandé est encore actif ; pas de rollback de configuration asynchrone. Les 24 palettes, six préférences notifications, 20 animations, 42 effets, 1400 ms miroir et pagination 60 restent inchangés. Aucun changement de Rust, dépendances, schéma ou AppData. Pas de nouvelle fonctionnalité métier.

272/272 contrôles Node cumulés (5 nouveaux : 4 comportementaux simulés et 1 garde source), 96 combinaisons Chromium (24 thèmes × 4 largeurs), cinq scénarios de cycle de vie WAAPI, recette T5B 8 contrôles et 14 Chromium, theme sweep PASS après correction du harnais qui doit retirer tous les exports, CLI 7/7, T2B 10/10 sur fixtures ; T2C interrompu au timeout, aucun verdict. Audit DEV-HUB PASS. Syntaxe TS extraite, pas de compilation Svelte. npm ci offline ENOTCACHED zimmerframe ; Rust/Cargo/PowerShell absents. T7J dernière version confirmée fonctionnelle. P0 : compiler T7P et qualifier les notifications Windows sur les trois éditions, mises à jour/relance, migrations et conservation des jaquettes. P1 : corriger défauts constatés et mesurer ressources WebView2 ; RC uniquement après preuves. Pas de publication ni activation automatique silencieuse.

## 1.0.8 T7O — Motion transversal et contrôles premium (04/12/2026)

Base T7N vérifiée par SHA-256. APP_VERSION=1.0.8, APP_BUILD=T7O, PROJECT_ID=gamedraw. Remplacer les transitions d'entrée Svelte des vues par une action WAAPI finie : fondu 170 ms sans translation, glissement directionnel ±10 px / 200 ms, aucune transition si désactivée. Opacité initiale .78 (au lieu d'un fondu depuis zéro) pour réduire le flash. Arrêt sur pointerdown/focusin, document masqué, réduction du mouvement à chaud ou destruction ; aucun fill persistant ni polling. Les transitions locales de récap et filtres restent inchangées. Le moteur de fenêtre sérialise les lectures `isMaximized`, fusionne les rafales, ignore les réponses obsolètes et bloque les doubles demandes de maximisation pendant l'IPC. Le garde de fermeture reste en place. Contrôles communs : switches satinés avec couleurs dérivées lisibles, focus visible cohérent, reflet glossy au focus clavier, commandes fenêtre aux contrastes améliorés. Les 24 palettes, six préférences notifications, 20 animations de tirage, 42 effets, 1400 ms miroir et pagination 60 restent inchangés. Aucun changement de Rust, dépendances, schéma ou AppData. Pas de nouvelle fonctionnalité.

267/267 tests cumulés Node (6 nouveaux : 3 lecteur fenêtre, 2 cycle animation simulé, 1 garde source), 96 combinaisons Chromium de layout, 24 vérifications des palettes sur les couleurs dérivées (seuil non-textuel 3:1 avec tolérance d'arrondi .01), 6 scénarios Chromium cycle de vie/interaction et reflet clavier ; recettes anciennes Motion 5/5, menus 14/14, header 8/8, thème PASS, T2C5 8/8 (min contraste calculé glossy 4.60:1), CLI 7/7, T2B/T2C 10/10 chacun sur fixtures, audit statique PASS. TypeScript strict ciblé sur les deux modules, syntaxe TS extraite uniquement pour Svelte. npm ci offline ENOTCACHED zimmerframe ; Rust/Cargo/PowerShell absents. Aucune compilation complète Windows ni profilage WebView2 ici. T7J demeure la dernière version confirmée fonctionnelle. Priorités P0 : compiler T7O et qualifier notifications Windows (Portable/MSI/NSIS), mises à jour/relance, migrations et conservation des jaquettes. P1 : corriger les défauts constatés et mesurer ressources ; RC après preuves. Pas de publication ni activation automatique silencieuse.

## 1.0.8 T7N — Recherche globale, Motion et fiabilité (04/12/2026)

Repartir du ZIP T7N vérifié, APP_VERSION=1.0.8, APP_BUILD=T7N, PROJECT_ID=gamedraw ; lire `docs/TRANSITION-1.0.8-T7N.md`. La recherche globale adopte les surfaces satinées du studio, un en-tête, une barre avec focus visible et effacement, un compteur, des cartes compactes avec titres/plateformes longs et jaquettes non recadrées. Animation WAAPI groupée existante (200 ms), survol 150 ms, sans flou par résultat ni boucle permanente hors indicateur de recherche en cours. Pagination 60 et recherche différée 250 ms conservées. Navigation : la sélection sur la plateforme actuelle invalide aussi les lectures précédentes ; changement de vue invalide les lectures en attente et échec courant produit un avertissement, échec obsolète ignoré. Notifications T7K–T7M, six réglages, modes, données et dépendances inchangés.

261/261 contrôles cumulés Node (6 nouveaux, dont 5 sur fonctions App extraites et 1 garde source), 20/20 T4A, 7/7 CLI, T2B/T2C 10/10 chacun sur fixtures, audit DEV-HUB PASS. Chromium : 96 combinaisons 24 thèmes × 4 tailles, contrastes ciblés ≥4,49:1, focus et mouvement réduit, absence de flou. T7M échoue sur trois cas comportementaux et la garde source T7N. TypeScript syntaxe seule ; npm offline ENOTCACHED zimmerframe ; Rust/Cargo/PowerShell absents. Aucune compilation Svelte/Rust ou mesure WebView2 ici. T7J reste la dernière base confirmée fonctionnelle par l'utilisateur. Priorité P0 : compiler T7N et qualifier notifications Windows (trois éditions), mises à jour/relance, migrations/jaquettes. P1 : corriger défauts graphiques constatés et mesurer ressources. Pas de publication ni installation automatique silencieuse. Aucun nouveau chantier hors demande.

## 1.0.8 T7M — Notification Studio, polish et fiabilité (04/12/2026)

Repartir du ZIP T7M vérifié, APP_VERSION=1.0.8, APP_BUILD=T7M, PROJECT_ID=gamedraw ; lire `docs/TRANSITION-1.0.8-T7M.md`. Base T7L : six réglages indépendants et quatre modes rapides préservés. Toast : avertissement prioritaire sur les alertes facultatives, 10 s pour avertissement/6 s pour autres, pause au survol et focus, un timeout sans polling et annulation des callbacks obsolètes. Les alertes facultatives ne sont pas mises en file pendant un avertissement ; Windows reste indépendant. `onPause` facultatif pour toast d’import manuel. Options : compteurs de canaux dérivés (événements configurés), jauges segmentées et actualisation explicite de l’état Windows sans envoi ni changement du registre ; retry IPC et garde de durée de vie. Contraste, focus, effets satinés finis et mouvement réduit. Aucun changement du Rust, du schéma, des données ou des dépendances.

255/255 contrôles cumulés Node, 7 nouveaux, 64 combinaisons compteurs, 96 combinaisons Chromium et contraste ciblé sur 24 palettes, recette Toast PASS, 7/7 CLI, T2B/T2C 10/10 chacun sur fixtures, audit DEV-HUB PASS. Syntaxe TS et helper strict ciblé seulement ; npm offline ENOTCACHED zimmerframe, Cargo/Rust/PowerShell absents. T7J confirmée fonctionnelle, T7K–T7M non qualifiées Windows. Priorité : compilation T7M puis recette réelle notifications, relance portable/MSI/NSIS, migrations/jaquettes et performances WebView2 avant RC. Pas de publication ni activation automatique silencieuse.

## 1.0.8 T7L — Notification Studio Premium (04/12/2026)

Repartir du ZIP T7L vérifié, APP_VERSION=1.0.8, APP_BUILD=T7L, PROJECT_ID=gamedraw ; lire `docs/TRANSITION-1.0.8-T7L.md`. Demande utilisateur explicite : canaux intégrés/Windows indépendants, choix multiples et Options plus premium. Rubrique Options > Notifications : quatre modes rapides, mode personnalisé, six interrupteurs (session/succès/update × deux canaux), deux tests distincts. Préserver les anciens choix désactivés ; quatre champs de config facultatifs transportés par serde, héritage historique et migration sans bump du schéma global. Notifications facultatives uniquement ; pas de repli forcé, confirmations et consentements updater indépendants, effets/sons de session/succès liés au canal interne. Identité portable T7K inchangée. Succès notifiés après persistance dans les deux parcours. Graphisme satiné, animation finie et mouvement réduit ; 24 thèmes et acquis conservés. Aucun changement de dépendances.

248/248 contrôles Node cumulés, 64 combinaisons JSON, 96 combinaisons Chromium et contraste ciblé sur 24 thèmes, recette T7K PASS, 7/7 CLI Node, T2B 10/10 simulé, audit DEV-HUB PASS. T2C interrompu au timeout, pas de verdict complet. Syntaxe TS seulement ; npm offline ENOTCACHED zimmerframe, Cargo/Rust/PowerShell absents. T7J confirmée fonctionnelle par l’utilisateur, T7K/T7L non qualifiées Windows. Tester les deux canaux et persistance sur Portable/MSI/NSIS, y compris minimisé ; puis P0 relance/migration et P1 performances avant RC. Pas de publication ni installation automatique silencieuse. Le rollback de config vers T7K ne préserve pas les nouveaux champs ; sauvegarder la config avant downgrade.

## 1.0.8 T7K — Notifications Windows et polish (04/12/2026)

Base T7J confirmée fonctionnelle par l'utilisateur. Repartir du ZIP T7K vérifié, APP_VERSION=1.0.8, APP_BUILD=T7K, PROJECT_ID=gamedraw ; lire `docs/TRANSITION-1.0.8-T7K.md`. Envoi natif explicite avec résultat IPC, identité installée conservée et identité portable distincte opt-in/réversible HKCU, carte Options > Tirage > Notifications Windows, respect des consentements et repli intégré. Dépendance directe Rust Windows notify-rust, déjà transitive ; npm inchangé. Le portable reste à qualifier, aucun raccourci AUMID/activation COM créé. Polish des notifications : surfaces satinées, hiérarchie, effets finis, contraste et mouvement réduit ; acquis graphiques et données préservés.

239/239 contrôles cumulés, 7/7 CLI Node, T2B/T2C 10/10 chacun sur fixtures, audit DEV-HUB PASS, Chromium 96 combinaisons et recettes Toast/T6V PASS. Windows T7K et Rust non exécutés ; npm hors ligne ENOTCACHED zimmerframe. Priorité : importer, synchroniser, tester, compiler, qualifier les notifications sur MSI/NSIS/portable et les événements réels, puis les chantiers P0 restants et performances. Aucun nouveau chantier hors demande, aucune publication ni activation automatique silencieuse.

## 1.0.8 T7J — Séparation Vitest / node:test (03/12/2026)

`vitest.config.ts` conserve les exclusions par défaut de Vitest et exclut uniquement les deux suites `node:test`. `npm test` exécute `test:vitest` puis `test:node` avec propagation des échecs. DEV-AUTO conserve ses étapes et codes 41/42/45 : Vitest, Cargo, puis les deux suites Node. Deux nouveaux contrôles T7J vérifient le routage et la non-exclusion des autres suites, avec une API de config Vitest simulée. Les sept tests CLI passent réellement sous Node (six PASS + un SKIP attendu sous Windows). Aucun test désactivé.

232/232 tests cumulés T6A–T7J sous Linux Node 22.16.0, 7/7 tests CLI, audit DEV-HUB PASS, T2B/T2C 10/10 chacun (fixtures). Vitest réel non réexécuté ici : npm ci hors ligne échoue ENOTCACHED sur zimmerframe-1.1.4 ; les 216 PASS proviennent du rapport Windows T7I. Rust/Cargo/PowerShell absents ici ; pas de compilation Windows certifiée.

## 1.0.8 T7I — Correctif jonctions Windows / DEV-HUB (03/12/2026)

Résolution native commune sync/async des chemins (`realpath.native`), identité du dossier existant via stat bigint (dev/ino si disponibles, sinon chemin natif exact), destination reconstruite dans le parent physique de la source, refus des autres parents et des destinations occupées (y compris liens pendants). Tests T6K/T6O/T2B/T2C adaptés à ce contrat ; aucune désactivation d’audit. Le log DEV-AUTO affiche le vrai marqueur T7I.

230/230 contrôles cumulés avec TEMP normal et aliasé sous Linux Node 22.16.0 ; quatre nouveaux tests (dont simulation de divergence du résolveur historique et refus de lien pendant Linux), audit complet PASS, T2B et T2C 10/10 chacun sur locks synthétiques. Pas de compilation Windows ni test de jonction Windows exécuté ici.

## 1.0.8 T7H — Correctif synchronisation DEV-HUB, code 28 (03/12/2026)

- Corrige le faux négatif T6O avec TEMP aliasé et la préparation du candidat Tauri ; aucune désactivation d’audit. Aucune modification du moteur applicatif ou du visuel. Version publique inchangée.

## 1.0.8 T7G — Options, données et finition graphique (03/12/2026)

- Corrige les réponses obsolètes SteamGridDB, les confirmations de données après sortie de vue et les erreurs d’aperçu. Finition Options, navigation responsive, contrastes de danger et fenêtres compactes. Qualification Windows restante. Aucun ajout fonctionnel.

## 1.0.8 T7F — Statistiques, succès et protection de la release (03/12/2026)

- Corrige les calculs concurrents et les erreurs de sauvegarde des succès ; reprise explicite, finition des statistiques et contrôle des contrastes. Refuse les dossiers de qualification marqués dans le staging release. Qualification Windows restante. Aucun ajout fonctionnel.

## 1.0.8 T7E — Relance portable et qualification locale fiable (03/12/2026)

- Corrige le verdict de qualification locale (six livrables revérifiés) et protège aussi l’ancien portable pendant le relais. Qualification Windows restante. Aucun ajout fonctionnel.

## 1.0.8 T7D — Qualification locale (03/12/2026)

- Corrige la disparition des trois livrables de recette après compilation locale ; conservation explicite et vérifiée, refus CI, test du relais Windows renforcé. Aucun changement de fonctionnalité applicative. Qualification Windows restante.

## 1.0.8 T7C — Relance native du portable versionné (03/12/2026)

- Relance explicite du portable signé via le même EXE en mode relais, attente du processus, revalidation et retour à l’ancien EXE avant création du nouveau en cas d’échec. Sources non qualifiées sous Windows. Aucun ajout de périmètre.

## 1.0.8 T7B — Consentement et provenance portable (03/12/2026)

- Corrige les réponses obsolètes après révocation du consentement, le clic sur le canal actif et la vérification de provenance du portable préparé. Aucun ajout fonctionnel.

## 1.0.8 T7A — Cache signé cohérent et finition des mises à jour (03/12/2026)

- Cohérence des caches numérotés, validation des installateurs signés et correction des débordements de chemins. Gel fonctionnel.

## 1.0.8 T6Z — Tirage, résultat et stabilisation transactionnelle (03/12/2026)

- Stabilisation du commit de tirage, isolation des animations et finition des libellés longs. Gel fonctionnel.

## 1.0.8 T6Y — Navigation, finition et cohérence des mises à jour (03/12/2026)

- Correction du rail et du header responsive ; sélection automatique stricte et notification réutilisable. Aucun ajout fonctionnel.

## 1.0.8 T6X — Menus, confirmations et isolation du téléchargement (03/12/2026)

- Menus bornés aux zones visibles, focus et confirmations améliorés.
- Isolation des observateurs du téléchargement.
- Gel fonctionnel, qualification Windows restante.

## 1.0.8 T6W — Fiche, bibliothèque et Backlog : finition et sécurité des jaquettes (03/12/2026)

- Finition bibliothèque/Backlog/fiche, contraste des commandes actives et titres longs.
- Rejet des résultats de jaquette hors contexte et capture du fournisseur/cible.
- Gel fonctionnel ; qualification Windows ouverte.

## 1.0.8 T6V — Finition visuelle et stabilisation du téléchargement (03/12/2026)

- Finition notification et Options > Mises à jour, palette claire/sombre, pulse Backlog allégé.
- Sélection manuelle unique et revalidation après confirmation ; refus des effets tardifs de vue.
- Périmètre gelé ; qualification Windows ouverte.

## 1.0.8 T6U — Correctif de stabilisation (03/12/2026)

- Téléchargement sans écrasement et refus des doublons.
- Isolation des observateurs du transfert ; gel des nouvelles fonctionnalités.
- Qualification Windows toujours ouverte.

## 1.0.8 T6T — Recovery Center (03/12/2026)

- Centre de récupération graphique en lecture seule, analyse native exclusive et détails paginés.
- Aucune réparation automatique ; qualification Windows ouverte.

## 1.0.8 T6S — Cover Recovery Diagnostics & Safe Publication (03/12/2026)

- Diagnostic hors ligne des jaquettes manquantes, déplacées ou non référencées, sans nettoyage automatique.
- Publication des jaquettes unitaires sans écrasement, dossiers gérés contrôlés ; identité des preuves Windows T6S.
- Tests natifs et qualification Windows encore ouverts.

## 1.0.8 T6R — Native Library Import Commit & Recovery (03/12/2026)

- Fusion ZIP, publication des jaquettes et commit JSON sous verrou exclusif natif ; scellement après commit incertain ou IPC perdu.
- Pas de second enregistrement frontend ; qualification Windows encore ouverte.

## 1.0.8 T6Q — Library Import Safety (03/12/2026)

- Import ZIP : refus des sauvegardes échouées, validation des dossiers et publication des jaquettes sans écrasement ; sauvegarde JSON avant confirmation UI.
- Qualification native toujours ouverte.

## 1.0.8 T6P — Library Export Integrity & Migration Safety (03/12/2026)

- Export bibliothèque vérifié, sans écrasement, sous réservation exclusive ; erreur explicite sur jaquette inaccessible.
- Préservation des octets, nom horodaté, comparaison migration stricte et contrôle des IDs. Qualification native ouverte.

## 1.0.8 T6O — Installer Safety & Unified Windows Qualification (03/12/2026)

- Correction du conflit de nom Svelte dans Options ; scellement MSI/NSIS avant transmission et dispatch.
- Qualification locale des deux builds en une commande, inventaires renforcés et récupération après erreur apply PE QA.
- 10 nouveaux contrôles PASS ; qualification Windows et moteur portable automatique toujours ouverts.

## 1.0.8 T6N — Portable Confirmation & Fail-Closed Handoff (02/12/2026)

- Fermeture portable fail-closed : reprise uniquement sur rejet natif explicite, journal borné et diagnostic SHA-256 du fichier ouvert.
- Retour utilisateur FR/EN et contrôle sans polling ; aucun remplacement ni lancement automatique.
- 9 contrôles locaux PASS ; qualification Windows restante.

## 1.0.8 T6M — Guarded Portable Handoff & Release Consolidation (02/12/2026)

- Fermeture de transition portable contrôlée : revalidation, reçu de demande et sortie complète.
- Garde de transmission MSI/NSIS et portable renforcé ; aucun lancement automatique.
- 7 contrôles locaux PASS, Windows restant.

## 1.0.8 T6L — Signed Portable Side-by-Side & Safe Recovery (02/12/2026)

- Nouveau parcours manuel signé côte à côte, réservé à la qualification, sans écrasement ni relance.
- Conservation de la marque d’origine Windows si présente ; rollback de test refusant les cibles inconnues.
- 7 contrôles locaux PASS ; recette Windows encore nécessaire.

## 1.0.8 T6K — Windows Build Evidence & Recovery Hardening (02/12/2026)

- Correction du blocage Tauri 2.12 dans la recette T6F et conservation anticipée des locks réels.
- Rapprochement des preuves Windows base/signé et contrôle des sources.
- Récupération plus stricte des données et garde d’export ; aucun auto-install.

## 1.0.8 T6J — Restore Recovery & Safe Restart (02/12/2026)

- Récupération interrompue : marqueur borné, dossiers vérifiés, refus d’état vide ou ambigu ; copie précédente préservée.
- File JS maintenue scellée après erreur de restauration jusqu’à réponse sûre de la sonde native exclusive ; dialogue et mot de passe protégés.
- 10 tests Node/source exécutés, 7 tests Rust non exécutés. Aucune nouvelle dépendance, aucun changement des données ou auto-install.

## 1.0.8 T6I — Backup Integrity & Data Protection

- Export complet exclusif et en tâche bloquante séparée ; file JS refuse les échecs de sauvegarde non résolus, attend les écritures et préserve les opérations suivantes.
- ZIP temporaire en flux, limites de restauration, relecture intégrale, publication sans écrasement, refus destination AppData et liens. Nom UTC et mot de passe capturé avant dialogue.
- Tests JS/source exécutés, tests Rust ajoutés non exécutés. Aucun changement AppData ou auto-install, qualification Windows restante.

## 1.0.8 T6H — Portable Recovery & Runtime Qualification

- Le helper QA prévalide les copies avant le holder ; en cas d’échec de `apply`, tente une récupération par empreinte et reste en erreur. La cible inconnue reste intacte.
- Runner de recette pour deux espaces frais de même mise à jour : succès et panne de sonde. Vérification indépendante après chaque action, sauvegardes, signature de la cible ou du binaire déplacé, séquence exacte du journal. Export de la recette Windows (logs et reçu, aucun binaire).
- Aucune activation de production, aucun changement de données ou de styles. Windows non exécuté.

## 1.0.8 T6G — Portable QA Handoff Bridge

- Préparation explicite des copies signées et du plan de qualification depuis le candidat portable, revalidation des octets, publication du plan en dernier. Inspecteur indépendant en lecture seule. Pas de remplacement actif.

## 1.0.8 T6F — Portable Signed Verification

- Vérification native du manifeste portable et du fichier téléchargé dans le candidat signé ; moteur cryptographique partagé avec le helper QA.
- Séparation stricte de l’installation MSI/NSIS ; contrat de clé publique et garde des sélections obsolètes. Pas de changement graphique, ni d’installation automatique.

## 1.0.8 T6E — Signature locale et sélection exacte

- Staging signé des trois éditions avec le CLI Tauri 2.12.6, vérification cryptographique, manifestes et SHA-256 ; aucun secret ou publication.
- Candidat signé : sélection exacte, taille et empreinte contrôlées avant installation manuelle. Installation automatique toujours inactive, recette Windows requise.

## 1.0.8 T6D — Update Cache & Release Safety

- Réutilisation vérifiée du téléchargement, Explorer, instructions par édition. Canal Stable strict, limite de taille et notification obsolète corrigées. Qualification Windows restante.

## 1.0.8 T6C — Runtime Evidence & Release Gate

- Vérification des journaux et locks de qualification Windows, contrôle de cohérence des reçus.
- Inventaire étendu aux cinq fichiers JSON et aux jaquettes/bibliothèques.
- 9 tests Node sur fixtures ; Windows non qualifié, installation automatique inactive.

## 1.0.8 T6B — Update Qualification & Evidence

- Correction du garde T2C7 dans le candidat signé explicite ; contrôle natif du nom et de la version signés.
- Qualification Windows reproductible des deux socles, trois bundles, rapport de preuves et workflow manuel.
- Inventaire jaquettes : référence invalide/vide refusée. Aucune activation automatique ; Windows non certifié.

## 1.0.8 T6A — Core Consolidation & Guarded Close

- Fermeture unifiée (croix, Alt+F4, barre système) : contrôle de la file JS, réservation native exclusive, confirmation unique des sessions et des échecs de sauvegarde ; retour à la barre système seulement si elle existe. Fermeture après restauration/réinitialisation limitée à un moteur scellé et inactif.
- Démarrage : l'icône et la création du tray ne doivent plus interrompre le chargement ; réseau GitHub après les lectures locales ; nettoyage du listener et des timers au démontage.
- Jaquettes : secours Base64 mutualisé par chemin pendant la lecture, 2 IPC simultanées maximum, annulation des demandes périmées, aucun cache permanent ni changement des originaux.
- Menus contextuels : dimension réelle, focus clavier restauré, raccourcis globaux neutralisés derrière les menus et modales, satin 150 ms et toast d'alerte dédié.
- 22 contrôles Node/source, Chromium isolé et audit cumulatif. Windows, compilation native et Svelte non certifiés ; installation automatique toujours désactivée.

## 1.0.8 T5C — Cinematic Reveal Ultra & Particle Engine+

- 42 effets de révélation conservés ; cadence cible 60 Hz, ralentissement fractionnaire, budget canvas 1 Mpx et DPR 1,5, arrêt au redimensionnement et nettoyage du contexte.
- Fiche résultat : badge, titre contrasté et ligne lumineuse unique, sans zoom de jaquette ; mesure après rendu final, succès sans interrompre une révélation active.
- 9 tests Node/source, 42 recettes Chromium + 7 contrôles, non-régression, TypeScript et audit cumulatif. Compilation et qualification Windows en attente ; installation automatique inactive.

## 1.0.8 T5B — Theme Studio+ & Adaptive Contrast

- Galerie de 24 aperçus issue des palettes originales, sélection, feedback d'enregistrement et nouvel essai ; FR/EN, grille adaptative, focus et mouvements réduits.
- Dégradés et encres de présentation adaptés, commandes actives corrigées. Contrastes vérifiés sur cinq surfaces de référence ; aucun changement de palette ou de donnée.
- 8 contrôles Node/source, 14 Chromium isolés, TypeScript ciblé et audit DEV-HUB. Compilation et qualification Windows restantes ; installation automatique désactivée.

## 1.0.8 T5A — Motion Dropdown+ & Motion Controls

- Composant de menu partagé (thèmes, densité, transition), 180 ms, pastilles, clavier et focus, placement adaptatif. Les sélecteurs critiques restent natifs avec style harmonisé.
- 14 interrupteurs Options et 3 mise à jour harmonisés avec état accessible ; consentements et installation désactivée conservés. Aucun timer supplémentaire ni dépendance.
- 5 contrôles source, 14 Chromium isolés, non-régression T4C, miroir, jaquettes et audit DEV-HUB. Compilation et qualification Windows restantes.

## 1.0.8 T4C — Fluid Library & Performance

- Pagination de rendu (60) sur bibliothèque, backlog et recherche globale, sélection sur toute la collection filtrée, navigation haut/bas, focus et mouvements réduits.
- Index historique par jeu en un passage ; miniature de recherche simplifiée sans toucher aux jaquettes originales.
- 10 contrôles Node/source, 8 Chromium isolés, audit cumulatif ; compilation Windows et métriques CPU/GPU/RAM réelles non qualifiées. Aucune nouvelle dépendance. Installation automatique inactive.

## 1.0.8 T4B — Draw Transaction

- Tirage : journal redo natif, écriture groupée de trois fichiers, reprise avant démarrage et affichage final après confirmation.
- Refus de sauvegarde importée avec journal en attente ; workflow Windows manuel.
- Tests JS/source et non-régression ; Rust/Windows non qualifiés. Aucune dépendance ni publication.

## 1.0.8 T4A — Core Stability+ / Idle Efficiency

- Chrono piloté par échéance absolue : aucun réveil récurrent sans session ou après expiration ; fenêtre masquée, échéance unique et recalcul au focus/retour de visibilité. Arrêt des animations de sablier et bandeau à la fin, respect des mouvements réduits.
- Recherche globale : anti-rebond, une seule lecture de recherche en cours, abandon des résultats et erreurs périmés, nettoyage à la destruction.
- Imports Steam et TXT/CSV : réservation composite et confirmation après sauvegarde, état d'erreur, fermeture différée ; affichage de la bibliothèque après écriture.
- Configuration : éviter les réapplications des thèmes/densités/icônes inchangés ; journal des thèmes depuis le header. Miniatures : pas de deuxième image décorative pour les aperçus 32 px.
- Tests ciblés Node/Chromium et audit DEV-HUB ; qualification complète Windows toujours ouverte. Pas d'auto-install ni de publication GitHub. Voir `docs/TRANSITION-1.0.8-T4A.md`.

## 1.0.8 T3D — Precision Satin & qualification PE (reprise)

- Lot reconstruit depuis le ZIP T3C après interruption ; cinq animations raffinées et 33 contrôles Chromium.
- Recette PE x64 isolée et workflow manuel ; Windows non exécuté. Aucun auto-install actif. Voir `docs/TRANSITION-1.0.8-T3D.md`.

## 1.0.8 T3C — Portable Handoff QA & Cinematic Satin

- Recette multiprocessus native sur copies synthétiques : attente, sonde et rollback (source, non compilée).
- Carte 3D double face, rideau satiné, coffre CSS et néon sans grésillement rapide ; tests Chromium ciblés.
- Installation automatique inactive. Voir `docs/TRANSITION-1.0.8-T3C.md`.

## 1.0.8 T3B — Native Portable & Casino Satin

- Helper Rust autonome de qualification sur copies : clé publique épinglée, remplacement Win32 et reprise/rollback. Code non compilé ici ; aucun auto-install actif.
- 20 animations DOM annulables, Casino Satin, correction du bandeau et arrêt des tics. 51 contrôles Chromium isolés.
- Voir `docs/TRANSITION-1.0.8-T3B.md` pour recette et limites.

## 1.0.8 T3A — Portable Transaction & Motion Reveal+

- Transaction signée sur copies isolées : manifeste, sauvegarde, contrôle du remplacement, rollback sur erreur.
- Halo 760 ms, canvas à propriétaire unique, mouvements réduits et noms sûrs.
- Aucun auto-install actif ; qualification Windows et helper natif restent ouverts. Voir `docs/TRANSITION-1.0.8-T3A.md`.

## 1.0.8 T2C7 — Update Transfer & Premium Loading

- Suivi partagé des téléchargements, anti-doublon et contrôle natif du digest, de la taille et du canal sélectionnés.
- Premium Loading : réception réelle, vérification, résultat ou erreur. Transition 180 ms, miroir 1400 ms conservé.
- Installation automatique toujours inactive ; recette Windows nécessaire. Voir `docs/TRANSITION-1.0.8-T2C7.md`.

## 1.0.8 T2C6 — Update Receipt & Living Header

- Journal de transmission signé en qualification, observation version/édition dans Options. Aucun auto-install actif.
- Living Header 720 ms, thème adaptatif, nettoyage et réduction des mouvements. Miroir 1400 ms conservé. Windows à qualifier.

## 1.0.8 T2C5 — Cover Persistence & Glossy Premium

- Réservation composite JS/Rust, sauvegarde de la référence attendue, copie originale synchronisée et cible de jeu/plateforme vérifiée.
- Inventaire de recette SHA-256 avant/après et Glossy Buttons+ 560 ms. Installation automatique toujours inactive, Windows à qualifier.

## 1.0.8 T2C4 — Signed Handoff & Motion Theme Switch

- Réservation de fermeture JS/Rust et essai sans installation ; contrôle de session et restauration.
- Qualification signée MSI/NSIS optionnelle, confirmation manuelle, octets vérifiés ; auto-install désactivé.
- Reflet de thème 240 ms, miroir de démarrage 1400 ms conservé. Windows non qualifié.

## 1.0.8 T2C3 — Verrou natif & Satin Toast

- Verrou natif coopératif par AppData, avant récupération ; refus d’instance concurrente. Restauration/reset exclusifs, scellement après remplacement, état natif dans Options.
- Toast satiné adaptatif, focus et petits écrans ; reflet 1400 ms conservé.
- Mise à jour automatique toujours inactive, recette Rust/Windows obligatoire.

## 1.0.8 T2C2 — Persistence Guard & Satin Dialogs

- File ordonnée, instantanés JSON, suivi des échecs et suspension après restauration. Temporaire JSON unique synchronisé avant renommage.
- Diagnostic de sauvegarde ponctuel dans Options et dialogues satinés, mouvement réduit.
- Installation automatique toujours inactive ; qualification Tauri et verrou natif restent nécessaires.

## 1.0.8 T2C1 — Signed Release Gate & Motion Cards

- Vérification réelle des signatures à la publication, liaison version/nom, refus d’artefacts non conformes.
- Préparation isolée du plugin updater officiel ; vérification MSI/NSIS sans installation, sous réserve de compilation Windows.
- Cartes satinées et entrée groupée, mouvement réduit respecté. Reflet 1,4 s conservé.

## 1.0.8 T2B — reflet ralenti et préparation Tauri (2026-11-30)

- Reflet miroir 1400 ms, mouvement progressif, un seul passage ; rail T2A conservé.
- Contrat Tauri 2.11.5/2.12.6 exact, contrôle CLI native Windows et locks ; migration isolée via `npm run prepare:tauri212`.
- Socle actif inchangé, résolution réelle et compilation Windows non exécutées. Installation automatique toujours inactive. Voir `docs/TRANSITION-1.0.8-T2B.md`.

## 1.0.8 T2A — fondations de l’updater signé et Motion (2026-11-30)

- Détection native du type MSI/NSIS via le marqueur Tauri ; suggestion du portable distribué, choix manuel pour un EXE inconnu. Accord auto lié à l’édition et au chemin. Dev : téléchargement manuel uniquement.
- Contrôle SHA-256 et taille du fichier téléchargé existant avant de le considérer disponible ; repli sur nouveau téléchargement si manquant/altéré et accord toujours actif.
- Générateur de manifestes Windows par édition, metadata portable et sommes SHA-256, à partir de trois artefacts déjà signés. Vérification syntaxique seulement, aucun secret fourni ni publication automatique.
- Rail animé du header (190 ms), navigation compacte et mouvement réduit ; boucle décorative du titre remplacée par une animation unique. Reflet T1 conservé.
- Installation automatique toujours inactive : migration de la famille Tauri, clé éditeur et recette Windows indispensables. Voir `docs/TRANSITION-1.0.8-T2A.md`.

## 1.0.8 T1 — transition locale (2026-11-30)

- Choix Portable/NSIS/MSI par chemin EXE, auto-download distinct et SHA-256 GitHub vérifié.
- Reflet miroir 860 ms, header satiné et états focus/hover.
- Installation signée et remplacement portable encore à réaliser ; recette Windows non exécutée.

## GameDraw 1.0.7 — STAB-C9 (30/11/2026) · Motion & Polish

- Transitions UI harmonisées, micro-animations WAAPI finies, réduction des animations système, contrastes des 24 thèmes.
- Recherche jaquettes : réponses obsolètes ignorées lors du changement de source, lien collé protégé, petites fenêtres.
- Mise à jour : progression transformée et consentement lié au tag/asset ; aucune installation automatique.
- Correctifs C4–C8 conservés ; tests isolés PASS, compilation Windows à confirmer.

## GameDraw 1.0.7 — STAB-C8 (25/10/2026) — recherche et mises à jour

- Deux sources de recherche visibles dans l'atelier : Steam sans clé (résultats intégrés), SteamGridDB (API avec clé ou recherche sur site public).
- Import guidé d'un lien public de jaquette SteamGridDB `/grid/NUMERO` : récupération best-effort d'une métadonnée Open Graph publique avec contrôles domaine/HTTPS/tailles ; import direct de l'image ou du fichier inchangé.
- Le bouton de notification « Voir et télécharger » ouvre et fait défiler vers la release disponible, sans requête inutile.
- Nouveau consentement indépendant pour télécharger automatiquement les MSI/Setup GitHub ; désactivé par défaut, aucune exécution du fichier.
- Installation automatique signée reportée : nécessite une configuration de signatures Tauri de l'éditeur. **N'est pas activée par C8**.
- Corrections C4 à C7 conservées ; numéro applicatif 1.0.7 inchangé.
- Tests statiques réalisés ; recette Windows/Cargo/npm à refaire sur poste DEV-HUB.

## GameDraw 1.0.7 — STAB-C6-HF2 (release / EXE)

- Correction des huit erreurs bloquantes de `npm run check` remontées par DEV-HUB (`CodeRetour=40`) lors de `--devhub-release`.
- Test de jaquettes déplacé vers `cover-layout.test.mjs` : même suite Vitest, hors typage applicatif Svelte, sans nouvelle dépendance npm.
- Types explicites `migrate<AppConfig>` pour les tests de consentement GitHub ; aucun changement de la logique de migration.
- Garde anti-régression du contrôle DEV-HUB et procédure Windows de qualification.
- **V1.0.7 inchangée**, sans fonctionnalité nouvelle ; Dev, covers et correctifs C4/C5/C6/HF1 conservés.
- Résultat Windows réel `--devhub-release` **à revalider** (tests locaux limités à l'audit statique).


## GameDraw 1.0.7 STAB-C6-HF1 (24/10/2026)
- Correction du test Rust `old_data_preserved_after_success` : synchronisation du marqueur de sauvegarde via un descripteur ouvert en écriture, sans `Accès refusé (os error 5)` sous Windows.
- Ne pas écraser un marqueur de récupération existant ; nettoyer le dossier de préparation si l'ouverture du marqueur échoue.
- Deux nouveaux tests de non-régression et contrôles statiques DEV-HUB ; conservation de C4/C5/C6 et du gel fonctionnel 1.0.7.
- **Validation Windows requise** : `--devhub-test`, `--devhub-validate`, `--devhub-build`.

# STAB-C6 — Import ZIP de bibliothèque durci (24/10/2026)

Validation des chemins et volumes, staging des images, nettoyage sur erreur, images des doublons ignorées, traitement hors thread interface ; aucun ajout fonctionnel. Tests Rust inclus non exécutés faute de Cargo. Version 1.0.7 conservée.

## GameDraw 1.0.7 — STAB-C5 (24/10/2026)

- Restauration des sauvegardes ZIP sécurisée : extraction en staging, contrôle des chemins et tailles, copie de récupération de l'ancien dossier, reprise sur interruption.
- Mot de passe erroné ou archive corrompue : les données actives restent intactes avant activation.
- Restauration hors thread UI, confirmation et fermeture complète requise avant reprise d'utilisation.
- Tests unitaires Rust ajoutés ; certification Cargo/Windows restant à réaliser. **Pas de nouvelle fonctionnalité.**

## GameDraw 1.0.7 — stabilisation STAB-C4 (24/10/2026)

- Correction du cadre des jaquettes dans la fiche du jeu : hauteur adaptée au ratio natif, bord supérieur et inférieur toujours visibles ; aucun ajout fonctionnel.
- Garde DEV-HUB et tests visuels Chromium sur cinq ratios, format normal et compact.
- Certification Windows/WebView2/EXE non encore exécutée.


## 1.0.7 — STAB-C3 (correction des jaquettes, sans nouvelle fonctionnalité)
- Visuel : protection des coins, recadrage interdit sur toute la jaquette originale, mise en page sur cinq ratios vérifiée dans Chromium.
- Fiabilité : le fallback local asynchrone ne peut plus masquer une nouvelle jaquette sélectionnée.
- Steam : prise en charge du chemin CDN haché officiel pour les jaquettes verticales natives, HD d'abord, sans clé API.
- Validation : audit statique PASS, tests Svelte/Rust et Windows encore à exécuter.

## Candidat de stabilisation V1 — rendu intégral des jaquettes (23/10/2026)

- Correctif uniquement : jaquettes centrées et entièrement visibles dans les écrans existants, sans effet `cover` ni zoom tronquant.
- Non-régression statique ajoutée à l'audit DEV-HUB et suite Vitest pour les huit vues concernées.
- Audit P0/P1, recette Windows et roadmap recentrée sur la stabilisation. **Aucune fonctionnalité ajoutée ; numéro applicatif conservé en 1.0.7, candidat non certifié Windows.**

## 1.0.7 — Bibliothèque et jaquettes (21/10/2026)

- Fusion « Catalogue » / « Importer » : un accès unique aux listes fournies avec confirmation, sans ajout silencieux.
- SteamGridDB sans clé : aperçu de l’URL directe avant validation et retour explicite sur le téléchargement.
- Interface des menus et de l’atelier adaptée aux fenêtres réduites ; flux existant avec clé préservé.
- Version npm, Rust, Tauri et DEV-HUB alignée en 1.0.7.

## 1.0.6 — HF3 (20/10/2026)
- Correction de la question de mise à jour : variable de langue corrigée et consentement Oui/Non mémorisé indépendamment de `config.json`.
- Fiche d'édition en dialogue natif avec barre d'actions toujours visible et défilement interne.
- SteamGridDB sans API : action « Importer l'image copiée » depuis le menu clic droit natif du navigateur avec fallback Ctrl+V.
- Responsive et documentation FR/EN actualisés, version applicative inchangée.

# CHANGELOG — GameDraw 1.0.6

Date : 18 octobre 2026


## Hotfix 1.0.6 HF2 — Atelier SteamGridDB responsive et consentement mises à jour (19/10/2026)

- L'atelier SteamGridDB utilise maintenant une vraie boîte de dialogue HTML modale au premier plan : fenêtre 100 % utilisable à 125/150 % de mise à l'échelle, croix visible, fermeture Échap, zones défilantes.
- Sans clé API, ouverture du site SteamGridDB dans une fenêtre WebView2 **appartenant à GameDraw**, puis import manuel d'une URL HTTPS directe ou d'une image enregistrée. Le navigateur externe reste disponible.
- Conservation de la galerie automatique **avec clé API uniquement** : pas de scraping ni de contournement de l'authentification SteamGridDB.
- Permissions Tauri ciblées pour remettre au premier plan une fenêtre SteamGridDB existante.
- Premier lancement : consentement explicite pour la recherche de mises à jour **Oui / Non**, présenté après le choix de langue. Préférences des installations existantes conservées.
- README français/anglais et recette Windows actualisés ; aucune migration des jeux enregistrés.

## Hotfix 1.0.6 HF1 — Listes intégrées et icônes Windows
- Import direct depuis l'application installée des listes PC (60), Switch 1 (60), Switch 2 (40) et Switch 1+2 (100).
- Import combiné PC + Switch (160 entrées) vers les bonnes plateformes, avec tags Switch préservés et sans écraser jeux ni jaquettes existants.
- Aperçu, confirmation, suppression des doublons et bilan ; plus besoin de retrouver les CSV dans le dossier source.
- Icône de fenêtre 256 px à l'exécution (au lieu de 64 px), et contenu optique agrandi pour les grandes résolutions ICO tout en conservant les pictogrammes dédiés aux petites tailles.
- Aucun changement des paramètres Windows de la barre des tâches, du schéma des données ou du moteur de tirage.

## Interface, jaquettes et fenêtres
- Ajout du **menu clic droit GameDraw sur la jaquette de la fiche** : éditer, importer une image, SteamGridDB, retirer après confirmation (le jeu est conservé).
- Correctif d'ouverture du site SteamGridDB via le navigateur Windows par défaut : ajout de la permission officielle Tauri `opener:default` pour les URL HTTP(S).
- L'atelier de jaquettes s'affiche hors du conteneur transformé de la fiche, pour éviter les panneaux tronqués.
- Confirmation d'import persistante et bouton **Terminer et fermer l'atelier** après application réussie.

## Mises à jour
- Paramètres GitHub techniques masqués de l'interface. Source officielle fixée sur `FaboulousSan/GameDraw` dans la configuration de publication ; les préférences utilisateur restent disponibles (vérification auto et canal).
- Notifications de mise à jour conservées.
- Pas d'installation silencieuse d'un EXE téléchargé : la mise à jour signée Tauri reste une étape distincte nécessitant la signature de l'éditeur.

## Qualité et documentation
- Version projet, Rust, Svelte, npm, Tauri et DEV-HUB alignée sur 1.0.6.
- Changelog présent dans **Options → À propos**, README français/anglais, Wiki.js.
- Aucun changement de schéma de bibliothèque et aucune suppression de données.

## Validation Windows à réaliser
Auto-test → Sync → Validate → Test → Dev → Build → Release. Vérifier SteamGridDB sans clé/avec clé, menu contextuel, import local et fermeture du studio, fenêtre non coupée, versions, MSI/NSIS/portable.


### Correctif de stabilisation V1.0.7 — jaquettes intégrales et sources sans clé
- Jaquettes entières et centrées dans un cadre visuellement rempli (habillage flouté indépendant, original non recadré).
- Parcours sans clé : recherche d'affiches officielles Steam en qualité native + import volontaire d'images du site public SteamGridDB via presse-papiers/URL/fichier.
- SteamGridDB API continue à nécessiter une clé ; aucune extraction automatisée non autorisée.
- Limitation des téléchargements distants pendant le transfert ; tests statiques renforcés.
- Numéro applicatif conservé : **1.0.7** ; compilation Windows à vérifier.
