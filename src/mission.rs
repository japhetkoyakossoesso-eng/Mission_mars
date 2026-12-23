// La mission contient la base, les colons, le jour actuel et l'état.

use crate::base::Base;
use crate::colon::Colon;
use crate::regles;
use crate::ressources::Ressources;

// état de la mission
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
    pub colons: Vec<Box<Colon>>, // dans le tas (bonus)
    pub etat: EtatMission,
}

impl Mission {
    pub fn new() -> Self {
        let mut colons = Vec::new();
        for nom in regles::NOMS_COLONS {
            colons.push(Box::new(Colon::new(nom.to_string())));
        }

        Mission {
            jour: 0,
            base: Base::new(),
            colons,
            etat: EtatMission::EnCours,
        }
    }

    pub fn afficher(&self) {
        println!("Jour {} / {}", self.jour, regles::DUREE_MISSION);
        println!("État : {:?}", self.etat);
        self.base.afficher();
        println!("Équipage ({} colons) :", self.colons.len());
        for c in &self.colons {
            c.afficher();
        }
    }

    // ce que tous les colons consomment en une journée
    pub fn consommation_colons(&self) -> Ressources {
        let mut total = Ressources::vide();
        for c in &self.colons {
            total.eau += c.consommation.eau;
            total.nourriture += c.consommation.nourriture;
            total.energie += c.consommation.energie;
        }
        total
    }

    // tout ce qu'il faut pour tenir la journée : colons + base + installations
    pub fn besoins_du_jour(&self) -> Ressources {
        let mut besoins = self.consommation_colons();
        besoins.energie += regles::ENERGIE_BASE;

        // TODO Ali : consommation_installations
        for inst in &self.base.installations {
            besoins.energie += inst.consommation.energie;
        }
        besoins
    }

    // fait passer une journée, dans l'ordre du sujet (partie 3.5)
    pub fn simuler_jour(&mut self) {
        // 1. les installations produisent
        // TODO Ali : production_totale et ajouter
        for inst in &self.base.installations {
            self.base.stocks.eau += inst.production.eau;
            self.base.stocks.nourriture += inst.production.nourriture;
            self.base.stocks.energie += inst.production.energie;
        }

        // 2. on calcule ce qu'il faut pour la journée
        let besoins = self.besoins_du_jour();

        // 3. on regarde ce qui manque
        // TODO Ali : manques
        let mut manques: Vec<String> = Vec::new();
        if self.base.stocks.eau < besoins.eau {
            manques.push("eau".to_string());
        }
        if self.base.stocks.nourriture < besoins.nourriture {
            manques.push("nourriture".to_string());
        }
        if self.base.stocks.energie < besoins.energie {
            manques.push("énergie".to_string());
        }

        // 4. s'il ne manque rien on consomme, sinon la mission échoue
        if manques.is_empty() {
            // TODO Ali : retirer
            self.base.stocks.eau -= besoins.eau;
            self.base.stocks.nourriture -= besoins.nourriture;
            self.base.stocks.energie -= besoins.energie;
            self.jour += 1;
        } else {
            // on ne touche pas aux stocks, donc ils ne passent jamais en négatif
            self.etat = EtatMission::Echouee(format!("il manque : {}", manques.join(", ")));
        }
    }

    // TODO étape 3 : boucle jusqu'à 365 jours
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(matches!(m.etat, EtatMission::EnCours));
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
            EtatMission::Echouee(cause) => assert_eq!(cause, "il manque : eau, nourriture"),
            _ => panic!("la mission aurait dû échouer"),
        }
        assert_eq!(m.jour, 0); // la journée n'est pas terminée
        // les stocks gardent la production du jour, rien n'est négatif
        assert_eq!(m.base.stocks.eau, 12.0);
        assert_eq!(m.base.stocks.nourriture, 3.0);
    }
}
