//! Decide qué decir sobre el servidor a partir de lo que se sabe de él.

use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

/// Fallos seguidos antes de darlo por caído, para no alarmar por un corte corto.
const FALLOS: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Informe {
    Bien,
    Caido,
    /// Sin red: hace cuántos minutos respondió por última vez.
    Viejo(u64),
}

impl Informe {
    /// El texto de `/run/murta/servidor`, versión 1.
    pub fn texto(self) -> String {
        let cuerpo = match self {
            Informe::Bien => "estado=ok\n".into(),
            Informe::Caido => "estado=caido\n".into(),
            Informe::Viejo(m) => format!("estado=viejo\nminutos={m}\n"),
        };
        format!("version=1\n{cuerpo}")
    }
}

#[derive(Debug, Default)]
pub struct Vigia {
    /// Cuándo respondió por última vez, en segundos desde 1970.
    pub ultimo: Option<u64>,
    fallos: u8,
    informe: Option<Informe>,
}

impl Vigia {
    pub fn nuevo(ultimo: Option<u64>) -> Self {
        Vigia {
            ultimo,
            ..Vigia::default()
        }
    }

    /// Sin red no se puede saber nada nuevo.
    pub fn sin_red(&mut self, ahora: u64) -> Option<Informe> {
        self.fallos = 0;
        self.informe = self
            .ultimo
            .map(|u| Informe::Viejo(ahora.saturating_sub(u) / 60));
        self.informe
    }

    /// Anota un intento. `None` mientras no haya nada que afirmar.
    pub fn intento(&mut self, ahora: u64, respondio: bool) -> Option<Informe> {
        if respondio {
            self.fallos = 0;
            self.ultimo = Some(ahora);
            self.informe = Some(Informe::Bien);
        } else {
            self.fallos = self.fallos.saturating_add(1);
            if self.fallos >= FALLOS {
                self.informe = Some(Informe::Caido);
            }
        }
        self.informe
    }
}

/// La línea `direccion=equipo:puerto` del archivo de configuración.
pub fn direccion(configuracion: &str) -> Option<&str> {
    configuracion
        .lines()
        .filter_map(|l| l.trim().split_once('='))
        .find_map(|(c, v)| (c.trim() == "direccion").then_some(v.trim()))
        .filter(|v| !v.is_empty())
}

/// Hay algo escuchando en `direccion`. No se envía ni se lee nada.
pub fn responde(direccion: &str, plazo: Duration) -> bool {
    direccion
        .to_socket_addrs()
        .is_ok_and(|mut d| d.any(|a| TcpStream::connect_timeout(&a, plazo).is_ok()))
}
