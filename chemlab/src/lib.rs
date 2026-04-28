// modelo_pila/src/lib.rs
//
// Modelo modular de simulación de pila alcalina (Zn–MnO₂).


pub mod modelo_pila;

pub use modelo_pila::simulacion::{SimuladorPila, ConfigSimulacion};
pub use modelo_pila::salida::{ResultadoSimulacion, PasoTemporal};