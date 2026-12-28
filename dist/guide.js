'use strict';
const checkpoints=[
'¿Se oye una sola cuerda? Si queda una vibración detrás, apoya un dedo en la cuerda que acabas de dejar.',
'¿Puedes volver de Do a La sin levantar toda la mano? Pisar cerca de la barra evita zumbidos.',
'Si cada nota se adelanta un poco más, baja 5 BPM. Mantén el pie en movimiento incluso al cambiar de dedo.',
'Di cada letra antes del sonido. Al llegar a B, el siguiente nombre es C y vuelves a empezar.',
'Rodean a Fa los dos puntos de la clave. Antes de tocar, señala esa línea y encuentra Mi justo debajo.',
'Prueba a saltar de espacio en espacio. Si dudas, vuelve al Do del segundo espacio y ubica los vecinos.',
'Evita cortar la blanca en el segundo clic. Deja que suene hasta que llegue el tercero.',
'Marca con el pie el pulso en silencio. La cuerda debe dejar de vibrar sin interrumpir tu cuenta.',
'Aprende la distancia por el sonido y el movimiento. Entre Mi y Fa basta con un traste.',
'Localiza los dos pasos cortos sin mirar. Toca el séptimo grado y escucha la tensión antes de volver a la tónica.',
'Prueba a cantar la quinta sin ayuda. Toca después para comprobar si cae donde imaginabas.',
'Mantén La como nota pedal. Compara Do natural con Do sostenido, un traste más alto. Escucha cómo cambia la tercera.',
'Toca solo tercera y fundamental. Al pasar de mayor a menor, la fundamental sigue donde estaba.',
'No alteres las notas al cambiar de grado. Sobre Re, Fa natural es la tercera menor de la tonalidad de Do.',
'Conserva Do, Mi y Sol. Alterna únicamente Si natural y Si bemol para aislar el efecto de la séptima.',
'Lee la cifra de izquierda a derecha. Nombra el acorde y luego di qué nota toca el bajo.',
'Si pierdes la forma, vuelve a una nota larga en el primer clic de cada compás. Deja dos compases para el I.',
'Escucha el descenso de Fa a Mi sobre la llegada a Do. Luego silencia el bajo guía y cántalo de memoria.',
'Compara los dos modos con la misma tónica. Así podrás distinguir la segunda y la sexta sin confundirlas con un cambio de registro.',
'El pie sigue cuatro pulsos iguales. Solo se desplaza la segunda corchea de cada pareja.',
'Si el cromatismo te distrae, practica solo los pulsos cuatro y uno de cada cambio. Después reconstruye el compás.',
'La séptima de La menor armónica es Sol sostenido, no La bemol. Su nombre explica por qué sube hacia La.',
'Di los grados antes que las notas. En otra tonalidad las letras cambian, pero la función del ii, V e I se conserva.',
'Silencia el bajo guía. Si se reconoce la progresión al escucharte sin acompañamiento, tu línea ya describe los acordes.'
];
function tempoButton(){return btn(`<span data-tempo>${P.bpm} BPM</span>`,'metronome()','light','metro')}
function todayPanel(i){
 let a=Math.max(1,Math.floor(P.goal*.2)),b=Math.max(2,Math.round(P.goal*.5)),m=P.goal-a-b;
 let cards=[['rhythm','Calienta el pulso',a,"go('rhythm')"],['book',course[i].name,b,`go('lesson',${i})`],['quiz',P.mistakes.length?'Repite tus errores':'Pon a prueba lo aprendido',m,P.mistakes.length?`begin('review')`:`begin('quick')`]];
 return `<section class="plan panel"><div class="spread"><h3>Tu sesión de ${P.goal} minutos</h3>${link('Ajustar','settings()')}</div><div class="planGrid">${cards.map(([ic,name,min,act])=>`<button class="row" onclick="${act}"><span class="mini">${ico(ic)}</span><span><small>${min} min</small><b>${name}</b></span></button>`).join('')}</div><div class="spread planBottom"><small>Sugerencia · ${learningPlan()[0]}</small>${link('Empezar',learningPlan()[1])}</div></section>`
}
const intervalsDays=[1,3,7,14,30];
function remember(q,yes,day=new Date()){
 if(!Number.isInteger(q.lid))return;
 const old=P.study[q.id],rank=yes?Math.min(4,(old?.rank??-1)+1):-1;
 let date=new Date(day);date.setDate(date.getDate()+(yes?intervalsDays[rank]:0));
 P.study[q.id]={rank,due:dateKey(date)}
}
function dueNow(){return allQ.filter(q=>P.study[q.id]?.due<=dateKey()).sort((a,b)=>P.study[a.id].due.localeCompare(P.study[b.id].due))}
function reviewStrip(){
 let due=dueNow(),n=due.length;return n?`<div class="spread callout due"><span><b>${n===1?'Un concepto para repasar':n+' conceptos para repasar'}</b><br>Recuerda la respuesta antes de ver las opciones.</span>${btn('Repasar',"begin('due')",'primary','repeat')}</div>`:''
}
function basics(){
 let strings=openStrings(),name=strings.map(m=>keys[pc(m)]),other=strings.map(m=>letters[pc(m)]);
 return strings.map((m,i)=>({id:'open'+P.strings+'-'+i,area:blocks[0],q:`¿Qué nota da la cuerda ${strings.length-i} al aire en tu bajo de ${P.strings} cuerdas?`,choices:[name[i],...shuffle(name.filter(n=>n!==name[i])).slice(0,3)],why:`De grave a aguda tienes ${name.join(', ')}. La cuerda ${strings.length-i} es ${name[i]} (${other[i]}). Se numera desde la más aguda.`}))
}
function quickSet(){
 let studied=new Set([0,...P.done,...P.seen]);
 let set=allQ.filter(x=>studied.has(x.lid)),now=dueNow().filter(x=>studied.has(x.lid)).slice(0,2);
 let available=shuffle(set.filter(x=>!now.includes(x))),list=now.concat(available,shuffle(basics()));return list.slice(0,5)
}
function lessonNotes(i){
 const l=course[i],line=i?l.line:openStrings();let made=[];
 if(i===8)made=[0,2,3,5].map(x=>nm(38)+' · '+(x||'aire'));
 if(i===1)made=[0,2,3,2].map(x=>nm(33)+' · '+(x||'aire'));
 return {line,positions:line.map((m,j)=>made[j]||positions(m))}
}
function demoLesson(again=false){
 const l=course[lid],line=lessonNotes(lid).line;
 linePlay(line,l.dur,{count:again,click:again||lid===2||lid>=6,loop:again,step:lid>=4?trackPaper:null});
}
function lessonExtra(){
 if([2,6,7,19].includes(lid))return btn('Medir mi ritmo','toRhythm('+({2:0,6:0,7:3,19:4})[lid]+')','light','rhythm');
 if([16,17,20,21,22,23].includes(lid))return btn('Practicar con banda','lessonBand()','light','combo');
 if(lid===18)return btn('Comparar los modos',"compareFromLesson()",'light','ear');
 return ''
}
function lessonBand(){contextLesson=lid;key=lid===21?9:0;formId=lid===21?1:0;bassStyle=lid===17?2:lid===20||lid===23?3:0;go('combo',null,true)}
function compareFromLesson(){contextLesson=lid;mode=3;key=2;selected=0;compareMode=4;compareOpen=true;go('harmony',null,true)}
function toRhythm(i){contextLesson=lid;beatType=i;go('rhythm',null,true)}
function cleanTake(){
 let k=dateKey()+'-'+lid;
 if(!P.daily[k])P.daily[k]=0;P.daily[k]=Math.min(3,P.daily[k]+1);save();
 if($('#takes'))$('#takes').innerHTML=takesView()
}
function takesView(){
 let n=P.daily[dateKey()+'-'+lid]||0;
 return `<div class="spread"><div><b>${n===3?'Tres vueltas limpias':'Objetivo de hoy'}</b><div class="takeDots">${[0,1,2].map(i=>`<i class="${i<n?'hit':''}"></i>`).join('')}<small>${n}/3 · Registro manual</small></div></div>${n===3?btn('Ir al quiz',"begin('lesson',lid)",'primary','quiz'):btn('Sumar vuelta','cleanTake()','light','check')}</div>`
}
function guideSymbol(i){
 const strokes=[
 "M2,17L8,17L12,5L18,27L22,13L25,17L30,17",
 "M3,6L29,6M3,13L12,13M3,20L12,20M3,27L29,27M19,12L27,21M19,21L27,12",
 "M5,27L11,5L19,5L25,27L5,27M7,21L23,21M15,21L28,5M22,9L25,12",
 "M9,23L9,7L27,4L27,20M9,12L27,9M9,22L5,22L3,24L3,26L6,27L9,25L9,22M27,19L23,19L21,21L21,23L24,24L27,22L27,19",
 "M6,13L4,12L5,8L9,5L15,5L19,8L20,13L18,18L14,22L6,27M6,13L8,12L8,10L5,10M26,8L27,8M26,15L27,15",
 "M3,26L10,26L10,20L17,20L17,14L24,14L24,8L29,8M4,17L16,5M10,5L16,5L16,11",
 "M3,5L29,5M3,11L29,11M3,17L14,17M8,25L24,25M21,24L21,10M21,23L17,22L13,24L13,27L17,28L21,26L21,23",
 "M16,3L26,8L29,19L22,28L10,28L3,19L6,8L16,3L16,16L26,8M10,28L16,16L29,19",
 "M3,22L8,22L8,27L3,27L3,22M13,13L18,13L18,18L13,18L13,13M23,4L28,4L28,9L23,9L23,4M8,22L13,17M18,13L23,8",
 "M4,8L11,8M17,8L28,8M4,16L18,16M24,16L28,16M4,24L8,24M14,24L28,24M14,5L14,11M21,13L21,19M11,21L11,27",
 "M3,22L7,11L10,7L14,6L18,8L22,15L24,22L26,23L29,16M3,27L17,27M23,27L29,27",
 "M4,6L28,6L28,26L4,26L4,6M10,6L10,26M16,6L16,26M22,6L22,26M4,13L28,13M4,19L28,19",
 "M5,11L9,6L15,4L21,5L26,10L28,16L26,22L21,27L14,28L8,25L5,21M4,5L4,12L11,12M16,10L16,17L21,20",
 "M4,26L15,26L19,24L19,20L16,17L10,17L7,15L7,11L10,8L23,8M22,4L27,8L22,12",
 "M3,5L29,5M3,13L29,13M3,21L29,21M3,27L29,27M5,5L5,27M16,5L16,27M27,5L27,27M21,17L22,17",
 "M4,7L28,7L28,28L4,28L4,7M10,4L10,10M22,4L22,10M4,13L28,13M10,20L14,24L22,16",
 "M11,8L12,5L16,3L20,5L21,8L21,14L19,17L16,18L13,17L11,14L11,8M6,13L7,18L11,22L16,23L21,22L25,18L26,13M16,23L16,28M11,28L21,28"
];
 const tone=['hi','sky','ora','hi','sky','sky','sky','lav','lav','lav','ora','ora','hi','hi','sky','lav','ora'][i];
 return `<span class="guideSymbol" style="--guideTone:var(--${tone})"><svg viewBox="0 0 32 32" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2.25" stroke-linecap="round" stroke-linejoin="round"><path d="${strokes[i]}"/></svg></span>`;
}
function helpView(){
 const refs=[
 ['StudyBass','Control del pulso','https://www.studybass.com/lessons/rhythm/playing-a-steady-pulse/'],
 ['StudyBass','Silenciar cuerdas al aire','https://www.studybass.com/lessons/bass-technique/open-string-muting/'],
 ['StudyBass','Contar la entrada y retirar clics','https://www.studybass.com/lessons/meter/counting-off-songs/exercises/'],
 ['Aural Skills Exercises','Lectura rítmica y subdivisión','https://mlpp.pressbooks.pub/auralskills/chapter/rhythm-practice/'],
 ['musictheory.net','Armaduras en clave de Fa','https://www.musictheory.net/lessons/24'],
 ['Open Music Theory','Escalas mayores, grados y armaduras','https://viva.pressbooks.pub/openmusictheory/chapter/major-scales/'],
 ['Open Music Theory','Figuras, claves y líneas adicionales','https://viva.pressbooks.pub/openmusictheory/chapter/notation-of-notes-clefs-and-ledger-lines/'],
 ...[['diatonic-modes','Modos diatónicos'],['ii-v-i','ii–V–I mayor y menor'],['jazz-voicings','Disposición de voces'],['swing-rhythms','Ritmo de swing'],['blues-harmony','Blues de doce compases']].map(([slug,title])=>['Open Music Theory',title,'https://viva.pressbooks.pub/openmusictheory/chapter/'+slug+'/']),
 ['Institute of Education Sciences','Recuperación activa y repaso espaciado · PDF','https://ies.ed.gov/ncee/wwc/Docs/PracticeGuide/20072004.pdf']
 ];
 return `<div class="stack"><section class="panel stack"><span class="tiny">Pulso · Edición web</span><h2>${guideSymbol(13)} Una cosa a la vez</h2>
 <p>Empieza en Mi ruta. Escucha, di los nombres y toca despacio. En Armaduras y escalas, prueba primero la regla del último sostenido y del penúltimo bemol. En Entrenar usa una serie sin límite antes de activar los destellos. En Academia hay 240 prácticas para aplicar las 24 lecciones. En el atril puedes imprimir y abrir tus propias partituras. La meta es repetir tres veces sin parar y con una sola cuerda sonando. Si no tienes el bajo cerca, trabaja el ritmo o el oído.</p>
 <div class="actions">${btn('Mi ruta',"go('route')",'primary','book')}${btn('Elegir bajo','settings()','light','gear')}</div>
 <details open><summary>${guideSymbol(14)} Cómo leer las pistas</summary><p>La/3 significa cuerda La en el tercer traste. Sol/0 es Sol al aire. En los acordes, C, D, E, F, G, A y B equivalen a Do, Re, Mi, Fa, Sol, La y Si. Un ♯ sube un traste, un ♭ baja uno y ♮ devuelve la nota a su estado natural. Una barra en C/E pide tocar Mi en el bajo sobre Do mayor.</p></details>
 <details><summary>${guideSymbol(15)} Cómo volver mañana</summary><p>Abre la misma copia en el mismo navegador. Tras acertar una pregunta de lección, Pulso propone recordarla al cabo de 1, 3, 7, 14 y 30 días si sigues acertando. Los fallos se repasan antes. Es un calendario orientativo.</p><p>Para cambiar de archivo o dispositivo, ve a Progreso, exporta tu copia y después impórtala en la nueva versión. Se admiten copias de Pulso 1, 2 y 3. Las grabaciones y los archivos importados no se incluyen en el JSON.</p></details>
 <details><summary>${guideSymbol(16)} Sonido, micrófono y teclas</summary><p>Si no escuchas nada, revisa el volumen de la app y la salida del dispositivo. Para el afinador usa una sola nota. Puedes elegir una interfaz como entrada y escuchar por auriculares. El afinador no graba audio. En Toca y escucha puedes grabar dos tomas temporales en memoria y descargarlas. Esc detiene la práctica. En los quizzes usa 1 a 4 y en Ritmo usa Espacio.</p></details></section>
 <section class="panel stack"><h2>Para profundizar</h2><p>Estas referencias en inglés orientaron los ejercicios. Solo necesitas conexión para abrirlas.</p>
 <div>${refs.map(([author,name,url],i)=>`<a href="${url}" rel="noopener noreferrer" target="_blank" class="item ref">${guideSymbol(i)}<span><b>${name}</b><small>${author}</small></span></a>`).join('')}</div></section></div>`
}
