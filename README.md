# Pulso · bajo y armonía jazz

Un estudio en español para aprender a tocar el bajo, leer en clave de Fa y acompañar una progresión de jazz en los doce tonos. Incluye 24 lecciones y herramientas que puedes abrir por separado. Los sonidos se generan en tu dispositivo.

**[Descargar la versión más reciente](https://github.com/Mrgamessurvivor/Pulso/releases/latest)** · [Cambios de la versión 2](RELEASE.md)

Descarga **Pulso.html** de los archivos adjuntos del release y ábrelo en Chrome o Edge. Conserva el archivo en la misma carpeta. El estudio funciona sin internet. Solo los enlaces de consulta necesitan conexión.

## Si vienes de Pulso 1

1. Abre tu archivo anterior en el navegador de siempre y elige **Progreso → Exportar progreso**. Conserva el JSON.
2. Abre la nueva copia y revisa **Progreso**. Si ya ves tus datos, continúa donde te quedaste.
3. Para trasladarlos, elige **Importar copia**, abre el JSON y verifica las cantidades. **Restaurar copia** sustituye los datos actuales de ese navegador. Exporta primero si quieres conservarlos.

## Tus primeros 15 minutos

En el menú, pulsa tu nombre para elegir 4, 5 o 6 cuerdas. La configuración inicial es de seis cuerdas. Prueba el sonido a volumen bajo.

| Tiempo | Abre | Qué hacer |
| --- | --- | --- |
| 3 min | Ritmo → Negras | A 60 BPM, escucha el patrón. Inicia la prueba, espera cuatro clics y pulsa Espacio una vez por clic durante cuatro compases. |
| 8 min | Mi ruta → Las cuerdas al aire | Escucha el ejemplo. Di cada nombre y toca la cuerda sin pisar trastes. Apágala antes de pasar a la siguiente. Cuenta las vueltas limpias. |
| 4 min | Hacer el quiz | Intenta responder antes de mirar las opciones. Repite los errores y revisa el repaso pendiente al volver mañana. |

Cuando estés listo para tocar con la banda, elige **Do → ii–V–I mayor → Fundamentales**. Cuenta cuatro tiempos por acorde. Toca Re, Sol, Do y otra vez Do. Después pulsa **Quitar bajo guía** y conserva el pulso con la batería y las teclas.

## Mapa de práctica

| Herramienta | Qué puedes hacer |
| --- | --- |
| Mi ruta | Avanzar por seis niveles. Dos respuestas correctas en una ronda completan la lección. Las vueltas limpias se registran a mano. |
| Partituras | Generar 2, 4 u 8 compases en tres dificultades. Escuchar notas, ver cuerda y traste, nombrar la nota indicada, imprimir o practicar con micrófono. |
| Diapasón | Localizar la tónica, recorrer escalas, alternar grados y nombres y escuchar posiciones. |
| Armonía | Comparar ocho escalas y modos, construir tríadas y séptimas, oír una nota pedal y seguir el reto de los 12 tonos. |
| Ritmo | Practicar seis patrones, revisar adelantos, retrasos y toques extra. El resultado mide las pulsaciones en pantalla o teclado y puede verse afectado por la latencia. |
| Banda de jazz | Elegir cuatro progresiones y cuatro líneas de bajo. Regular bajo, batería y teclas mientras suenan. |
| Oído musical y Quizzes | Distinguir dirección, intervalos, tríadas y séptimas. Repasar las preguntas pendientes y los errores. |
| Pedalera | Probar compresión, chorus y delay sobre el bajo virtual. La nota pedal de Armonía sostiene la tónica. |
| Afinador | Comparar notas aisladas. Si el navegador permite el micrófono, la entrada se analiza localmente. La detección no mide digitación ni ritmo. |
| Progreso | Registrar práctica, tiempos aproximados, resultados y notas. Exportar e importar copias JSON. |

**Teclas** · Esc detiene la reproducción, 1–4 responden los quizzes y Espacio registra toques durante la prueba de ritmo. Si el navegador restringe el micrófono, siguen disponibles las referencias sonoras. Las copias locales dependen del navegador y de la ubicación del archivo. No hay sincronización en la nube.

## Fuentes de estudio

En **Guía y fuentes** se incluyen 12 enlaces. Entre ellos están [StudyBass](https://www.studybass.com/lessons/meter/counting-off-songs/exercises/), [Open Music Theory](https://viva.pressbooks.pub/openmusictheory/chapter/ii-v-i/), [Aural Skills Exercises](https://mlpp.pressbooks.pub/auralskills/chapter/rhythm-practice/) y la [guía del Institute of Education Sciences](https://ies.ed.gov/ncee/wwc/Docs/PracticeGuide/20072004.pdf). Los intervalos de 1, 3, 7, 14 y 30 días son una decisión de diseño que aplica el principio de práctica distribuida.

## Código, pruebas y empaquetado

Para usar el código fuente, abre `dist/index.html` con el resto de la carpeta en su sitio. Para obtener el archivo único, usa Node.js 22 o posterior desde la raíz del repositorio. No necesita dependencias de npm.

```sh
node check.cjs
node build.cjs
node check-portable.cjs
```

El primer script comprueba lecciones, posiciones, escalas, quizzes, plantillas y detección de altura. El segundo integra scripts, estilos e ilustración en `build/Pulso.html` y genera `build/SHA256SUMS.txt`. El tercero ejecuta el JavaScript de la copia integrada con reloj, almacenamiento, nodos de audio y elementos de interfaz simulados. Comprueba progresiones, lecturas, puntuación, repasos y copias. La acústica del instrumento, el aspecto en cada pantalla y la latencia real requieren comprobación en el dispositivo.
