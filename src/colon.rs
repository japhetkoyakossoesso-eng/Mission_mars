// Pour l'instant un colon c'est juste un nom et ce qu'il consomme.
// A l'étape 4 on en fera un trait (classique, jardinier, ingénieur).

use crate::regles;
use crate::ressources::Ressources;

#[derive(Debug)]
pub struct Colon {
    pub nom: String,
    pub consommation: Ressources, // par jour
}

impl Colon {
    // colon classique : 3 L d'eau et 0.8 kg de nourriture par jour
    pub fn new(nom: String) -> Self {
        Colon {
            nom,
            consommation: Ressources::new(
                regles::EAU_PAR_COLON,
                regles::NOURRITURE_PAR_COLON,
                0.0,
            ),
        }
    }

    pub fn afficher(&self) {
        println!(
            "  - {:<10} consomme {} L d'eau et {} kg de nourriture / jour",
            self.nom, self.consommation.eau, self.consommation.nourriture
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consommation_colon_classique() {
        let c = Colon::new("Test".to_string());
        assert_eq!(c.consommation.eau, 3.0);
        assert_eq!(c.consommation.nourriture, 0.8);
    }
}
