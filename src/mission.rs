// La mission contient la base, les colons, le jour actuel et l'état.

use crate::affichage;
use crate::base::Base;
use crate::colon::{Colon, ColonClassique};
use crate::regles;
use crate::ressources::Ressources;

#[derive(Debug)]
pub enum EtatMission {
    EnCours,
    Reussie,
    Echouee(String), // on garde la raison de l'échec
}

#[derive(Debug)]
pub struct Mission {
    pub jour: u32, // nombre de jours terminés
    pub base: Base,
    pub colons: Vec<Box<dyn Colon>>, // dans le tas (bonus), tous types mélangés
    pub etat: EtatMission,
}

impl Mission {
    pub fn new() -> Self {
        // au départ les 6 colons sont classiques (18 L et 4.8 kg par jour dans le sujet)
        let mut colons: Vec<Box<dyn Colon>> = Vec::new();
        for nom in regles::NOMS_COLONS {
            colons.push(Box::new(ColonClassique::new(nom.to_string())));
        }

        Mission {
            jour: 0,
            base: Base::new(),
            colons,
            etat: EtatMission::EnCours,
        }
    }

    pub fn en_cours(&self) -> bool {
        match self.etat {
            EtatMission::EnCours => true,
            _ => false,
        }
    }

    pub fn afficher(&self) {
        if !self.en_cours() {
            println!("La mission est terminée.");
        } else if self.jour == 0 {
            println!("On vient d'arriver sur Mars. Il faut tenir {} jours.", regles::DUREE_MISSION);
        } else {
            println!("Jour {} sur {}, l'équipage tient bon.", self.jour, regles::DUREE_MISSION);
        }
        self.base.afficher();
        affichage::titre("L'équipage");
        for c in &self.colons {
            c.afficher();
        }
        let conso = self.consommation_colons();
        println!(
            "Chaque jour, à eux {}, ils boivent {:.1} L d'eau et mangent {:.1} kg de nourriture.",
            self.colons.len(),
            conso.eau,
            conso.nourriture
        );
    }

    // ce que tous les colons consomment en une journée
    pub fn consommation_colons(&self) -> Ressources {
        let mut total = Ressources::vide();
        for c in &self.colons {
            total.ajouter(&c.consommation());
        }
        total
    }

    // tout ce qu'il faut pour tenir la journée : colons + base + installations
    pub fn besoins_du_jour(&self) -> Ressources {
        let mut besoins = self.consommation_colons();
        besoins.energie += regles::ENERGIE_BASE;
        besoins.ajouter(&self.base.consommation_installations());
        besoins
    }

    // fait passer une journée, dans l'ordre du sujet (partie 3.5)
    pub fn simuler_jour(&mut self) {
        if !self.en_cours() {
            return;
        }

        // 1. les installations produisent
        let production = self.base.production_totale();
        self.base.stocks.ajouter(&production);

        // 2. on calcule ce qu'il faut pour la journée
        let besoins = self.besoins_du_jour();

        // 3. on regarde ce qui manque
        let manques = self.base.stocks.manques(&besoins);

        // 4. s'il ne manque rien on consomme, sinon la mission échoue
        if manques.is_empty() {
            self.base.stocks.retirer(&besoins);
            self.jour += 1;
            if self.jour == regles::DUREE_MISSION {
                self.etat = EtatMission::Reussie;
            }
        } else {
            // on n'enlève rien, sinon les stocks seraient négatifs
            self.etat = EtatMission::Echouee(format!(
                "Le jour {}, les réserves n'ont pas suffi. Ce qui a manqué : {}",
                self.jour + 1,
                manques.join(", ")
            ));
        }
    }

    // on répète les journées jusqu'à la fin
    pub fn simuler_mission(&mut self) {
        while self.en_cours() {
            self.simuler_jour();
        }
    }

    pub fn afficher_bilan(&self) {
        affichage::titre("Fin de la mission");
        match &self.etat {
            EtatMission::Reussie => {
                affichage::en_vert("Mission réussie, tout le monde a survécu !");
            }
            EtatMission::Echouee(cause) => {
                affichage::en_rouge("Mission échouée, l'équipage a rendu son dernier souffle.");
                println!("{}.", cause);
            }
            EtatMission::EnCours => println!("La mission n'est pas encore finie."),
        }
        println!("Jours tenus : {} sur {}", self.jour, regles::DUREE_MISSION);
        affichage::titre("Ce qu'il reste dans les réserves");
        self.base.stocks.afficher();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colon::{ColonIngenieur, ColonJardinier};

    #[test]
    fn mission_initiale() {
        let m = Mission::new();
        assert_eq!(m.jour, 0);
        assert_eq!(m.colons.len(), 6);
        assert_eq!(m.base.installations.len(), 3);
        assert_eq!(m.base.stocks.eau, 1200.0);
    }

    // 6 x 0.8 ne tombe pas pile sur 4.8 avec les f64, donc on accepte un tout petit écart
    fn presque_egal(a: f64, b: f64) -> bool {
        (a - b).abs() < 0.001
    }

    #[test]
    fn consommation_des_six_colons() {
        let total = Mission::new().consommation_colons();
        assert_eq!(total.eau, 18.0);
        assert!(presque_egal(total.nourriture, 4.8));
        assert_eq!(total.energie, 0.0);
    }

    #[test]
    fn consommation_avec_les_trois_types_de_colons() {
        let mut m = Mission::new();
        m.colons = Vec::new();
        m.colons.push(Box::new(ColonClassique::new("Amina".to_string())));
        m.colons.push(Box::new(ColonJardinier::new("Bastien".to_string())));
        m.colons.push(Box::new(ColonIngenieur::new("Chloé".to_string())));
        m.colons[2].changer_occupe(true); // l'ingénieur construit

        let total = m.consommation_colons();
        assert!(presque_egal(total.eau, 9.0)); // 3 + 2.4 + 3.6
        assert!(presque_egal(total.nourriture, 2.72)); // 0.8 + 0.96 + 0.96
    }

    #[test]
    fn besoins_avec_base_et_installations() {
        // 25 pour la base + 3 pour le recycleur + 5 pour la serre
        let besoins = Mission::new().besoins_du_jour();
        assert_eq!(besoins.eau, 18.0);
        assert!(presque_egal(besoins.nourriture, 4.8));
        assert_eq!(besoins.energie, 33.0);
    }

    #[test]
    fn bilan_apres_une_journee() {
        let mut m = Mission::new();
        m.simuler_jour();
        assert_eq!(m.jour, 1);
        assert_eq!(m.base.stocks.eau, 1194.0); // 1200 + 12 - 18
        assert!(presque_egal(m.base.stocks.nourriture, 398.2)); // 400 + 3 - 4.8
        assert_eq!(m.base.stocks.energie, 122.0); // 120 + 35 - 33
        assert!(m.en_cours());
    }

    #[test]
    fn journee_juste_suffisante() {
        // 6 + 12 = 18 : pile ce qu'il faut, donc la journée passe
        let mut m = Mission::new();
        m.base.stocks.eau = 6.0;
        m.simuler_jour();
        assert_eq!(m.jour, 1);
        assert_eq!(m.base.stocks.eau, 0.0);
    }

    #[test]
    fn echec_si_il_manque_des_ressources() {
        let mut m = Mission::new();
        m.base.stocks = Ressources::new(0.0, 0.0, 120.0);
        m.simuler_jour();

        match &m.etat {
            EtatMission::Echouee(cause) => assert_eq!(cause, "Le jour 1, les réserves n'ont pas suffi. Ce qui a manqué : eau, nourriture"),
            _ => panic!("la mission aurait dû échouer"),
        }
        assert_eq!(m.jour, 0); // la journée n'est pas terminée
        // les stocks gardent la production du jour, rien n'est négatif
        assert_eq!(m.base.stocks.eau, 12.0);
        assert_eq!(m.base.stocks.nourriture, 3.0);
    }

    #[test]
    fn plus_rien_ne_bouge_apres_un_echec() {
        let mut m = Mission::new();
        m.base.stocks = Ressources::new(0.0, 0.0, 120.0);
        m.simuler_jour(); // échec
        m.simuler_jour(); // ne doit rien faire
        assert_eq!(m.jour, 0);
        assert_eq!(m.base.stocks.eau, 12.0);
    }
}
