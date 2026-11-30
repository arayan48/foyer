# Fichiers du dépôt

Rôle de chaque fichier, en une ou deux lignes. À tenir à jour quand un fichier naît ou change de rôle.

## Agent (`agent/src`)
- `main.rs` : démarrage, routes de l'API, authentification par jeton, modèle `Server` (port, RAM, limites, Java, arguments Java et réglages d'Aikar), lancement et arrêt des jeux, console WebSocket, relance après crash, mesures CPU/RAM/disque, historique 24 h (`/history`), icône Minecraft (`/icon`), propriétés et plugins.
- `games.rs` : recettes des jeux (Minecraft, FiveM) : installation, commande de lancement, Java (Temurin) par version, `server.properties`, MariaDB pour FiveM.
- `software.rs` : logiciels Minecraft (Vanilla, Paper, Purpur, Fabric, Forge, NeoForge) : versions proposées et installation.
- `import.rs` : reprise d'un serveur Minecraft existant ; devine logiciel, version, port et RAM.
- `pack.rs` : modpacks `.mrpack` (Modrinth) ou server pack `.zip` à la création.
- `players.rs` : joueurs Minecraft présents (lus dans la console), op, liste blanche, bannis, règles (PvP, blocs de commande).
- `files.rs` : gestionnaire de fichiers d'un serveur (lister, lire, écrire, renommer, supprimer, extraire), bloqué dans `servers/<id>`.
- `backups.rs` : sauvegardes manuelles et automatiques, restauration, rotation.
- `tasks.rs` : tâches planifiées par serveur (redémarrage, sauvegarde, commande, message).
- `trash.rs` : corbeille des serveurs supprimés, 30 jours avant effacement.
- `limits.rs` : limites processeur, cœurs et mémoire (Job Objects sous Windows, cgroups v2 sous Linux).
- `orphans.rs` : arrête les jeux restés allumés après un arrêt brutal de l'agent.
- `devices.rs` : un jeton par appareil, gardé en empreinte SHA-256, révocable un par un.
- `journal.rs` : journal des actions (IP, action, date) et journal de l'agent.
- `tunnel.rs` : accès Internet par playit.gg, un tunnel par serveur, intégré à l'agent.
- `remote.rs` : accès à distance par identifiant (iroh), sans ouvrir de port.

## Appli, interface (`app/src`)
- `App.svelte` : coquille de l'appli, navigation entre pages, historique de navigation.
- `main.ts` : point d'entrée, coupe le menu contextuel du navigateur.
- `app.css` : jetons de la charte (couleurs, thèmes clair/sombre, accents) et styles communs.
- `lib/api.ts` : types et appels à l'agent (via Rust dans Tauri, `fetch` dans un navigateur), console, envoi et téléchargement de fichiers, liste des jeux et logiciels.
- `lib/settings.ts` : réglages locaux de l'appli (thème, accent, fermeture dans la barre).
- `lib/pack.ts` : pack joueurs `.mrpack` (mods côté client) généré depuis le serveur.
- `lib/Connect.svelte` : connexion à un agent (code de connexion, adresse, agent local).
- `lib/Dashboard.svelte` : tableau de bord : machine, alertes (RAM, disque des données sous 10 % ou 5 Go, CPU), serveurs en marche et à l'arrêt.
- `lib/ServerList.svelte` : liste des serveurs, menu « … » et clic droit (corbeille).
- `lib/NewServer.svelte` : création d'un serveur (jeu, logiciel, version, modpack, import).
- `lib/ServerView.svelte` : page d'un serveur et ses onglets.
- `lib/ServerConsole.svelte` : console en direct, tuiles CPU/RAM/joueurs/uptime, adresse à copier.
- `lib/ServerGeneral.svelte` : réglages généraux en sous-pages : nom, export, ressources (RAM, CPU, cœurs, historique), démarrage (auto, relance, Java/Aikar), suppression.
- `lib/ServerHistory.svelte` : petits graphiques SVG processeur, mémoire, joueurs sur 1 h ou 24 h.
- `lib/ServerProperties.svelte` : `server.properties` en formulaire ; message d'accueil avec aperçu des couleurs §, icône 64 × 64.
- `lib/ServerVersion.svelte` : changement de logiciel ou de version, version de Java.
- `lib/ServerPlugins.svelte` : plugins et mods (recherche Modrinth, activer, supprimer), shaders.
- `lib/ServerPlayers.svelte` : joueurs Minecraft : présents, op, liste blanche, bannis, règles.
- `lib/ServerNetwork.svelte` : port et tunnel playit.gg.
- `lib/ServerFiles.svelte` : explorateur et éditeur de fichiers.
- `lib/ServerBackups.svelte` : sauvegardes et retour arrière.
- `lib/ServerTasks.svelte` : tâches planifiées.
- `lib/ServerFivem.svelte` : réglages FiveM (txAdmin, clé de licence).
- `lib/ServerSoon.svelte` : page « bientôt » pour une fonction pas encore faite.
- `lib/SettingsView.svelte` : paramètres de l'appli et de l'agent (thème, accent, appareils, accès à distance, journal).
- `lib/Journal.svelte` : journal des actions de l'agent.
- `lib/Trash.svelte` : corbeille des serveurs.
- `lib/Update.svelte` : mises à jour de l'appli (vérification, bandeau, installation en arrière-plan).
- `lib/WhatsNew.svelte` : notes des versions installées depuis la dernière ouverture.
- `lib/SubPages.svelte`, `SaveBar.svelte`, `Confirm.svelte` : sous-pages, barre Enregistrer/Annuler, fenêtre de confirmation.
- `lib/Logo.svelte`, `GameMark.svelte`, `GithubMark.svelte` : logos.

## Appli, côté Rust (`app/src-tauri/src`)
- `lib.rs` : fenêtre, icône de la barre, démarrage auto, agent local détecté, commandes Tauri.
- `agent.rs` : appels HTTPS à l'agent avec certificat épinglé, console WebSocket, envoi et téléchargement de fichiers.
- `remote.rs` : pont local vers un agent joint par identifiant (iroh).
- `main.rs` : lance `lib.rs`.

## Scripts et outils
- `app/mock-agent.mjs` : faux agent pour travailler l'interface sans serveur (jeton `test`).
- `release.example.sh` : modèle de l'ancien script de publication depuis le Mac (remplacé par `~/bin/foyer-release` sur claude-box).
- `.github/workflows/mac.yml` : compilation de l'appli Mac.
- `app/src-tauri/installer.nsh`, `client.nsh`, `tauri.server.json` : installeurs Windows Foyer Serveur et Foyer Client.
