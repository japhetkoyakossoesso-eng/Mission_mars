use dernier_souffle::mission::Mission;

fn main() {
    println!("Dernier Souffle — Mission Mars : 365 jours pour ne pas rendre l'âme");
    println!();

    let mut mission = Mission::new();
    mission.afficher();

    // étape 2 : on fait passer une seule journée
    mission.simuler_jour();
    println!();
    println!("Après la journée {} :", mission.jour);
    mission.base.stocks.afficher();
}
