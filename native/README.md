# Pulso 4 · Windows x64

[Instalador de Windows](https://github.com/Mrgamessurvivor/Pulso/releases/download/v4.3.1/Pulso-Setup.exe) · [Versión portátil](https://github.com/Mrgamessurvivor/Pulso/releases/download/v4.3.1/Pulso.exe) · [Novedades](RELEASE.md) · [Diseño y movimiento](MOVIMIENTO.md)

Elige **Pulso-Setup.exe** para instalar en tu cuenta de Windows. La carpeta de instalación es `%LOCALAPPDATA%\Programs\Pulso`. Puedes desinstalar desde Aplicaciones instaladas. La aplicación, el instalador y el desinstalador son nativos. Están destinados a Windows 10 y 11 de 64 bits en procesadores x64. El instalador permite añadir un acceso directo al escritorio.

## Ventana de Windows en 4.3.1

En la esquina superior derecha, el botón **amarillo** minimiza, el **verde** maximiza o restaura y el **rojo** cierra Pulso. Puedes pulsar en toda la zona del botón original de Windows. Al pasar el cursor aparece un símbolo. Si cambias de idea, arrastra el puntero fuera del botón antes de soltarlo. Al cerrar, Pulso conserva el aviso de tomas pendientes.

Pulsa **F8** en Windows para mostrar u ocultar los FPS junto al semáforo. El contador mide los cuadros que dibuja la aplicación. En reposo conserva la última lectura sin forzar una animación. La barra clásica sigue disponible si inicias Pulso con el contraste alto de Windows.

Para repetir las pruebas de dibujo en PowerShell desde esta carpeta, usa un proceso de prueba aislado. La primera prueba usa superficies de memoria. La segunda crea una ventana fuera de pantalla y comprueba coordenadas del sistema, mensajes de ratón, comandos y tiempos. Usa un perfil temporal. Ninguna de estas pruebas necesita una interfaz de audio.

```powershell
$env:PULSO_PACING = '1'
try {
    cargo test --release --locked --bin pulso windows_frame_ -- --nocapture --test-threads=1
} finally {
    Remove-Item Env:PULSO_PACING
}
```

## Buscar y guardar en 4.3.0

**Elige qué practicar sin recorrer los menús.** En Windows, pulsa **Ctrl + K** o abre la lupa. Escribe `leccion 03`, `A-012` o un tema como `armaduras`. Puedes buscar entre 24 lecciones, 240 prácticas y 16 secciones. Pulsa **Enter** para abrir el primer resultado o **Esc** para volver.

**Arma tu sesión.** Marca las lecciones y los ejercicios con **+** y pulsa **Guardar en Mi práctica**. Al volver a la lupa, abre **Mi práctica** para retomar la lista. Puedes quitar ejercicios de la lista sin borrar tu progreso.

**Más espacio para tocar.** El inicio da prioridad a continuar la ruta. Los controles secundarios quedan en **Opciones** y **Explorar**. Elige el tema claro u oscuro junto a la lupa. Pulso recuerda tu elección.

<p align="center">
  <img src="./docs/ruta430.png" alt="Mi ruta en tema claro con la partitura de Las cuerdas al aire" width="48%">
  <img src="./docs/buscar430.png" alt="Buscar en Pulso y abrir Mi práctica" width="48%">
</p>

## Práctica guiada en 4.2.0

**Mi ruta** tiene una sola acción principal para empezar. Pulsa una nota para oírla y ver su posición. Usa **Modo atril** para ampliar la partitura y **Esc** para volver. El contador separa la entrada, el compás, el pulso y el total. En **Taller** puedes repetir el pulso difícil con sus vecinos.

**Entrenar** distingue el ensayo dirigido, el repaso pendiente y las respuestas con ayuda. El progreso de memoria se acredita en días diferentes. **Diapasón** pide encontrar la misma altura en otra cuerda. **Banda de jazz** permite seguir dos voces guía y retirar el bajo por etapas.

**Mis tomas** compara los ataques que ambas interpretaciones tienen en común. Ante el silencio indica «Sin medida». Las notas muy cortas conservan la medición del ritmo y una orientación de altura cuando hay suficiente señal. **F7** muestra botones grandes y **F6** abre el menú de Windows.

Elige **Entrenar → Primero de memoria** para ocultar las opciones y comprobar una respuesta mental. En la ronda verificada una pista o una repetición de audio marca el intento como asistido. La agenda programa los repasos a 1, 3, 7, 14 y 30 días. Un error anticipa la revisión. Las tarjetas antiguas mantienen sus fechas hasta que elijas revisarlas en Progreso. Exportar métricas incluye hasta 4.000 intentos con fecha, identificadores, tiempo, ayuda y resultado. La exportación excluye bitácora, nombres de equipos y muestras.

En **Mi ruta → Taller**, usa **Aislar pulso difícil**, luego **Compás entero**. La lección 19 compara Re dórico y Re frigio. En **Banda de jazz**, elige una voz del ii–V–I en el tono indicado. En el reto de menos bajo marca el primer pulso de la nueva vuelta con Espacio. La comprobación se basa en esa pulsación, sin evaluar el fraseo del instrumento.

[Pruebas, datos y limitaciones](VALIDACION-420.md)

## Mi ruta y grabaciones

En las cuatro primeras lecciones, abre **Jugar** y selecciona uno de los cinco retos. Con **Tab** recorre los controles, con **Enter** o **Espacio** actívalos y con **F6** abre el menú de acciones de Windows. Las opciones de **Taller** cambian según la lección. **Entrenar → Entender antes de correr** separa el razonamiento de la velocidad.

**Oír bajo** requiere una Line 6 HX Stomp o HX Stomp XL como entrada USB y unos Razer BlackShark V2 Pro como salida. La escucha se inicia a petición y usa WASAPI. Empieza con poca ganancia. Esc termina la escucha. La cadena digital añade retardo y la calibración compensa la evaluación, sin eliminar el retardo del monitoreo. Para grabar elige también la entrada de la HX en **Mis tomas**. Usa una señal limpia y toca una nota por vez.

**Mis tomas** reserva A y B para cada lección y un par para el trabajo libre. **Detalles A/B** muestra los errores y compara tomas con la misma frase, configuración, tempo y compensación. En **Ajustes**, la recuperación es opcional y guarda audio local en `%LOCALAPPDATA%\Pulso\estudio.tomas`. Guarda una copia cada cuatro segundos durante la captura y al terminar. Al desactivarla se conservan las copias existentes. El JSON de progreso excluye el audio. Para archivar más de dos interpretaciones, usa **Guardar WAV** antes de reemplazar un espacio.

[Lista de 50 mejoras y pruebas](MEJORAS.md)

## Tamaño de la ventana

Pulso se abre maximizado. Haz doble clic en la barra de título para alternar entre la pantalla maximizada y una ventana de tamaño ajustable. Al colocar Pulso y otra aplicación lado a lado, los accesos rápidos se reorganizan si la ventana queda estrecha. El escalado de la interfaz es independiente de la impresión y la exportación de ejercicios.

## Cómo estudiar

- **Mi ruta** empieza con las cuerdas al aire. En **Ajustes** puedes elegir cuatro, cinco o seis cuerdas. En **Academia** marca lo que comprendiste, oíste, leíste y tocaste. Regresa otro día para comprobar si todavía lo recuerdas.
- **Partituras** incluye La y Re, alternancia de cuerdas, escala de Do, ii–V–I en Do y en Fa, cortes y silencios. Abre **Cambiar ejercicio** con el ratón o Tab y Enter. Elige con ↑ y ↓ y confirma con Enter. Esc cierra el menú. Las teclas del 1 al 6 también eligen una frase con el menú abierto.
- **Armaduras** conecta cada tonalidad y su relativa. En Do mayor, Re dórico y Mi frigio comparten las notas de Do. Busca esas escalas con **Por familia** y compara su sonido. Con **Misma tónica** se mantiene la raíz para comparar intervalos.
- **Entrenar** combina preguntas de identificación, construcción, grados y oído. Comienza sin límite. Prueba luego una exposición de 1 segundo. Mira la mediana de los aciertos y la precisión antes de intentar 500 ms. La exposición visual y el plazo para responder son independientes.
- **Diapasón** permite escuchar una posición, explorar hasta el traste 24 y guardar una guía animada. **Armonía** muestra tríadas y séptimas. En **Banda de jazz** cambia el tono, el estilo y la mezcla o crea una progresión.
- **Ritmo** mide los toques con Espacio. **Oído musical** proporciona siete familias de preguntas. En las rondas, 1 a 4 responde, Enter avanza y Espacio repite el audio disponible.
- **Toca y escucha** usa el dispositivo elegido solo tras activar el afinador, grabar o confirmar la calibración. Pulsa La al aire ocho veces después de los cuatro clics de calibración. Graba una frase por toma, con auriculares, y pulsa Detener. Guarda en WAV antes de salir. El límite de grabación es de unos 95 segundos.
- **Pedalera** procesa la síntesis de Pulso con compresión, chorus y eco. Conecta un controlador MIDI que envíe CC y asigna reproducir, metrónomo y detener. La entrada del instrumento sirve para afinación, captura y análisis de una voz.

## Guía y fuentes

Hay una ilustración distinta en cada una de las 13 referencias y en los cuatro apartados de ayuda. En la lista puedes usar la rueda del ratón, arrastrar el indicador, pulsar ↑, ↓, Inicio, Fin, Re Pág o Av Pág. **Dos columnas** muestra todos los enlaces a la vez. El pie indica la versión del programa instalado y permite abrir su publicación en GitHub. Puedes practicar sin conexión. Las referencias y la búsqueda de versiones usan internet.

## Actualizaciones

El botón amarillo solo aparece si GitHub confirma una versión estable posterior con el instalador de Windows disponible y su huella SHA-256. Para buscarla a mano, usa **Ajustes → Buscar actualizaciones**.

El aviso muestra el número de la versión nueva y espera a que termines la ronda o la grabación. **Más tarde** o **Esc** cierran el aviso y conservan el icono. La pregunta automática aparece una sola vez por versión durante la sesión. Vuelve a pulsar la flecha si decides instalarla. Con el aviso abierto, Tab permite seleccionar una acción y Enter la confirma.

![Ejemplo del aviso con una versión de prueba](docs/actualizaciones.png)

Al abrir Pulso y cada cuatro horas, el programa consulta la publicación estable más reciente del repositorio público. No envía el progreso, las tomas ni las notas de la bitácora. Para usar solo comprobaciones manuales, abre **Ajustes** y desactiva **Avisos automáticos**.

Cuando aparezca una versión nueva, guarda las tomas en WAV, termina las rondas activas y pulsa **Actualizar y reiniciar**. Pulso guarda el perfil y comprueba que el archivo recibido coincide en nombre, versión, tamaño y SHA-256 con el instalador publicado en GitHub. Esta comprobación depende de la cuenta que publica el release. Los ejecutables carecen de firma de editor. Si la conexión falla puedes seguir estudiando.

El nuevo instalador comprueba el arranque del programa y conserva los accesos existentes. Al finalizar se abre Pulso con un aviso de confirmación. Desde el modo portátil se instala la aplicación para el usuario actual y se conserva el archivo portátil original. Este mecanismo requiere la versión 4.0.2 o posterior.

El proyecto se distribuye con [licencia MIT](../LICENSE).

![Fuentes en formato de lista](docs/lista.png)

## Progreso y formatos

El perfil está en `%LOCALAPPDATA%\Pulso\estudio.json`. Las dos ediciones de Windows usan el mismo perfil. Para migrar desde el navegador, exporta un JSON desde la copia habitual de Pulso 3 y elige **Ajustes → Importar progreso**. Pulso 4 conserva los campos anteriores y respalda el perfil local antes de reemplazarlo. Los resúmenes de rendimiento de PC empiezan con las nuevas rondas. Conserva tu archivo de origen para consultar los informes de la edición web.

Con la recuperación apagada, exporta las tomas antes de cerrar. El detector compara ataques y alturas, con estimaciones sujetas a ruido y latencia. Utiliza una señal limpia y toca una sola nota por vez. El importador está pensado para líneas sencillas de bajo en MIDI o MusicXML sin comprimir, con un compás estable, sin voces superpuestas, hasta 256 pulsos de negra y alturas MIDI de 23 a 62. Se simplifica la escritura enarmónica. El metrónomo toma la negra como unidad.

## Compilación

Con Rust estable para MSVC x64, Visual Studio Build Tools para C++ y Windows SDK, ejecuta desde este directorio en PowerShell.

```powershell
cargo run --locked
.\package.ps1
```

El script ejecuta las pruebas, compila primero la aplicación y luego el instalador con el binario integrado. En una carpeta temporal comprueba la apertura y cancelación del asistente, la instalación y actualización de archivos, un acceso directo y el arranque del binario extraído en modo de prueba. Evita modificar el registro durante esa prueba. Deja ambos ejecutables y sus sumas SHA-256 en `target/entrega` o bajo el directorio indicado por `CARGO_TARGET_DIR`.

Para verificar la descarga, compara la salida de `Get-FileHash .\Pulso-Setup.exe -Algorithm SHA256` con el valor del archivo SHA256SUMS.txt del mismo release. Los ejecutables no llevan firma digital.
