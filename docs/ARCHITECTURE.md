# Architecture technique — Miam Africa

- **Version :** 0.1
- **État :** architecture cible proposée

## 1. Vue d'ensemble

Architecture modulaire, avec un backend Rust central et des clients Web et mobiles séparés.

```text
Web (Next.js / TypeScript)       Mobile (React Native / Expo)
              \                   /
               \                 /
                API HTTPS versionnée
                         |
                  Rust + Axum
             domaines métier modulaires
                         |
              PostgreSQL (Supabase)
                |              |
          Supabase Auth   Supabase Storage
```

Le backend Rust est la source de vérité des règles métier. Les clients ne doivent pas accéder directement aux tables métier pour contourner les validations de l'API. Supabase fournit les services managés retenus, mais les opérations sensibles passent par l'API Rust.

## 2. Technologies retenues

| Couche | Technologie | Responsabilité |
|---|---|---|
| API | Rust, Axum | règles métier, endpoints, validation |
| Accès SQL | SQLx | requêtes PostgreSQL typées et migrations |
| Base | PostgreSQL via Supabase | données relationnelles |
| Auth | Supabase Auth | identité, sessions et récupération |
| Médias | Supabase Storage | photos et fichiers publics/privés |
| Web | Next.js, TypeScript | site public et interface d'administration |
| Mobile | React Native, Expo, TypeScript | Android et iOS |
| Hébergement API | Render | service Rust |
| Hébergement Web | Vercel | application Next.js |
| Qualité | cargo fmt, clippy, tests Rust, TypeScript, ESLint | contrôle qualité |

Les versions exactes seront fixées dans les manifestes au démarrage du code et mises à jour de manière contrôlée.

## 3. Organisation du dépôt cible

```text
miam-africa/
├── apps/
│   ├── web/                 # Next.js
│   └── mobile/              # Expo Android/iOS
├── services/
│   └── api/                 # Rust + Axum
├── packages/
│   └── contracts/           # schémas/types partagés si pertinent
├── docs/
│   ├── PRODUCT_SPEC.md
│   ├── ARCHITECTURE.md
│   └── ROADMAP.md
├── infra/
│   └── supabase/
│       ├── migrations/
│       └── config.toml
├── .github/
│   └── workflows/
├── CONTRIBUTING.md
├── README.md
└── .gitignore
```

Ne pas créer un package partagé artificiel : les contrats partagés seront ajoutés lorsque leur format et leur génération seront décidés.

## 4. Modules métier Rust

Le monolithe modulaire est privilégié au départ. Chaque domaine garde ses modèles, validations, services et accès aux données.

- **identity** : utilisateurs, profils et liaison avec l'identité Supabase ;
- **catalog** : catégories, tags et navigation ;
- **recipes** : recettes, ingrédients, étapes, portions et publication ;
- **search** : recherche textuelle et filtres ;
- **favorites** : favoris par utilisateur ;
- **submissions** : brouillons et soumissions communautaires ;
- **moderation** : décisions éditoriales, signalements et historique ;
- **media** : métadonnées et règles de stockage des images ;
- **admin** : opérations réservées aux rôles privilégiés ;
- **health** : santé et disponibilité du service.

Les modules peuvent être regroupés dans un binaire unique au lancement. Pas de microservices avant qu'un besoin opérationnel mesuré le justifie.

## 5. Modèle de données initial

Tables indicatives, à préciser dans les migrations :

- `profiles` : id UUID lié à l'identité Auth, nom public, avatar, biographie, langue, dates ;
- `roles` et `profile_roles` : rôles et attribution ;
- `categories` : nom, slug, description, ordre, état ;
- `recipes` : auteur, titre, slug, description, catégorie, portions, temps, difficulté, statut, dates ;
- `recipe_translations` : langue, titre et contenus traduits si le modèle multilingue est activé ;
- `ingredients` : référentiel d'ingrédients et libellés ;
- `recipe_ingredients` : recette, ingrédient, quantité, unité, note et ordre ;
- `recipe_steps` : recette, instruction, média facultatif, ordre ;
- `recipe_media` : chemin Storage, type, texte alternatif, ordre, auteur et droits/source ;
- `favorites` : utilisateur, recette, date ;
- `recipe_submissions` : auteur, payload ou relation à une recette brouillon, statut et retour éditorial ;
- `moderation_events` : acteur, action, objet, motif et date ;
- `reports` : signalements et traitement.

Contraintes :
- UUID pour les identifiants exposés ;
- clés étrangères et contraintes d'unicité ;
- index sur slugs, statuts, catégories, relations de favoris et champs de recherche ;
- dates stockées en UTC ;
- quantités numériques décimales avec unité explicite ;
- suppression logique seulement lorsqu'elle répond à un besoin métier, pas systématiquement.

Le modèle final devra être validé avant la première migration de production.

## 6. Contrat API

- Préfixe : `/api/v1`.
- JSON UTF-8 ; erreurs normalisées avec code stable et message exploitable.
- Pagination cohérente (curseur ou page/limite, à choisir avant implémentation).
- Validation de toutes les entrées côté serveur.
- OpenAPI généré ou maintenu à jour.
- Idempotence pour les opérations où une répétition réseau pourrait créer des doublons.
- Limitation de débit sur authentification, recherche coûteuse et soumissions.

Endpoints indicatifs :
- `GET /api/v1/categories`
- `GET /api/v1/recipes`
- `GET /api/v1/recipes/{slug}`
- `GET /api/v1/search`
- `GET|POST|DELETE /api/v1/me/favorites`
- `GET|POST /api/v1/me/submissions`
- `POST /api/v1/admin/recipes`
- `POST /api/v1/admin/submissions/{id}/decision`

Les endpoints définitifs dépendront des contrats de données et des règles d'autorisation.

## 7. Authentification et autorisation

- Supabase Auth gère l'identité et les flux de connexion.
- Le client transmet un jeton d'accès ; l'API Rust le vérifie cryptographiquement selon la configuration officielle du projet.
- Ne jamais faire confiance à un rôle fourni uniquement par le client.
- Les opérations éditoriales vérifient les permissions côté serveur.
- Les clés de service Supabase ne sont jamais embarquées dans le Web public ou les applications mobiles.
- Activer et tester les politiques RLS comme défense en profondeur.
- Définir les flux de suppression et d'export des données personnelles.

## 8. Médias

- Téléversement contrôlé, limites de taille et de type MIME ;
- validation du contenu réel du fichier, pas seulement de son extension ;
- génération de variantes optimisées et miniatures ;
- noms de fichiers non prévisibles ;
- stockage des crédits, autorisations et textes alternatifs ;
- éviter de rendre publics les médias soumis avant modération si leur confidentialité l'exige.

## 9. Sécurité et confidentialité

- secrets dans les variables d'environnement du fournisseur, jamais dans Git ;
- fichier `.env.example` avec noms et valeurs fictives uniquement ;
- TLS, CORS limité aux origines attendues et cookies sécurisés si utilisés ;
- requêtes SQL paramétrées via SQLx ;
- validation, taille maximale des requêtes et protection contre abus ;
- journaux sans jetons, mots de passe ni données personnelles inutiles ;
- dépendances auditées et mises à jour planifiées ;
- sauvegardes et tests de restauration ;
- politique de conservation et suppression à définir.

## 10. Environnements et déploiement

- **local** : développement et tests ;
- **staging** : validation intégrée sur données non sensibles ;
- **production** : données réelles, accès restreints et sauvegardes.

Render héberge l'API Rust ; Vercel héberge le Web ; Supabase fournit PostgreSQL, Auth et Storage. Les secrets et projets Supabase doivent être séparés par environnement.

## 11. Stratégie de tests

- tests unitaires Rust pour les règles métier ;
- tests d'intégration avec PostgreSQL ;
- tests d'autorisation et de permissions ;
- tests de contrat API ;
- tests Web et mobile sur les parcours critiques ;
- tests de migration sur une base temporaire ;
- tests de sécurité des téléversements ;
- vérification build, formatage et lint en CI.

## 12. Décisions techniques encore ouvertes

- stratégie de vérification des JWT Supabase (JWKS/algorithmes et rotation) ;
- pagination et moteur de recherche ;
- génération des contrats TypeScript depuis OpenAPI ;
- stockage local et synchronisation des favoris invités ;
- pipeline de transformation des images ;
- stratégie exacte de traduction ;
- notifications push et e-mail ;
- métriques et outil d'observabilité.

Ces décisions seront prises avant l'implémentation des modules concernés, avec priorité à la simplicité opérationnelle.
