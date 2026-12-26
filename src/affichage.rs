// Les couleurs dans le terminal.
// \x1b[1;36m met en cyan, 32 c'est vert, 31 rouge, et \x1b[0m remet normal.

pub fn grand_titre(texte: &str) {
    println!("\x1b[1m{}\x1b[0m", texte);
}

pub fn titre(texte: &str) {
    println!();
    println!("\x1b[1;36m{}\x1b[0m", texte);
}

pub fn en_vert(texte: &str) {
    println!("\x1b[1;32m{}\x1b[0m", texte);
}

pub fn en_rouge(texte: &str) {
    println!("\x1b[1;31m{}\x1b[0m", texte);
}
