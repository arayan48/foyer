# Foyer — feuille de route

_Créée le 2026-11-18, après la v0.1.0 (testée et fonctionnelle sur la .240)._
Cocher au fur et à mesure. Priorités : **P1** = prochaine version, **P2** = ensuite, **P3** = plus tard.

## 1. Ressources et performances
- [x] **P1** Limite CPU par serveur (Windows : Job Objects `JOBOBJECT_CPU_RATE_CONTROL` ; Linux : cgroups v2 `cpu.max`)
- [x] **P1** Limite RAM « dure » par serveur (Job Objects / `memory.max`), pas seulement `-Xmx` pour Minecraft
- [x] **P1** Choix des cœurs (affinité CPU) par serveur
- [ ] **P2** Priorité processus (basse / normale / haute)
- [x] **P2** Graphiques CPU / RAM / joueurs sur 1 h, 24 h (v0.4.34, en mémoire ; reste : 7 j gardés sur disque)
- [x] **P2** Taille du dossier de chaque serveur, alerte disque presque plein (v0.4.35)
- [ ] **P3** Alerte si un serveur dépasse sa limite longtemps

## 2. Paramètres et options
- [x] **P1** Page **Paramètres de l'appli** (v0.1.2 : arrière-plan, démarrage auto, mises à jour, connexion ; reste : thème, langue, rafraîchissement) : thème, langue, fréquence de rafraîchissement, vérifier les mises à jour, version installée
- [x] **P1** Page **Paramètres d'un serveur** (v0.2 : tout sauf CPU) : nom, port, RAM, CPU, démarrage auto au boot, redémarrage auto si crash
- [x] **P1** Éditeur `server.properties` (Minecraft) en formulaire : difficulté, joueurs max, mode de jeu, whitelist, seed, MOTD
- [ ] **P1** Éditeur `server.cfg` (FiveM) : nom, slots, clé de licence (masquée)
- [x] **P2** Choix de la version du jeu (Minecraft 1.20, 1.21, 26.x… ; build FiveM recommandé / dernier)
- [x] **P2** Choix du type Minecraft : Paper, Vanilla, Fabric, Forge, NeoForge, Purpur
- [x] **P2** Variables / arguments Java avancés (flags Aikar) (v0.4.33)
- [ ] **P2** Paramètres de l'agent depuis l'appli : port, dossier de données, régénérer le jeton
- [ ] **P3** Profils de réglages réutilisables (« Survie 10 joueurs », « RP 32 slots »)
- [ ] **P2** Fréquence de vérification des mises à jour réglable (aujourd'hui fixe : au lancement puis toutes les 6 h), avec bouton « Vérifier maintenant »

## 3. Interface et style
- [ ] **P1** Vrais visuels des jeux dans la liste et la création (bannière + icône par jeu) — voir note droits ci-dessous
- [x] **P1** Supprimer un serveur depuis la liste (menu « … » sur chaque ligne), pas seulement en bas de sa page
- [x] **P1** Écran d'accueil de chaque serveur plus riche : joueurs connectés, uptime, version
- [ ] **P1** Animations plus soignées (transitions de pages, apparition des cartes, états de chargement)
- [x] **P2** Thème clair + choix de la couleur d'accent
- [ ] **P2** Palette de commandes (Ctrl+K) : démarrer, aller à un serveur, ouvrir la console
- [ ] **P2** Notifications Windows : serveur planté, mise à jour dispo, sauvegarde finie
- [x] **P2** Icône dans la zone de notification (près de l'horloge) avec état des serveurs
- [ ] **P3** Mode compact / mode « grand écran »
- [ ] **P3** Version Mac (.dmg) — à compiler sur un Mac

## 4. Installateur
- [ ] **P1** Logo Foyer partout dans l'installateur : bannière en haut, image latérale, icône (NSIS `headerImage`, `sidebarImage`)
- [ ] **P2** Installateur au style de l'appli : petit programme Tauri « bootstrapper » (même design sombre, choix serveur / interface en cartes, barre de progression), qui lance l'installation en silence
- [ ] **P2** Choix du dossier de données (autre disque que C:)
- [ ] **P2** Signature de code (supprimer l'alerte SmartScreen) — certificat payant, à décider
- [ ] **P3** Paquets Linux `.deb` / `.AppImage` dans chaque release

## 5. Fichiers et sauvegardes
- [x] **P1** Gestionnaire de fichiers : parcourir, éditer, envoyer, télécharger, supprimer
- [x] **P1** Sauvegardes : manuelle, restauration en un clic, rétention (5 automatiques)
- [x] **P1** Sauvegardes planifiées (Minecraft)
- [x] **P2** Sauvegarde avant chaque changement de version du jeu, retour automatique si l'installation échoue
- [x] **P2** Corbeille : la suppression d'un serveur passe par une archive au lieu d'effacer direct (30 jours)
- [ ] **P3** Envoi des sauvegardes sur le HDD 300 Go, un NAS ou le cloud

## 6. Jeux
- [x] **P1** Gestion des mods / plugins Minecraft (Modrinth ; reste : Hangar)
- [ ] **P1** Ressources FiveM (dossier `resources`, activer / désactiver)
- [ ] **P2** Recettes de jeux en fichiers (TOML) pour en ajouter sans recompiler
- [ ] **P2** Nouveaux jeux : RedM, Rust, Valheim, Palworld, Terraria, ARK, 7 Days to Die, Satisfactory, Counter-Strike 2, DayZ, Garry’s Mod, Assetto Corsa (via SteamCMD)
- [ ] **P3** Catalogue communautaire de recettes
- [x] **P2** Icône du serveur et aperçu des couleurs du message d'accueil (Minecraft, v0.4.36)

## 7. Réseau et accès
- [x] **P1** Liste des joueurs connectés, kick / ban / op depuis l'appli (Minecraft)
- [x] **P2** Accès depuis l'extérieur pour les joueurs : intégration playit.gg (tunnel sans ouvrir la box)
- [x] **P2** Connexion à l'agent depuis n'importe quel réseau par son identifiant (iroh, sans ouvrir de port)
- [ ] **P3** Relais iroh auto-hébergé, réglable dans l'appli et l'agent
- [ ] **P3** Annuaire facultatif sur le site (nom → identifiant)
- [ ] **P2** Vérification des ports (« ton serveur est-il joignable ? »)
- [ ] **P2** Plusieurs machines dans le même client (liste de serveurs Foyer)
- [ ] **P3** Découverte automatique des agents sur le réseau local

## 8. Sécurité
- [x] **P1** HTTPS entre client et agent (certificat auto-signé épinglé au premier appairage)
- [ ] **P1** Appairage par code à 6 chiffres au lieu de copier le jeton
- [x] **P1** Jeton de la console hors de l'URL (sous-protocole WebSocket ou ticket court)
- [x] **P1** Jeton par appareil, révocable un par un
- [x] **P2** Blocage temporaire après plusieurs mauvais jetons
- [x] **P2** Corbeille : serveur supprimé archivé quelques jours avant effacement
- [ ] **P2** `SECURITY.md` (signaler une faille en privé) + `cargo audit` / `npm audit` dans GitHub Actions
- [ ] **P2** Comptes utilisateurs et rôles (admin, modérateur, lecture seule) pour les amis
- [x] **P2** Journal des actions (adresse IP, action, date)
- [ ] **P2** Faire tourner les jeux sous un compte Windows dédié, pas SYSTEM
- [ ] **P3** Sauvegarde de la clé de signature des mises à jour (aujourd'hui seulement sur claude-box)

## 9. Planification et automatisation
- [x] **P1** Redémarrage auto si crash (avec limite de tentatives)
- [x] **P2** Tâches planifiées (Minecraft) : redémarrage quotidien, sauvegarde, commande, message aux joueurs
- [x] **P2** Démarrage auto des serveurs choisis au boot de la machine
- [ ] **P3** Webhooks Discord (serveur en ligne, crash, joueur connecté)

## 10. Qualité et projet
- [ ] **P1** Tests de l'agent (install, start, stop, limites) dans un CI GitHub Actions
- [ ] **P1** Build et release automatiques par GitHub Actions (plus besoin de claude-box)
- [x] **P2** Journal de l'agent dans un fichier (`C:\Foyer\agent.log`), rotation
- [ ] **P2** Page de documentation (installation, FAQ, dépannage)
- [ ] **P3** Traduction anglaise (projet open source)

## Notes
- **Logos des jeux** : Minecraft (Mojang/Microsoft), FiveM (Cfx.re/Rockstar) sont des marques. Dans un dépôt public, préférer des visuels propres à Foyer ou des images officielles « press kit » si leurs conditions l'autorisent. À vérifier jeu par jeu avant d'intégrer.
- **Publier une version** : sur claude-box, `systemd-run --user --unit foyer-release --collect ~/bin/foyer-release <version> "<notes>"` (voir `docs/RELEASES-A-PUBLIER.md`).
