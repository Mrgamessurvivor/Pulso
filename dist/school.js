'use strict';
// Each class combines a concept, a specific task and a playable variation.
const syllabus=[
 ['Fundamentos',4,[
 ['La cuerda La','La al aire suena sin apretar. Alterna índice y medio.','33 33 33 33'],
 ['Dos cuerdas','Cambia entre La y Re. Apaga la cuerda anterior con un dedo libre.','33 38 33 38'],
 ['El primer Do','En la cuerda La, avanza dos trastes hasta Si y uno más hasta Do.','33 35 36 35'],
 ['Paso corto','Mi y Fa están separados por un traste. Compara con los dos trastes de Fa a Sol.','28 29 31 29'],
 ['Primer acompañamiento','Deja sonar la fundamental y vuelve sin saltarte el pulso de regreso.','36 36 41 43']]],
 ['Técnica',4,[
 ['Alternancia','Mantén la fuerza de ambos dedos pareja. Repite con el dedo contrario al inicio.','33 33 35 35'],
 ['Cruce de cuerdas','Toca solo cuerdas al aire y comprueba que queda una sola vibrando.','28 33 38 43'],
 ['Desplazamiento','En la cuerda La, acerca la mano a cada nueva posición antes de pulsar.','33 36 38 40'],
 ['Octavas','Desde el Do del tercer traste de La, busca el Do del quinto traste de Sol. Apaga la primera nota antes de pulsar la otra.','36 48 36 48'],
 ['Control del final','Acorta cada sonido sin adelantar la entrada que le sigue.','38 38 41 43']]],
 ['Lectura en clave de Fa',5,[
 ['Anclas del pentagrama','Los dos puntos rodean Fa. El segundo espacio es Do. Ubícalos antes de contar.','36 41 36 41'],
 ['Vecinos','Subir de línea a espacio avanza una letra. Anticipa siempre la nota siguiente.','35 36 38 40'],
 ['De línea a línea','Al saltar un espacio, saltas un nombre. Lee la dirección antes que la distancia.','31 35 38 41'],
 ['Fuera del pentagrama','Mi grave y Do agudo pueden aparecer en líneas adicionales. Usa las líneas exteriores como referencia.','28 31 45 48'],
 ['Accidentales','Un bemol baja un traste. Busca el becuadro que cancela su efecto dentro del compás.','38 39 40 38']]],
 ['Ritmo y subdivisión',4,[
 ['Una cuerda','Cuenta 1 y 2 y 3 y 4 y. Conserva ese movimiento aun en los silencios.','33 33 33 33'],
 ['Acentos','Haz destacar 2 y 4 sin cambiar la duración de los pulsos.','36 43 36 43'],
 ['Síncopa','Sostén el sonido que entra entre dos pulsos. Evita atacarlo al pasar el siguiente clic.','33 36 38 36'],
 ['Notas cortas','Apaga el sonido con las dos manos y continúa contando.','36 36 43 43'],
 ['Cambio de acorde','Mira la siguiente raíz mientras tocas el último pulso del compás.','38 43 36 36']]],
 ['Tonos e intervalos',5,[
 ['Escala mayor','Cuenta 2, 2, 1, 2, 2, 2, 1 trastes. Los pasos cortos caen al llegar a 4 y 8.','0 2 4 5 7 9 11 12'],
 ['Tercera menor','Tres trastes entre raíz y tercera dan el color menor. Canta esa tercera antes de tocarla.','0 3 7 3'],
 ['Tercera mayor','Cuatro trastes sobre la raíz. Vuelve a la misma raíz y compara con solo tres.','0 4 7 4'],
 ['Cuartas y quintas','La cuarta justa abarca cinco trastes. La quinta justa, siete.','0 5 7 12'],
 ['Sexta y séptima','Escucha la sexta mayor, luego el impulso de la séptima mayor hacia la octava.','0 9 11 12']]],
 ['Armonía funcional',5,[
 ['Reposo','El grado I establece la tónica. Toca raíz, tercera, quinta y séptima mayor.','0 4 7 11'],
 ['Preparar el V','El ii de una tonalidad mayor es menor. Identifica su tercera antes de tocar el arpegio.','2 5 9 12'],
 ['Tensión','La tercera y la séptima menor del dominante forman un tritono. Canta el regreso al I.','7 11 14 17'],
 ['Grado vi','El vi es un acorde menor construido en el sexto grado. Compáralo con el I.','-3 0 4 7'],
 ['Bajo invertido','Empieza por la tercera del acorde mayor. El bajo cambia aunque el acorde sea el mismo.','4 7 12 7']]],
 ['Modos y escalas',2,family.slice(0,10).map((name,i)=>[name,scInfo[[0,1,2,0,3,4,5,6,7,0][i]],''])],
 ['Construir líneas',4,[
 ['Raíz y quinta','Alterna dos apoyos del acorde. Para variar, cambia de octava en la última nota.','0 7 12 7'],
 ['Arpegio ascendente','Dibuja el acorde mayor de séptima sin repetir la raíz.','0 4 7 11'],
 ['Aproximación inferior','Llega a la siguiente raíz desde el traste inferior al final de cada vuelta.','0 4 7 -1'],
 ['Aproximación superior','Toca el vecino cromático superior al final para que resuelva hacia abajo.','0 4 7 1'],
 ['Movimiento contrario','Baja por el acorde y termina con un paso ascendente hacia la octava al repetir.','12 7 4 11']]],
 ['Armonía jazz',5,[
 ['Novena y trecena','La novena es una segunda una octava más arriba. Sobre el dominante, la trecena agrega el color de la sexta.','0 4 10 14 21 14 10 4'],
 ['Dominante secundario','Convierte el segundo grado en un acorde dominante y dirige su tercera hacia la raíz del V.','2 6 9 12 7 11 14 17'],
 ['Sustitución tritonal','Sustituye la raíz del V por la nota a seis semitonos. Escucha su descenso cromático al I.','2 5 1 5 0 4 7 11'],
 ['Intercambio modal','Compara IV mayor y iv menor prestado del modo menor. Solo la tercera desciende un semitono.','5 9 5 8 0 4 7 11'],
 ['Voces guía','Une la séptima del ii con la tercera del V. Después mueve la séptima del V a la tercera del I.','12 11 5 4']]],
 ['Improvisación',4,[
 ['Motivo','Imita el ritmo y cambia solo la última altura. Compara el resultado con la frase original.','0 2 4 2'],
 ['Pregunta y respuesta','Toca la idea, deja un compás vacío y contesta con otra dirección.','0 3 5 7'],
 ['Pentatónica menor','Limita tu respuesta a los grados 1, ♭3, 4, 5 y ♭7.','0 3 5 7 10 7 5 3'],
 ['Envolvente','Rodea la nota de llegada con un vecino por arriba y otro por abajo.','7 5 3 4'],
 ['Desarrollo','Conserva la figura rítmica y toca su contorno desde otro grado.','0 2 4 7 2 4 5 9']]],
 ['Oído y transcripción',2,[
 ['Dirección','Cierra los ojos. Explica la dirección de cada salto antes de buscar las notas.','0 4 2 0'],
 ['Mayor o menor','Canta ambas terceras partiendo del mismo sonido y compara su distancia.','0 4 0 3'],
 ['Escuchar el bajo','Identifica las raíces de un ii–V–I. Toca primero la última, que es el reposo.','2 7 0 0'],
 ['Inversiones','Reconoce cómo se conserva la tríada aunque empiece en su quinta.','7 12 16 12'],
 ['Dictado','Anota primero el ritmo y luego las alturas. Verifica en el atril.','0 2 3 7 5 3 2 0']]],
 ['Interpretación y composición',2,[
 ['Frase de dos compases','Diseña una respuesta al segundo compás. Conserva un sonido común con el primero.','0 4 7 4 5 9 12 9'],
 ['Final','Ensaya una llegada del dominante a la tónica y decide cuánto durará la última nota.','7 11 14 11 0 4 7 12'],
 ['Blues','Usa estas raíces como mapa y prueba una vuelta entera en Banda de jazz.','0 0 0 0 5 5 0 0 7 5 0 7'],
 ['Rearmonización','Compara el bajo del ii–V–I con el que sustituye V por ♭II. Graba las dos versiones.','2 7 0 0 2 1 0 0'],
 ['Recital','Prepara una vuelta de I–vi–ii–V, silencia el bajo guía y desarrolla dos variaciones propias.','0 -3 2 7 0 4 7 11']]]
];
const schoolList=syllabus.flatMap(([group,count,topics],g)=>topics.flatMap(([title,tip,recipe],u)=>range(count).map(v=>{
 const keysByStep=g===8&&u===0?[0,5,7,4,9]:[0,5,7,2,3],k=g===6?[2,7][v]:keysByStep[v],root=g<4?0:rootM(k);
 let pat=recipe.split(' ').map(Number),line=pat.map(n=>root+n-(g>=4&&root+Math.max(...pat)>58?12:0)),dur=[],name='',task='',m=0;
 if(g<4){
  name=['Imitar','Leer','Variar','Mantener','Anticipar'][v];
  task=['Escucha una vuelta y repite.','Lee sin reproducir primero.','Fíjate en el cambio de duración.','Toca el ejemplo tres veces sin cortar el pulso.','Mira un pulso por delante de tus dedos.'][v];
  let patterns=g===3?[[1,1,1,1],[.5,1.5,1,1],[1,.5,.5,2],[.5,.5,1,2]]:[[1,1,1,1],[2,2,2,2],[1,1,2,4],[.5,.5,1,2],[1.5,.5,1,1]];
  dur=patterns[v].slice();if(g<2&&v===1)line.reverse();
  if(g===3&&v===3){line.splice(2,0,null);dur.splice(2,1,1,1);dur[4]=1}
 }else{
  name=keys[k];task='Nombra la tónica. Toca el patrón y llévalo después a otra tonalidad.';
  if(g===6){let s=scaleList(fifthsFor(k),u,true);line=s.map(x=>root+x.v).concat(root+12);while(line.length%4)line.push(null);
   tip='Desde '+keys[k]+', usa los grados '+formulas[u].replaceAll('b','♭').replaceAll('#','♯')+'. Escucha el color sobre el pedal y canta el regreso a la tónica.';task='Compara la tercera y la séptima con la escala mayor. Si falta un grado, identifica la nota que lo rodea.'}
  if(g===10){task=v?'Escribe y toca de memoria antes de revelar las notas.':'Canta y encuentra la frase de oído.'}
 }
 return {g,u,v,k,group,title,name,task,tip,line,dur,root}
})));
function fifthsFor(k){return [0,-5,2,-3,4,-1,-6,1,-4,3,-2,5][pc(k)]}
let schoolGroup=0,schoolId=-1,schoolMask=false,schoolAnswer='',schoolTab=0;
function studyStatus(i){
 let v=P.lab.steps[i]||{};
 return [v.understood,v.heard,v.read,v.played,v.mastered]
}
function schoolChoose(i){
 silence();schoolId=i;schoolGroup=schoolList[i].g;schoolMask=schoolGroup===10||schoolList[i].v===1;schoolAnswer='';
 P.lab.last=i;save();go('school')
}
function schoolCheck(i,j,on=true){
 let v=P.lab.steps[i]??={},a=['understood','heard','read','played','mastered'][j];
 if(j===4&&(!studyStatus(i).slice(0,4).every(Boolean)||!v.first||v.first>=dateKey())){notify('Completa las cuatro prácticas y vuelve otro día para comprobar que lo recuerdas.');return}
 v[a]=on;if(j===3&&on){v.first??=dateKey();v.bpm=P.bpm;v.help=!schoolMask}
 if(!on&&j<4)v.mastered=false;save();render()
}
const conceptChecks=[
 ['¿Qué significa tocar al aire?|Sin pisar|Traste 1|Sin pulgar|Traste 12','¿Qué debe pasar al cambiar de cuerda?|Se apaga la anterior|Siguen sonando ambas|Acelero|Corto el pulso','¿Dónde está Do en la cuerda La?|Traste 3|Traste 1|Traste 5|Traste 7','¿Qué distancia hay de Mi a Fa?|1 traste|2 trastes|3 trastes|4 trastes','¿Qué nota da nombre al acorde?|Fundamental|Tercera|Quinta|Séptima'],
 ['¿Qué dedos alternas en este ejercicio?|Índice y medio|Índice y pulgar|Anular y pulgar|Solo índice','¿Cuántas cuerdas deben seguir sonando al cambiar?|Una|Dos|Tres|Todas','¿Cuándo preparas el cambio de posición?|Antes del ataque|Al terminar la vuelta|Dos pulsos después|Solo al final','¿Cuántos trastes equivalen a una octava en una cuerda?|12|7|5|8','¿Cómo haces más corta una nota?|Apago antes la cuerda|Subo el tempo|Adelanto la siguiente|Cambio de tonalidad'],
 ['¿Qué nota rodean los puntos de la clave?|Fa|Re|Do|Sol','¿Qué nota viene al subir un paso diatónico desde Si?|Do|Re|La|Sol','¿Qué intervalo hay entre líneas contiguas?|Tercera|Segunda|Cuarta|Octava','¿Qué nota va en la primera línea adicional inferior en clave de Fa?|Mi|Fa|Do|La','¿Qué cancela un bemol en la misma altura?|Becuadro|Puntillo|Ligadura|Silencio'],
 ['¿Cuántas corcheas llenan un 4/4?|8|4|6|12','¿Qué tiempos destaca la práctica de jazz?|2 y 4|1 y 2|1 y 3|Solo 1','¿Qué haces si una nota se prolonga con una ligadura?|Mantengo el sonido|La ataco otra vez|Me detengo|Cambio de cuerda','¿Qué pasa con el pulso al apagar la nota?|Continúa|Desaparece|Se divide|Se acelera','¿Cuándo conviene mirar el acorde siguiente?|Antes de llegar|Un compás después|Al parar|Al terminar'],
 ['¿Dónde están los semitonos en la mayor?|3–4 y 7–8|1–2 y 4–5|2–3 y 5–6|3–4 y 6–7','¿Cuántos trastes abarca la tercera menor?|3|4|5|6','¿Cuántos trastes abarca la tercera mayor?|4|3|2|5','¿Qué intervalo hay a siete semitonos?|Quinta justa|Cuarta justa|Octava|Tritono','¿Cuánto sube la séptima mayor hasta la octava?|1 semitono|2 semitonos|3 semitonos|4 semitonos'],
 ['¿Qué grado es la tónica?|I|ii|V|vi','En una tonalidad mayor, ¿qué séptima tiene el ii?|m7|maj7|7|°7','¿Qué grados del acorde V7 forman el tritono?|3ª y 7ª|1ª y 5ª|1ª y 3ª|3ª y 5ª','¿Dónde empieza la relativa menor?|VI|III|II|V','Si la tercera va en el bajo, ¿qué inversión escuchas?|Primera|Segunda|Tercera|Estado fundamental'],
 [],
 ['¿Qué dos notas alterna esta línea?|Raíz y quinta|Raíz y sexta|Tercera y cuarta|Séptima y segunda','¿Qué grado completa el arpegio maj7?|7|♭7|6|9','¿Cómo llega una aproximación inferior cromática?|Sube un semitono|Baja un semitono|Sube dos tonos|Baja una quinta','¿Cómo llega una aproximación superior cromática?|Baja un semitono|Sube un semitono|Salta una octava|Sube una tercera','¿Qué grado se encuentra justo debajo de la octava en mayor?|7|♭7|6|5'],
 ['¿Qué grado corresponde a la trecena una octava abajo?|Sexto|Segundo|Cuarto|Quinto','¿A dónde resuelve V del V?|Al V|Al ii|Al vi|Al IV','¿Cuántos semitonos separan las raíces de los dominantes sustitutos?|6|5|7|3','Al pasar de IV mayor a iv menor, ¿qué baja en la tríada?|Tercera|Raíz|Quinta|Octava','¿Qué dominante prepara el ii en esta vuelta?|VI7|V7|Imaj7|iv7'],
 ['¿Cómo se reconoce una variación del motivo propuesto?|Mantiene el ritmo|Cambia todo|No tiene pulso|Omite la respuesta','¿Qué dejas entre las dos ideas?|Un compás libre|Un acorde fijo obligatorio|Un cambio de tempo|Una modulación','¿Qué nota pertenece a la pentatónica menor?|♭7|7|2|♭2','¿Qué hacen los vecinos de la nota objetivo?|La rodean|La duplican|La silencian|La prolongan','¿Qué se mantiene al desarrollar este contorno?|Figura rítmica|Altura inicial|Todas las notas|Cuerda exacta'],
 ['¿Qué escuchas primero?|Dirección|Número de traste|Nombre de cuerda|Digitación','¿Cómo cambia de tercera mayor a menor?|Baja un semitono|Sube un semitono|Baja una quinta|No cambia','¿En qué grado descansa ii–V–I?|I|V|ii|vi','Si la quinta suena abajo, ¿qué inversión es?|Segunda|Primera|Tercera|Estado fundamental','¿Qué anotas primero en esta práctica?|El ritmo|La digitación|La mezcla|El nombre del estilo'],
 ['¿Qué ayuda a unir dos acordes de esta frase?|Una nota común|Cambiar de tempo|Detenerse|Duplicar el volumen','¿Qué movimiento crea el cierre propuesto?|V a I|I a ii|vi a IV|I a V','¿Cuántos compases dura esta forma de blues?|12|8|16|4','¿Qué raíz sustituye al V en este ejercicio?|♭II|III|IV|vi','¿Qué grado prepara el regreso al I?|V|vi|ii|I']
];
function schoolQuiz(i){
 let l=schoolList[i],item=conceptChecks[l.g][l.u],options,question;
 if(l.g===6){
  let a=scaleList(fifthsFor(l.k),l.u,true),n=l.v?2:1;
  question='¿Qué nota ocupa el lugar '+(n+1)+' en '+l.name+' · '+l.title+'?';
  options=[a[n].name,a[0].name,a[3].name,a[4].name]
 }else [question,...options]=item.split('|');
 let answer=(l.u+l.g*3+l.v)%4;[options[0],options[answer]]=[options[answer],options[0]];
 return {question,answer,options}
}
function checkSchool(v){
 let q=schoolQuiz(schoolId);schoolAnswer=q.answer===v?'Correcto · '+q.options[v]:'Revisa la pista y vuelve a probar. '+schoolList[schoolId].tip;
 if(q.answer===v)schoolCheck(schoolId,0);else render()
}
function schoolView(){
 if(schoolId<0){
 return `<div class="stack"><section class="panel stack"><div class="spread"><div><span class="tiny">12 módulos · 240 prácticas guiadas</span><h2>Aprende tocando</h2></div>${btn('Continuar · '+(P.lab.last+1),'schoolChoose(P.lab.last)','primary','play')}</div>
 <p>Si estás empezando, haz primero las 24 lecciones de Mi ruta. Aquí aplicas cada concepto con el bajo. Puedes elegir cualquier módulo.</p>
 <div class="actions">${syllabus.map(([s],i)=>chip((i+1)+' · '+s,schoolGroup===i,'schoolGroup='+i+';refresh()')).join('')}</div></section>
 <section class="panel"><h2>${syllabus[schoolGroup][0]}</h2>${schoolList.map((l,i)=>l.g!==schoolGroup?'':`<button class="item" onclick="schoolChoose(${i})"><span class="mini">${i+1}</span><span class="grow"><b>${l.title} · ${l.name}</b><small>${studyStatus(i).filter(Boolean).length} / 5 habilidades</small></span>${ico('play',17)}</button>`).join('')}</section></div>`}
 let i=schoolId,l=schoolList[i],s=studyStatus(i),q=schoolQuiz(i);
 return `<div class="stack"><div class="spread">${link('Todos los módulos',"schoolId=-1;go('school')")}<small>Práctica ${i+1} / 240</small></div>
 <section class="panel stack"><span class="tiny">${l.group}</span><h2>${l.title} · ${l.name}</h2><p>${l.tip}</p>
 <div class="callout">${l.task}</div>
 ${schoolMask?'':score(l.line,l.dur,true,true,{touch:true})}
 <div class="actions">${transport('Escuchar','schoolPlay()')}${btn(schoolMask?'Ver partitura':'Ocultarla','schoolMask=!schoolMask;refresh()','light','score')}${tempoButton()}<b id="countIn"></b></div>
 <div class="actions">${btn('Ensayar con el bajo','schoolStage()','primary','stage')}${btn('Abrir en atril','classDesk()','light','desk')}${btn('Banda','classBand()','light','combo')}</div>
 <h3>Comprueba tu avance</h3><p>${q.question}</p><div class="actions">${q.options.map((v,j)=>btn(v,'checkSchool('+j+')','light')).join('')}</div><small>${schoolAnswer}</small>
 <div class="actions">${['Lo entiendo','Lo reconozco','Lo leo','Lo toco','Lo recuerdo'].map((n,j)=>chip((s[j]?'✓ ':'')+n,s[j],'schoolCheck('+i+','+j+','+!s[j]+')')).join('')}</div>
 <small>Registro personal. Marca cada habilidad cuando puedas demostrarla. Para la última, vuelve otro día y repite sin pistas en otro tono. El ensayo medido también puede acreditar «Lo toco».</small>
 <div class="spread">${i?link('Anterior','schoolChoose('+(i-1)+')'):''}${i<239?btn('Siguiente práctica','schoolChoose('+(i+1)+')','primary'):btn('Ver mi progreso',"go('progress')",'primary')}</div></section></div>`
}
function schoolPlay(){let l=schoolList[schoolId];linePlay(l.line,l.dur,{click:true,count:true,step:trackPaper})}
function classBand(){let l=schoolList[schoolId];key=l.k;formId=l.g===11&&l.u===2?3:l.g===11&&l.u===4?2:0;go('combo')}
