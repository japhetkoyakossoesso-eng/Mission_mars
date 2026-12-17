// On met ici tous les chiffres du sujet, comme ça on ne les cherche pas partout.

// réserves au départ
pub const EAU_INITIALE: f64 = 1200.0; // litres
pub const NOURRITURE_INITIALE: f64 = 400.0; // kg
pub const ENERGIE_INITIALE: f64 = 120.0; // kWh

// consommation par jour
pub const EAU_PAR_COLON: f64 = 3.0; // litres / jour
pub const NOURRITURE_PAR_COLON: f64 = 0.8; // kg / jour
pub const ENERGIE_BASE: f64 = 25.0; // kWh / jour pour la base

// les 6 colons
pub const NOMS_COLONS: [&str; 6] = ["Amina", "Bastien", "Chloé", "Diego", "Élise", "Farid"];

// durée à tenir
pub const DUREE_MISSION: u32 = 365; // jours
