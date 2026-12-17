// On utilise la même struct pour les stocks, la production et la consommation.

#[derive(Debug, Clone, Copy)]
pub struct Ressources {
    pub eau: f64,        // litres
    pub nourriture: f64, // kg
    pub energie: f64,    // kWh
}

impl Ressources {
    pub fn new(eau: f64, nourriture: f64, energie: f64) -> Self {
        Ressources { eau, nourriture, energie }
    }

    // tout à 0 (ex : les panneaux ne consomment rien)
    pub fn vide() -> Self {
        Ressources::new(0.0, 0.0, 0.0)
    }

    pub fn afficher(&self) {
        println!("  Eau        : {:>8.1} L", self.eau);
        println!("  Nourriture : {:>8.1} kg", self.nourriture);
        println!("  Énergie    : {:>8.1} kWh", self.energie);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creation_ressources() {
        let r = Ressources::new(10.0, 2.5, 7.0);
        assert_eq!(r.eau, 10.0);
        assert_eq!(r.nourriture, 2.5);
        assert_eq!(r.energie, 7.0);
    }
}
