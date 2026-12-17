// Une installation produit quelque chose et consomme de l'énergie.

use crate::ressources::Ressources;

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
        println!(
            "  - {:<18} produit (eau {} L, nourriture {} kg, énergie {} kWh), coûte {} kWh / jour",
            self.nom,
            self.production.eau,
            self.production.nourriture,
            self.production.energie,
            self.consommation.energie
        );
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
