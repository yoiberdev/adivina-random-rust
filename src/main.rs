use rand::{thread_rng, Rng};
use read_line::read_line_prompt;

fn main() {

    println!("ADIVINA EL NUMERO!!");

    let mut rng = thread_rng();

    let numero: u32 = rng.gen_range(1..10);
    println!("Se ha generado un numero del 1 al 9, adivinalo!");

    loop {
        let user_input = read_line_prompt("Ingresa un numero:");

        if user_input.contains(&numero.to_string()) {
            break;
        }
        println!("Intentalo de nuevo");
    }

    println!("Felicitaciones, has adivinado!");

}