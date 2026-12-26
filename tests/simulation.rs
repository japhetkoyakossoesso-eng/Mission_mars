// Tests d'une mission complète (Japhet) : échec avec peu de réserves,
// réussite au bout de 365 jours.

use dernier_souffle::colon::ColonClassique;
use dernier_souffle::construction::Construction;
use dernier_souffle::mission::{EtatMission, Mission};
use dernier_souffle::ressources::Ressources;

#[test]
fn la_config_de_depart_ne_tient_pas_365_jours() {
    // on perd 6 L d'eau par jour (12 - 18), donc 1200 L durent 200 jours
    let mut m = Mission::new();
    m.simuler_mission();

    assert_eq!(m.jour, 200);
    match &m.etat {
        EtatMission::Echouee(cause) => assert_eq!(cause, "Le jour 201, les réserves n'ont pas suffi. Ce qui a manqué : eau"),
        _ => panic!("la mission aurait dû échouer"),
    }
}

#[test]
fn echec_rapide_avec_peu_de_nourriture() {
    // on perd 1.8 kg par jour, donc avec 10 kg on tient 5 jours
    let mut m = Mission::new();
    m.base.stocks.nourriture = 10.0;
    m.simuler_mission();

    assert_eq!(m.jour, 5);
    match &m.etat {
        EtatMission::Echouee(cause) => assert_eq!(cause, "Le jour 6, les réserves n'ont pas suffi. Ce qui a manqué : nourriture"),
        _ => panic!("la mission aurait dû échouer"),
    }
}

#[test]
fn reussite_au_bout_de_365_jours() {
    // 365 x 6 = 2190 L : il y a juste assez d'eau pour finir
    let mut m = Mission::new();
    m.base.stocks = Ressources::new(2190.0, 1000.0, 120.0);
    m.simuler_mission();

    match m.etat {
        EtatMission::Reussie => {}
        _ => panic!("la mission aurait dû réussir"),
    }
    assert_eq!(m.jour, 365);
    assert_eq!(m.base.stocks.eau, 0.0);

    // la mission est finie, un jour de plus ne change rien
    m.simuler_jour();
    assert_eq!(m.jour, 365);
}

#[test]
fn echec_le_dernier_jour() {
    // 1 L de moins que dans le test d'avant et ça rate au jour 365
    let mut m = Mission::new();
    m.base.stocks = Ressources::new(2189.0, 1000.0, 120.0);
    m.simuler_mission();

    match m.etat {
        EtatMission::Echouee(_) => {}
        _ => panic!("la mission aurait dû échouer"),
    }
    assert_eq!(m.jour, 364);
}

#[test]
fn reussite_avec_les_trois_constructions() {
    // les réserves du sujet, mais on construit tout dès le premier jour possible
    let mut m = Mission::new();
    assert!(m.commencer_construction(Construction::PanneauxSupplementaires, 0).is_ok());
    m.simuler_jour();
    assert!(m.commencer_construction(Construction::ExtracteurEau, 1).is_ok());
    m.simuler_jour();
    assert!(m.commencer_construction(Construction::ExtensionSerre, 2).is_ok());
    m.simuler_mission();

    match m.etat {
        EtatMission::Reussie => {}
        _ => panic!("la mission aurait dû réussir"),
    }
    assert_eq!(m.jour, 365);
    assert_eq!(m.base.installations.len(), 6);
}

#[test]
fn echec_si_on_construit_seulement_l_extracteur() {
    // l'extracteur coûte 6 kWh par jour alors qu'on n'en gagne que 2 :
    // sans les panneaux en plus, on finit par manquer d'énergie
    let mut m = Mission::new();
    assert!(m.commencer_construction(Construction::ExtracteurEau, 0).is_ok());
    m.simuler_mission();

    match &m.etat {
        EtatMission::Echouee(cause) => assert!(cause.ends_with("énergie")),
        _ => panic!("la mission aurait dû échouer"),
    }
}

#[test]
fn un_colon_de_plus_vide_les_reserves_plus_vite() {
    // 30 jours à -6 L, il reste 1020 L, puis -9 L par jour avec le septième colon :
    // ça fait 113 jours de plus, donc 143 au lieu de 200
    let mut m = Mission::new();
    assert!(m.faire_venir_colon(Box::new(ColonClassique::new("Gaëlle".to_string()))).is_ok());
    m.simuler_mission();

    assert_eq!(m.colons.len(), 7);
    assert_eq!(m.jour, 143);
}
