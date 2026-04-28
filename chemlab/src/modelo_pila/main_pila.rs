
use crate::modelo_pila::simulacion::{SimuladorPila, ConfigSimulacion};

fn main_pila() {
    let config = ConfigSimulacion::builder()
        .capacidad_inicial_mah(2500.0)
        .corriente_descarga_ma(200.0)
        .temperatura_celsius(25.0)
        .voltaje_corte_v(0.9)
        .paso_tiempo_s(30.0)
        .build();

    let resultado = SimuladorPila::ejecutar(&config);

    println!(
        "Simulados {} pasos. Corte en: {:?} s",
        resultado.series_temporales.len(),
        resultado.tiempo_hasta_corte_s
    );

    // Imprime una muestra de la serie temporal (cada 10 pasos).
    println!("{:>8}  {:>6}  {:>8}  {:>10}", "t [s]", "SOC", "V [V]", "Q [mAh]");
    for paso in resultado.series_temporales.iter().step_by(10) {
        println!(
            "{:>8.0}  {:>6.3}  {:>8.4}  {:>10.1}",
            paso.tiempo_s, paso.soc, paso.voltaje_v, paso.carga_restante_mah
        );
    }
}