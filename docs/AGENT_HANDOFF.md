# Passation de projet — Miam Africa

Ce document permet à un nouvel agent IA de reprendre le projet sans historique de conversation. Il décrit l'état vérifié du dépôt, les décisions et le prochain travail.

- **Projet :** Miam Africa
- **Dépôt :** https://github.com/refontiq-dotcom/miam-africa
- **Décisionnaire produit :** le propriétaire du dépôt
- **Rôle attendu de l'agent :** architecte/exécutant technique ; proposer les choix, réaliser les tâches validées, tester et documenter.
- **Langue de coordination et documentation :** français.

## 1. Lire dans cet ordre

1. `/AGENTS.md` — règles impératives pour les agents.
2. `/README.md` — présentation et démarrage.
3. `/docs/PRODUCT_SPEC.md` — vision, MVP et règles fonctionnelles.
4. `/docs/ARCHITECTURE.md` — architecture et contrats cibles.
5. `/docs/ROADMAP.md` — phases et avancement.
6. `/CONTRIBUTING.md` — workflow Git.
7. `/services/api/README.md` — exécution et tests de l'API.

Si ces documents se contredisent, ne pas choisir arbitrairement : signaler le conflit et demander une décision. Les fichiers du dépôt et les contrôles CI sont la source de vérité sur l'état technique courant.

## 2. Vision et périmètre

Construire une plateforme de recettes africaines, démarrant par la Côte d'Ivoire et ouverte aux autres pays. Le MVP comprend accueil, catégories, recherche, fiches recette, favoris, comptes, soumission communautaire, modération éditoriale et pages d'aide/légales. Les fonctionnalités post-MVP sont listées dans le cahier des charges.

L'UX doit rester simple, visuelle, accueillante, lisible sur téléphone et robuste avec une connexion limitée. Ne pas confondre la reconstruction fonctionnelle avec la copie de l'ancienne application : aucun code ou média n'est réutilisé sans droits établis.

## 3. Décisions techniques déjà prises

| Sujet | Décision |
|---|---|
| API | Rust + Axum |
| SQL | SQLx |
| Base | PostgreSQL managé par Supabase |
| Auth / fichiers | Supabase Auth et Storage |
| Web | Next.js + TypeScript |
| Mobile | React Native + Expo |
| Hébergement API | Render |
| Hébergement Web | Vercel |
| Architecture | Monolithe modulaire au départ |
| Langue initiale | Français |

Ne pas remplacer Rust par un autre backend, ni transformer le projet en microservices, sans décision explicite du propriétaire.

## 4. État technique vérifié au 22 décembre 2026

### Dépôt et branches

- Dépôt GitHub créé : `refontiq-dotcom/miam-africa`.
- `main` contient le README de départ.
- `develop` contient la documentation de cadrage et le premier socle Rust.
- Une Pull Request de fondation `develop → main` est préparée : https://github.com/refontiq-dotcom/miam-africa/pull/1.
- Ne pas supposer que la PR est fusionnée : vérifier son état sur GitHub avant de commencer.
- Ne pas pousser directement sur `main`.

### Ce qui existe dans le code

- Workspace Cargo à la racine et toolchain Rust stable.
- Service `services/api` basé sur Axum.
- Configuration par variables d'environnement.
- Journalisation et arrêt gracieux.
- `GET /healthz` : liveness.
- `GET /readyz` : readiness, exige PostgreSQL configuré et joignable.
- `GET /api/v1/` : endpoint d'identification API.
- Pool SQLx PostgreSQL facultatif au démarrage local ; migrations lancées au démarrage si `DATABASE_URL` est défini.
- Migration initiale pour profils, catégories, recettes, ingrédients, ingrédients de recette, étapes, médias et favoris.
- Dockerfile et workflow GitHub Actions pour format, Clippy et tests.

### Validation observée

Le workflow CI sur le commit de tête `bb6acf94ac7fa163fb5d1a4e3873aa7caa7386b4` a terminé avec succès :
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`

Cela valide le socle Rust et ses tests actuels, pas l'ensemble du produit.

### Ce qui n'est PAS encore fait

- Aucun client Next.js ni application Expo n'est initialisé.
- Aucun projet Supabase n'est connecté ; aucun secret ou identifiant de projet n'est configuré.
- La migration SQL n'a pas été appliquée à une base réelle.
- Auth Supabase/JWT et permissions métier ne sont pas encore implémentées.
- Pas d'OpenAPI généré, ni de contrat API complet.
- Pas de déploiement Render ou Vercel.
- Pas d'inventaire fonctionnel définitif de l'APK d'origine ni validation des droits de ses médias.
- Pas de protection de branche/règleset GitHub confirmée.

## 5. Priorités recommandées

### Priorité 0 — Stabiliser la passation
1. Vérifier PR #1 et son statut CI.
2. Après revue et approbation du propriétaire, fusionner la fondation dans `main`.
3. Synchroniser `develop` avec `main`.
4. Configurer une règle de protection pour `main` : PR obligatoire, CI requise, pas de force-push ni suppression.
5. Vérifier si `develop` doit aussi avoir une règle adaptée à l'équipe.

### Priorité 1 — Finir le contrat backend
1. Relire la migration initiale et comparer au cahier des charges.
2. Ajouter les tables manquantes nécessaires au MVP (rôles, traductions si retenues, soumissions, modération, signalements).
3. Définir erreurs API, pagination, validation et conventions de réponse.
4. Ajouter OpenAPI et tests d'intégration avec PostgreSQL réel/éphémère.
5. Préparer le mécanisme de vérification JWT Supabase sans exposer de secrets.

### Priorité 2 — Base et catalogue
1. Obtenir l'accès au projet Supabase choisi par le propriétaire.
2. Configurer les environnements local et staging avec secrets hors Git.
3. Appliquer et vérifier les migrations en staging.
4. Construire endpoints catégories, recherche, liste et détail de recettes.
5. Ajouter données de démonstration uniquement si elles sont clairement fictives et identifiées comme telles.

### Priorité 3 — Clients
1. Initialiser Next.js et Expo dans `apps/web` et `apps/mobile`.
2. Mettre en place le système visuel de Miam Africa.
3. Construire accueil, catégories, recherche et fiche recette en consommant l'API.
4. Ajouter tests, accessibilité, états vides/erreurs et performance mobile.

Ne pas essayer de livrer tout le périmètre en une seule PR. Découper chaque priorité en livraisons testables.

## 6. Règles de collaboration avec le propriétaire

- Le propriétaire est décisionnaire produit et valide les changements qui affectent le périmètre, les règles métier, les coûts, les fournisseurs ou les données.
- L'agent doit agir dans le dépôt lorsqu'il dispose des accès nécessaires, mais expliquer clairement toute limite d'accès.
- Ne pas demander à l'utilisateur de répéter les décisions consignées dans ce dépôt.
- Poser une seule question ciblée lorsqu'une information indispensable manque.
- À chaque fin de session, mettre à jour ce document : date, commits, tâches terminées, tests, blocages et prochaine action.
