// Punto de entrada principal de la simulación.
//
// Uso:
//
// ```rust
// let config = ConfigSimulacion::builder()
//     .capacidad_inicial_mah(2500.0)
//     .corriente_descarga_ma(200.0)
//     .temperatura_celsius(25.0)
//     .build();
//
// let resultado = SimuladorPila::ejecutar(&config);
// ```

use crate::{
    modelo_pila::quimica,
    modelo_pila::descarga::{self, ParamsEmpiricos},
    modelo_pila::salida::{ResumenConfig, ResultadoSimulacion, PasoTemporal},
    modelo_pila::estado::EstadoPila,
    modelo_pila::termica,
};

// ─── Configuración expuesta al usuario ──────────────────────────────────────

/// Todos los inputs controlables de la simulación.
///
/// Estas son las variables que se exponen en la UI.
#[derive(Debug, Clone)]
pub struct ConfigSimulacion {
    // ── Eléctricos ───────────────────────────────────────────────────────────
    /// Capacidad nominal a la corriente de referencia [mAh]
    pub capacidad_inicial_mah: f64,

    /// Voltaje de circuito abierto nominal / inicial [V]
    pub voltaje_inicial_v: f64,

    /// Resistencia interna inicial (pila nueva) [Ω]
    pub r_int_inicial_ohm: f64,

    /// Corriente de descarga constante [mA]
    pub corriente_descarga_ma: f64,

    /// Voltaje por debajo del cual la pila se considera muerta [V]
    pub voltaje_corte_v: f64,

    // ── Térmicos ─────────────────────────────────────────────────────────────
    /// Temperatura de la celda [°C]
    pub temperatura_celsius: f64,

    /// Coeficiente térmico tipo Arrhenius [K⁻¹]
    pub beta_termico: f64,

    // ── Degradación ──────────────────────────────────────────────────────────
    /// Incremento de resistencia desde SOC=1 hasta SOC=0 [Ω]
    pub alpha_degradacion: f64,

    // ── Peukert ──────────────────────────────────────────────────────────────
    /// Exponente de Peukert (1.1–1.3 para alcalinas)
    pub peukert_k: f64,

    /// Corriente de referencia usada al especificar la capacidad [mA]
    pub peukert_referencia_ma: f64,

    // ── Forma empírica ───────────────────────────────────────────────────────
    pub empirico: ParamsEmpiricos,

    // ── Resolución de la simulación ──────────────────────────────────────────
    /// Paso de tiempo para la integración numérica [s]
    pub paso_tiempo_s: f64,

    /// Límite superior de duración de la simulación [s] (válvula de seguridad)
    pub duracion_maxima_s: f64,
}

impl Default for ConfigSimulacion {
    /// Valores por defecto razonables para una pila alcalina AA estándar.
    fn default() -> Self {
        Self {
            capacidad_inicial_mah: 2500.0,
            voltaje_inicial_v: quimica::E0_VOLTIOS,
            r_int_inicial_ohm: 0.15,
            corriente_descarga_ma: 200.0,
            voltaje_corte_v: 0.9,
            temperatura_celsius: 25.0,
            beta_termico: termica::BETA_DEFAULT,
            alpha_degradacion: 0.20,
            peukert_k: 1.2,
            peukert_referencia_ma: 200.0,
            empirico: ParamsEmpiricos::alcalina_aa(),
            paso_tiempo_s: 10.0,
            duracion_maxima_s: 86_400.0, // techo de 24 h
        }
    }
}

impl ConfigSimulacion {
    /// Punto de entrada para el patrón builder.
    pub fn builder() -> BuilderConfigSimulacion {
        BuilderConfigSimulacion::default()
    }

    fn temperatura_k(&self) -> f64 {
        self.temperatura_celsius + 273.15
    }

    /// Capacidad efectiva corregida por la tasa de descarga (Peukert).
    fn capacidad_efectiva_mah(&self) -> f64 {
        descarga::capacidad_peukert(
            self.capacidad_inicial_mah,
            self.corriente_descarga_ma,
            self.peukert_referencia_ma,
            self.peukert_k,
        )
    }

    fn corriente_a(&self) -> f64 {
        self.corriente_descarga_ma / 1000.0
    }
}

// ─── Builder ─────────────────────────────────────────────────────────────────

/// Builder ergonómico para `ConfigSimulacion`.
///
/// Solo hace falta setear los campos que interesan; el resto hereda los
/// valores de `Default`.
#[derive(Default)]
pub struct BuilderConfigSimulacion {
    inner: ConfigSimulacion,
}

impl BuilderConfigSimulacion {
    pub fn capacidad_inicial_mah(mut self, v: f64) -> Self {
        self.inner.capacidad_inicial_mah = v;
        self
    }
    pub fn voltaje_inicial_v(mut self, v: f64) -> Self {
        self.inner.voltaje_inicial_v = v;
        self
    }
    pub fn r_int_inicial_ohm(mut self, v: f64) -> Self {
        self.inner.r_int_inicial_ohm = v;
        self
    }
    pub fn corriente_descarga_ma(mut self, v: f64) -> Self {
        self.inner.corriente_descarga_ma = v;
        self
    }
    pub fn voltaje_corte_v(mut self, v: f64) -> Self {
        self.inner.voltaje_corte_v = v;
        self
    }
    pub fn temperatura_celsius(mut self, v: f64) -> Self {
        self.inner.temperatura_celsius = v;
        self
    }
    pub fn alpha_degradacion(mut self, v: f64) -> Self {
        self.inner.alpha_degradacion = v;
        self
    }
    pub fn peukert_k(mut self, v: f64) -> Self {
        self.inner.peukert_k = v;
        self
    }
    pub fn paso_tiempo_s(mut self, v: f64) -> Self {
        self.inner.paso_tiempo_s = v;
        self
    }
    pub fn empirico(mut self, p: ParamsEmpiricos) -> Self {
        self.inner.empirico = p;
        self
    }
    pub fn build(self) -> ConfigSimulacion {
        self.inner
    }
}

// ─── Simulador ───────────────────────────────────────────────────────────────

/// Ejecutor sin estado: recibe una configuración y devuelve la salida completa.
pub struct SimuladorPila;

impl SimuladorPila {
    /// Ejecuta la simulación desde t=0 hasta el corte o `duracion_maxima_s`.
    ///
    /// La integración usa un paso simple de Euler hacia adelante:
    ///
    /// ```text
    /// Q(t+Δt) = Q(t) − I·Δt_h          (Δt_h en horas)
    /// SOC(t)  = Q(t) / Q_ef
    /// R_int   = corrección_térmica × degradación_soc
    /// V(t)    = voltaje_empirico(SOC, I, R_int)
    /// ```
    pub fn ejecutar(config: &ConfigSimulacion) -> ResultadoSimulacion {
        let cap_efectiva = config.capacidad_efectiva_mah();
        let corriente_a = config.corriente_a();
        let temp_k = config.temperatura_k();

        // La corrección térmica es constante (modelo isotérmico).
        let r_termica = termica::resistencia_termica(
            config.r_int_inicial_ohm,
            temp_k,
            config.beta_termico,
        );

        let mut estado = EstadoPila::inicial(
            cap_efectiva,
            config.voltaje_inicial_v,
            r_termica,
        );

        let mut series: Vec<PasoTemporal> = Vec::new();
        let mut tiempo_corte: Option<f64> = None;
        let dt_h = config.paso_tiempo_s / 3600.0; // segundos → horas

        loop {
            // ── Instantánea ─────────────────────────────────────────────────
            series.push(PasoTemporal {
                tiempo_s: estado.tiempo_transcurrido_s,
                soc: estado.soc,
                voltaje_v: estado.voltaje,
                r_int_ohm: estado.resistencia_interna,
                carga_restante_mah: estado.carga_restante_mah,
            });

            // ── Verificación de terminación ──────────────────────────────────
            if estado.esta_agotada(config.voltaje_corte_v) {
                tiempo_corte = Some(estado.tiempo_transcurrido_s);
                break;
            }
            if estado.tiempo_transcurrido_s >= config.duracion_maxima_s {
                break;
            }

            // ── Integración Euler hacia adelante ─────────────────────────────
            let carga_consumida = corriente_a * 1000.0 * dt_h; // mAh
            let nueva_carga = (estado.carga_restante_mah - carga_consumida).max(0.0);
            let nuevo_soc = (nueva_carga / cap_efectiva).clamp(0.0, 1.0);

            // R_int combina la corrección térmica de base con la degradación por SOC.
            let nueva_r_int =
                termica::resistencia_soc(r_termica, nuevo_soc, config.alpha_degradacion);

            let nuevo_voltaje = descarga::voltaje_empirico(
                nuevo_soc,
                corriente_a,
                nueva_r_int,
                &config.empirico,
            );

            // ── Avanzar estado ───────────────────────────────────────────────
            estado.carga_restante_mah = nueva_carga;
            estado.soc = nuevo_soc;
            estado.resistencia_interna = nueva_r_int;
            estado.voltaje = nuevo_voltaje;
            estado.tiempo_transcurrido_s += config.paso_tiempo_s;
        }

        ResultadoSimulacion {
            series_temporales: series,
            tiempo_hasta_corte_s: tiempo_corte,
            resumen_config: ResumenConfig {
                capacidad_inicial_mah: config.capacidad_inicial_mah,
                corriente_descarga_ma: config.corriente_descarga_ma,
                voltaje_corte_v: config.voltaje_corte_v,
                temperatura_celsius: config.temperatura_celsius,
            },
        }
    }
}