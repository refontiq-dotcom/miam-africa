# Cahier des charges fonctionnel — Miam Africa

- **Version :** 0.1 — cadrage initial
- **État :** proposition structurée à valider
- **Produit :** Miam Africa
- **Slogan de travail :** Cuisinons l’Afrique ensemble !

## 1. Vision et objectifs

Miam Africa est une plateforme de cuisine africaine qui aide chacun à découvrir, préparer, conserver et transmettre des recettes. Le lancement prend appui sur la cuisine ivoirienne, sans enfermer le produit dans une seule région ou tradition.

Objectifs :
- centraliser des recettes fiables, illustrées et faciles à suivre ;
- rendre les contenus accessibles sur téléphone, tablette et ordinateur ;
- permettre aux utilisateurs de sauvegarder leurs recettes et de contribuer ;
- créer progressivement une communauté culinaire saine et bien modérée ;
- construire une base technique capable d'accueillir plusieurs pays, langues et volumes de contenus.

## 2. Publics et principes UX

Publics : personnes qui cuisinent au quotidien, débutants, familles, passionnés, cuisiniers expérimentés, créateurs de recettes et équipes éditoriales.

Principes d'expérience :
- mobile-first, rapide et utilisable avec une connexion limitée ;
- navigation explicite, libellés courts, pictogrammes accompagnés de texte ;
- contraste suffisant, tailles tactiles confortables et textes lisibles ;
- photos utiles sans rendre l'application lourde ;
- parcours de recette simple, sans jargon technique ;
- états vides, erreurs et confirmations compréhensibles ;
- accessibilité clavier et lecteur d'écran sur les interfaces compatibles.

Direction de marque retenue : populaire africaine, chaleureuse, colorée, joyeuse et inclusive. Palette de travail : orange mangue, jaune soleil, vert naturel et crème. Les couleurs et le système visuel définitifs seront validés avec l'identité de marque.

## 3. Périmètre fonctionnel

### 3.1 Socle de lancement (MVP)

1. **Accueil**
   - recettes mises en avant et nouveautés ;
   - accès rapide aux catégories ;
   - recherche visible ;
   - sélections éditoriales configurables.

2. **Catalogue et catégories**
   - catégories initiales : sauces, accompagnements, grillades, boissons, gourmandises et desserts ;
   - navigation par catégorie et sous-catégorie ;
   - pagination ou chargement progressif ;
   - filtres simples : temps, difficulté, régime ou occasion lorsque les données sont disponibles.

3. **Recherche**
   - recherche par nom de recette ;
   - recherche par ingrédient ;
   - filtres combinables ;
   - résultats avec image, titre, durée et catégorie ;
   - état sans résultat avec possibilité d'effacer les filtres.

4. **Fiche recette**
   - titre, description, photo principale et auteur/source ;
   - portions, temps de préparation, temps de cuisson et difficulté ;
   - ingrédients avec quantités et unités ;
   - étapes numérotées et illustrées si disponibles ;
   - conseils, variantes, allergènes et informations nutritionnelles uniquement si vérifiés ;
   - partage par lien ;
   - ajout/retrait des favoris pour les utilisateurs connectés.

5. **Favoris**
   - ajout et retrait d'une recette ;
   - liste des favoris du compte ;
   - synchronisation entre appareils après connexion ;
   - parcours invité à définir : les favoris locaux pourront être conservés puis fusionnés à la connexion si cela est validé.

6. **Comptes et profils**
   - inscription, connexion, déconnexion et récupération de compte via Supabase Auth ;
   - profil minimal : nom public, avatar facultatif, biographie facultative ;
   - paramètres de langue et de confidentialité ;
   - suppression de compte et traitement des données associés.

7. **Contribution de recettes**
   - formulaire de soumission : titre, catégorie, description, portions, durées, ingrédients, étapes et photos ;
   - sauvegarde en brouillon ;
   - soumission pour modération ;
   - suivi du statut : brouillon, soumis, à corriger, approuvé, refusé ou archivé ;
   - retour éditorial en cas de correction nécessaire.
   - La soumission ne dépendra pas de Facebook : elle sera native à Miam Africa.

8. **Administration éditoriale**
   - créer, modifier, publier, dépublier et archiver une recette ;
   - gérer catégories, tags, auteurs et médias ;
   - examiner les contributions ;
   - gérer les signalements et les comptes selon les permissions ;
   - journaliser les actions sensibles.

9. **À propos et aide**
   - présentation du projet ;
   - contact/support ;
   - règles de communauté, confidentialité et conditions d'utilisation.

### 3.2 Évolutions après le MVP

- ajustement automatique des quantités selon le nombre de portions ;
- mode cuisine pas-à-pas avec écran toujours lisible ;
- listes de courses générées depuis une recette ou plusieurs recettes ;
- notes et commentaires, avec signalement et modération ;
- évaluations et avis, sous réserve d'une politique anti-abus ;
- pages de créateurs, abonnements à des auteurs et collections ;
- suggestions selon les ingrédients disponibles ;
- recommandations personnalisées ;
- vidéos courtes et médias enrichis ;
- nutrition et calories à partir de données fiables, jamais présentées comme des mesures exactes si elles sont estimées ;
- langues supplémentaires, dont des langues africaines selon disponibilité de traductions validées ;
- contenus hors ligne et synchronisation ;
- partenariats ou services commerciaux éventuels, à cadrer séparément.

L'assistant IA, le commerce alimentaire, la commande de repas et la monétisation ne font pas partie du MVP. Ils nécessitent des décisions produit, économiques, juridiques et de sécurité distinctes.

## 4. Règles métier

- Une recette publiée doit avoir un titre, une catégorie, une liste d'ingrédients et au moins une étape.
- Une recette peut avoir plusieurs images, mais une image principale est désignée.
- Les unités et quantités doivent être structurées, pas uniquement intégrées dans un texte libre.
- Une recette soumise par un membre n'est pas publique avant approbation.
- L'auteur ne peut modifier directement une version déjà publiée sans repasser par le processus éditorial, selon les permissions définies.
- Les contenus copiés sans autorisation ou sans attribution requise ne sont pas publiés.
- Les informations allergènes et nutritionnelles doivent être sourcées ou clairement signalées comme non renseignées.
- Les rôles sont appliqués côté serveur ; masquer un bouton dans l'interface ne constitue pas un contrôle d'accès.

## 5. Rôles et permissions

- **Visiteur :** consulter les recettes publiques, catégories et recherche.
- **Membre :** gérer son profil, ses favoris, ses brouillons et ses soumissions.
- **Éditeur :** créer et modifier les recettes éditoriales, traiter les soumissions.
- **Modérateur :** examiner les contributions et signalements, appliquer les règles de communauté.
- **Administrateur :** gérer les rôles, paramètres et contenus globaux.

Les permissions devront être détaillées dans une matrice d'accès et testées dans l'API et la base de données.

## 6. Contenu initial et migration

Le produit reprend les grandes fonctions observées dans Ivoire Bouffe : catégories culinaires, catalogue, recherche, détail avec ingrédients et préparation, favoris et contribution de recettes.

L'inventaire exhaustif des écrans, recettes, champs et règles de l'APK version 1.1 reste à confirmer par une inspection technique de l'APK original. Les nombres de recettes ou d'images ne seront pas considérés comme définitifs avant déduplication et vérification éditoriale.

Les contenus et médias seront recréés ou importés uniquement si les droits d'utilisation sont établis. Le code et les ressources propriétaires de l'application d'origine ne seront pas copiés.

## 7. Exigences non fonctionnelles

- sécurité par défaut, validation serveur et contrôle d'accès par rôle ;
- API versionnée et documentée ;
- performances mesurées sur appareils Android modestes et réseaux mobiles ;
- images redimensionnées et optimisées, chargement différé ;
- sauvegardes et stratégie de restauration PostgreSQL ;
- observabilité sans journaliser mots de passe, jetons ou données sensibles ;
- tests automatisés pour les règles métier critiques ;
- conformité aux exigences applicables de protection des données et de droits sur les contenus ;
- architecture évolutive sans microservices prématurés.

## 8. Indicateurs de réussite

À instrumenter après définition des seuils :
- recherches aboutissant à l'ouverture d'une recette ;
- taux d'ajout aux favoris ;
- recettes consultées et retours des utilisateurs ;
- soumissions approuvées et délai de modération ;
- stabilité, temps de réponse API et temps d'affichage ;
- rétention et usage récurrent.

## 9. Décisions à valider avant le lancement public

- nom, marque, domaine et disponibilité juridique de Miam Africa ;
- pays et zone de lancement ;
- règles exactes de comptes et favoris invités ;
- politique de modération et délais de traitement ;
- droits et provenance du catalogue initial ;
- langues effectivement disponibles ;
- modèle économique éventuel et politique de publicité ;
- conditions d'utilisation, confidentialité et durée de conservation.

## 10. Critères d'acceptation du MVP

Le MVP est acceptable lorsque :
- un visiteur peut parcourir les catégories, rechercher et consulter une recette ;
- un membre peut s'inscrire, se connecter et gérer ses favoris ;
- un membre peut soumettre une recette et suivre son statut ;
- un éditeur/modérateur autorisé peut examiner et publier une soumission ;
- les accès non autorisés sont refusés côté API et base ;
- les parcours principaux sont couverts par des tests automatisés ;
- le Web et les applications mobiles consomment la même API métier documentée.
