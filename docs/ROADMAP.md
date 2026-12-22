# Feuille de route — Miam Africa

La feuille de route est progressive. Chaque phase doit être démontrée et testée avant d'élargir le périmètre.

## Phase 0 — Cadrage et fondations
- [x] Dépôt GitHub créé et renommé `miam-africa`
- [x] Branche `develop` créée
- [x] Vision produit et périmètre initial documentés
- [x] Architecture cible documentée
- [ ] Valider le cahier des charges avec le décisionnaire
- [ ] Inspecter l'APK original version 1.1 et établir l'inventaire fonctionnel vérifié
- [ ] Vérifier droits et provenance des contenus/médias
- [ ] Définir les conventions de nommage, commits et PR

## Phase 1 — Socle technique
- [x] Initialiser le workspace Cargo et le service API Rust/Axum
- [x] Ajouter configuration, journalisation, arrêt gracieux et endpoints health/readiness
- [x] Préparer SQLx et la première migration PostgreSQL
- [x] Ajouter Dockerfile et CI Rust (format, Clippy, tests)
- [ ] Créer les applications web et mobile dans le monorepo
- [ ] Connecter Supabase Auth et Storage de manière sécurisée
- [ ] Créer les environnements local et staging
- [ ] Ajouter OpenAPI et définir les contrats d'erreurs et de pagination

## Phase 2 — Catalogue de recettes
- [ ] Modèle de catégories, recettes, ingrédients, étapes et médias
- [ ] Endpoints publics catalogue et fiche recette
- [ ] Interface Web et mobile d'accueil et de catégories
- [ ] Recherche par nom, catégorie et ingrédient
- [ ] Optimisation des images et chargement progressif
- [ ] Tests d'intégration du catalogue

## Phase 3 — Comptes et contributions
- [ ] Inscription, connexion et profil
- [ ] Favoris synchronisés
- [ ] Brouillons et soumission de recettes
- [ ] Interface d'administration éditoriale
- [ ] Workflow de modération et journal d'événements
- [ ] Tests d'accès par rôle

## Phase 4 — Expérience de cuisine
- [ ] Ajustement des portions et quantités
- [ ] Mode pas-à-pas
- [ ] Partage de recettes
- [ ] Accessibilité et performances sur appareils modestes
- [ ] Tests utilisateurs et corrections UX

## Phase 5 — Préparation au lancement
- [ ] Politique de confidentialité et conditions d'utilisation
- [ ] Audit sécurité et dépendances
- [ ] Sauvegarde et test de restauration
- [ ] Monitoring, alertes et journalisation
- [ ] Tests Android/iOS/Web sur appareils et navigateurs cibles
- [ ] Publication progressive et collecte de retours

## Phase 6 — Évolutions
À prioriser selon les retours : commentaires, évaluations, listes de courses, collections, profils de créateurs, suggestions par ingrédients, langues supplémentaires, vidéos, hors-ligne et recommandations.

## Règles de livraison

- Travailler sur `develop`, jamais directement sur `main` pour les évolutions courantes.
- Une branche de fonctionnalité par changement cohérent si le chantier devient conséquent.
- Chaque PR décrit le besoin, les changements, les tests et les risques.
- Ne pas fusionner si la CI échoue ou si une règle métier critique n'est pas testée.
- Les migrations sont relues et testées avant toute mise en production.
- Pas de secrets, données réelles ou fichiers binaires volumineux dans Git.
