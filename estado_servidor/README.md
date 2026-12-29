# estado_servidor

`murta-servidor` comprueba cada 20 segundos si el servidor acepta una conexión
y escribe `/run/murta/servidor` (formato en el repositorio `interfaces`).
Lo da por caído después de dos fallos seguidos. No usa la API ni envía datos.

La dirección se pone en `/etc/murta/servidor.conf`, solo en el equipo:

```
direccion=equipo:puerto
```

Sin ese archivo, la barra no muestra el servidor.
