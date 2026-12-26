// Les constructions que le joueur peut lancer : leur coût, leur durée
// et l'installation qu'on obtient à la fin.

use crate::installation::Installation;
use crate::regles;
use crate::ressources::Ressources;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Construction {
    ExtracteurEau,
    ExtensionSerre,
    PanneauxSupplementaires,
}

impl Construction {
    // la liste complète, pratique pour faire une boucle dessus
    pub fn toutes() -> Vec<Construction> {
        vec![
            Construction::ExtracteurEau,
            Construction::ExtensionSerre,
            Construction::PanneauxSupplementaires,
        ]
    }

    pub fn nom(&self) -> &str {
        match self {
            Construction::ExtracteurEau => "Extracteur d'eau",
            Construction::ExtensionSerre => "Extension de serre",
            Construction::PanneauxSupplementaires => "Panneaux en plus",
        }
    }

    // énergie à payer tout de suite, en kWh
    pub fn cout(&self) -> f64 {
        match self {
            Construction::ExtracteurEau => regles::COUT_EXTRACTEUR,
            Construction::ExtensionSerre => regles::COUT_EXTENSION_SERRE,
            Construction::PanneauxSupplementaires => regles::COUT_PANNEAUX_SUP,
        }
    }

    // durée normale en jours (certains colons vont plus vite, voir colon.rs)
    pub fn duree(&self) -> u32 {
        match self {
            Construction::ExtracteurEau => regles::DUREE_EXTRACTEUR,
            Construction::ExtensionSerre => regles::DUREE_EXTENSION_SERRE,
            Construction::PanneauxSupplementaires => regles::DUREE_PANNEAUX_SUP,
        }
    }

    // ce qu'on ajoute à la base quand c'est fini
    pub fn installation(&self) -> Installation {
        let production;
        let consommation;
        match self {
            Construction::ExtracteurEau => {
                production = Ressources::new(8.0, 0.0, 0.0);
                consommation = Ressources::new(0.0, 0.0, 6.0);
            }
            Construction::ExtensionSerre => {
                production = Ressources::new(0.0, 2.0, 0.0);
                consommation = Ressources::new(0.0, 0.0, 5.0);
            }
            Construction::PanneauxSupplementaires => {
                production = Ressources::new(0.0, 0.0, 15.0);
                consommation = Ressources::vide();
            }
        }
        Installation::new(self.nom().to_string(), production, consommation)
    }
}

// Un chantier, c'est une construction qu'on a lancée et le colon qui s'en occupe.
#[derive(Debug)]
pub struct Chantier {
    pub construction: Construction,
    pub colon: usize, // sa place dans le Vec des colons
    pub jours_restants: u32,
    pub fini: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn couts_et_durees_du_sujet() {
        assert_eq!(Construction::ExtracteurEau.cout(), 30.0);
        assert_eq!(Construction::ExtracteurEau.duree(), 2);
        assert_eq!(Construction::ExtensionSerre.cout(), 30.0);
        assert_eq!(Construction::ExtensionSerre.duree(), 5);
        assert_eq!(Construction::PanneauxSupplementaires.cout(), 50.0);
        assert_eq!(Construction::PanneauxSupplementaires.duree(), 1);
    }

    #[test]
    fn ce_que_les_constructions_produisent() {
        let extracteur = Construction::ExtracteurEau.installation();
        assert_eq!(extracteur.production.eau, 8.0);
        assert_eq!(extracteur.consommation.energie, 6.0);

        let serre = Construction::ExtensionSerre.installation();
        assert_eq!(serre.production.nourriture, 2.0);
        assert_eq!(serre.consommation.energie, 5.0);

        let panneaux = Construction::PanneauxSupplementaires.installation();
        assert_eq!(panneaux.production.energie, 15.0);
        assert_eq!(panneaux.consommation.energie, 0.0);
    }
}
