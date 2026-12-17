mod base;
mod colon;
mod installation;
mod mission;
mod regles;
mod ressources;

use mission::Mission;

fn main() {
    println!("Dernier Souffle — Mission Mars : 365 jours pour ne pas rendre l'âme");
    println!();

    let mission = Mission::new();
    mission.afficher();
}
