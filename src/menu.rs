// Étape 5 (Ali) : le menu du joueur et la lecture de ce qu'il tape.

use std::io::{self, Write};

use crate::affichage;
use crate::colon::{Colon, ColonClassique, ColonIngenieur, ColonJardinier};
use crate::construction::Construction;
use crate::mission::Mission;

// Pose une question et renvoie ce que le joueur a tapé, sans les espaces autour.
fn lire_texte(question: &str) -> String {
    print!("{} ", question);
    // si l'affichage immédiat échoue, ce n'est pas grave
    let _ = io::stdout().flush();

    let mut saisie = String::new();
    match io::stdin().read_line(&mut saisie) {
        // plus rien à lire (ou erreur) : on quitte au lieu de boucler sans fin
        Ok(0) | Err(_) => {
            println!("\nFin de la saisie, au revoir.");
            std::process::exit(0);
        }
        Ok(_) => saisie.trim().to_string(),
    }
}

// Redemande tant qu'on n'a pas un nombre entre min et max.
fn lire_choix(min: usize, max: usize) -> usize {
    loop {
        match lire_texte("Votre choix :").parse::<usize>() {
            Ok(n) if n >= min && n <= max => return n,
            _ => println!("Saisie invalide, tapez un nombre entre {} et {}.", min, max),
        }
    }
}

// Renvoie true si une construction a bien été lancée.
fn menu_construction(mission: &mut Mission) -> bool {
    let constructions = Construction::toutes();

    affichage::titre("Que construire ?");
    for (i, c) in constructions.iter().enumerate() {
        let etat = if mission.deja_lancee(*c) { " (déjà lancée)" } else { "" };
        println!("  {}. {} : {} kWh{}", i + 1, c.nom(), c.cout(), etat);
    }
    println!("  0. Retour");
    let choix = lire_choix(0, constructions.len());
    if choix == 0 {
        return false;
    }
    let construction = constructions[choix - 1];

    affichage::titre("Avec quel colon ?");
    for (i, colon) in mission.colons.iter().enumerate() {
        let etat = if colon.est_occupe() { " (occupé)" } else { "" };
        println!("  {}. {} ({}){}", i + 1, colon.nom(), colon.metier(), etat);
    }
    println!("  0. Retour");
    let numero = lire_choix(0, mission.colons.len());
    if numero == 0 {
        return false;
    }

    // les colons sont affichés à partir de 1 mais rangés à partir de 0
    match mission.commencer_construction(construction, numero - 1) {
        Ok(()) => {
            println!("C'est parti : {}.", construction.nom());
            true
        }
        Err(raison) => {
            println!("{}", raison);
            false
        }
    }
}

fn menu_nouveau_colon(mission: &mut Mission) {
    affichage::titre("Quel type de colon ?");
    println!("  1. Classique");
    println!("  2. Jardinier");
    println!("  3. Ingénieur");
    println!("  0. Retour");
    let choix = lire_choix(0, 3);
    if choix == 0 {
        return;
    }

    let mut nom = lire_texte("Son nom :");
    while nom.is_empty() {
        println!("Le nom ne peut pas être vide.");
        nom = lire_texte("Son nom :");
    }

    let colon: Box<dyn Colon> = match choix {
        1 => Box::new(ColonClassique::new(nom)),
        2 => Box::new(ColonJardinier::new(nom)),
        _ => Box::new(ColonIngenieur::new(nom)),
    };

    match mission.faire_venir_colon(colon) {
        Ok(()) => println!("Le colon est en route."),
        Err(raison) => println!("{}", raison),
    }
}

// La boucle principale : un tour = un jour.
pub fn lancer(mission: &mut Mission) {
    while mission.en_cours() {
        println!();
        mission.afficher();
        let mut a_construit = false;

        // le joueur fait ses choix jusqu'à ce qu'il passe au jour suivant
        loop {
            affichage::titre("Que faire ?");
            println!("  1. Construire");
            println!("  2. Faire venir un colon");
            println!("  3. Passer au jour suivant");

            match lire_choix(1, 3) {
                1 => {
                    if a_construit {
                        println!("Une seule construction par jour.");
                    } else {
                        a_construit = menu_construction(mission);
                    }
                }
                2 => menu_nouveau_colon(mission),
                _ => break,
            }
        }

        mission.simuler_jour();
    }

    mission.afficher_bilan();
}