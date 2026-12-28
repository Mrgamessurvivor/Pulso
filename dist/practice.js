'use strict';
const qTypes={lesson:'Lección',quick:'Quiz rápido',block:'Por nivel',read:'Lectura',fret:'Diapasón',keys:'Tonalidades',dir:'Dirección',interval:'Intervalos',triad:'Acordes',review:'Repaso',due:'Repaso de hoy',quality:'Séptimas',degree:'Función armónica'};
const allQ=course.flatMap((l,lid)=>l.quiz.map(([q,answers,why],j)=>({id:'c'+lid+'.'+j,lid,q,choices:answers.split('|'),why,area:blocks[Math.floor(lid/4)]})));
function quizzes(){
 return `<div class="stack">${reviewStrip()}<div class="panel stack"><div class="tiny">Sesiones de 5 preguntas</div><h2>¿Qué quieres practicar?</h2><p>El quiz rápido combina lecciones abiertas y completadas. Responde con un toque o con las teclas 1 a 4. Guardamos tus errores para volver a intentarlos.</p>
 <div class="actions">${btn('Quiz rápido',"begin('quick')",'primary','play')}${btn('Repasar errores · '+P.mistakes.length,"begin('review')",'light','repeat',!P.mistakes.length?'disabled':'')}</div></div>
 <div class="grid"><section class="panel"><h3>Por nivel</h3>${blocks.map((b,i)=>`<button class="item" onclick="begin('block',${i})"><span class="mini">${i+1}</span><b class="grow">${b}</b>${ico('play',16)}</button>`).join('')}</section>
 <section class="panel"><h3>Por habilidad</h3>${[['read','score'],['fret','neck'],['keys','harmony'],['dir','ear'],['interval','headphones'],['triad','score'],['quality','ear'],['degree','harmony']].map(([k,ic])=>`<button class="item" onclick="begin('${k}')"><span class="mini">${ico(ic)}</span><b class="grow">${qTypes[k]}</b>${ico('play',16)}</button>`).join('')}</section></div></div>`
}
function makeQ(t,j){
 let q,correct,pool,why,id,audioLine,staff,area=qTypes[t],root=pick([33,35,36,38,40,41,43]),i=Math.floor(Math.random()*4);
 if(t==='read'){
  let m=pick([28,29,31,33,35,36,38,40,41,43,45,47,48]);id='r'+m;staff=m;correct=nm(m);pool=base.map(n=>nm(n));q='¿Qué nota ves en clave de Fa?';let n=staffStep(m);
  let loc=n===-2?'la primera línea adicional inferior':n===-1?'el espacio bajo la primera línea':n===9?'el espacio por encima del pentagrama':n===10?'la primera línea adicional superior':(n%2?'el espacio '+((n+1)/2):'la línea '+(1+n/2))+' contando desde abajo';
  why=correct+' está en '+loc+'. En tu bajo puedes usar '+positions(m)+'.'
 }else if(t==='fret'){
  let s=pick(openStrings()),f=Math.floor(Math.random()*13);id='f'+s+'-'+f;correct=nm(s+f);pool=keys.map((_,i)=>nm(i));q=`¿Qué nota encuentras en la cuerda ${nm(s)}, traste ${f}?`;
  why='Desde '+nm(s)+' avanzas '+f+' semitonos. '+(f===0?'La cuerda queda al aire.':f===12?'Repites el nombre una octava más arriba.':'Llegas a '+correct+'.')
 }else if(t==='keys'){
  let k=Math.floor(Math.random()*12),d=pick([1,2,3,4,5,6]);id='k'+k+'-'+d;pool=spelled(k,'Mayor',P.letters);correct=pool[d];q=`¿Cuál es el grado ${d+1} de ${keys[k]} mayor?`;why='Cuenta desde la tónica. '+pool.join(' · ')+'.'
 }else if(t==='quality'){
  pool=['Mayor con 7ª mayor','Dominante 7','Menor con 7ª menor','Semidisminuido'];correct=pool[i];id='quality'+root+'-'+i;
  q='¿Qué acorde de séptima escuchas?';let pattern=[[0,4,7,11],[0,4,7,10],[0,3,7,10],[0,3,6,10]][i];audioLine=[pattern.map(n=>n+root+12)];
  why=letters[pc(root)]+['maj7','7','m7','m7♭5'][i]+'. Cuenta desde la fundamental. Las distancias en semitonos son '+pattern.join(' · ')+'.'
 }else if(t==='degree'){
  let k=Math.floor(Math.random()*12),idx=pick([1,4,0,5]),d=chordData(k,'Mayor');pool=d.map(c=>c.name);correct=pool[idx];id='degree'+k+'-'+idx;
  q='¿Cuál es el acorde de séptima del grado '+d[idx].deg+' en '+keys[k]+' mayor?';why=correct+' reúne '+d[idx].notes.join(', ')+'. El ii–V–I de este tono es '+[1,4,0].map(j=>d[j].name).join(' · ')+'.'
 }else if(t==='interval'){
  id='i'+root+'-'+i;pool=ivs;correct=ivs[i];q='¿Qué intervalo escuchas?';audioLine=[root,root+ivNum[i]];why=audioLine.map(nm).join(' y ')+' están a '+ivNum[i]+' semitonos.'
 }else if(t==='dir'){
  i=Math.floor(Math.random()*3);id='d'+root+'-'+i;pool=['Sube','Baja','Se mantiene'];correct=pool[i];q='¿Hacia dónde va la segunda nota?';audioLine=[root,root+[1,-1,0][i]*pick([1,2,3,4,5,7])];why='Suena '+nm(root)+' y después '+nm(audioLine[1])+'. '+['Termina más aguda.','Termina más grave.','Es el mismo sonido.'][i]
 }else{
  i=Math.floor(Math.random()*3);id='t'+root+'-'+i;pool=['Mayor','Menor','Disminuida'];correct=pool[i];q='¿Qué tipo de tríada suena?';audioLine=[[[0,4,7],[0,3,7],[0,3,6]][i].map(x=>root+12+x)];why=['Tercera mayor y quinta justa.','Tercera menor y quinta justa.','Tercera menor y quinta disminuida.'][i]+' Desde la fundamental son '+(i===0?'4 y 7':i===1?'3 y 7':'3 y 6')+' semitonos.'
 }
 return {id,q,choices:[correct,...shuffle(pool.filter(x=>x!==correct)).slice(0,3)],why,area,audioLine,staff}
}
function begin(t,arg=0){
 let list=[];
 if(t==='lesson')list=allQ.filter(q=>q.lid===arg);
 else if(t==='quick')list=quickSet();
 else if(t==='due')list=dueNow().slice(0,5);
 else if(t==='block'){
  list=shuffle(allQ.filter(q=>Math.floor(q.lid/4)===arg)).slice(0,5)
 }else if(t==='review')list=shuffle(P.mistakes).slice(0,5);
 else{for(let n=0;list.length<5&&n<200;n++){let q=makeQ(t,n);if(!list.some(x=>x.id===q.id))list.push(q)}}
 if(!list.length)return;
 timer();leaveLab("quiz");silence();contextLesson=null;page='quiz';drawHeader();nowQuiz={t,arg,list,i:0,correct:0,answered:false,failures:[]};question()
}
function question(){
 endLine();let z=nowQuiz,q=z.list[z.i];z.answered=false;z.choices=shuffle(q.choices);
 mount.innerHTML=`<section class="quiz panel stack"><div class="spread"><span class="tiny">${qTypes[z.t]} · ${z.i+1} / ${z.list.length}</span>${link('Salir',z.t==='lesson'?`go('lesson',${z.arg})`:"go('quiz')")}</div>${track(z.i/z.list.length*100)}
 <small>${escapeHTML(q.area)}</small><h2>${escapeHTML(q.q)}</h2>
 ${q.staff!=null?score([q.staff],[4],false):''}
 ${q.audioLine?`<div class="actions">${btn('Volver a escuchar','replay()','light','volume')}</div>`:''}
 <div class="options">${z.choices.map((s,i)=>`<button id="opt${i}" class="option" onclick="answer(${i})"><span>${i+1}</span>${escapeHTML(s)}</button>`).join('')}</div>
 <div id="feedback" aria-live="polite"></div></section>`;
 if(q.audioLine)replay();window.scrollTo(0,0)
}
function replay(){let q=nowQuiz.list[nowQuiz.i];linePlay(q.audioLine,Array.isArray(q.audioLine[0])?[2]:[],{bpm:78,clean:true,noMark:true})}
function answer(i){
 let z=nowQuiz;if(!z||z.answered||i<0||i>=z.choices.length)return;
 let q=z.list[z.i],right=q.choices[0],yes=z.choices[i]===right;z.answered=true;
 document.querySelectorAll('.option').forEach((b,j)=>{b.disabled=true;if(z.choices[j]===right)b.classList.add('good');else if(i===j)b.classList.add('bad')});
 let a=P.stats[q.area]??={n:0,ok:0};a.n++;P.mistakes=P.mistakes.filter(x=>x.id!==q.id);
 remember(q,yes);if(yes){a.ok++;z.correct++}else{P.mistakes.push(q);z.failures.push(q)}
 save();
 $('#feedback').innerHTML=`<div class="stack"><div class="callout"><strong class="${yes?'':'warn'}">${yes?'¡Correcto!':'Respuesta correcta · '+escapeHTML(right)}</strong>${escapeHTML(q.why)}</div>
 <div class="actions">${btn(z.i+1===z.list.length?'Ver resultado':'Siguiente pregunta','advance()','primary')}${q.staff!=null?btn('Escuchar nota','playOne('+q.staff+')','light','volume'):''}</div></div>`
}
function advance(){
 let z=nowQuiz;if(!z||!z.answered)return;if(++z.i<z.list.length){question();return}
 endLine();let full=z.correct===z.list.length,isLesson=z.t==='lesson';
 if(isLesson&&full){if(!P.done.includes(z.arg))P.done.push(z.arg);P.current=course.findIndex((l,i)=>i>z.arg&&!P.done.includes(i));if(P.current<0)P.current=course.findIndex((l,i)=>!P.done.includes(i));if(P.current<0)P.current=23;save()}
 let action=isLesson?full?(P.done.length===24?btn('Ver progreso',"go('progress')",'primary'):btn('Siguiente lección',`go('lesson',${P.current})`,'primary')):btn('Volver a la lección',`go('lesson',${z.arg})`,'primary'):btn('Otra ronda',`begin('${(z.t==='review'&&!P.mistakes.length||z.t==='due'&&!dueNow().length)?'quick':z.t}',${z.arg})`,'primary');
 mount.innerHTML=`<section class="panel stack quiz"><div class="tiny">${isLesson&&full?'Teoría superada':'Resultado'}</div><h1>${z.correct} de ${z.list.length} aciertos</h1>${track(100*z.correct/z.list.length)}
 <p>${full?'Bien hecho. Toca el ejercicio sin mirar las pistas y escucha si mantienes el pulso.':isLesson?'Repasa y acierta las dos preguntas en una ronda para completar la lección.':'Guardé las preguntas que te costaron para que puedas repetirlas.'}</p>
 ${z.failures.map(q=>`<div class="callout"><strong>${escapeHTML(q.q)} · ${escapeHTML(q.choices[0])}</strong>${escapeHTML(q.why)}</div>`).join('')}
 <div class="actions">${action}${isLesson&&!full?btn('Reintentar quiz',`begin('lesson',${z.arg})`,'light'):!full?btn('Repasar errores',"begin('review')",'light'):''}${link('Mi ruta',"go('route')")}</div></section>`;nowQuiz=null;window.scrollTo(0,0)
}
function progress(){
 let ss=Object.entries(P.stats),n=ss.reduce((a,[,s])=>a+s.n,0),ok=ss.reduce((a,[,s])=>a+s.ok,0);
 return `<div class="stack"><div class="grid"><section class="panel stack">${days()}</section><section class="panel stack"><div class="spread"><h3>Mi ruta · teoría</h3><b class="green">${percent()}%</b></div>${track(percent())}<div class="spread"><span>${P.done.length} de 24 lecciones</span>${link('Ver mi ruta',"go('route')")}</div></section></div>
 <section class="panel stack"><div class="spread"><h2>Resultados de quizzes</h2><b class="green">${n?Math.round(ok/n*100)+'% de aciertos':'Sin intentos'}</b></div>
 ${ss.length?ss.map(([name,v])=>`<div><div class="spread" style="margin-bottom:8px"><b>${escapeHTML(name)}</b><small>${v.ok} / ${v.n}</small></div>${track(v.ok/v.n*100)}</div>`).join(''):'<p>Al resolver tu primer quiz aparecerá aquí el desglose por tema.</p>'}
 <div class="actions">${btn('Ir a quizzes',"go('quiz')",'primary')}${P.mistakes.length?btn('Repasar errores · '+P.mistakes.length,"begin('review')",'light'):''}</div></section>
 ${labProgress()}${reviewStrip()}${tapHistory()}${toneChallenge(true)}<section class="panel stack"><h2>Bitácora de práctica</h2><label>¿Qué te salió bien y qué vas a repetir?<textarea id="journal" maxlength="1400" placeholder="Ej. A 60 BPM pude tocar tres vueltas. Mañana voy a repasar los silencios."></textarea></label><div>${btn('Guardar nota','saveNote()','primary','check')}</div>
 ${P.journal.map(j=>`<div class="rule"><small>${escapeHTML(j.day)} · ${j.bpm} BPM</small><p class="journal">${escapeHTML(j.text)}</p></div>`).join('')}</section>
 <section class="panel stack"><h3>Tu copia de seguridad</h3><p>Los datos se guardan en este navegador. El tiempo es una estimación de los minutos en las lecciones, quizzes y herramientas. El contador se pausa al ocultar la página o tras tres minutos sin actividad ni reproducción.</p>
 <div class="actions">${btn('Exportar progreso','exportP()','light')}${btn('Importar copia',"$('#import').click()",'light')}<input id="import" type="file" accept=".json" hidden onchange="importP(this)"></div></section></div>`
}
function saveNote(){let text=$('#journal').value.trim();if(!text){notify('Escribe primero una nota.');return}P.journal.unshift({text,day:dateKey(),bpm:P.bpm});let ok=save();render();if(ok)notify('Nota guardada')}
function exportP(){
 let a=document.createElement('a');a.href=URL.createObjectURL(new Blob([JSON.stringify({pulso:3,data:P},null,2)],{type:'application/json'}));a.download='Pulso-'+dateKey()+'.json';a.click();setTimeout(()=>URL.revokeObjectURL(a.href),2000)
}
let pending=null;
async function importP(el){
 pending=null;try{
  let f=el.files[0];if(!f)return;if(f.size>4000000)throw Error();
  let {pulso,data:d}=JSON.parse(await f.text()),int=(x,max=1e8)=>Number.isInteger(x)&&x>=0&&x<=max,txt=x=>typeof x==='string',midi=m=>int(m,100);
  if(![1,2,3].includes(pulso))throw Error();
  if(pulso<3)d.lab=newLab();else if(!validLab(d.lab))throw Error();
  d.taps??=[];d.study??={};d.daily??={};d.seen??=d.done.slice();
  const validDay=v=>txt(v)&&/^\d{4}-\d\d-\d\d$/.test(v);
  if(!Array.isArray(d.seen)||!d.seen.every(n=>int(n,23))||!Array.isArray(d.taps)||!d.taps.every(t=>int(t.score,100)&&int(t.bpm,220)&&int(t.type,beatPatterns.length-1)&&validDay(t.day)&&Number.isFinite(t.bias))||![d.tones??{},d.study,d.daily,d.seconds,d.stats].every(x=>x&&typeof x==='object'&&!Array.isArray(x))||!Object.entries(d.study).every(([k,v])=>allQ.some(q=>q.id===k)&&validDay(v.due)&&Number.isInteger(v.rank)&&int(v.rank+1,5))||!Object.entries(d.daily).every(([k,v])=>/^\d{4}-\d\d-\d\d-\d{1,2}$/.test(k)&&int(v,3)))throw Error();
  if(!d.tones)d.tones={};if(!Object.entries(d.tones).every(([k,v])=>String(Number(k))===k&&int(+k,11)&&Array.isArray(v)&&v.every(t=>int(t.bpm,220)&&t.bpm>=35&&validDay(t.day))))throw Error();if(![4,5,6].includes(d.strings)||typeof d.letters!=='boolean'||!int(d.volume,100)||!int(d.bpm,220)||d.bpm<35||!['one','even','off'].includes(d.accent)||![5,10,15,20,30,45,60,90].includes(d.goal)||!int(d.current,23)||!d.done.every(i=>int(i,23))||new Set(d.done).size!==d.done.length||d.fx.length!==3||!d.fx.every(f=>int(f.v,100)&&typeof f.on==='boolean')||!d.journal.every(j=>txt(j.text)&&validDay(j.day)&&int(j.bpm,220))||!Object.entries(d.seconds).every(([k,v])=>/^\d{4}-\d\d-\d\d$/.test(k)&&Number.isFinite(v)&&v>=0)||!Object.entries(d.stats).every(([k,a])=>[...blocks,...Object.values(qTypes)].includes(k)&&int(a.n)&&a.n&&int(a.ok,a.n))||!d.mistakes.every(q=>txt(q.id)&&[...blocks,...Object.values(qTypes)].includes(q.area)&&(q.lid==null||allQ.some(t=>t.id===q.id&&t.lid===q.lid))&&txt(q.q)&&txt(q.why)&&q.choices.length>=2&&q.choices.length<=4&&q.choices.every(txt)&&(q.staff==null||midi(q.staff))&&(!q.audioLine||Array.isArray(q.audioLine)&&q.audioLine.length>0&&q.audioLine.length<=2&&q.audioLine.every(m=>midi(m)||Array.isArray(m)&&m.length<=4&&m.every(midi)))))throw Error();
  pending=Object.fromEntries(Object.keys(blank()).map(k=>[k,d[k]]));modal('Restaurar copia',`<p>Esta copia contiene ${d.done.length} lecciones completadas y ${d.journal.length} notas. Sustituirá el progreso de este navegador.</p><div class="actions">${btn('Restaurar copia','restoreP()','primary')}${btn('Cancelar','box.close()')}</div>`)
 }catch{notify('No reconozco esta copia de Pulso. El progreso actual sigue intacto.')}finally{el.value=''}
}
function restoreP(){let old=P;P=pending;if(!save()){P=old;box.close();notify('Falta espacio para restaurar. Tu progreso anterior se conserva.');return}pending=null;restoreChart();formId=0;schoolId=-1;singleString=0;stageResult=null;fxUpdate();go('progress');notify('Copia restaurada')}
drawHeader();render();
