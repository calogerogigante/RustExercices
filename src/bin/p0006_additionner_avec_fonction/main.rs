fn ajouter(a: i32, b: i32) -> i32
{
    // Retourne la somme de a et b (cf expression sans point-virgule final)
    a + b
}

fn main()
{
    let x = 14;
    let y = 28;
    let somme = ajouter(x, y);

    println!("{} + {} = {}", x, y, somme);
}
