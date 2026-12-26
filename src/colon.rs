// Les colons : un trait Colon et trois structs (classique, jardinier, ingénieur).

use std::fmt::Debug;

use crate::construction::Construction;
use crate::regles;
use crate::ressources::Ressources;
use crate::traits::Consommateur;

// Un colon est forcément un Consommateur (super-trait).
// On demande aussi Debug pour pouvoir garder #[derive(Debug)] sur Mission.
pub trait Colon: Consommateur + Debug {
    fn nom(&self) -> &str;
    fn metier(&self) -> &str;

    // un colon est occupé quand il travaille sur une construction
    fn est_occupe(&self) -> bool;
    fn changer_occupe(&mut self, occupe: bool);

    // la durée normale, sauf pour le jardinier et l'ingénieur qui la réécrivent
    fn duree_construction(&self, construction: Construction) -> u32 {
        construction.duree()
    }

    // pareil pour les trois, donc on l'écrit une seule fois ici
    fn afficher(&self) {
        println!("  {:<20}{}", self.nom(), self.metier());
    }
}

// 3 L d'eau et 0.8 kg de nourriture par jour
fn consommation_normale() -> Ressources {
    Ressources::new(regles::EAU_PAR_COLON, regles::NOURRITURE_PAR_COLON, 0.0)
}

// Le colon classique : rien de spécial.

#[derive(Debug)]
pub struct ColonClassique {
    nom: String,
    occupe: bool,
}

impl ColonClassique {
    pub fn new(nom: String) -> Self {
        ColonClassique { nom, occupe: false }
    }
}

impl Consommateur for ColonClassique {
    fn consommation(&self) -> Ressources {
        consommation_normale()
    }
}

impl Colon for ColonClassique {
    fn nom(&self) -> &str {
        &self.nom
    }

    fn metier(&self) -> &str {
        "classique"
    }

    fn est_occupe(&self) -> bool {
        self.occupe
    }

    fn changer_occupe(&mut self, occupe: bool) {
        self.occupe = occupe;
    }
}

// Le jardinier : il boit moins mais il mange plus.

#[derive(Debug)]
pub struct ColonJardinier {
    nom: String,
    occupe: bool,
}

impl ColonJardinier {
    pub fn new(nom: String) -> Self {
        ColonJardinier { nom, occupe: false }
    }
}

impl Consommateur for ColonJardinier {
    fn consommation(&self) -> Ressources {
        let mut conso = consommation_normale();
        conso.eau *= regles::EAU_JARDINIER;
        conso.nourriture *= regles::NOURRITURE_JARDINIER;
        conso
    }
}

impl Colon for ColonJardinier {
    fn nom(&self) -> &str {
        &self.nom
    }

    fn metier(&self) -> &str {
        "jardinier"
    }

    fn est_occupe(&self) -> bool {
        self.occupe
    }

    fn changer_occupe(&mut self, occupe: bool) {
        self.occupe = occupe;
    }

    // il connaît bien la serre, il l'agrandit en 3 jours
    fn duree_construction(&self, construction: Construction) -> u32 {
        if construction == Construction::ExtensionSerre {
            regles::DUREE_SERRE_JARDINIER
        } else {
            construction.duree()
        }
    }
}

// L'ingénieur : il consomme plus, mais seulement quand il construit.

#[derive(Debug)]
pub struct ColonIngenieur {
    nom: String,
    occupe: bool,
}

impl ColonIngenieur {
    pub fn new(nom: String) -> Self {
        ColonIngenieur { nom, occupe: false }
    }
}

impl Consommateur for ColonIngenieur {
    fn consommation(&self) -> Ressources {
        let mut conso = consommation_normale();
        if self.occupe {
            conso.eau *= regles::EFFORT_INGENIEUR;
            conso.nourriture *= regles::EFFORT_INGENIEUR;
        }
        conso
    }
}

impl Colon for ColonIngenieur {
    fn nom(&self) -> &str {
        &self.nom
    }

    fn metier(&self) -> &str {
        "ingénieur"
    }

    fn est_occupe(&self) -> bool {
        self.occupe
    }

    fn changer_occupe(&mut self, occupe: bool) {
        self.occupe = occupe;
    }

    // un jour de moins sur tout (donc 0 jour pour les panneaux)
    fn duree_construction(&self, construction: Construction) -> u32 {
        construction.duree() - regles::JOURS_GAGNES_INGENIEUR
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // les f64 ne tombent pas toujours pile, on accepte un tout petit écart
    fn presque_egal(a: f64, b: f64) -> bool {
        (a - b).abs() < 0.001
    }

    #[test]
    fn consommation_colon_classique() {
        let mut c = ColonClassique::new("Test".to_string());
        assert_eq!(c.consommation().eau, 3.0);
        assert_eq!(c.consommation().nourriture, 0.8);

        // construire ne change rien pour lui
        c.changer_occupe(true);
        assert_eq!(c.consommation().eau, 3.0);
    }

    #[test]
    fn consommation_colon_jardinier() {
        let c = ColonJardinier::new("Test".to_string());
        assert!(presque_egal(c.consommation().eau, 2.4)); // 3 x 0.8
        assert!(presque_egal(c.consommation().nourriture, 0.96)); // 0.8 x 1.2
    }

    #[test]
    fn l_ingenieur_consomme_plus_quand_il_construit() {
        let mut c = ColonIngenieur::new("Test".to_string());
        assert_eq!(c.consommation().eau, 3.0);
        assert_eq!(c.consommation().nourriture, 0.8);

        c.changer_occupe(true);
        assert!(c.est_occupe());
        assert!(presque_egal(c.consommation().eau, 3.6)); // 3 x 1.2
        assert!(presque_egal(c.consommation().nourriture, 0.96)); // 0.8 x 1.2

        // une fois la construction finie, il reconsomme normalement
        c.changer_occupe(false);
        assert_eq!(c.consommation().eau, 3.0);
    }

    // les durées dans l'ordre : extracteur, serre, panneaux
    fn durees(c: &dyn Colon) -> Vec<u32> {
        let mut liste = Vec::new();
        for construction in Construction::toutes() {
            liste.push(c.duree_construction(construction));
        }
        liste
    }

    #[test]
    fn duree_des_constructions_selon_le_colon() {
        assert_eq!(durees(&ColonClassique::new("Test".to_string())), vec![2, 5, 1]);
        assert_eq!(durees(&ColonJardinier::new("Test".to_string())), vec![2, 3, 1]);
        assert_eq!(durees(&ColonIngenieur::new("Test".to_string())), vec![1, 4, 0]);
    }
}
