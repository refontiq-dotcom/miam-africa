# Contribuer à Miam Africa

## Langue et qualité

La documentation produit est rédigée en français. Le code, les identifiants techniques et les messages de commit utilisent l'anglais lorsque cela améliore la cohérence de l'écosystème.

## Workflow Git

- `main` : branche stable, destinée aux versions validées.
- `develop` : intégration des travaux en cours.
- branches courtes : `feat/<sujet>`, `fix/<sujet>`, `docs/<sujet>`, `chore/<sujet>`.
- Les changements passent par Pull Request vers `develop`.
- La fusion de `develop` vers `main` intervient après validation et tests.

Ne jamais pousser directement sur `main` pour un développement ordinaire.

## Commits

Utiliser des messages courts et explicites, de préférence selon Conventional Commits :

- `feat: add recipe search filters`
- `fix: prevent duplicate favorites`
- `docs: clarify moderation workflow`
- `test: cover recipe publication permissions`

## Règles de conception

1. Préférer une solution simple à une abstraction prématurée.
2. Garder les règles métier dans l'API Rust, pas dans les composants d'interface.
3. Ne jamais exposer de secret ou de clé de service dans un client.
4. Valider les entrées et les permissions côté serveur.
5. Écrire des tests pour les règles métier et les accès.
6. Documenter toute décision qui modifie les contrats ou le modèle de données.
7. Préserver les fonctionnalités validées ; toute suppression fonctionnelle doit être justifiée et approuvée.

## Avant une Pull Request

- vérifier le formatage et le lint ;
- exécuter les tests concernés ;
- vérifier les migrations et les permissions ;
- mettre à jour la documentation ;
- décrire les risques et les étapes de vérification.

Les commandes précises seront ajoutées avec l'initialisation de chaque application et service.
