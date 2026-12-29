<p align="center">
  <img src="./docs/pulso.svg" width="94" height="94" alt="Logo de Pulso">
</p>

<h1 align="center">Pulso</h1>

<blockquote>
  <p align="center">Estudio de bajo eléctrico y armonía jazz en español.<br>Lee en clave de Fa, entrena el oído y compara tus propias tomas, una lección a la vez.</p>
</blockquote>

<p align="center">
  <a href="https://github.com/Mrgamessurvivor/Pulso/releases/tag/v4.4.0"><img alt="Versión 4.4.0" src="https://img.shields.io/badge/versi%C3%B3n-v4.4.0-006edc?style=flat-square"></a>
  <a href="https://github.com/Mrgamessurvivor/Pulso/actions/workflows/windows.yml"><img alt="Compilación y pruebas de Windows" src="https://github.com/Mrgamessurvivor/Pulso/actions/workflows/windows.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/Mrgamessurvivor/Pulso/blob/main/LICENSE"><img alt="Licencia MIT" src="https://img.shields.io/badge/licencia-MIT-7eddbc?style=flat-square"></a>
  <img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-6cbaef?style=flat-square">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-nativo-f5ae76?style=flat-square&amp;logo=rust">
  <img alt="Funciona sin conexión" src="https://img.shields.io/badge/pr%C3%A1ctica-sin_conexi%C3%B3n-bca4ff?style=flat-square">
</p>

<p align="center">
  <a href="https://github.com/Mrgamessurvivor/Pulso/blob/main/VERSIONES.md">Historial de versiones</a> ·
  <a href="https://github.com/Mrgamessurvivor/Pulso/releases">Releases</a> ·
  <a href="https://github.com/Mrgamessurvivor/Pulso/tree/main/native">Documentación</a> ·
  <a href="https://github.com/Mrgamessurvivor/Pulso/blob/main/ARMADURAS.md">Armaduras y escalas</a> ·
  <a href="https://github.com/Mrgamessurvivor/Pulso/blob/main/native/MEJORAS.md">50 mejoras</a>
</p>

<p align="center">
  <a href="https://github.com/Mrgamessurvivor/Pulso/releases/download/v4.4.0/Pulso-Setup.exe"><img src="./docs/descarga.svg" width="273" alt="Descargar Pulso-Setup.exe"></a>
  <br><a href="https://github.com/Mrgamessurvivor/Pulso/releases/download/v4.4.0/Pulso.exe">Abrir sin instalar</a> · <a href="https://github.com/Mrgamessurvivor/Pulso/releases/download/v4.4.0/Pulso.html">Descargar edición web</a> · <a href="https://github.com/Mrgamessurvivor/Pulso/releases/download/v4.4.0/SHA256SUMS.txt">Verificar archivos</a>
</p>

<p align="center">
  <a href="https://github.com/Mrgamessurvivor/Pulso/actions/workflows/panel.yml"><img src="docs/actividad.svg" alt="Actividad real de Pulso durante los últimos treinta días" width="100%"></a>
  <br><sub>Panel diario generado por <a href="https://github.com/Mrgamessurvivor/Pulso/actions/workflows/panel.yml">GitHub Actions</a> con datos del repositorio.</sub>
</p>

## Novedades de 4.4.0

### Banda de jazz con instrumentos reales

Elige **Banda de jazz → Jazz swing → Walking** y pulsa **Tocar con la banda**. Al terminar la primera vuelta, elige **Tocar yo**. El bajo guía se retira y puedes tocar con el piano y la batería sin volver al principio.

- **Escuchar** devuelve el bajo guía mientras los demás músicos siguen tocando.
- **Reto** retira la guía poco a poco en cada vuelta. En Windows pulsa Espacio cuando regrese el primer compás.
- **Diálogo de saxo** propone dos compases y deja dos para que respondas. En Windows lo encontrarás dentro de Ajustar mezcla.
- **Balada con escobillas** se suma a los nueve estilos anteriores. El banco incluye 77 grabaciones individuales de batería, percusión, piano, contrabajo, bajo eléctrico y saxo. Funciona sin conexión.

### En Windows

El nuevo motor mezcla en estéreo a 48 kHz. Permite ajustar niveles y tempo sin reiniciar el acompañamiento. El piano enlaza inversiones, Walking prepara la fundamental siguiente y las voces guía siguen los acordes del ejercicio, también en menor, blues y progresiones propias. En **Ajustar mezcla** puedes activar novenas y trecenas o desactivar el ambiente de sala. La monitorización de la HX Stomp sigue separada.

### En el navegador

Pulso.html incluye las mismas grabaciones, diez estilos y los modos de práctica. Usa el motor de audio del navegador y conserva sus propios arreglos y controles. La mezcla de la banda admite cambios mientras tocas.

[Guía de la banda, fuentes y licencias de los instrumentos](native/INSTRUMENTOS.md)

## También en 4.3.1

En la esquina superior derecha, el botón **amarillo** minimiza, el **verde** maximiza o restaura y el **rojo** cierra Pulso. Puedes pulsar en toda la zona del botón original de Windows. Al pasar el cursor aparece un símbolo. Si cambias de idea, arrastra el puntero fuera del botón antes de soltarlo. Al cerrar, Pulso conserva el aviso de tomas pendientes.

Pulsa **F8** en Windows para mostrar u ocultar los FPS junto al semáforo. El contador mide los cuadros que dibuja la aplicación. En reposo conserva la última lectura sin forzar una animación. La barra clásica sigue disponible si inicias Pulso con el contraste alto de Windows.

<p align="center">
  <img src="./native/docs/semaforo431.png" width="48%" alt="Controles de ventana en modo oscuro con F8 activo">
  <img src="./native/docs/semaforo-claro431.png" width="48%" alt="Controles de ventana en modo claro con F8 activo">
</p>

[Mediciones de rendimiento de 4.3.1](https://github.com/Mrgamessurvivor/Pulso/releases/tag/v4.3.1)

## También en 4.3.0

**Elige qué practicar sin recorrer los menús.** En Windows, pulsa **Ctrl + K** o abre la lupa. Escribe `leccion 03`, `A-012` o un tema como `armaduras`. Puedes buscar entre 24 lecciones, 240 prácticas y 16 secciones. Pulsa **Enter** para abrir el primer resultado o **Esc** para volver.

**Arma tu sesión.** Marca las lecciones y los ejercicios con **+** y pulsa **Guardar en Mi práctica**. Al volver a la lupa, abre **Mi práctica** para retomar la lista. Puedes quitar ejercicios de la lista sin borrar tu progreso.

**Más espacio para tocar.** El inicio da prioridad a continuar la ruta. Los controles secundarios quedan en **Opciones** y **Explorar**. Elige el tema claro u oscuro junto a la lupa. Pulso recuerda tu elección.

<p align="center">
  <img src="./native/docs/ruta430.png" alt="Mi ruta en tema claro con la partitura de Las cuerdas al aire" width="48%">
  <img src="./native/docs/buscar430.png" alt="Buscar en Pulso y abrir Mi práctica" width="48%">
</p>

**[Pulso.html](https://github.com/Mrgamessurvivor/Pulso/releases/download/v4.4.0/Pulso.html)** reúne la edición web en un archivo que puedes abrir sin conexión. Se adapta a pantallas pequeñas. El navegador y la aplicación de Windows guardan el progreso por separado. Exporta una copia JSON antes de cambiar de navegador, equipo o archivo.

Para generar el archivo desde la raíz del repositorio, ejecuta `node local/build.cjs Pulso.html` con Node.js 22 o posterior. Para practicar en [localhost](http://localhost:4173), ejecuta `node local/server.cjs`. Las fuentes locales Inter se distribuyen con [SIL OFL](local/OFL-Inter.txt).

## También en 4.2.0

**Mi ruta** tiene una sola acción principal para empezar. Pulsa una nota para oírla y ver su posición. Usa **Modo atril** para ampliar la partitura y **Esc** para volver. El contador separa la entrada, el compás, el pulso y el total. En **Taller** puedes repetir el pulso difícil con sus vecinos.

**Entrenar** distingue el ensayo dirigido, el repaso pendiente y las respuestas con ayuda. El progreso de memoria se acredita en días diferentes. **Diapasón** pide encontrar la misma altura en otra cuerda. **Banda de jazz** permite seguir dos voces guía y retirar el bajo por etapas.

**Mis tomas** compara los ataques que ambas interpretaciones tienen en común. Ante el silencio indica «Sin medida». Las notas muy cortas conservan la medición del ritmo y una orientación de altura cuando hay suficiente señal. **F7** muestra botones grandes y **F6** abre el menú de Windows.

[Estudio y comprobaciones de las 48 mejoras](native/VALIDACION-420.md) · [Notas de 4.2.0](https://github.com/Mrgamessurvivor/Pulso/releases/tag/v4.2.0) · [Icono para Windows](native/assets/pulso.ico) · [Icono vectorial](docs/pulso.svg)

## Practica a tu ritmo

**Mi ruta** reúne cinco juegos, un taller por lección y una guía para tocar con tu bajo. Puedes empezar sin conectar nada. Las tomas A y B permanecen en su lección y una interpretación completa puede ganar una estrella. Para conservar el audio al cerrar, activa **Ajustes → Recuperación de tomas** o guárdalo en WAV.

[Revisa las 50 mejoras de la 4.1.0](native/MEJORAS.md)

## Actualizar desde Windows

El botón amarillo solo aparece cuando hay una versión estable más reciente. Elige **Actualizar y reiniciar** o **Más tarde**. Si lo aplazas, la flecha te permite volver al aviso desde cualquier sección.

![Partitura en modo atril](native/docs/atril420.png)

Desde **Pulso 4.0.2**, un aviso indica si hay una versión estable nueva. En **Ajustes → Buscar actualizaciones**, selecciona **Actualizar y reiniciar**. Al volver a abrirse, Pulso confirma la versión instalada. Si usas una edición anterior, descarga el instalador una vez.

[Licencia MIT](LICENSE) · [Cómo funcionan las actualizaciones](native/README.md#actualizaciones)

## Primeros cinco minutos

1. Abre **Partituras → Cambiar ejercicio → La y Re · Primer cambio**. Pulsa **Con entrada** y escucha los cuatro clics.
2. Toca cuatro veces La al aire y cuatro veces Re. Cambia a **Alternar cuerdas** cuando te salgan tres vueltas limpias.
3. Busca **Armaduras** y mueve el círculo de Do a Sol. Identifica el Fa sostenido y compruébalo en el diapasón.

![Selección de ejercicios en Pulso](native/docs/ejercicios.png)

## Aprende a tu ritmo

Pulso incluye 24 lecciones, 240 prácticas, 15 armaduras y 18 escalas y modos. Puedes empezar sin límite de tiempo, ocultar las pistas y medir la mediana de tus respuestas. En **Guía y fuentes** hay 13 referencias de lectura y una guía rápida para practicar con el bajo.

![Guía con ilustraciones para cada tema](native/docs/fuentes.png)

**Si vienes de la edición web**, exporta tu copia JSON e impórtala en **Ajustes → Importar progreso**. Los ejecutables de Windows se distribuyen sin firma digital.

[Manual de Windows](native/README.md) · [Qué incluye la versión 4](native/RELEASE.md) · [Diseño y movimiento](native/MOVIMIENTO.md)

<details>
<summary>Manual de la edición web anterior</summary>

## Pulso 3 para navegador

**[Descargar Pulso 3](https://github.com/Mrgamessurvivor/Pulso/releases/tag/v3.0.0)** · [Guía de armaduras](ARMADURAS.md) · [Novedades](RELEASE.md)

En esta edición, **Pulso.html** contiene la interfaz, la ilustración y la síntesis de sonido. Usa la misma copia y el mismo navegador para conservar tu progreso.

### Si vienes de Pulso 1 o 2

Antes de cambiar de archivo, abre tu copia anterior y pulsa **Progreso → Exportar progreso**. En Pulso 3, abre **Progreso → Importar copia** y revisa las cantidades antes de confirmar. La restauración sustituye los datos locales de esta copia. Si ya practicaste con la nueva versión, exporta sus datos primero. La exportación no incluye archivos de audio, MIDI ni partituras importadas.

## Una sesión de 15 minutos

| Tiempo | Práctica | Meta |
| --- | --- | --- |
| 3 min | Ritmo · Negras | Cuenta cuatro clics y marca con Espacio a 60 BPM. |
| 4 min | Armaduras y escalas | Di en voz alta la mayor y su relativa menor. Reconoce Do, Sol y Fa antes de sumar más signos. |
| 5 min | Toca y escucha | Alterna un compás de La al aire y otro de Re. Repite el cambio más difícil. |
| 3 min | Quizzes o Academia | Responde sin pistas. Anota el tempo y algo concreto que quieras probar mañana. |

## Herramientas

| Sección | Qué hacer |
| --- | --- |
| Armaduras y escalas | Explora el círculo, las 15 escrituras y las 18 escalas. Construye, compara, escucha y mide tu velocidad. |
| Academia | Sigue 12 módulos con ejemplos, explicaciones y preguntas. Registra comprensión, reconocimiento, lectura, ejecución y recuerdo otro día. |
| Mi ruta | Conserva el recorrido inicial de 24 lecciones y sus 48 preguntas. La barra de teoría representa quizzes superados. |
| Partituras y Atril | Lee con o sin nombres, compara digitaciones y tablatura, selecciona compases, imprime o guarda en PDF. |
| Toca y escucha | Escucha el modelo, graba una línea, compara tomas y revisa los ataques. |
| Banda de jazz | Practica cuatro progresiones, nueve estilos y cuatro líneas. Crea una progresión de hasta 24 compases. Baja el canal del bajo guía y ocupa tú su lugar. |
| Armonía | Recorre escalas, tríadas, séptimas y modos sobre una nota pedal. En Armaduras → Armonizar prueba tensiones y sustituciones. |
| Ritmo | Seis patrones de toques, silencios, swing y pulso interno. El tiempo en pantalla o teclado se mide por separado del audio del bajo. |
| Oído musical | Intervalos, inversiones, cadencias, tensiones, progresiones y dictados. |
| Pedalera | Cambia el sonido del bajo virtual o aprende tres mensajes MIDI CC para controlar la práctica. |
| Progreso | Repasos, errores, habilidades, tiempos aproximados, resultados, bitácora y copias de seguridad. |

## Notación, grabación y límites

- **Lectura**. La partitura del bajo se escribe una octava sobre el sonido real. La indicación La/3 señala cuerda La, tercer traste. En 6/8 cuenta dos grupos de tres corcheas. El tempo de la app mide negras por minuto.
- **Archivos propios**. El atril abre líneas monofónicas sencillas MIDI y MusicXML sin comprimir, de hasta 1,5 MB, 256 ataques y 256 pulsos. Usa una parte, compás constante de 4/4, 3/4 o 6/8, figuras sencillas alineadas a la corchea y notas MIDI entre 23 y 62. El importador no intenta reconstruir acordes simultáneos, cambios de compás, polirritmia, ligaduras o repeticiones escritas. MIDI se reproduce al tempo elegido en Pulso. Para partituras extensas imprime fragmentos.
- **Ensayo**. Selecciona un micrófono o interfaz disponible, activa auriculares y calibra con ocho ataques tras la cuenta. Las entradas repetidas necesitan una separación breve. La puntuación estima notas y comienzos a partir de una toma monofónica de hasta 95 segundos. Ruido, eco, registros graves, compresión y notas ligadas pueden alterar el resultado. Verifica de oído. La señal por sí sola no identifica la digitación.
- **Privacidad**. Pulso procesa el audio en el dispositivo. Las dos últimas tomas permanecen en memoria hasta recargar. Descárgalas si quieres conservarlas. El modo libre permite capturar hasta 30 segundos. Puedes reproducir una toma en bucle y tocar encima.
- **MIDI**. Requiere un navegador que permita Web MIDI y un equipo configurado para enviar mensajes CC. En Pedalera pulsa «Conectar entrada MIDI» y elige la acción que quieres asignar. El interruptor debe enviar un valor de 64 o superior. La app recibe mensajes, sin escribir presets en tu dispositivo. Si se restringen los permisos, puedes usar todos los ejercicios manuales.
- **Accesos**. Esc detiene la práctica. 1–4 responden los quizzes y series. Enter avanza en las series. Espacio registra toques en Ritmo. La interfaz evita la selección accidental, pero la bitácora sigue siendo editable.

## Compilar y probar

Con Node.js 22 o posterior, desde la raíz del repositorio.

```sh
node build.cjs
node check.cjs
node check-portable.cjs
```

Se genera `build/Pulso.html` y su verificación `build/SHA256SUMS.txt`. También puedes abrir `dist/index.html` con la carpeta completa. Las pruebas de lógica y audio simulado no necesitan paquetes. La comprobación adicional de interfaz de GitHub usa jsdom 26.1.0 temporalmente para ejercitar navegación, eventos y MusicXML. No se distribuye con la aplicación. Una instalación real de navegador, micrófono y pedalera sigue siendo necesaria para evaluar la latencia y el sonido en tu equipo.

## Referencias

[StudyBass](https://www.studybass.com/lessons/meter/counting-off-songs/exercises/) · [Open Music Theory, escalas y armaduras](https://viva.pressbooks.pub/openmusictheory/chapter/major-scales/) · [Modos](https://viva.pressbooks.pub/openmusictheory/chapter/diatonic-modes/) · [ii–V–I](https://viva.pressbooks.pub/openmusictheory/chapter/ii-v-i/) · [Berklee Practice Method](https://online.berklee.edu/store/product?product_id=11340) · [Práctica distribuida](https://ies.ed.gov/ncee/wwc/Docs/PracticeGuide/20072004.pdf) · [MusicXML](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/duration/) · [Line 6](https://origin2.line6.com/hx-stomp-xl/).

</details>

<p align="center"><a href="https://github.com/Mrgamessurvivor/Pulso/releases/tag/v4.4.0">Pulso · v4.4.0</a></p>
