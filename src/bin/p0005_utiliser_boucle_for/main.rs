fn main()
{
    // 1..=5 inclut les bornes 1 et 5 (1..5 exclut 5)
    for nombre in 1..=5
    {
        println!("Itération : {}", nombre);
    }
}

// affichera :

//Itération : 1
//Itération : 2
//Itération : 3
//Itération : 4
//Itération : 5