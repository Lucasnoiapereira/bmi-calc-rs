use std::io;
struct Entradas {
    altura: f64,
    peso: f64,
}
impl Entradas {
    fn calcular (&self) -> f64 {
        self.peso/(self.altura*self.altura)
    }
    fn classificar (&self) -> &str {
        match self.calcular() {
            imc if imc < 18.5 => "Abaixo do peso",
            imc if imc < 25.0 => "Peso normal", 
            imc if imc < 30.0 => "Sobrepeso",
            _ => "Obeso",
        }
    }
}
fn main() {
    let mut altura: String = String::new();
    let mut peso = String::new();
    let altura = loop {
        altura.clear();
        println!("Digite sua altura");
        io::stdin()
            .read_line(&mut altura)
            .expect("Digite algo");
        match altura.trim().parse::<f64>() {
            Ok(numero) => break numero,
            Err(_) => println!("Digite um numero valido"),
        };
    };
    let peso = loop {
        peso.clear();
        println!("Digite seu peso");
        io::stdin()
            .read_line(&mut peso)
            .expect("Digite algo");
        match peso.trim().parse::<f64>() {
            Ok(numero) => break numero,
            Err(_) => println!("Digite um numero valido"),
        }
    };
    let individuo: Entradas = Entradas { altura, peso };
    println!("Seu IMC: {:.1}\nEle eh classificado como: {}!", individuo.calcular(), individuo.classificar());

}
