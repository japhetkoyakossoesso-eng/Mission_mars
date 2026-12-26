// La base garde les stocks et les installations.
// Pour le bonus, on met chaque installation dans le tas avec Box.

use crate::affichage;
use crate::installation::Installation;
use crate::regles;
use crate::ressources::Ressources;
use crate::traits::{Consommateur, Producteur};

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

    pub fn production_totale(&self) -> Ressources {
        let mut total = Ressources::vide();
        for inst in &self.installations {
            total.ajouter(&inst.production());
        }
        total
    }

    pub fn consommation_installations(&self) -> Ressources {
        let mut total = Ressources::vide();
        for inst in &self.installations {
            total.ajouter(&inst.consommation());
        }
        total
    }

    pub fn afficher(&self) {
        affichage::titre("Nos réserves");
        self.stocks.afficher();
        affichage::titre("Ce qui tourne dans la base (par jour)");
        for inst in &self.installations {
            inst.afficher();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_totale_au_depart() {
        let p = Base::new().production_totale();
        assert_eq!((p.eau, p.nourriture, p.energie), (12.0, 3.0, 35.0));
    }

    #[test]
    fn consommation_des_installations_au_depart() {
        assert_eq!(Base::new().consommation_installations().energie, 8.0);
    }
}