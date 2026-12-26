// Les traits communs aux colons et aux installations.

use crate::ressources::Ressources;

// tout ce qui consomme des ressources chaque jour
pub trait Consommateur {
    fn consommation(&self) -> Ressources;
}

// tout ce qui produit des ressources chaque jour
pub trait Producteur {
    fn production(&self) -> Ressources;
}
