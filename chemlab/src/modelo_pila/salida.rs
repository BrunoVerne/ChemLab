//
// Tipos de salida consumidos por el frontend.
//
// `PasoTemporal` es una instantánea de todas las magnitudes observables
// en un instante dado.
// `ResultadoSimulacion` es el resultado completo devuelto al finalizar la ejecución.

/// Una fila en la tabla de series temporales.
///
/// Serializar a JSON para el frontend web.
#[derive(Debug, Clone)]
pub struct PasoTemporal {
    /// Tiempo transcurrido [s]
    pub tiempo_s: f64,

    /// Estado de Carga, adimensional [0.0, 1.0]
    pub soc: f64,

    /// Voltaje terminal [V]
    pub voltaje_v: f64,

    /// Resistencia interna en este instante [Ω]
    pub r_int_ohm: f64,

    /// Carga restante [mAh]
    pub carga_restante_mah: f64,
}

/// Resultado completo de la simulación.
#[derive(Debug, Clone)]
pub struct ResultadoSimulacion {
    /// Series temporales completas (una entrada por tick de simulación)
    pub series_temporales: Vec<PasoTemporal>,

    /// Tiempo en que el voltaje terminal cayó por debajo del corte [s].
    /// `None` si la pila nunca alcanzó el corte durante la ejecución.
    pub tiempo_hasta_corte_s: Option<f64>,

    /// Configuración reflejada para que el llamador pueda etiquetar gráficos.
    pub resumen_config: ResumenConfig,
}

/// Eco legible de los parámetros de entrada clave.
#[derive(Debug, Clone)]
pub struct ResumenConfig {
    pub capacidad_inicial_mah: f64,
    pub corriente_descarga_ma: f64,
    pub voltaje_corte_v: f64,
    pub temperatura_celsius: f64,
}