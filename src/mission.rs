// La mission contient la base, les colons, le jour actuel et l'état.

use crate::base::Base;
use crate::colon::Colon;
use crate::regles;

// état de la mission
#[derive(Debug)]
pub enum EtatMission {
    EnCours,
    Reussie,
    Echouee(String), // on garde la raison de l'échec
}

#[derive(Debug)]
pub struct Mission {
    pub jour: u32,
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
        println!("===== Jour {} / {} =====", self.jour, regles::DUREE_MISSION);
        println!("État : {:?}", self.etat);
        self.base.afficher();
        println!("Équipage ({} colons) :", self.colons.len());
        for c in &self.colons {
            c.afficher();
        }
    }

    // TODO étape 2 : simuler_jour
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
}
