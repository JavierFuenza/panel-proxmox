//! `murta-servidor`: mantiene `/run/murta/servidor` al día para la barra.

use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use estado_servidor::{direccion, responde, Informe, Vigia};

/// Dirección del servidor. Es un dato privado: vive solo en el equipo.
const CONFIGURACION: &str = "/etc/murta/servidor.conf";
const DESTINO: &str = "/run/murta/servidor";
const RED: &str = "/run/murta/red";
/// Para recordar la última respuesta después de apagar.
const ULTIMO: &str = "/var/lib/murta/servidor.ultimo";

const ENTRE_INTENTOS: Duration = Duration::from_secs(20);
const SIN_RED: Duration = Duration::from_secs(5);
const PLAZO: Duration = Duration::from_secs(5);

fn ahora() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn hay_red() -> bool {
    std::fs::read_to_string(RED).is_ok_and(|t| {
        matches!(
            estado_red::leer(&t),
            Ok(estado_red::Estado::Cable | estado_red::Estado::Wifi { .. })
        )
    })
}

/// Escribe de una vez: quien lea ve el archivo anterior o el nuevo.
fn reemplazar(ruta: &str, texto: &str) -> std::io::Result<()> {
    let ruta = Path::new(ruta);
    if let Some(carpeta) = ruta.parent() {
        std::fs::create_dir_all(carpeta)?;
    }
    let temporal = ruta.with_extension("nuevo");
    std::fs::write(&temporal, texto)?;
    std::fs::rename(temporal, ruta)
}

fn publicar(informe: Option<Informe>) {
    let resultado = match informe {
        Some(i) => reemplazar(DESTINO, &i.texto()),
        // Sin nada que afirmar, la barra no muestra el servidor.
        None => match std::fs::remove_file(DESTINO) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        },
    };
    if let Err(e) = resultado {
        eprintln!("murta-servidor: no se pudo escribir {DESTINO}: {e}");
    }
}

fn main() {
    let ultimo = std::fs::read_to_string(ULTIMO)
        .ok()
        .and_then(|t| t.trim().parse().ok());
    let mut vigia = Vigia::nuevo(ultimo);
    let mut guardado = 0;
    loop {
        let configuracion = std::fs::read_to_string(CONFIGURACION).unwrap_or_default();
        let Some(servidor) = direccion(&configuracion) else {
            publicar(None);
            std::thread::sleep(ENTRE_INTENTOS);
            continue;
        };
        let espera = if hay_red() {
            let respondio = responde(servidor, PLAZO);
            publicar(vigia.intento(ahora(), respondio));
            // Una vez por minuto basta, y cuida el disco.
            if let Some(u) = vigia.ultimo.filter(|u| u.saturating_sub(guardado) >= 60) {
                if reemplazar(ULTIMO, &u.to_string()).is_ok() {
                    guardado = u;
                }
            }
            ENTRE_INTENTOS
        } else {
            publicar(vigia.sin_red(ahora()));
            SIN_RED
        };
        std::thread::sleep(espera);
    }
}
