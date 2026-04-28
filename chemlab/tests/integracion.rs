
use chemlab::{SimuladorPila, ConfigSimulacion};

/// Con I = 2500 mA en una pila de 2500 mAh debería agotarse en ≈ 1 h = 3600 s.
/// Con el exponente de Peukert k=1.2 la capacidad efectiva es menor, por lo que
/// el corte debería ocurrir antes de los 3600 s.
#[test]
fn corriente_alta_descarga_mas_rapido() {
    let config = ConfigSimulacion::builder()
        .capacidad_inicial_mah(2500.0)
        .corriente_descarga_ma(2500.0)
        .peukert_k(1.2)
        .paso_tiempo_s(10.0)
        .build();

    let resultado = SimuladorPila::ejecutar(&config);
    let corte = resultado.tiempo_hasta_corte_s.expect("debería alcanzar el corte");

    assert!(corte < 3600.0, "Peukert debería acortar la vida por debajo de 1 h, obtenido: {corte} s");
}

/// A 200 mA estándar la pila debería durar varias horas antes del corte.
#[test]
fn drenaje_estandar_dura_horas() {
    let config = ConfigSimulacion::builder()
        .capacidad_inicial_mah(2500.0)
        .corriente_descarga_ma(200.0)
        .paso_tiempo_s(10.0)
        .build();

    let resultado = SimuladorPila::ejecutar(&config);
    let corte = resultado.tiempo_hasta_corte_s.expect("debería alcanzar el corte");

    assert!(corte > 3_600.0, "200 mA debería durar > 1 h, obtenido: {corte} s");
}

/// Temperatura fría (−10 °C) debería aumentar R_int en t=0.
#[test]
fn frio_aumenta_resistencia() {
    let frio = ConfigSimulacion::builder()
        .temperatura_celsius(-10.0)
        .corriente_descarga_ma(200.0)
        .paso_tiempo_s(60.0)
        .build();

    let calido = ConfigSimulacion::builder()
        .temperatura_celsius(25.0)
        .corriente_descarga_ma(200.0)
        .paso_tiempo_s(60.0)
        .build();

    let resultado_frio = SimuladorPila::ejecutar(&frio);
    let resultado_calido = SimuladorPila::ejecutar(&calido);

    let r_frio = resultado_frio.series_temporales[0].r_int_ohm;
    let r_calido = resultado_calido.series_temporales[0].r_int_ohm;

    assert!(r_frio > r_calido, "R_int en frío {r_frio} debería superar al cálido {r_calido}");
}

/// El primer paso debería tener SOC = 1 y voltaje > 0.
#[test]
fn condiciones_iniciales_son_correctas() {
    let config = ConfigSimulacion::default();
    let resultado = SimuladorPila::ejecutar(&config);
    let t0 = &resultado.series_temporales[0];

    assert!((t0.soc - 1.0).abs() < 1e-9, "el SOC inicial debe ser 1.0");
    assert!(t0.voltaje_v > 0.0, "el voltaje inicial debe ser positivo");
}