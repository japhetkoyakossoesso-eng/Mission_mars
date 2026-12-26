// Une installation produit quelque chose et consomme de l'énergie.

use crate::ressources::Ressources;
use crate::traits::{Consommateur, Producteur};

#[derive(Debug)]
pub struct Installation {
    pub nom: String,
    pub production: Ressources,   // par jour
    pub consommation: Ressources, // par jour
}

impl Installation {
    pub fn new(nom: String, production: Ressources, consommation: Ressources) -> Self {
        Installation { nom, production, consommation }
    }

    // les 3 installations qu'on a au début (voir le sujet)

    pub fn panneaux_solaires() -> Self {
        Installation::new(
            "Panneaux solaires".to_string(),
            Ressources::new(0.0, 0.0, 35.0),
            Ressources::vide(),
        )
    }

    pub fn recycleur_eau() -> Self {
        Installation::new(
            "Recycleur d'eau".to_string(),
            Ressources::new(12.0, 0.0, 0.0),
            Ressources::new(0.0, 0.0, 3.0),
        )
    }

    pub fn serre_agricole() -> Self {
        Installation::new(
            "Serre agricole".to_string(),
            Ressources::new(0.0, 3.0, 0.0),
            Ressources::new(0.0, 0.0, 5.0),
        )
    }

    pub fn afficher(&self) {
        // chaque installation produit une seule ressource
        let produit;
        if self.production.eau > 0.0 {
            produit = format!("{} L d'eau", self.production.eau);
        } else if self.production.nourriture > 0.0 {
            produit = format!("{} kg de nourriture", self.production.nourriture);
        } else {
            produit = format!("{} kWh", self.production.energie);
        }

        // {:<20} complète avec des espaces pour aligner les colonnes
        if self.consommation.energie > 0.0 {
            println!("  {:<20}{:<22}coûte {} kWh", self.nom, produit, self.consommation.energie);
        } else {
            println!("  {:<20}{}", self.nom, produit);
        }
    }
}

impl Producteur for Installation {
    fn production(&self) -> Ressources {
        self.production
    }
}

impl Consommateur for Installation {
    fn consommation(&self) -> Ressources {
        self.consommation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_installations_depart() {
        assert_eq!(Installation::panneaux_solaires().production.energie, 35.0);
        assert_eq!(Installation::recycleur_eau().production.eau, 12.0);
        assert_eq!(Installation::serre_agricole().production.nourriture, 3.0);
    }
}
