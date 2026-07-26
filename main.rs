use std::io;

fn main() {
    let n: i32 = rand::random_range(1..=100);

    let resposta:i32 = -1;

    while resposta != n{
        let mut texto = String::new();
        println!("Adivinhe o número em que estou pensando");
        io::stdin().read_line(&mut texto).expect("err");
        let respost: i32 = texto.trim().parse().expect("err");

        let resposta = respost;
        
        if resposta < n {
            println!("é maior\n");
        }
        else if resposta > n {
            println!("é menor\n");
        }
        else if resposta == n {
            println!("Acertou!\n");
            break;
        }
    }
}
