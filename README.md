# Miam Africa

**Cuisinons l’Afrique ensemble !**

Miam Africa est une plateforme dédiée aux recettes africaines, à la transmission du patrimoine culinaire et au partage entre passionnés. Le projet démarre en Côte d’Ivoire avec une ambition panafricaine.

## Applications et technologies

- **API :** Rust, Axum, SQLx
- **Base de données :** PostgreSQL, gérée via Supabase
- **Web :** Next.js et TypeScript
- **Mobile :** React Native et Expo
- **API hosting :** Render
- **Web hosting :** Vercel

## Démarrage du backend

Voir [services/api/README.md](services/api/README.md) pour lancer l’API Rust, ses endpoints de santé et les vérifications locales.

## Documentation et passation

- [Instructions pour les agents IA](AGENTS.md)
- [Passation de projet et prochaines tâches](docs/AGENT_HANDOFF.md)
- [Journal des décisions](docs/DECISIONS.md)

## Documentation produit et technique

- [Spécification produit](docs/PRODUCT_SPEC.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Feuille de route](docs/ROADMAP.md)
- [Contribution](CONTRIBUTING.md)

## Principes

- Préserver les fonctionnalités validées et livrer progressivement.
- Garder une expérience visuelle simple, chaleureuse et accessible.
- Centraliser les règles métier et les autorisations dans l’API.
- Respecter les droits sur les recettes, textes et médias.
- Tester chaque évolution avant sa mise en production.

## État du projet

Les fondations documentaires et le premier socle de l’API Rust sont présents sur `develop`. La CI Rust valide le formatage, Clippy et les tests. Les clients web et mobile, la connexion à un projet Supabase réel et les déploiements restent à réaliser. Consultez `docs/AGENT_HANDOFF.md` pour l’état vérifié et la prochaine tâche.

## Langues

Français en premier, anglais ensuite, puis langues africaines selon les besoins.

---

© Miam Africa
