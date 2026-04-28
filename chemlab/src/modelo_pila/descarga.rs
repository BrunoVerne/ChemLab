// Modelos de descarga.
//
// Se proveen dos modelos complementarios:
//
//  1. `voltaje_empirico` — modelo de tres parámetros ampliamente usado que
//     reproduce la curva típica: caída inicial / meseta / colapso final.
//
//  2. `capacidad_peukert` — corrige la capacidad nominal según la tasa real
//     de descarga mediante la ley de Peukert.

use crate::modelo_pila::quimica::E0_VOLTIOS;

/// Parámetros del modelo empírico dinámico de descarga.
///
/// Todos los campos son públicos para que el consumidor pueda ajustarlos;
/// hay valores por defecto razonables en `ParamsEmpiricos::alcalina_aa()`.
#[derive(Debug, Clone)]
pub struct ParamsEmpiricos {
    /// Voltaje nominal [V] (típicamente ≈ E0)
    pub v_nom: f64,

    /// Amplitud de la caída exponencial inicial [V]
    pub coef_a: f64,

    /// Tasa de decaimiento exponencial de la región inicial (adimensional)
    pub coef_b: f64,

    /// Coeficiente de pendiente de la meseta [V] — gobierna la caída a media vida
    pub coef_c: f64,
}

impl ParamsEmpiricos {
    /// Valores típicos calibrados para una pila alcalina AA a drenaje moderado.
    pub fn alcalina_aa() -> Self {
        Self {
            v_nom: E0_VOLTIOS,
            coef_a: 0.04,
            coef_b: 20.0,
            coef_c: 0.10,
        }
    }
}

/// Calcula el voltaje terminal usando el modelo empírico dinámico:
///
/// ```text
/// V(t) = V_nom  −  A·(1−SOC)  −  B·exp(−C·SOC)  −  I·R_int
/// ```
///
/// Produce la curva característica:
/// - caída inicial     (término exponencial domina cerca de SOC=1)
/// - meseta plana      (término lineal domina a media descarga)
/// - colapso final     (ambos términos se suman cerca de SOC=0)
///
/// # Argumentos
/// * `soc`         – Estado de Carga en [0.0, 1.0]
/// * `corriente_a` – Corriente de descarga [A] (positivo = descargando)
/// * `r_int`       – Resistencia interna [Ω]
/// * `params`      – Coeficientes de forma empírica
///
/// # Retorna
/// Voltaje terminal [V], acotado a ≥ 0.
pub fn voltaje_empirico(
    soc: f64,
    corriente_a: f64,
    r_int: f64,
    params: &ParamsEmpiricos,
) -> f64 {
    let soc = soc.clamp(0.0, 1.0);
    let v = params.v_nom
        - params.coef_a * (1.0 - soc)
        - params.coef_b * (-params.coef_c * soc).exp()
        - corriente_a * r_int;
    v.max(0.0)
}

/// Ley de Peukert: capacidad efectiva a una tasa de descarga dada.
///
/// ```text
/// t = C / I^k
/// ```
///
/// donde `k` ∈ [1.1, 1.3] para pilas alcalinas.
///
/// # Argumentos
/// * `capacidad_nominal_mah` – Capacidad nominal a la corriente de referencia [mAh]
/// * `corriente_ma`          – Corriente de descarga real [mA]
/// * `referencia_ma`         – Corriente de referencia usada al especificar la capacidad [mA]
/// * `peukert_k`             – Exponente de Peukert (típicamente 1.1–1.3 para alcalinas)
///
/// # Retorna
/// Capacidad efectiva [mAh] a la corriente dada.
pub fn capacidad_peukert(
    capacidad_nominal_mah: f64,
    corriente_ma: f64,
    referencia_ma: f64,
    peukert_k: f64,
) -> f64 {
    if corriente_ma <= 0.0 || referencia_ma <= 0.0 {
        return capacidad_nominal_mah;
    }
    capacidad_nominal_mah * (referencia_ma / corriente_ma).powf(peukert_k - 1.0)
}