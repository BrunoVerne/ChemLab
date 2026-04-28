// Variables de estado interno que evolucionan durante la simulación.
// No se exponen directamente al usuario — se actualizan en cada tick
// y luego se empaquetan en `PasoTemporal` para la salida.

/// Estado interno completo de la pila en un instante dado.
#[derive(Debug, Clone, PartialEq)]
pub struct EstadoPila {
    /// Carga restante [mAh]
    pub carga_restante_mah: f64,

    /// Estado de Carga, adimensional en [0.0, 1.0]
    pub soc: f64,

    /// Voltaje terminal [V]
    pub voltaje: f64,

    /// Resistencia interna en este instante [Ω]
    pub resistencia_interna: f64,

    /// Tiempo de simulación transcurrido [s]
    pub tiempo_transcurrido_s: f64,
}

impl EstadoPila {
    /// Construye el estado inicial a partir de los valores de configuración.
    pub fn inicial(
        carga_inicial_mah: f64,
        voltaje_inicial: f64,
        resistencia_inicial: f64,
    ) -> Self {
        Self {
            carga_restante_mah: carga_inicial_mah,
            soc: 1.0,
            voltaje: voltaje_inicial,
            resistencia_interna: resistencia_inicial,
            tiempo_transcurrido_s: 0.0,
        }
    }

    /// Devuelve `true` cuando la pila se considera completamente descargada
    /// (es decir, el SOC llegó a cero o el voltaje cayó por debajo del corte).
    pub fn esta_agotada(&self, voltaje_corte: f64) -> bool {
        self.soc <= 0.0 || self.voltaje <= voltaje_corte
    }
}