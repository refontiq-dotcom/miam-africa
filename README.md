# Miam Africa

**Cuisinons l’Afrique ensemble !**

Miam Africa est une plateforme culinaire dédiée à la découverte, à la transmission et au partage des cuisines africaines, avec un ancrage initial en Côte d’Ivoire et une ambition panafricaine.

Le projet vise Android, iOS et le Web. Il reconstruit les usages essentiels de l’application Ivoire Bouffe — découverte de recettes, catégories, recherche, favoris et contributions de la communauté — dans une expérience moderne, accessible et évolutive.

## Vision produit

- Rendre les recettes africaines faciles à découvrir, comprendre et cuisiner.
- Préserver et transmettre les savoir-faire culinaires.
- Permettre aux cuisiniers et passionnés de publier leurs recettes.
- Construire une communauté fiable autour de contenus modérés et de qualité.
- Concevoir une plateforme multilingue, mobile-first et adaptée aux usages et budgets locaux.

## Plateformes

- Android et iOS : React Native avec Expo.
- Web : Next.js et TypeScript.
- API métier : Rust avec Axum.
- Données : PostgreSQL, avec Supabase pour les services managés retenus (base, authentification et stockage).

## Documentation

- [Cahier des charges fonctionnel](docs/PRODUCT_SPEC.md)
- [Architecture technique](docs/ARCHITECTURE.md)
- [Feuille de route](docs/ROADMAP.md)
- [Guide de contribution](CONTRIBUTING.md)

## Principes de développement

1. Préserver les fonctionnalités métier validées avant d’ajouter des nouveautés.
2. Privilégier une interface simple, visuelle et compréhensible par tous.
3. Séparer clairement l’API métier Rust des clients Web et mobiles.
4. Protéger les données personnelles et modérer les contenus communautaires.
5. Livrer par étapes testées, documentées et réversibles.

## Statut

**Phase : cadrage et fondations.** Les spécifications sont en cours de formalisation. Les fonctionnalités, règles métier et choix techniques restent soumis à validation avant leur implémentation.

## Langues initiales

Français d’abord, anglais ensuite. Les langues africaines pourront être ajoutées progressivement après définition des contenus et des besoins de traduction.

---

© Miam Africa — Projet en construction.
