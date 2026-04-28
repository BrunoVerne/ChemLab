// Capa electroquímica.
//
// Reacción de la pila alcalina (Zn–MnO₂):
//   Ánodo   : Zn + 2OH⁻  → ZnO + H₂O + 2e⁻
//   Cátodo  : 2MnO₂ + H₂O + 2e⁻ → 2MnOOH + 2OH⁻
//   Global  : Zn + 2MnO₂ → ZnO + 2MnOOH   (n = 2)
//
// Este módulo calcula el voltaje de circuito abierto (termodinámico)
// mediante la ecuación de Nernst. El voltaje terminal real bajo carga
// se gestiona en `descarga.rs` con el modelo empírico dinámico.

/// Constante universal de los gases [J·mol⁻¹·K⁻¹]
const R: f64 = 8.314_462_618;

/// Constante de Faraday [C·mol⁻¹]
const F: f64 = 96_485.332_12;

/// FEM estándar de una pila alcalina Zn–MnO₂ [V]
pub const E0_VOLTIOS: f64 = 1.5;

/// Número de electrones transferidos por unidad de fórmula (adimensional)
pub const N_ELECTRONES: f64 = 2.0;

/// Calcula el voltaje de circuito abierto mediante la ecuación de Nernst.
///
/// # Argumentos
/// * `temperatura_k`      – temperatura de la celda [K]
/// * `cociente_reaccion`  – Q (adimensional); usar `1.0` para estado estándar
///
/// # Retorna
/// Voltaje de circuito abierto [V]
pub fn voltaje_nernst(temperatura_k: f64, cociente_reaccion: f64) -> f64 {
    if cociente_reaccion <= 0.0 {
        return E0_VOLTIOS;
    }
    let correccion = (R * temperatura_k) / (N_ELECTRONES * F) * cociente_reaccion.ln();
    E0_VOLTIOS - correccion
}

/// Proxy simplificado del voltaje de circuito abierto basado en el SOC.
///
/// A medida que la pila se descarga, la FEM efectiva cae levemente desde E0.
/// Se modela como una caída lineal en el último 20 % de carga.
///
/// # Argumentos
/// * `soc` – Estado de Carga en [0.0, 1.0]
///
/// # Retorna
/// Voltaje de circuito abierto estimado [V]
pub fn vca_desde_soc(soc: f64) -> f64 {
    let soc = soc.clamp(0.0, 1.0);
    // Región plana por encima del 20 % de SOC; caída lineal por debajo.
    if soc > 0.2 {
        E0_VOLTIOS
    } else {
        E0_VOLTIOS * (soc / 0.2)
    }
}