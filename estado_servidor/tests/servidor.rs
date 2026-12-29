use std::net::TcpListener;
use std::time::Duration;

use estado_servidor::{direccion, responde, Informe, Vigia};

#[test]
fn hace_falta_fallar_dos_veces_para_darlo_por_caido() {
    let mut v = Vigia::nuevo(None);
    assert_eq!(v.sin_red(1000), None);
    assert_eq!(v.intento(1000, false), None);
    assert_eq!(v.intento(1020, false), Some(Informe::Caido));
    assert_eq!(v.intento(1040, true), Some(Informe::Bien));
    assert_eq!(v.intento(1060, false), Some(Informe::Bien));
    assert_eq!(v.intento(1080, false), Some(Informe::Caido));
    assert_eq!(v.sin_red(1040 + 12 * 60 + 5), Some(Informe::Viejo(12)));
    // Lo recordado de antes de apagar también sirve, y un reloj atrasado no rompe.
    assert_eq!(Vigia::nuevo(Some(500)).sin_red(100), Some(Informe::Viejo(0)));
}

#[test]
fn el_texto_y_la_configuracion() {
    assert_eq!(Informe::Bien.texto(), "version=1\nestado=ok\n");
    assert_eq!(Informe::Viejo(3).texto(), "version=1\nestado=viejo\nminutos=3\n");
    assert_eq!(direccion("# nota\n direccion = equipo:8006 \n"), Some("equipo:8006"));
    assert_eq!(direccion("direccion=\n"), None);
    assert_eq!(direccion(""), None);
}

#[test]
fn responde_solo_si_hay_algo_escuchando() {
    let oidor = TcpListener::bind("127.0.0.1:0").unwrap();
    let donde = oidor.local_addr().unwrap().to_string();
    assert!(responde(&donde, Duration::from_secs(2)));
    drop(oidor);
    assert!(!responde(&donde, Duration::from_secs(2)));
    assert!(!responde("sin-puerto", Duration::from_secs(1)));
}
