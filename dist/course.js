'use strict';
const blocks=['Primer contacto','Leer en clave de Fa','Tonos y escalas','Construir acordes','Lenguaje del jazz','Tocar con intención'];
const course=[];
function lesson(name,sub,info,task,line,q,a,why,q2,a2,why2,tool='neck',dur=[]){
 course.push({name,sub,info,task,line,quiz:[[q,a,why],[q2,a2,why2]],tool,dur,min:8+Math.floor(course.length/4)*2});
}
lesson('Las cuerdas al aire','Conoce tu bajo y aprende a identificar el sonido de cada cuerda.',
'Una cuerda al aire suena sin que pises ningún traste. Se escribe 0. La más gruesa suena más grave y la más delgada, más aguda. La cuerda 1 es la más aguda. En el dibujo queda arriba.',
'Apoya el pulgar en la pastilla. Pulsa suavemente con el índice, apaga la cuerda y sigue con el medio. Di el nombre de cada nota, primero de grave a aguda y luego al revés.',[],
'¿Cómo tocas una cuerda al aire?','Sin pisar trastes|Piso el primero|Piso el quinto|Piso el doce','El 0 significa que la mano que pisa deja esa cuerda libre.',
'¿Cuál suele sonar más grave?','La más gruesa|La más delgada|La más corta|Todas igual','En tu afinación estándar, la más gruesa da la nota más baja.');
lesson('Encuentra tu primer Do','Descubre qué cambia cuando avanzas un traste.',
'Los trastes son las barritas de metal. Pisa justo antes de la barrita, del lado de la cabeza del bajo. Cada traste que avanzas hacia el cuerpo sube un semitono, el paso más pequeño que usaremos.',
'Busca la cuerda La. Toca al aire y luego en los trastes 2 y 3. Di La, Si, Do y vuelve a Si. Repite cuatro veces dejando sonar una sola cuerda.',[33,35,36,35],
'¿Dónde está Do en la cuerda La?','Traste 3|Traste 1|Traste 2|Al aire','Desde La subes a La♯, Si y Do. Son tres trastes.',
'¿Cuánto subes al avanzar un traste?','Un semitono|Un tono|Una octava|Una quinta','Un traste es un semitono. Dos seguidos hacen un tono.');
lesson('Un pulso estable','Toca a tiempo y deja espacio entre las notas.',
'El pulso es el latido regular que puedes seguir con el pie. BPM indica cuántos pulsos hay en un minuto. A 60 BPM pasa un segundo entre dos clics. En 4/4 agrupamos los pulsos de cuatro en cuatro.',
'Pon 60 BPM. Cuenta 1, 2, 3, 4. Primero da palmadas. Luego toca un La por clic alternando índice y medio. Prueba ocho compases sin acelerar el último pulso.',[33,33,33,33],
'¿Cuántos pulsos de negra hay en un compás de 4/4?','4|2|3|8','El número superior indica cuatro pulsos y el inferior que la negra vale un pulso.',
'¿A qué velocidad hay un clic por segundo?','60 BPM|120 BPM|40 BPM|90 BPM','Sesenta pulsos en sesenta segundos dan uno cada segundo.','metro');
lesson('Los nombres de las notas','Aprende a leer Do, Re, Mi y también C, D, E.',
'Do, Re, Mi, Fa, Sol, La, Si se escriben C, D, E, F, G, A, B. Después de Si volvemos a Do, ahora más agudo. El mismo nombre a otra altura puede quedar a una octava.',
'Toca Do, Re, Mi y Fa. Luego di C, D, E, F sobre los mismos sonidos. Cambia entre ambos idiomas sin detener el pulso.',[36,38,40,41],
'¿Qué nota es B?','Si|La|Re|Fa','Las letras comienzan por La = A. La siguiente es Si = B.',
'¿Cómo se escribe Mi con letras?','E|D|M|F','C, D, E corresponden a Do, Re, Mi.');
lesson('Tu primera partitura','Usa los puntos de la clave de Fa como referencia.',
'El pentagrama tiene cinco líneas. Se cuentan desde abajo. Los dos puntos de la clave de Fa rodean la cuarta línea, que es Fa. La línea inferior es Sol y la superior es La. El bajo eléctrico suena una octava por debajo de lo escrito.',
'Mira primero el Fa. Baja al espacio vecino para Mi y sube al siguiente para Sol. Canta y toca los cuatro sonidos, luego oculta los nombres en Partituras.',[41,40,41,43],
'¿Qué nota rodean los puntos de la clave?','Fa|Do|La|Re','El Fa de la cuarta línea es tu punto de referencia.',
'¿Desde dónde cuentas las líneas?','Desde abajo|Desde arriba|Desde el centro|Desde la derecha','La primera línea queda abajo. Las notas más agudas se colocan más arriba.','score');
lesson('Líneas y espacios','Lee sin ir contando desde la primera nota.',
'De abajo arriba, las líneas son Sol, Si, Re, Fa y La. Los espacios son La, Do, Mi y Sol. Pasar de una línea al espacio contiguo significa ir al nombre vecino, aunque la distancia en trastes puede cambiar.',
'Toca las cuatro notas de los espacios. Después ve a Partituras, elige Líneas y espacios y lee una vuelta sin nombres. Señala el Do antes de tocar.',[33,36,40,43],
'¿Qué hay en el segundo espacio?','Do|Si|Mi|Sol','Los espacios son La, Do, Mi y Sol. El segundo es Do.',
'¿Qué hay en la línea del centro?','Re|Do|La|Mi','Sol, Si, Re. La tercera línea corresponde a Re.','score');
lesson('Cuánto dura una nota','Lee negras, blancas y redondas sobre cuatro pulsos.',
'En 4/4 una negra tiene cabeza rellena y dura un pulso. Una blanca lleva cabeza hueca y plica, el palito vertical, y dura dos. La redonda es hueca sin plica y dura cuatro.',
'Sostén Do mientras cuentas uno y dos. Toca dos negras en tres y cuatro. En el compás siguiente deja sonar Do durante los cuatro pulsos.',[36,38,40,36],
'¿Cuántas negras dura una blanca?','2|1|3|4','Una blanca ocupa dos pulsos de negra.',
'¿Qué figura ocupa el compás completo de 4/4?','Redonda|Blanca|Negra|Corchea','Una redonda dura cuatro negras.','score',[2,1,1,4]);
lesson('Silencio y subdivisión','Divide el pulso en dos y aprende a cortar el sonido.',
'Dos corcheas iguales caben en una negra. Cuéntalas diciendo «uno y, dos y». Un silencio de negra ocupa un pulso completo. Sigue contando aunque detengas el sonido con los dedos.',
'Toca dos corcheas en uno, calla en dos, toca otra pareja en tres y sostén la última nota durante el cuarto pulso. Luego intercambia las manos que apagan la cuerda.',[36,36,null,38,40,36],
'¿Cuántas corcheas caben en una negra?','2|4|1|3','Cada corchea dura la mitad de una negra.',
'¿Qué haces durante un silencio?','Sigo contando sin sonar|Paro el metrónomo|Repito la nota|Salto un pulso','El silencio tiene duración. El pulso sigue.','score',[.5,.5,1,.5,.5,1]);
lesson('Tonos y semitonos','Distingue los dos tamaños de paso en una escala.',
'Un tono equivale a dos semitonos. Mi y Fa están a un traste, igual que Si y Do. Los demás vecinos naturales están a dos. El sostenido ♯ sube un semitono y el bemol ♭ lo baja.',
'En la cuerda Re toca los trastes 0, 2, 3 y 5. Di Re, Mi, Fa, Sol. Observa el paso corto de Mi a Fa y el largo de Fa a Sol.',[38,40,41,43],
'¿Cuántos trastes separan Mi de Fa en una cuerda?','1|2|3|4','Mi y Fa son vecinos a distancia de semitono.',
'¿Qué hace un bemol?','Baja un semitono|Sube un tono|Sube un semitono|Baja dos tonos','Por ejemplo, Si♭ está un traste por debajo de Si.');
lesson('La escala mayor','Construye la escala de Do y llévala a cualquier tono.',
'Una tonalidad se organiza alrededor de una nota de reposo, la tónica. La escala mayor se construye con los pasos tono, tono, semitono, tono, tono, tono, semitono. Llamamos grados a sus posiciones del 1 al 7.',
'Toca Do mayor de ida y vuelta. Cuenta los grados en voz alta. En Armonía cambia a Sol mayor y escucha cómo Fa♯ deja a Sol a un semitono.',[36,38,40,41,43,45,47,48],
'¿Qué notas están a medio tono en Do mayor?','Mi–Fa y Si–Do|Do–Re y Re–Mi|Sol–La y La–Si|Fa–Sol y Sol–La','Los pasos cortos son del grado 3 al 4 y del 7 al 8.',
'¿Qué alteración lleva Sol mayor?','Fa♯|Mi♭|Si♭|Do♯','Subir Fa a Fa♯ conserva el último semitono hasta Sol.','harmony');
lesson('Tercera, quinta y octava','Reconoce las distancias que dibujan una línea de bajo.',
'Un intervalo es la distancia entre dos notas. Desde Do, Mi es la tercera mayor, Sol la quinta justa y el Do siguiente la octava. Están a 4, 7 y 12 semitonos. Contamos los nombres incluyendo la primera nota.',
'Canta la siguiente nota antes de escucharla. Toca Do, Mi, Sol, Do. Busca después la octava de La en la misma cuerda, doce trastes más arriba.',[36,40,43,48],
'¿Cuál es la quinta justa de Do?','Sol|Fa|Mi|La','Do, Re, Mi, Fa, Sol. Siete semitonos de distancia.',
'¿Cuántos semitonos tiene una octava?','12|7|8|10','Del traste 0 al 12 repites el nombre a otra altura.','ear');
lesson('El color menor','Compara Do mayor con La menor natural.',
'La menor natural usa La, Si, Do, Re, Mi, Fa y Sol. Comparte notas con Do mayor, pero descansa en La. Se llaman relativas. Comparando desde la misma raíz, la tercera menor queda un semitono por debajo de la mayor.',
'Activa el pedal de La en Armonía y selecciona Menor natural. Canta La, Do, Mi, La. Compara después Do y Do♯ sobre el mismo La.',[33,36,40,45],
'¿Cuál es la relativa menor de Do mayor?','La menor|Do menor|Mi menor|Re menor','Empieza en el sexto grado de Do mayor y conserva las notas.',
'¿Cuál es la tercera menor de La?','Do|Do♯|Re|Si','La a Do son tres semitonos. La a Do♯ son cuatro.','harmony');
lesson('Tríadas mayores y menores','Convierte tres notas en un acorde y un arpegio.',
'Una tríada básica reúne fundamental, tercera y quinta. La tercera mayor está a cuatro semitonos y la menor a tres. Al tocar las notas una tras otra haces un arpegio. Juntas forman el acorde.',
'Toca Do, Mi, Sol, Mi. En la segunda vuelta baja Mi a Mi♭ y escucha cómo cambia el color de la tríada.',[36,40,43,40],
'¿Qué notas forman Do mayor?','Do Mi Sol|Do Mi♭ Sol|Do Fa Sol|Do Re Mi','La tercera mayor de Do es Mi y la quinta justa es Sol.',
'¿Qué nota cambia de Do mayor a Do menor?','Mi baja a Mi♭|Sol baja a Fa|Do sube a Re|Sol sube a La','Cambias la tercera de mayor a menor.','harmony');
lesson('Acordes de una tonalidad','Entiende por qué Re es menor en Do mayor.',
'Forma un acorde saltando una nota de la escala cada vez. Desde Re salen Re, Fa y La. Re a Fa son tres semitonos, así que la tríada es menor. En una escala mayor las tríadas son mayor, menor, menor, mayor, mayor, menor y disminuida.',
'En Do mayor escucha los grados I, ii, iii y IV. Toca solo sus fundamentales. Repite en Fa mayor y nombra los dos acordes menores.',[36,38,40,41],
'¿Qué acorde sale del segundo grado de Do mayor?','Re menor|Re mayor|Mi menor|Fa mayor','Al elegir una nota sí y otra no salen Re, Fa y La.',
'¿Cuál es la tercera de Mi menor en Do mayor?','Sol|Sol♯|Fa|La','Mi, Sol y Si forman Mi menor. Mi sigue siendo natural.','harmony');
lesson('Acordes de séptima','Descifra maj7, m7, 7 y m7♭5.',
'Añade otra tercera a la tríada. Cmaj7 tiene Do Mi Sol Si. C7 baja Si a Si♭ y Cm7 también baja Mi a Mi♭. En Cm7♭5 también baja Sol a Sol♭. Un 7 sin otras letras, como en C7, indica una tríada mayor con séptima menor.',
'Toca las cuatro notas de Cmaj7. Luego reemplaza la última por Si♭ y escucha la diferencia. Usa el selector de séptimas para comparar Dm7 y G7.',[36,40,43,47],
'¿Qué nota completa Cmaj7?','Si|Si♭|La|Re','La séptima mayor de Do es Si, once semitonos por encima.',
'¿Cuál tiene tercera mayor y séptima menor?','C7|Cm7|Cmaj7|Cm7♭5','C7 contiene Do, Mi, Sol y Si♭.','harmony');
lesson('Fundamental y bajo','Aprende a leer un acorde con barra.',
'La fundamental da nombre al acorde. La nota más grave puede ser otra. En C/E, la letra a la izquierda dice Do mayor y la de la derecha pide Mi como bajo. Como Mi es la tercera, es la primera inversión.',
'Imagina C, C/E, F y G7. Toca Do, Mi, Fa y Sol, una por pulso. Repite dejando que el resto del acorde suene en tu cabeza.',[36,40,41,43],
'¿Qué nota grave pide C/E?','Mi|Do|Sol|Fa','La nota tras la barra es la del bajo.',
'¿Cuál sigue siendo la fundamental de C/E?','Do|Mi|Sol|La','El acorde se llama Do mayor, aunque Mi sea el sonido más grave.','neck');
lesson('El ii–V–I mayor','Escucha cómo la tensión encuentra reposo.',
'En Do mayor, ii–V–I se toca Dm7, G7, Cmaj7. El ii prepara, el V crea tensión y el I descansa. Las cifras indican los grados de la escala sobre los que nacen los acordes.',
'Escucha el ciclo en Armonía. Toca Re durante cuatro clics, luego Sol y termina en Do durante dos compases. Hazlo en Fa y Si♭ antes de subir el tempo.',[38,31,36,36],
'¿Cuál es el V7 de Do mayor?','G7|Dm7|Cmaj7|Am7','Sol es el quinto grado. Sol, Si, Re y Fa forman G7.',
'¿Qué completa Dm7 y G7 en un ii–V–I de Do?','Cmaj7|Dmaj7|Gm7|F7','La progresión resuelve al primer grado, Do mayor con séptima mayor.','harmony',[4,4,4,4]);
lesson('Las notas guía','Une los acordes con movimientos pequeños.',
'La tercera y la séptima revelan gran parte del color del acorde. En Dm7, Fa es tercera. En G7, Fa es séptima. Cuando llega Cmaj7, Fa puede bajar un semitono a Mi.',
'Canta Fa, Fa, Mi, Mi mientras suena ii–V–I. Luego prueba Do, Si, Si, Si. Por último recupera las fundamentales y escucha por dentro las voces que cantaste.',[41,41,40,40],
'¿Qué función tiene Fa en G7?','Séptima menor|Tercera mayor|Quinta justa|Fundamental','Sol, Si, Re y Fa forman G7. Fa es la séptima.',
'¿A qué tercera de Cmaj7 puede bajar Fa?','Mi|La|Do|Si','El movimiento de Fa a Mi es de un semitono.','harmony',[4,4,4,4]);
lesson('Dórico y frigio','Distingue dos modos menores por su segunda.',
'Con las notas naturales, si Re es el centro oyes Re dórico. Si Mi es el centro oyes Mi frigio. Ambos tienen tercera menor. El dórico tiene segunda mayor y sexta mayor. El frigio tiene segunda menor y sexta menor.',
'En Armonía elige Re dórico y enciende el pedal. Después compara con Re frigio sin cambiar la tónica. Fíjate en Mi frente a Mi♭. Finalmente escucha Mi frigio y Mi dórico.',[38,40,41,45,38,39,41,45],
'En Do mayor, ¿qué modo parte de Mi con las mismas notas?','Mi frigio|Mi dórico|Mi lidio|Mi mayor','Mi, Fa, Sol, La, Si, Do y Re. El primer paso corto identifica su segunda menor.',
'¿Qué sexta tiene Re dórico?','Si natural|Si♭|La|Do','La sexta mayor desde Re es Si natural. Re menor natural tendría Si♭.','harmony');
lesson('Swing y contratiempo','Siente el peso de los tiempos dos y cuatro.',
'En el swing, la pareja de corcheas suele sonar larga y corta. Para empezar, divide el pulso en tres y toca la primera y la tercera parte. Es una aproximación. La proporción cambia al variar el tempo y el estilo.',
'Abre el metrónomo y acentúa 2 y 4. Camina a negras con el bajo mientras marcas esos dos tiempos con el pie. Luego canta las parejas de corcheas por encima.',[36,40,43,45],
'¿Qué pulsos vamos a destacar en 4/4?','2 y 4|1 y 3|Solo el 1|3 y 4','El ejercicio entrena el apoyo en los tiempos pares.',
'¿Cómo puedes empezar a sentir una pareja con swing?','Larga y corta|Dos largas iguales|Solo silencios|Corta y larga','Piensa en tres partes por pulso y entra en la primera y en la última.','metro');
lesson('Walking bass','Llega al siguiente acorde con una dirección clara.',
'En un walking básico hay una negra por pulso. Empieza en una fundamental, usa notas del acorde y apunta al siguiente acorde en el cuarto pulso. Una aproximación cromática llega desde un semitono arriba o abajo.',
'Toca Re, Fa, La y La♭ sobre Dm7. Llega a Sol en G7. Continúa por Si, Re y Re♭ para aterrizar en Do cuando reinicies en Cmaj7. Crea otra ruta cambiando los pulsos 2 y 3.',[38,41,45,44,43,47,38,37,36,40,43,40],
'¿Cuál se acerca a Sol desde un semitono arriba?','La♭|La|Fa|Si','La♭ baja un traste hasta Sol.',
'¿Qué papel tiene el cuarto pulso en este ejercicio?','Preparar la llegada|Parar el compás|Cambiar la afinación|Duplicar el tempo','Puedes crear dirección anticipando la siguiente fundamental.','score');
lesson('El ii–V–i menor','Resuelve el dominante hacia un acorde menor.',
'En La menor puedes usar Bm7♭5, E7 y Am. El segundo grado tiene quinta disminuida. En E7 aparece Sol♯, que sube a La con mucha dirección. Esa nota viene de La menor armónica.',
'Toca Si, Mi y La. Canta el Sol♯ justo antes de llegar a La. En Armonía selecciona La y Menor armónica para escuchar la séptima elevada.',[35,40,44,45],
'¿Qué nota de E7 conduce por semitono a La?','Sol♯|Sol|Mi|Si','Sol♯ es la tercera de E7 y está un semitono por debajo de La.',
'¿Cuál es el ii semidisminuido en La menor?','Bm7♭5|Bmaj7|Dm7|G7','Si, Re, Fa y La forman Bm7♭5.','harmony');
lesson('Transporta por cuartas','Conserva la función al cambiar de tonalidad.',
'Transportar es mover todo el ejercicio manteniendo sus distancias. Recorre las tónicas Do, Fa, Si♭, Mi♭, La♭, Re♭, Sol♭, Si, Mi, La, Re y Sol. Cambia de octava para mantenerte en un registro cómodo.',
'Toca las fundamentales del ii–V–I en Do y después en Fa. Repite en tres tonos al día. Anota el tempo al que logras tres vueltas sin perder el pulso.',[38,31,36,36,31,36,41,41],
'¿Cuál es el ii–V–I en Fa mayor?','Gm7 C7 Fmaj7|Dm7 G7 Cmaj7|Am7 D7 Gmaj7|Em7 A7 Dmaj7','En Fa los grados segundo, quinto y primero son Sol, Do y Fa.',
'¿Qué tónica sigue a Si♭ al subir una cuarta justa?','Mi♭|Mi|La|Re','Sube cinco semitonos desde Si♭.','harmony');
lesson('Tu primera línea de jazz','Diseña, toca y evalúa una línea propia de cuatro compases.',
'Usa un compás de Dm7, otro de G7 y dos de Cmaj7. En la primera vuelta toca solo fundamentales. En la segunda crea una respuesta con terceras y quintas. En la tercera añade una aproximación en el cuarto tiempo.',
'Graba una toma por tu cuenta a 65 BPM. Escucha el pulso, la limpieza y las llegadas. Anota una sola mejora en Progreso. Repite a igual velocidad en otros tres tonos y después en los doce.',[38,41,45,44,43,35,38,37,36,40,43,47,48,43,40,36],
'¿Qué conviene evaluar primero al escuchar tu toma?','Si mantengo el pulso|Cuántos efectos usé|El volumen máximo|La velocidad máxima','Una línea clara y estable permite que los acordes se entiendan.',
'¿Qué harías después de tres vueltas limpias?','Probar otro tono|Cambiar todo a la vez|Dejar de contar|Duplicar los BPM','Transportar comprueba que entiendes los grados y no dependes de una posición.','harmony');
