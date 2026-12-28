# Pulso

Estudio personal de bajo eléctrico y armonía jazz en español. La aplicación funciona sin conexión y sin servicios externos.

## Cómo empezar

1. En [Releases](https://github.com/Mrgamessurvivor/Pulso/releases/latest), descarga **Pulso.html** y ábrelo en Chrome o Edge.
2. En **Ajustes** selecciona el número de cuerdas. La configuración inicial es de seis cuerdas.
3. Abre **Mi ruta** y elige **Las cuerdas al aire**. Escucha cada nota, tócala en tu bajo y contesta el quiz.

Para trabajar desde el código fuente abre `dist/index.html` con todos los archivos de `dist` en su sitio.

## Herramientas

| Sección | Práctica |
| --- | --- |
| Mi ruta | 24 lecciones, de las cuerdas al aire al walking bass |
| Quizzes | Lectura, intervalos, acordes, posiciones y repaso de errores |
| Diapasón y Partituras | Notas, digitaciones, silencios y reproducción a tempo |
| Armonía | Ocho escalas y modos, tríadas, séptimas, nota pedal y reto de los doce tonos |
| Pedalera y Afinador | Efectos sobre el bajo virtual y detección opcional de notas aisladas |
| Progreso | Registro de práctica y copias de seguridad en JSON |

El progreso pertenece al navegador y a la ubicación desde donde abres la aplicación. Expórtalo antes de cambiar de copia. El micrófono se activa a petición del usuario y la señal se procesa en el dispositivo. Las pruebas del afinador usan señales simuladas.

## Validación y empaquetado

Usa Node.js 22 o posterior. No hay dependencias de npm.

```sh
node check.cjs
node build.cjs
```

El primer comando prueba la teoría musical, los ejercicios, los quizzes y el afinador mediante simulaciones. El segundo reúne los estilos, los scripts y la ilustración en `build/Pulso.html` y genera su suma SHA-256. El archivo HTML se puede distribuir por separado.

