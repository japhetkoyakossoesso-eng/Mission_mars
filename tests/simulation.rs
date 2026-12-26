// Tests d'une mission complète (Japhet) : échec avec peu de réserves,
// réussite au bout de 365 jours.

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
