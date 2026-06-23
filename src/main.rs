fn filtrar_pares(vec: &Vec<i32>) -> Vec<i32> {
    v.iter().filter(|&&x| x % 2 == 0).cloned().collect()
}

fn dobrar(v: &Vec<i32>) -> Vec<i32> {
    v.iter().map(|&x| x * 2).collect()
}

fn somar(v: &Vec<i32>) -> i32 {
    v.iter().fold(0, |acc, &x| acc + x)
}

fn pipeline(v: &Vec<i32>) -> i32 {
    let pares = filtrar_pares(v);
    let dobrados = dobrar(&pares);
    somar(&dobrados)
}
fn main() {
    let numeros: Vec<i32> = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    println!("Original: {:?}", numeros);
    println!("Pares: {:?}", filtrar_pares(&numeros));
    println!("Dobrados: {:?}", dobrar(&filtrar_pares(&numeros)));
    println!("Resultado final: {}", pipeline(&numeros));

    let numero_str = "42";
    let numero: i32 = numero_str.parse().unwrap();
    println!("Parsed: {}", numero);

    let v: Vec<i32> = vec![10, 20, 30];
    let primeiro = v.first().unwrap();
    println!("Primeiro: {}", primeiro);
}
