use std::io;

fn leer_numero() -> f64 {
    let mut entrada = String::new();

    io::stdin()
        .read_line(&mut entrada)
        .expect("Error al leer la entrada");

    entrada.trim()
        .parse::<f64>()
        .expect("Debes introducir un numero valido")
}

fn sumar(a: f64, b: f64) -> f64 {
    a + b
}

fn restar(a: f64, b: f64) -> f64 {
    a - b
}

fn multiplicar(a: f64, b: f64) -> f64 {
    a * b
}

fn dividir(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}

fn main() {
    println!("=== CALCULADORA RUST ===");

    println!("Introduce el primer numero:");
    let a = leer_numero();

    println!("Introduce el segundo numero:");
    let b = leer_numero();

    println!("Selecciona una operacion:");
    println!("1. Sumar");
    println!("2. Restar");
    println!("3. Multiplicar");
    println!("4. Dividir");

    let mut opcion = String::new();

    io::stdin()
        .read_line(&mut opcion)
        .expect("Error al leer la opcion");

    let resultado = match opcion.trim() {
        "1" => Some(sumar(a, b)),
        "2" => Some(restar(a, b)),
        "3" => Some(multiplicar(a, b)),
        "4" => dividir(a, b),
        _ => None,
    };

    match resultado {
        Some(valor) => println!("Resultado: {valor}"),
        None => println!("Operacion invalida o division por cero"),
    }
}
