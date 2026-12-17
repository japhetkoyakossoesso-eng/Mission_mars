// La base garde les stocks et les installations.
// Pour le bonus, on met chaque installation dans le tas avec Box.

use crate::installation::Installation;
use crate::regles;
use crate::ressources::Ressources;

#[derive(Debug)]
pub struct Base {
    pub stocks: Ressources,
    pub installations: Vec<Box<Installation>>,
}

impl Base {
    // au début : les stocks de départ et les 3 installations
    pub fn new() -> Self {
        let mut installations = Vec::new();
        installations.push(Box::new(Installation::panneaux_solaires()));
        installations.push(Box::new(Installation::recycleur_eau()));
        installations.push(Box::new(Installation::serre_agricole()));

        Base {
            stocks: Ressources::new(
                regles::EAU_INITIALE,
                regles::NOURRITURE_INITIALE,
                regles::ENERGIE_INITIALE,
            ),
            installations,
        }
    }

    pub fn afficher(&self) {
        println!("Stocks :");
        self.stocks.afficher();
        println!("Installations ({}) :", self.installations.len());
        for inst in &self.installations {
            inst.afficher();
        }
    }
}
