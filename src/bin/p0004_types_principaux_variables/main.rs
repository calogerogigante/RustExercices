fn main()
{
    // Entiers (signés par défaut : i32, non signés : u32, i64, u8, etc.)
    let entier_signe: i32 = -42;
    let entier_non_signe: u64 = 1_000_000;

    // Flottants (f64 par défaut, ou f32)
    let flottant: f64 = 3.14159;

    // Booléen
    let est_actif: bool = true;

    // Caractère Unicode (4 octets, guillemets simples)
    let caractere: char = 'ê';

    // Chaîne de caractères (&str = tranche statique, String = chaîne allouée)
    let texte_statique: &str = "Bonjour Rust";
    let texte_dynamique: String = String::from("Variables principales");

    // Tuple (taille fixe, types variés)
    let tuple: (i32, f64, bool) = (10, 2.5, false);

    // Tableau (taille fixe, même type)
    let tableau: [i32; 3] = [1, 2, 3];

    println!("Entier signé     : {}", entier_signe);
    println!("Entier non signé : {}", entier_non_signe);
    println!("Flottant         : {}", flottant);
    println!("Booléen          : {}", est_actif);
    println!("Caractère        : {}", caractere);
    println!("&str             : {}", texte_statique);
    println!("String           : {}", texte_dynamique);
    println!("Tuple            : {:?}", tuple);
    println!("Tableau          : {:?}", tableau);
}
