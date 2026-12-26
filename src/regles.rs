// On met ici tous les chiffres du sujet, comme ça on ne les cherche pas partout.

// réserves au départ
pub const EAU_INITIALE: f64 = 1200.0; // litres
pub const NOURRITURE_INITIALE: f64 = 400.0; // kg
pub const ENERGIE_INITIALE: f64 = 120.0; // kWh

// consommation par jour
pub const EAU_PAR_COLON: f64 = 3.0; // litres / jour
pub const NOURRITURE_PAR_COLON: f64 = 0.8; // kg / jour
pub const ENERGIE_BASE: f64 = 25.0; // kWh / jour pour la base

// ce qui change pour certains colons (on multiplie la consommation normale)
pub const EAU_JARDINIER: f64 = 0.8;
pub const NOURRITURE_JARDINIER: f64 = 1.2;
pub const EFFORT_INGENIEUR: f64 = 1.2; // eau et nourriture, quand il construit

// les constructions : énergie à payer (kWh) et durée (jours)
pub const COUT_EXTRACTEUR: f64 = 30.0;
pub const DUREE_EXTRACTEUR: u32 = 2;
pub const COUT_EXTENSION_SERRE: f64 = 30.0;
pub const DUREE_EXTENSION_SERRE: u32 = 5;
pub const COUT_PANNEAUX_SUP: f64 = 50.0;
pub const DUREE_PANNEAUX_SUP: u32 = 1;

// les colons qui construisent plus vite
pub const DUREE_SERRE_JARDINIER: u32 = 3; // jours
pub const JOURS_GAGNES_INGENIEUR: u32 = 1;

// les 6 colons
pub const NOMS_COLONS: [&str; 6] = ["Amina", "Bastien", "Chloé", "Diego", "Élise", "Farid"];

// un nouveau colon doit faire le voyage depuis la Terre
pub const DUREE_VOYAGE: u32 = 30; // jours

// durée à tenir
pub const DUREE_MISSION: u32 = 365; // jours
