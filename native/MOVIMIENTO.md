# Diseño y movimiento en Pulso

Se revisaron las catorce referencias y se adaptaron las ideas aplicables al estudio de bajo. El código de ejecución está escrito en Rust. Las referencias son proyectos de componentes, animación, gráficos, interpolación y formación. Pulso utiliza implementaciones propias con GDI+, GDI y el reloj de audio de Windows. No instala esos paquetes ni interpreta escenas, scripts o archivos Lottie.

| Referencia | Aplicación concreta en Pulso | Dónde comprobarla |
| --- | --- | --- |
| [Affect UI](https://github.com/flohoeller/affectui) | Controles reutilizables, foco visible, estados de selección y confirmación. | En Partituras, abre Cambiar ejercicio con el teclado. |
| [Remotion](https://github.com/remotion-dev/skills) | La escala exportada se genera por índice de nota. Cada fotograma dura 6000 dividido por los BPM, redondeado a centésimas de segundo. | En Diapasón, guarda la misma guía a 60 y a 120 BPM. |
| [Motion](https://github.com/motiondivision/motion) | El halo de la tonalidad y la entrada de la portada usan la respuesta de un resorte amortiguado. | Selecciona otra tonalidad en el círculo. |
| [Lottie Web](https://github.com/airbnb/lottie-web) | Las formas vectoriales de cada signo tienen un momento de aparición, compartido al redibujar en distintas resoluciones. | Observa cómo aparecen los signos de Si mayor. |
| [Anime.js](https://github.com/juliangarnier/anime) | La entrada de cada sostenido o bemol se retrasa en función de su posición. | Compara las armaduras de Sol y Re. En el quiz aparece todo de inmediato. |
| [Motion Canvas](https://github.com/motion-canvas/motion-canvas) | Una línea de tiempo musical controla la cuenta previa, el compás, el resaltado y los cambios de página. | Usa Con entrada en Cuatro compases. |
| [Manim](https://github.com/ManimCommunity/manim) | Geometría didáctica del círculo de quintas, separación por ángulos de 30° y relación mayor y menor. | Cambia de Do a Sol y a Re. Observa las relativas y la regla escrita. |
| [Two.js](https://github.com/jonobr1/two.js) | El pentagrama, los signos, las figuras y los controles se construyen con trazos vectoriales. | Amplía la ventana y revisa Corcheas y silencios. |
| [Konva](https://github.com/konvajs/konva) | Cada zona interactiva se registra por orden de dibujo. El menú superior intercepta los clics sobre las capas inferiores. | Abre el selector y haz clic fuera. La primera pulsación solo cierra el menú. |
| [TweenJS](https://github.com/CreateJS/TweenJS) | Las barras interpolan su anchura con una curva cúbica que se frena al llegar a la meta. | Abre Inicio después de practicar. |
| [Lume](https://github.com/lume/lume) | El diapasón representa profundidad mediante grosor, sombras y relieve. La separación de los trastes sigue la relación física del temperamento igual. | Compara el primer traste con el duodécimo. La representación es 2D. |
| [gifenc](https://github.com/mattdesl/gifenc) | El exportador propio crea un GIF89a con paleta indexada y compresión LZW. | Guarda una escala en GIF y ábrela fuera de Pulso. |
| [Shifty](https://github.com/jeremyckahn/shifty) | El avance normalizado de cada pulso determina el tamaño del marcador y su retorno al tamaño de reposo. | Escucha una escala en el diapasón. |
| [Ola](https://github.com/franciscop/ola) | La aguja interpola hacia la nueva medición de afinación. | Activa el afinador y pulsa una cuerda sostenida. |

En **Ajustes → Reducir movimiento** se omiten las entradas graduales, los pulsos de tamaño, el recorrido continuo y la interpolación de la aguja. Los estados musicales y la nota activa siguen visibles. El GIF tiene su propio tiempo y solo se crea al solicitarlo.

Las rutinas se encuentran en [dibujo](src/draw.rs), [interfaz](src/ui.rs), [partitura y GIF](src/visual.rs), [audio](src/audio.rs) y [sesiones](src/app.rs).
