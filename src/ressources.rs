// On utilise la même struct pour les stocks, la production et la consommation.

// évite un faux manque dû aux arrondis des nombres à virgule
const TOLERANCE: f64 = 1e-9;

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

    pub fn ajouter(&mut self, autre: &Ressources) {
        self.eau += autre.eau;
        self.nourriture += autre.nourriture;
        self.energie += autre.energie;
    }

    // noms des ressources insuffisantes (Vec vide si tout va bien)
    pub fn manques(&self, besoins: &Ressources) -> Vec<String> {
        let mut liste = Vec::new();
        if besoins.eau > self.eau + TOLERANCE {
            liste.push("eau".to_string());
        }
        if besoins.nourriture > self.nourriture + TOLERANCE {
            liste.push("nourriture".to_string());
        }
        if besoins.energie > self.energie + TOLERANCE {
            liste.push("énergie".to_string());
        }
        liste
    }

    // max(0.0) empêche un stock négatif
    pub fn retirer(&mut self, besoins: &Ressources) {
        self.eau = (self.eau - besoins.eau).max(0.0);
        self.nourriture = (self.nourriture - besoins.nourriture).max(0.0);
        self.energie = (self.energie - besoins.energie).max(0.0);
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

    #[test]
    fn ajouter_deux_ressources() {
        let mut s = Ressources::new(1.0, 2.0, 3.0);
        s.ajouter(&Ressources::new(1.0, 1.0, 1.0));
        assert_eq!((s.eau, s.nourriture, s.energie), (2.0, 3.0, 4.0));
    }

    #[test]
    fn manques_signale_ce_qui_manque() {
        let s = Ressources::new(10.0, 1.0, 10.0);
        let besoins = Ressources::new(5.0, 2.0, 10.0);
        assert_eq!(s.manques(&besoins), vec!["nourriture"]);
    }

    #[test]
    fn retirer_sans_passer_en_negatif() {
        let mut s = Ressources::new(10.0, 1.0, 5.0);
        s.retirer(&Ressources::new(4.0, 2.0, 5.0));
        assert_eq!((s.eau, s.nourriture, s.energie), (6.0, 0.0, 0.0));
    }
}