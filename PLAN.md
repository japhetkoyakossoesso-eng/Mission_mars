# Notre plan de travail

On fait le projet étape par étape. On ne passe à la suite que quand
l'étape d'avant compile, que ses tests passent et qu'elle est sur GitHub.

## Planning

On doit rendre le projet le vendredi 15 janvier.

| Pour le | Quoi | Qui |
|---|---|---|
| dim. 27 déc. | Étape 2 : les calculs (`ressources.rs`, `base.rs`) | Ali |
| mer. 30 déc. | Étape 2 : `simuler_jour` et ses tests | Japhet |
| dim. 3 janv. | Étape 3 : les 365 jours et le bilan | Japhet |
| jeu. 7 janv. | Étape 4 : traits, colons, constructions | Japhet |
| dim. 10 janv. | Étape 5 : l'arrivée des nouveaux colons (`mission.rs`) | Japhet |
| dim. 10 janv. | Étape 5 : le menu et ses tests | Ali |
| mer. 13 janv. | Étape 6 : doc (Ali), tests de simulation (Japhet), README (ensemble) | Tous les deux |
| jeu. 14 janv. | Dernière relecture | Tous les deux |
| ven. 15 janv. | Rendu | Tous les deux |

## Étape 0 : mise en place
- [x] Créer le projet avec `cargo new dernier_souffle`
- [x] Découper en modules : `regles`, `ressources`, `colon`, `installation`, `base`, `mission`
- [x] Créer le dépôt GitHub `Mission_mars` et y pousser le code

## Étape 1 : les structures de base
- [x] Structs `Ressources`, `Colon`, `Installation`, `Base`, `Mission`
- [x] Enum `EtatMission` (EnCours, Reussie, Echouee(cause))
- [x] Mettre tous les chiffres du sujet dans `regles.rs`
- [x] Afficher les stocks initiaux, les 6 colons et les 3 installations
- [x] Premiers tests unitaires

## Étape 2 : simuler une journée
- [x] Calculer la production totale des installations
- [x] Calculer la consommation (colons + 25 kWh de la base + installations)
- [x] Vérifier que les stocks suffisent, sinon noter les ressources manquantes
- [x] Mettre à jour les stocks sans jamais passer en négatif
- [x] Tests : consommation de l'équipage, production, bilan d'une journée

## Étape 3 : simuler toute la mission
- [x] Boucle jour après jour jusqu'à 365 jours ou un échec
- [x] Bilan final : résultat, jours terminés, stocks finaux, cause de l'échec
- [x] Vérifier que la configuration de départ échoue avant 365 jours
- [x] Tests : échec avec réserves faibles, réussite à 365 jours

## Étape 4 : traits et types de colons
- [x] Traits `Consommateur` et `Producteur`
- [x] Trait `Colon` + `ColonClassique`, `ColonJardinier`, `ColonIngenieur`
- [x] Constructions : extracteur d'eau, extension de serre, panneaux supplémentaires
      (coût en énergie, durée de construction, une seule fois chacune)
- [x] Stockage polymorphe dans le tas : `Vec<Box<dyn Colon>>`

## Étape 5 : les choix du joueur
- [x] Faire venir un nouveau colon (arrive après 30 jours, un par jour maximum)
- [ ] Menu texte chaque jour : construire (et choisir le colon), appeler un nouveau colon ou passer
- [ ] Refuser une construction déjà faite, trop chère ou un colon déjà occupé
- [ ] Gérer les saisies invalides (vide, texte, choix inexistant) sans planter
- [ ] Tests : refus de construction, plusieurs installations en même temps

## Étape 6 : ce qu'il faut rendre
- [ ] README : compilation, lancement, fonctionnalités, choix de conception
- [ ] Description de l'architecture (structs, responsabilités, traits)
- [ ] Tests d'intégration dans le dossier `tests/`
- [ ] Exemple de simulation commenté (réussie ou échouée)

## Bonus
- [x] Colons et installations dans le tas avec `Box` (bonus, 2 points max)
- [ ] Si on a le temps : événements au hasard, pannes, comparer des stratégies

## Qui fait quoi

### Japhet
- `mission.rs` : simuler une journée, la boucle des 365 jours et le bilan (étapes 2 et 3)
- `mission.rs` aussi : l'arrivée des nouveaux colons (étape 5)
- `traits.rs` et `colon.rs` : les traits et les 3 types de colons avec `Box<dyn Colon>` (étape 4)
- `construction.rs` : les constructions, leur coût et leur durée (étape 4)
- `tests/simulation.rs`

### Ali
- `ressources.rs`, `base.rs` et `installation.rs`
- `menu.rs` : le menu du joueur et les saisies (étape 5)
- `tests/joueur.rs`
- `doc/architecture.md` et `doc/exemple_partie.md`

### Tous les deux
- `regles.rs`, `main.rs`, `lib.rs`, le README et ce PLAN
- Chacun relit le code de l'autre avant de le mettre sur GitHub
