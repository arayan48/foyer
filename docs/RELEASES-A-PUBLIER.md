# Releases à publier

Sur claude-box, dans `/srv/foyer-dev`, une version à la fois. Le script de release publie la tête de `origin/main` puis y ajoute un commit « Version X ». Pour que chaque version ne contienne que son changement, on pousse un commit à la fois, puis on récupère le commit « Version X » avant le suivant.

Pour chaque version, dans l'ordre :
1. `cd /srv/foyer-dev && git pull --rebase -q`
2. `git push origin $(git log --format=%H -1 --grep="^<début du message>"):main`
3. lancer la commande de release ci-dessous
4. attendre la fin : `tail -f ~/foyer-release.log`

## 0.4.33
Début du message : `Arguments Java`. Contient aussi les trois changements faits après 0.4.32 (nouveautés au démarrage, mises à jour en arrière-plan, lecteur de fichier).
```
systemd-run --user --unit foyer-release --collect ~/bin/foyer-release 0.4.33 "Arguments Java pour Minecraft : réglages optimisés d'Aikar et arguments en plus (Réglages généraux, Démarrage). Fenêtre des nouveautés après une mise à jour. Mises à jour installées en arrière-plan quand Foyer est dans la barre. Fichiers ouverts en lecture seule, bouton Modifier."
```

## 0.4.34
Début du message : `Historique sur 24 h`.
```
systemd-run --user --unit foyer-release --collect ~/bin/foyer-release 0.4.34 "Historique : processeur, mémoire et joueurs mesurés chaque minute sur 24 h, graphique 1 h / 24 h dans Réglages généraux, Ressources."
```

## 0.4.35
Début du message : `Alerte disque`.
```
systemd-run --user --unit foyer-release --collect ~/bin/foyer-release 0.4.35 "Alerte disque : le tableau de bord prévient quand le disque des données a moins de 10 % ou 5 Go libres."
```

## 0.4.36
Début du message : `Icône et message`. Pousser ensuite tout `main` (`git push`) pour la documentation.
```
systemd-run --user --unit foyer-release --collect ~/bin/foyer-release 0.4.36 "Minecraft : icône du serveur (PNG 64 × 64) et aperçu des couleurs § du message d'accueil, dans Propriétés, Accès."
```
