// La mission contient la base, les colons, les chantiers, les colons en route,
// le jour actuel et l'état.

use crate::affichage;
use crate::base::Base;
use crate::colon::{Colon, ColonClassique};
use crate::construction::{Chantier, Construction};
use crate::regles;
use crate::ressources::Ressources;

#[derive(Debug)]
pub enum EtatMission {
    EnCours,
    Reussie,
    Echouee(String), // on garde la raison de l'échec
}

// Un colon qu'on a appelé mais qui n'est pas encore arrivé.
#[derive(Debug)]
pub struct Arrivee {
    pub colon: Box<dyn Colon>,
    pub jours_restants: u32,
}

#[derive(Debug)]
pub struct Mission {
    pub jour: u32, // nombre de jours terminés
    pub base: Base,
    pub colons: Vec<Box<dyn Colon>>, // dans le tas (bonus), tous types mélangés
    pub chantiers: Vec<Chantier>,    // en cours ou finis, on garde tout
    pub arrivees: Vec<Arrivee>,      // les colons en route, dans l'ordre des appels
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
            chantiers: Vec::new(),
            arrivees: Vec::new(),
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
        self.afficher_chantiers();
        self.afficher_arrivees();
    }

    // n'affiche rien s'il n'y a pas de travaux en cours
    pub fn afficher_chantiers(&self) {
        let mut titre_affiche = false;
        for chantier in &self.chantiers {
            if !chantier.fini {
                if !titre_affiche {
                    affichage::titre("Les travaux en cours");
                    titre_affiche = true;
                }
                println!(
                    "  {:<20}{} s'en occupe, jours restants : {}",
                    chantier.construction.nom(),
                    self.colons[chantier.colon].nom(),
                    chantier.jours_restants
                );
            }
        }
    }

    // n'affiche rien si personne n'est en route
    pub fn afficher_arrivees(&self) {
        if !self.arrivees.is_empty() {
            affichage::titre("En route vers Mars");
            for arrivee in &self.arrivees {
                println!(
                    "  {:<20}{}, jours restants : {}",
                    arrivee.colon.nom(),
                    arrivee.colon.metier(),
                    arrivee.jours_restants
                );
            }
        }
    }

    // vrai si on l'a déjà lancée, même si elle n'est pas encore finie
    pub fn deja_lancee(&self, construction: Construction) -> bool {
        for chantier in &self.chantiers {
            if chantier.construction == construction {
                return true;
            }
        }
        false
    }

    // Lance une construction avec le colon numéro `colon` (sa place dans le Vec, à partir de 0).
    // Si c'est refusé, on renvoie la raison et rien n'a changé.
    pub fn commencer_construction(&mut self, construction: Construction, colon: usize) -> Result<(), String> {
        if colon >= self.colons.len() {
            return Err("Ce colon n'existe pas.".to_string());
        }
        if self.deja_lancee(construction) {
            return Err(format!("{} : on ne peut le faire qu'une seule fois.", construction.nom()));
        }
        if self.colons[colon].est_occupe() {
            return Err(format!("{} travaille déjà sur un autre chantier.", self.colons[colon].nom()));
        }
        if self.base.stocks.energie < construction.cout() {
            return Err(format!(
                "Pas assez d'énergie : il faut {} kWh et on a {:.1} kWh.",
                construction.cout(),
                self.base.stocks.energie
            ));
        }

        // tout est bon : on paye et le colon se met au travail
        self.base.stocks.energie -= construction.cout();
        let duree = self.colons[colon].duree_construction(construction);
        self.colons[colon].changer_occupe(true);
        self.chantiers.push(Chantier { construction, colon, jours_restants: duree, fini: false });

        // l'ingénieur pose les panneaux en 0 jour, donc ils marchent dès aujourd'hui
        if duree == 0 {
            self.base.installations.push(Box::new(construction.installation()));
        }
        Ok(())
    }

    // à la fin de la journée, chaque chantier avance d'un jour
    fn avancer_chantiers(&mut self) {
        for chantier in &mut self.chantiers {
            if !chantier.fini {
                if chantier.jours_restants > 0 {
                    chantier.jours_restants -= 1;
                    if chantier.jours_restants == 0 {
                        self.base.installations.push(Box::new(chantier.construction.installation()));
                    }
                }
                // c'est fini, le colon est libre
                if chantier.jours_restants == 0 {
                    chantier.fini = true;
                    self.colons[chantier.colon].changer_occupe(false);
                }
            }
        }
    }

    // Le compteur baisse à la fin de chaque journée, donc s'il est encore
    // au maximum c'est que le colon a été appelé aujourd'hui.
    pub fn deja_appele_aujourd_hui(&self) -> bool {
        for arrivee in &self.arrivees {
            if arrivee.jours_restants == regles::DUREE_VOYAGE {
                return true;
            }
        }
        false
    }

    // Appelle un nouveau colon (n'importe quel type), il arrive dans 30 jours.
    // Si c'est refusé, on renvoie la raison et rien n'a changé.
    pub fn faire_venir_colon(&mut self, colon: Box<dyn Colon>) -> Result<(), String> {
        if self.deja_appele_aujourd_hui() {
            return Err("On a déjà appelé un colon aujourd'hui, il faut attendre demain.".to_string());
        }
        self.arrivees.push(Arrivee { colon, jours_restants: regles::DUREE_VOYAGE });
        Ok(())
    }

    // à la fin de la journée, les colons en route se rapprochent d'un jour
    fn avancer_arrivees(&mut self) {
        for arrivee in &mut self.arrivees {
            arrivee.jours_restants -= 1;
        }
        // un seul appel par jour, donc un seul colon peut arriver et c'est le premier de la liste
        if !self.arrivees.is_empty() && self.arrivees[0].jours_restants == 0 {
            let arrivee = self.arrivees.remove(0);
            self.colons.push(arrivee.colon); // à la fin, pour ne pas décaler les numéros des autres
        }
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
            self.avancer_chantiers();
            self.avancer_arrivees();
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

    #[test]
    fn l_extracteur_marche_au_bout_de_2_jours() {
        let mut m = Mission::new();
        assert!(m.commencer_construction(Construction::ExtracteurEau, 0).is_ok());
        assert_eq!(m.base.stocks.energie, 90.0); // 120 - 30, payé tout de suite
        assert!(m.colons[0].est_occupe());

        m.simuler_jour();
        assert_eq!(m.base.installations.len(), 3); // pas encore fini
        m.simuler_jour();
        assert_eq!(m.base.installations.len(), 4);
        assert!(!m.colons[0].est_occupe());
        assert_eq!(m.base.stocks.eau, 1188.0); // 2 jours à -6

        m.simuler_jour();
        assert_eq!(m.base.stocks.eau, 1190.0); // 12 + 8 - 18 = +2
    }

    #[test]
    fn refus_si_deja_lancee() {
        let mut m = Mission::new();
        assert!(m.commencer_construction(Construction::ExtracteurEau, 0).is_ok());
        assert!(m.commencer_construction(Construction::ExtracteurEau, 1).is_err());
        assert_eq!(m.base.stocks.energie, 90.0); // payé une seule fois

        // toujours refusé quand elle est finie
        m.simuler_jour();
        m.simuler_jour();
        assert!(m.commencer_construction(Construction::ExtracteurEau, 1).is_err());
        assert_eq!(m.base.installations.len(), 4);
    }

    #[test]
    fn refus_si_pas_assez_d_energie() {
        let mut m = Mission::new();
        m.base.stocks.energie = 49.0;
        assert!(m.commencer_construction(Construction::PanneauxSupplementaires, 0).is_err());
        assert_eq!(m.base.stocks.energie, 49.0); // les stocks n'ont pas bougé
        assert!(!m.colons[0].est_occupe());

        // avec 50 pile, ça passe
        m.base.stocks.energie = 50.0;
        assert!(m.commencer_construction(Construction::PanneauxSupplementaires, 0).is_ok());
        assert_eq!(m.base.stocks.energie, 0.0);
    }

    #[test]
    fn refus_si_le_colon_est_occupe_ou_n_existe_pas() {
        let mut m = Mission::new();
        assert!(m.commencer_construction(Construction::ExtracteurEau, 0).is_ok());
        assert!(m.commencer_construction(Construction::ExtensionSerre, 0).is_err());
        assert!(m.commencer_construction(Construction::ExtensionSerre, 6).is_err());
        assert_eq!(m.base.stocks.energie, 90.0);

        // un autre colon peut le faire en même temps
        assert!(m.commencer_construction(Construction::ExtensionSerre, 1).is_ok());
    }

    #[test]
    fn l_ingenieur_pose_les_panneaux_le_jour_meme() {
        let mut m = Mission::new();
        m.colons[0] = Box::new(ColonIngenieur::new("Amina".to_string()));
        assert!(m.commencer_construction(Construction::PanneauxSupplementaires, 0).is_ok());
        m.simuler_jour();

        assert_eq!(m.base.stocks.energie, 87.0); // 120 - 50 + 35 + 15 - 33
        assert!(presque_egal(m.base.stocks.eau, 1193.4)); // il a bu 3.6 L au lieu de 3
        assert!(!m.colons[0].est_occupe());
        assert_eq!(m.base.installations.len(), 4); // ajoutés une seule fois
    }

    #[test]
    fn le_jardinier_agrandit_la_serre_en_3_jours() {
        let mut m = Mission::new();
        m.colons[0] = Box::new(ColonJardinier::new("Amina".to_string()));
        assert!(m.commencer_construction(Construction::ExtensionSerre, 0).is_ok());
        m.simuler_jour();
        m.simuler_jour();
        assert_eq!(m.base.installations.len(), 3);
        m.simuler_jour();
        assert_eq!(m.base.installations.len(), 4);
    }

    #[test]
    fn le_nouveau_colon_arrive_au_bout_de_30_jours() {
        let mut m = Mission::new();
        assert!(m.faire_venir_colon(Box::new(ColonJardinier::new("Gaëlle".to_string()))).is_ok());
        for _ in 0..29 {
            m.simuler_jour();
        }
        assert_eq!(m.colons.len(), 6); // encore en route

        m.simuler_jour();
        assert_eq!(m.colons.len(), 7);
        assert_eq!(m.colons[6].nom(), "Gaëlle");
        assert_eq!(m.colons[6].metier(), "jardinier");
        assert!(m.arrivees.is_empty());
        // pendant le voyage il n'a rien pris dans nos réserves
        assert_eq!(m.base.stocks.eau, 1020.0); // 1200 - 30 x 6

        // maintenant il boit avec les autres
        m.simuler_jour();
        assert!(presque_egal(m.base.stocks.eau, 1011.6)); // 12 - 18 - 2.4
    }

    #[test]
    fn un_seul_appel_par_jour() {
        let mut m = Mission::new();
        assert!(m.faire_venir_colon(Box::new(ColonClassique::new("Gaëlle".to_string()))).is_ok());
        assert!(m.faire_venir_colon(Box::new(ColonIngenieur::new("Hugo".to_string()))).is_err());
        assert_eq!(m.arrivees.len(), 1); // le deuxième n'a pas été ajouté

        // le lendemain on peut de nouveau
        m.simuler_jour();
        assert!(m.faire_venir_colon(Box::new(ColonIngenieur::new("Hugo".to_string()))).is_ok());
        assert_eq!(m.arrivees.len(), 2);

        // ils arrivent à un jour d'écart
        for _ in 0..29 {
            m.simuler_jour();
        }
        assert_eq!(m.colons.len(), 7);
        m.simuler_jour();
        assert_eq!(m.colons.len(), 8);
        assert_eq!(m.colons[7].nom(), "Hugo");
    }

    #[test]
    fn le_nouveau_colon_peut_construire() {
        let mut m = Mission::new();
        assert!(m.faire_venir_colon(Box::new(ColonIngenieur::new("Hugo".to_string()))).is_ok());
        // pas encore là, donc on ne peut pas lui donner de travail
        assert!(m.commencer_construction(Construction::ExtracteurEau, 6).is_err());

        for _ in 0..30 {
            m.simuler_jour();
        }
        assert!(m.commencer_construction(Construction::ExtracteurEau, 6).is_ok());
        m.simuler_jour(); // 1 jour au lieu de 2 pour un ingénieur
        assert_eq!(m.base.installations.len(), 4);
    }
}
