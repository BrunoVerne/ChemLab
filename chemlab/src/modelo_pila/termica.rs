// Efectos térmicos sobre la resistencia interna.
//
// Modelo:
//   R_int(T) = R_ref · exp( β · (T_ref − T) )
//
// A temperaturas por debajo de T_ref la resistencia crece exponencialmente,
// reduciendo la potencia disponible — comportamiento conocido de las alcalinas.

/// Temperatura de referencia [K] (25 °C)
pub const T_REF_K: f64 = 298.15;

/// Coeficiente β por defecto [K⁻¹] — empíricamente ~0.04 para alcalinas
pub const BETA_DEFAULT: f64 = 0.04;

/// Calcula la resistencia interna corregida por temperatura.
///
/// # Argumentos
/// * `r_ref`   – Resistencia a la temperatura de referencia [Ω]
/// * `temp_k`  – Temperatura real de la celda [K]
/// * `beta`    – Coeficiente tipo Arrhenius [K⁻¹]
///
/// # Retorna
/// Resistencia interna corregida [Ω]
pub fn resistencia_termica(r_ref: f64, temp_k: f64, beta: f64) -> f64 {
    r_ref * (beta * (T_REF_K - temp_k)).exp()
}

/// Calcula el incremento de resistencia interna dependiente del SOC.
///
/// A medida que la pila se descarga, la degradación de los electrodos y el
/// agotamiento del electrolito aumentan R_int linealmente:
///
/// ```text
/// R_int(SOC) = R_base + α · (1 − SOC)
/// ```
///
/// # Argumentos
/// * `r_base` – Resistencia interna base (ya corregida por temperatura) [Ω]
/// * `soc`    – Estado de Carga en [0.0, 1.0]
/// * `alpha`  – Coeficiente de degradación [Ω] (cuánto sube R al llegar a SOC=0)
///
/// # Retorna
/// Resistencia interna ajustada por SOC [Ω]
pub fn resistencia_soc(r_base: f64, soc: f64, alpha: f64) -> f64 {
    let soc = soc.clamp(0.0, 1.0);
    r_base + alpha * (1.0 - soc)
}