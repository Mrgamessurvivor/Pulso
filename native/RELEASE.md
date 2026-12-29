<p align="center">
  <img src="https://raw.githubusercontent.com/Mrgamessurvivor/Pulso/v4.3.1/docs/pulso.svg" width="94" height="94" alt="Logo de Pulso">
</p>

<h1 align="center">Pulso 4.3.1</h1>

<blockquote>
  <p align="center">Estudio de bajo eléctrico y armonía jazz en español.<br>Lee en clave de Fa, entrena el oído y compara tus propias tomas, una lección a la vez.</p>
</blockquote>

<p align="center">
  <a href="https://github.com/Mrgamessurvivor/Pulso"><img alt="Versión 4.3.1" src="https://img.shields.io/badge/versi%C3%B3n-v4.3.1-006edc?style=flat-square"></a>
  <a href="https://github.com/Mrgamessurvivor/Pulso/actions/workflows/windows.yml"><img alt="Compilación y pruebas de Windows" src="https://github.com/Mrgamessurvivor/Pulso/actions/workflows/windows.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/Mrgamessurvivor/Pulso/blob/v4.3.1/LICENSE"><img alt="Licencia MIT" src="https://img.shields.io/badge/licencia-MIT-7eddbc?style=flat-square"></a>
  <img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-6cbaef?style=flat-square">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-nativo-f5ae76?style=flat-square&amp;logo=rust">
  <img alt="Funciona sin conexión" src="https://img.shields.io/badge/pr%C3%A1ctica-sin_conexi%C3%B3n-bca4ff?style=flat-square">
</p>

<p align="center">
  <a href="https://github.com/Mrgamessurvivor/Pulso/blob/v4.3.1/VERSIONES.md">Historial de versiones</a> ·
  <a href="https://github.com/Mrgamessurvivor/Pulso/releases">Releases</a> ·
  <a href="https://github.com/Mrgamessurvivor/Pulso/tree/v4.3.1/native">Documentación</a> ·
  <a href="https://github.com/Mrgamessurvivor/Pulso/blob/v4.3.1/ARMADURAS.md">Armaduras y escalas</a> ·
  <a href="https://github.com/Mrgamessurvivor/Pulso/blob/v4.3.1/native/MEJORAS.md">50 mejoras</a>
</p>

<p align="center">
  <a href="https://github.com/Mrgamessurvivor/Pulso/releases/download/v4.3.1/Pulso-Setup.exe"><img src="https://raw.githubusercontent.com/Mrgamessurvivor/Pulso/v4.3.1/docs/descarga.svg" width="273" alt="Descargar Pulso-Setup.exe"></a>
  <br><a href="https://github.com/Mrgamessurvivor/Pulso/releases/download/v4.3.1/Pulso.exe">Abrir sin instalar</a> · <a href="https://github.com/Mrgamessurvivor/Pulso/releases/download/v4.3.1/Pulso.html">Descargar edición web</a> · <a href="https://github.com/Mrgamessurvivor/Pulso/releases/download/v4.3.1/SHA256SUMS.txt">Verificar archivos</a>
</p>

<p align="center">
  <a href="https://github.com/Mrgamessurvivor/Pulso/actions/workflows/panel.yml"><img src="https://raw.githubusercontent.com/Mrgamessurvivor/Pulso/main/docs/actividad.svg" alt="Actividad real de Pulso durante los últimos treinta días" width="100%"></a>
  <br><sub>Panel diario generado por <a href="https://github.com/Mrgamessurvivor/Pulso/actions/workflows/panel.yml">GitHub Actions</a> con datos del repositorio.</sub>
</p>

## Controles de ventana y rendimiento

En la esquina superior derecha, el botón **amarillo** minimiza, el **verde** maximiza o restaura y el **rojo** cierra Pulso. Puedes pulsar en toda la zona del botón original de Windows. Al pasar el cursor aparece un símbolo. Si cambias de idea, arrastra el puntero fuera del botón antes de soltarlo. Al cerrar, Pulso conserva el aviso de tomas pendientes.

Pulsa **F8** en Windows para mostrar u ocultar los FPS junto al semáforo. El contador mide los cuadros que dibuja la aplicación. En reposo conserva la última lectura sin forzar una animación. La barra clásica sigue disponible si inicias Pulso con el contraste alto de Windows.

<p align="center">
  <img src="https://raw.githubusercontent.com/Mrgamessurvivor/Pulso/v4.3.1/native/docs/semaforo431.png" width="48%" alt="Controles de ventana en modo oscuro con F8 activo">
  <img src="https://raw.githubusercontent.com/Mrgamessurvivor/Pulso/v4.3.1/native/docs/semaforo-claro431.png" width="48%" alt="Controles de ventana en modo claro con F8 activo">
</p>

### Qué cambió al dibujar

Pulso reutiliza la ilustración de Inicio para cada tema y tamaño de ventana. Las transiciones usan un temporizador de alta resolución cuando Windows lo permite, con un objetivo de 60 cuadros por segundo.

| Prueba de dibujo a 2560 × 1360 | 4.3.0 | 4.3.1 |
| --- | ---: | ---: |
| Inicio | 10,8 FPS | 60,3 FPS |
| Navegación lateral | 38,7 FPS | 60,0 FPS |
| Mi ruta | 35,4 FPS | 60,0 FPS |
| Alternar Inicio y Mi ruta | 17,9 FPS | 60,1 FPS |

Mediciones locales de dibujo y copia de cuadros en memoria, con una compilación optimizada y 60 intervalos por escenario. La prueba adicional de ventana Win32 fuera de pantalla registró aproximadamente 60 FPS en Inicio y Mi ruta. Los valores dependen del equipo y la carga. La frecuencia del monitor se mide por separado.

En el navegador se mantienen los controles de ventana del propio navegador.

## Cómo actualizar

Si ya usas Pulso para Windows, guarda tus tomas y elige **Ajustes → Buscar actualizaciones → Actualizar y reiniciar**. Para una primera instalación en Windows 10 u 11 x64, descarga [Pulso-Setup.exe](https://github.com/Mrgamessurvivor/Pulso/releases/download/v4.3.1/Pulso-Setup.exe). También puedes ejecutar [Pulso.exe](https://github.com/Mrgamessurvivor/Pulso/releases/download/v4.3.1/Pulso.exe) sin instalar.

**[Pulso.html](https://github.com/Mrgamessurvivor/Pulso/releases/download/v4.3.1/Pulso.html)** reúne la edición web en un archivo que puedes abrir sin conexión. Se adapta a pantallas pequeñas. El navegador y la aplicación de Windows guardan el progreso por separado. Exporta una copia JSON antes de cambiar de navegador, equipo o archivo.

Los ejecutables se distribuyen **sin firma digital**. Compara la huella SHA-256 de la descarga con [SHA256SUMS.txt](https://github.com/Mrgamessurvivor/Pulso/releases/download/v4.3.1/SHA256SUMS.txt). El código de Pulso usa la licencia MIT. La edición web incluye Inter con su licencia SIL OFL.

[Comparar con 4.3.0](https://github.com/Mrgamessurvivor/Pulso/compare/v4.3.0...v4.3.1) · [Historial de versiones](https://github.com/Mrgamessurvivor/Pulso/blob/v4.3.1/VERSIONES.md)
