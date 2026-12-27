// Tests des choix du joueur (Ali) : constructions refusées,
// plusieurs installations en même temps.

use dernier_souffle::construction::Construction;
use dernier_souffle::mission::Mission;

#[test]
fn refus_d_une_construction_deja_faite() {
    let mut m = Mission::new();
    assert!(m.commencer_construction(Construction::ExtracteurEau, 0).is_ok());
    let energie = m.base.stocks.energie;

    assert!(m.commencer_construction(Construction::ExtracteurEau, 1).is_err());
    assert_eq!(m.base.stocks.energie, energie); // pas payée deux fois
}

#[test]
fn refus_sans_assez_d_energie() {
    let mut m = Mission::new();
    m.base.stocks.energie = 29.0; // il en faut 30

    assert!(m.commencer_construction(Construction::ExtracteurEau, 0).is_err());
    assert_eq!(m.base.stocks.eau, 1200.0);
    assert_eq!(m.base.stocks.nourriture, 400.0);
    assert_eq!(m.base.stocks.energie, 29.0);
}

#[test]
fn plusieurs_installations_en_meme_temps() {
    let mut m = Mission::new();
    assert!(m.commencer_construction(Construction::PanneauxSupplementaires, 0).is_ok());
    m.simuler_jour();
    assert!(m.commencer_construction(Construction::ExtracteurEau, 1).is_ok());
    m.simuler_jour();
    assert!(m.commencer_construction(Construction::ExtensionSerre, 2).is_ok());
    for _ in 0..5 {
        m.simuler_jour();
    }

    assert_eq!(m.base.installations.len(), 6);
    let production = m.base.production_totale();
    assert_eq!(production.eau, 20.0); // 12 + 8
    assert_eq!(production.nourriture, 5.0); // 3 + 2
    assert_eq!(production.energie, 50.0); // 35 + 15
    assert_eq!(m.base.consommation_installations().energie, 19.0); // 3 + 5 + 6 + 5
}