# Pulso 4.2.0 · Validación de las 48 mejoras

Edición de Windows x64 en Rust. Referencia de comparación [4.1.2](https://github.com/Mrgamessurvivor/Pulso/tree/v4.1.2). El HTML anterior conserva su propio motor. Esta entrega cambia su pie de versión.

## Qué se probó

La batería ordinaria de Windows pasó 71 pruebas. Otros dos ensayos requieren la pareja física HX Stomp XL y Razer BlackShark V2 Pro. Ambos se ejecutaron por separado en modo silenciado. El instalador se prueba en una carpeta temporal y la prueba de migración usa un perfil sintético. Las capturas usan lecciones públicas y datos de prueba.

| Tareas | Comportamiento e indicio verificable |
| --- | --- |
| P01 | Do mayor admite «Ninguno». Se comprueban 15 armaduras, en cifrado latino y anglosajón, con el tono acreditado. |
| P02 | Cinco aciertos el mismo día conservan la revisión de mañana. El reloj atrasado no concede crédito doble. Una corrección tras un error se practica de nuevo. |
| P03, P08 | Entre 25 vencidas, la más antigua entra primero. Tras veinte errores, las cinco aún sin ver pasan por delante en la tanda siguiente. |
| P04, P07 | Se guarda un desplazamiento opcional por ataque. La comparación calcula el cambio medio del error absoluto de los pares comunes y muestra faltantes. Cero pares da «Sin medida». Las tomas antiguas sin datos comparables se identifican. |
| P05, P12 | Cuatro corcheas de La a 180, 184, 185 y 190 BPM conservan los cuatro ataques. A partir de 185 BPM la ventana de una corchea queda por debajo de 3.584 muestras a 22.050 Hz. Se avisa antes de grabar y se evita puntuar la altura provisional. |
| P06, P09 | El historial separa Quiz rápido, Repaso pendiente, Ensayo dirigido, Autoevaluación y rondas normales. Se registra el número de estímulos distintos. |
| P10, P42 | Resultados libres, asistidos, erróneos, fuera de tiempo, autoevaluados y pistas de partitura. Exportación local con campos permitidos, sin muestras, dispositivos, texto libre ni datos de la bitácora. |
| P11 | El aviso ocupa el pie, bajo los controles de grabación. En una sesión de solo lectura se pide exportar. |
| P13, P14 | Primer paso con «Escuchar ejemplo» como única acción principal. Omitir y recuperar conservan el paso individual de cada lección. |
| P15, P16 | Marcas en los interruptores. Entrada separada y contador de pulso local y total, con límite de 32 en el ejercicio de ocho compases. |
| P17, P18 | Pulsar una nota la reproduce y señala la posición. Se pasa de toda la ayuda a solo trastes y luego a lectura sin pistas. Se puede revelar una sola nota. |
| P19 | Atril con notación ampliada al 140 %, indicador de pulso, tres acciones principales y retorno con Esc. |
| P20 | F7 agrupa las acciones en páginas de diez. Los controles alternativos se comprueban a 840 × 528 y 96, 144 y 192 DPI, en Inicio, Mi ruta, Entrenar y Toca y escucha. Los botones compactos originales siguen disponibles. |
| P21, P22 | Orden de foco por zona y retorno al cerrar paneles. F6 abre el menú de Windows. El proveedor UI Automation expone nombre, rol, foco, estado por texto e invocación. Prueba de todos los controles de la primera lección y rechazo de una acción obsoleta. Falta validar el recorrido con una persona usando Narrador. |
| P23 | Reducir movimiento conserva los objetivos de interacción y el pulso musical. Pruebas de animación, repintado, foco y tamaño. |
| P24 | Guarda lección, vista, posición, taller, atril, tonalidad y ayudas, independientemente de la recuperación de audio. Se restaura sin abrir la entrada ni iniciar la reproducción. |
| P25, P26 | Lectura y Academia comparten agenda con Mi ruta. Las armaduras en repaso rotan entre nombre, signos, grado y ubicación de la tónica. |
| P27 | Al equivocarse en Fa o Si♭ se explica el bemol decisivo. Se intercalan dos estímulos y se recupera la pregunta. Si termina la ronda, queda para la siguiente ronda mixta del ejercicio. |
| P28, P29 | Respuesta mental y revelación separadas. Dos días de rondas mixtas con al menos 90 % sin ayuda habilitan la sugerencia de acortar la exposición. El límite de respuesta es independiente. |
| P30 | Mi♯ en Fa♯ mayor aparece escrito por función en la escala y el pentagrama. Se explica su equivalencia sonora con Fa. |
| P31 | Cada una de las 240 fichas de Academia alterna la pregunta inicial con la lectura y ejecución de una nota del propio ejemplo. El control automático verifica el nombre elegido. |
| P32 | El reto del diapasón distingue misma altura, misma cuerda y otra octava en instrumentos de cuatro, cinco y seis cuerdas. |
| P33 | En el Taller de la lección 19, Re dórico y Re frigio conservan un pedal de Re. Se contrastan los grados 2 y 6. |
| P34 | Dos voces del ii–V–I mayor con las funciones 3–7–3 y 7–3–7, comprobadas en doce centros. |
| P35 | El pulso difícil se escucha con los vecinos disponibles y se puede volver al compás entero. |
| P36 | Bajo guía por etapas. El cambio de tono durante el reto exige pulsar en el cierre tras una vuelta completa. La tolerancia es de 150 ms, con un tope de 0,45 pulsos. |
| P37, P39 | La monitorización verifica los dispositivos y muestra nombres, canales y frecuencia. La compensación personal se asocia a la ruta de captura y su formato. Se distingue del retardo físico sin medir. |
| P38, P41 | Se diferencian silencio, nivel débil, útil y saturación. Tras una pérdida simulada de la HX se mantiene la nota pendiente y hace falta reanudar manualmente. El programa no sube la ganancia automáticamente. |
| P40 | Detector orientativo de ventanas cortas, sin otorgar estrellas por una lectura provisional. Resultados sintéticos en la tabla inferior. |
| P43 | Se muestra si la toma está en memoria, es recuperable o fue exportada en WAV. Se comprobó la restauración de ambos espacios desde archivos temporales de la lección. |
| P44 | Copia anterior válida y escritura temporal. Se simularon una colisión de escritura y un perfil truncado. Se bloquea el reemplazo y se ofrece exportar. |
| P45 | Muestreo local de pintura y discontinuidades de captura por minuto. Véanse condiciones y resultados abajo. |
| P46 | Perfil de formato anterior, conservación de campos y tomas pendientes, bloqueo antes de descargar y antes de reiniciar. El instalador verifica dos despliegues temporales. |
| P47 | Firma opcional de la aplicación antes de incrustarla y del instalador después. Esta distribución carece de firma de editor. |
| P48 | Notas, capturas, historial, licencia MIT y comprobación de los archivos por GitHub Actions. |

## Señales cortas

Se probaron 245 ventanas sintéticas con fundamental y segundo armónico. Cada combinación se repitió con cinco fases. Los registros corresponden a MIDI 23, 28, 33, 38, 43, 48 y 55. Se contó una abstención cuando faltaban muestras o ciclos estables.

| Muestras por ventana | Casos | Aciertos | Abstenciones | Errores de octava | Otros errores |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1.500 | 35 | 0 | 35 | 0 | 0 |
| 2.000 | 35 | 30 | 5 | 0 | 0 |
| 2.500, 3.000, 3.575, 3.584 y 4.410 | 175 | 175 | 0 | 0 | 0 |

Queda por contrastar el detector con interpretaciones reales etiquetadas, articulaciones, cuerdas y niveles distintos. No se conservaron grabaciones de un alumno.

## Rendimiento en Windows

Prueba local en modo release, a 1280 × 840, con monitorización WASAPI a 48 kHz, salida silenciada y seis segundos por fase. El percentil 95 incluye la pintura de la superficie en memoria. En la última fase se dibujó una forma de onda sintética durante la captura de la HX. No se guardaron muestras de entrada.

| Fase | Cuadros dibujados | Pintura p95 | Tramas de audio entregadas | Descartes | Discontinuidades por minuto observadas |
| --- | ---: | ---: | ---: | ---: | ---: |
| Inicio en reposo, repintado forzado | 58 | 37,89 ms | 287.040 | 0 | 0 |
| Navegación por 16 secciones | 246 | 31,27 ms | 287.040 | 0 | 0 |
| Vista de grabación | 280 | 7,58 ms | 287.040 | 0 | 0 |

La prueba silenciosa independiente también entregó 287.040 tramas sin descartes ni discontinuidades. Estas ventanas cortas no miden latencia acústica, una sesión larga ni la experiencia de tocar. Para evaluar el aprendizaje, compara aciertos sin pistas y mediana de reacción al inicio y siete días después con tonos mezclados.

## Reproducción

Desde la raíz del repositorio en Windows x64, con Rust MSVC y Windows SDK.

```powershell
cargo test --locked --manifest-path native/Cargo.toml --bin pulso
cargo test --locked --manifest-path native/Cargo.toml --bin pulso labeled_windows_by_register -- --nocapture
node check.cjs
node check-portable.cjs
./native/package.ps1
```

Las siguientes pruebas opcionales abren la pareja USB durante unos segundos con salida silenciada.

```powershell
cargo test --locked --manifest-path native/Cargo.toml --bin pulso hardware_silent -- --ignored --nocapture
cargo test --locked --manifest-path native/Cargo.toml --release --bin pulso muted_under_render_load -- --ignored --nocapture
```

Para publicar una compilación firmada, el responsable del editor configura un certificado propio en el almacén de Windows, su huella en `PULSO_SIGN_THUMBPRINT` y el servicio de sellado RFC 3161 en `PULSO_TIMESTAMP_URL`. El empaquetado comprueba SignTool, el editor y el sello antes de anunciar la identidad. No se incluyen claves en el repositorio. [Referencia de Microsoft sobre SignTool](https://learn.microsoft.com/en-us/dotnet/framework/tools/signtool-exe).
