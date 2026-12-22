# Instructions pour les agents IA — Miam Africa

Ce fichier est la règle d'entrée pour tout agent IA ou développeur qui intervient dans ce dépôt. Le cahier des charges détaillé est dans `docs/PRODUCT_SPEC.md`, l'architecture dans `docs/ARCHITECTURE.md`, l'état et la prochaine tâche dans `docs/AGENT_HANDOFF.md`.

## 1. Avant toute modification

1. Lire ce fichier, puis `README.md`, `docs/AGENT_HANDOFF.md`, `docs/PRODUCT_SPEC.md`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md` et `CONTRIBUTING.md`.
2. Examiner l'état réel du code et de la CI ; ne pas supposer qu'une tâche est terminée parce qu'elle figure dans un ancien compte rendu.
3. Identifier la phase, la tâche prioritaire et les dépendances dans `docs/AGENT_HANDOFF.md`.
4. Si une décision produit ou métier manque, poser une question au décisionnaire au lieu d'inventer une règle.

## 2. Vision produit à préserver

Miam Africa est une plateforme de recettes et de transmission du patrimoine culinaire africain, démarrant en Côte d'Ivoire avec une ambition panafricaine. Slogan de travail : « Cuisinons l'Afrique ensemble ! ».

Expérience recherchée : chaleureuse, populaire, accessible, mobile-first, utilisable par des personnes peu à l'aise avec le numérique et avec une connexion limitée. Français d'abord, anglais ensuite, langues africaines selon priorités validées.

Le MVP et ses limites sont définis dans `docs/PRODUCT_SPEC.md`. Ne pas ajouter de monétisation, commande de repas, fonctions IA ou fonctionnalités hors MVP sans validation explicite.

## 3. Architecture non négociable sans décision validée

- Backend principal : Rust stable + Axum.
- Accès PostgreSQL : SQLx et migrations versionnées.
- Base managée : Supabase PostgreSQL.
- Authentification et stockage média : Supabase Auth / Storage, intégrés de manière sécurisée.
- Web : Next.js + TypeScript.
- Mobile : React Native + Expo.
- Hébergement cible : API sur Render, Web sur Vercel.
- Architecture initiale : monolithe modulaire, pas de microservices prématurés.
- Les règles métier et autorisations sensibles sont vérifiées côté API Rust.
- Ne jamais exposer de secrets ou de clé Supabase service-role dans les clients.

## 4. Règles de travail

- Ne jamais coder directement sur `main`.
- Développer sur branche de fonctionnalité depuis `develop`, puis PR vers `develop`.
- Fusionner `develop` vers `main` uniquement après validation du décisionnaire et CI verte.
- Faire des changements petits, cohérents et réversibles ; préserver les fonctions validées.
- Ne jamais supprimer ou remplacer une fonction existante sans expliquer l'impact et obtenir validation.
- Ne pas inventer de données, de nombre de recettes, de droits sur des médias ou de résultats de tests.
- Ne jamais copier du code, des images ou des contenus propriétaires de l'application source sans autorisation vérifiée.
- Aucun secret, jeton, mot de passe ou fichier `.env` réel dans Git.
- Toute migration doit être relue, testée et documentée.
- Mettre à jour la documentation et `docs/AGENT_HANDOFF.md` à chaque livraison significative.

## 5. Qualité minimale

Pour l'API Rust, exécuter avant PR :

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Pour chaque client ajouté, configurer les contrôles équivalents de formatage, lint, types, tests et build. Une PR n'est pas considérée terminée si la CI n'est pas verte ou si les tests pertinents ne sont pas exécutés.

## 6. Compte rendu obligatoire à la fin d'une tâche

Fournir :
- objectif et périmètre réalisés ;
- fichiers et migrations modifiés ;
- décisions prises et hypothèses ;
- commandes de tests exécutées et résultats exacts ;
- CI/PR et état de fusion ;
- risques, limites et éléments non réalisés ;
- prochaine tâche recommandée.

Ne jamais déclarer un déploiement, une connexion Supabase ou une migration de production réussis sans preuve vérifiable.
