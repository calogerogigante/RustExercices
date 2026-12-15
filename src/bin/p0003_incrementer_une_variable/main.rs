fn main()
{
    let mut compteur: i32 = 0;

    compteur = compteur + 1;
    compteur += 3;

    println!("Valeur de compteur = {}", compteur);
}

// La variable compteur est modifiable car elle est déclarée comme mut.