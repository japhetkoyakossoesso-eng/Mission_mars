use dernier_souffle::affichage;
use dernier_souffle::mission::Mission;

fn main() {
    affichage::grand_titre("Dernier Souffle — Mission Mars : 365 jours pour ne pas rendre l'âme");
    println!();

    let mut mission = Mission::new();
    mission.afficher();

    mission.simuler_mission();
    mission.afficher_bilan();
}
