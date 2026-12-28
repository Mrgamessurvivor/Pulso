'use strict';
const games=['Armadura → mayor','Armadura → menor','Tono → armadura','Mayor → relativa','Orden de signos','Grado → nota','Nota → grado','¿Qué nota falta?','Escala → modo','Acorde del grado','A oído · escala','Mezcla'];
const speeds=[0,5000,3000,2000,1000,750,500],speedsLabel=['Sin límite','5 s','3 s','2 s','1 s','0,75 s','0,50 s'];
let exposure=0,veilTimer,fastSilent=false;
const exposureTimes=[0,1500,1000,750,500,300,200];
let fastKind=0,fastLevel=0,fastGoal=0,fastMode=0,fastCount=10,flash=null,flashToken=0,fastTimeout,makeSeq=[],makeKind=0,makeErrors=0,makeDone=false;
const med=a=>{let b=a.slice().sort((a,b)=>a-b);return b.length?Math.round((b[(b.length-1)>>1]+b[b.length>>1])/2):0},rate=a=>a.length?Math.round(100*a.filter(x=>x.ok).length/a.length):0;
function speedPool(){return [fifthRange.filter(x=>Math.abs(x)<=2),fifthRange.filter(x=>Math.abs(x)<=4),fifthRange,fifthRange.filter(x=>x>=0),fifthRange.filter(x=>x<=0),[sigF]][fastLevel]}
function sigQuestion(f,t,kind=0,d=0){
 let a=keyInfo(f),all=fifthRange.map(i=>keyInfo(i)),n=scaleList(f,kind),r=rootM(n[0].p),answer,pool,ask,explain=keyRule(f),paper='',audioLine=null;
 d=d%n.length;
 const target=n[d],root=n[0].name+' · '+family[kind],scale=n.map(x=>x.name).join('  '),names=n.map(z=>z.name);
 if(t===0||t===1){
  paper=signStaff(f);ask=t?'¿Cuál es la relativa menor?':'¿Qué tonalidad mayor corresponde?';
  let prop=t?'min':'maj';answer=a[prop];pool=all.map(z=>z[prop])
 }else if(t===2){ask='¿Qué armadura tiene '+a.maj+' mayor?';answer=a.tag;pool=all.map(z=>z.tag)}
 else if(t===3){ask='¿Relativa menor de '+a.maj+' mayor?';answer=a.min;pool=all.map(z=>z.min)}
 else if(t===4){
  let dir=f<0?-1:1,i=f?Math.abs(f)-1:d,order=keyInfo(7*dir).alter;
  ask='¿Qué signo ocupa el lugar '+(i+1)+' en el orden de '+(dir<0?'bemoles':'sostenidos')+'?';answer=order[i];pool=order;explain=order.join(' → ')
 }else if(t===5||t===6||t===7){
  if(t===5){ask=root+' · ¿Qué nota ocupa el lugar '+(d+1)+'?';answer=target.name;pool=names}
  if(t===6){ask=root+' · ¿Qué grado es '+target.name+'?';answer=target.deg;pool=n.map(z=>z.deg)}
  if(t===7){ask=root+' · '+names.map((s,i)=>i===d?'__':s).join('  ');answer=target.name;pool=names.concat([pitchName(target.j,0),pitchName(target.j,1),pitchName(target.j,-1)])}
  explain=scale+'. '+target.name+' está a '+target.v+' semitonos de '+n[0].name+'.'
 }else if(t===8||t===10){
  const modes=[0,1,2,3,4,5,6,7,8];let p=scaleList(f,kind,true);r=rootM(p[0].p);
  ask=t===8?p.map(t=>t.name).join(' · '):'¿Qué escala sube desde '+p[0].name+'?';
  if(t===10)audioLine=p.map(v=>r+v.v).concat(r+12);
  answer=family[kind];pool=modes.map(i=>family[i]);explain=p.map(x=>x.deg).join(' · ')+' sobre '+p[0].name+'. '+p.map(x=>x.name).join(' · ')
 }else{
  let ns=keyInfo(f,true).pitches,rom=['I','ii','iii','IV','V','vi','viiø'],ch=ns.map((x,i)=>x.name+['maj7','m7','m7','maj7','7','m7','m7♭5'][i]);
  ask='En '+a.maj+' mayor, ¿qué séptima corresponde a '+rom[d]+'?';answer=ch[d];pool=ch;
  explain=ch[d]+' reúne '+[0,2,4,6].map(v=>a.pitches[(d+v)%7].name).join(' · ')+'.'
 }
 let options=shuffle([answer,...shuffle([...new Set(pool)].filter(n=>n!==answer)).slice(0,3)]);
 return {f,t,kind,d,ask,answer,options,explain,paper,audioLine}
}
function stopFlash(){clearTimeout(veilTimer);clearTimeout(fastTimeout);flashToken++;flash=null}
function nextFast(){
 clearTimeout(veilTimer);let z=flash;z.result=null;z.start=null;z.invalid=false;z.replay=false;
 let fs=speedPool(),q,review=z.redo.find(x=>x.after<=z.i);
 if(review){q=sigQuestion(...review.tuple);z.redo.splice(z.redo.indexOf(review),1)}
 else{
  let t=fastKind===11?Math.floor(Math.random()*11):fastKind;
  let ranked=fs.map(f=>{let r=P.lab.runs.filter(x=>x.f===f&&x.t===t).slice(-8);return {f,need:(!r.length?3:(1-rate(r)/100)*3+Math.min(1,med(r.map(x=>x.ms))/4000))+Math.random()*2}});
  let prev=z.items.at(-1)?.f,allowed=ranked.filter(x=>fs.length===1||x.f!==prev);
  let f=allowed.sort((a,b)=>b.need-a.need)[0].f;
  let kind=[8,10].includes(t)?pick(range(9)):[5,6,7].includes(t)?(fastMode===family.length?pick(range(family.length)):fastMode):0;
  q=sigQuestion(f,t,kind,Math.floor(Math.random()*scaleList(f,kind).length))
 }
 z.q=q;z.serial=++flashToken;render();window.scrollTo(0,0)
}
function practiceMisses(){
 let tuples=flash.items.filter(x=>!x.ok||!x.valid||x.goal&&x.ms>x.goal).map(x=>[x.f,x.t,x.kind,x.d]);
 if(!tuples.length)return;silence();stopFlash();flash={i:0,items:[],redo:shuffle(tuples).map(tuple=>({after:0,tuple})),count:tuples.length,goal:0};nextFast()
}
function startFast(){silence();stopFlash();flash={i:0,items:[],redo:[],count:fastCount,goal:speeds[fastGoal]};nextFast()}
function armFast(z){
 if(z!==flash||z.result||z.invalid||z.start!==null)return;
 z.start=performance.now();
 if(exposure&&!z.q.audioLine){
  let id=z.serial;veilTimer=setTimeout(()=>{let q=$('#briefCue');if(z===flash&&z.serial===id&&!z.result&&q)q.classList.add('veiled')},exposureTimes[exposure])
 }
 let a=$('#latency');if(a){a.style.transition='none';a.style.width='100%';if(z.goal){void a.offsetWidth;a.style.transition='width '+z.goal+'ms linear';a.style.width='0%'}}
}
function startClock(){
 let z=flash;if(!z||z.result||z.finished||z.invalid||z.start!==null)return;
 let serial=z.serial;const ready=()=>{if(z===flash&&z.serial===serial&&!document.hidden)armFast(z)};
 if(z.q.audioLine){linePlay(z.q.audioLine,[],{clean:true,bpm:155,complete:ready});return}
 if(window.requestAnimationFrame)window.requestAnimationFrame(()=>window.requestAnimationFrame(ready));else ready()
}
function listenFast(){
 let z=flash;if(!z||z.result)return;z.start=null;z.replay=true;z.serial=++flashToken;startClock()
}
function showCue(){if(!flash||flash.result)return;flash.replay=true;clearTimeout(veilTimer);$('#briefCue')?.classList.remove('veiled')}
function fastAnswer(i){
 let z=flash;if(!z||z.result||z.start===null||z.invalid||!z.q.options[i])return;
 let ms=Math.round(performance.now()-z.start);if(ms<95)return;
 let q=z.q,ok=q.options[i]===q.answer,late=z.goal>0&&ms>z.goal,valid=!z.replay&&ms<60000;
 clearTimeout(veilTimer);let record={exposure,t:q.t,f:q.f,kind:q.kind,d:q.d,ms:Math.min(60000,ms),goal:z.goal,ok,valid,day:dateKey()};
 z.items.push(record);z.result={...record,chosen:i};P.lab.runs.push(record);P.lab.runs=P.lab.runs.slice(-3000);
 if(!ok||late)z.redo.push({tuple:[q.f,q.t,q.kind,q.d],after:z.i+3});
 save();render();
 if(ok&&!late&&z.goal&&z.q.t!==10)fastTimeout=setTimeout(()=>{if(flash===z&&z.result)advanceFast()},650)
}
function advanceFast(){clearTimeout(fastTimeout);if(!flash?.result||flash.finished)return;if(++flash.i>=flash.count){flash.finished=true;render()}else nextFast()}
function statsFast(rows){
 let good=rows.filter(x=>x.ok&&x.valid),ms=med(good.map(x=>x.ms)),inTime=good.filter(x=>x.goal&&x.ms<=x.goal);
 return `<div class="numbers3"><div><small>Precisión</small><b>${rows.length?rate(rows)+'%':'—'}</b></div><div><small>Mediana al acertar</small><b>${ms?ms+' ms':'—'}</b></div><div><small>A tiempo</small><b>${rows.some(x=>x.goal)?inTime.length+' / '+rows.filter(x=>x.goal).length:'Libre'}</b></div></div>`
}
function flashView(){
 if(!flash){
 let rows=P.lab.runs.filter(x=>(fastKind===11||x.t===fastKind)&&speedPool().includes(x.f)).slice(-20);
 return `<section class="panel stack"><div class="spread"><h2>Reconocimiento rápido</h2><span class="tiny">Precisión antes que velocidad</span></div>
 <div class="actions">${games.map((n,i)=>chip(n,fastKind===i,'fastKind='+i+';refresh()')).join('')}</div>
 <div class="fields3"><label>Armaduras${sel(['Inicio · 0 a 2','Intermedio · 0 a 4','Las 15','Solo ♯ y Do','Solo ♭ y Do','Solo '+keyInfo(sigF).maj],fastLevel,'fastLevel=+this.value;refresh()','Alcance')}</label>
 <label>Tiempo objetivo${sel(speedsLabel,fastGoal,'fastGoal=+this.value','Tiempo')}</label>
 <label>Tiempo visible${sel(['Siempre','1,5 s','1 s','750 ms','500 ms','300 ms','200 ms'],exposure,'exposure=+this.value','Exposición visual')}</label>
 <label>Preguntas${sel([5,10,20,40],[5,10,20,40].indexOf(fastCount),'fastCount=[5,10,20,40][+this.value]','Cantidad')}</label>
 ${[5,6,7,11].includes(fastKind)?`<label>Escala para grados${sel(family.concat('Todas'),fastMode,'fastMode=+this.value','Escala')}</label>`:''}</div>
 <div class="callout"><b>Primero acierta 9 de 10 sin mirar pistas.</b> Acorta después el objetivo. Para entrenar la memoria visual, reduce «Tiempo visible». El estímulo desaparece, las respuestas se quedan. El reloj cuenta desde que ves la pregunta o termina el audio. Si se agota el tiempo, puedes responder igual. Practica con las teclas 1 a 4 o toca una opción.</div>
 <div class="actions">${btn('Empezar serie','startFast()','primary','play')}${btn('Aprender la regla','signTab(0)','light')}</div>
 <small>Últimos ${rows.length} intentos del grupo. Los aciertos rápidos avanzan solos en las series con tiempo. Las escuchas repetidas quedan fuera de la mediana.</small>${statsFast(rows)}</section>`
 }
 let z=flash,q=z.q,r=z.result;
 if(z.finished){
 let hits=z.items.filter(x=>x.ok&&x.valid&&(!x.goal||x.ms<=x.goal)).length;
 return `<section class="panel stack"><span class="tiny">Serie completa</span><h2>${hits>=.9*z.count?'Listo para un reto más rápido':'Vuelve a las que te costaron'}</h2>${statsFast(z.items)}
 <p>${z.items.filter(x=>x.ok).length} de ${z.count} correctas. ${hits>=.9*z.count?'Prueba un objetivo más corto o incluye más armaduras.':'Revisa la regla y conserva el mismo tiempo hasta ganar precisión.'}</p>
 <div class="actions">${hits<z.count?btn('Repetir pendientes','practiceMisses()','light','repeat'):''}${btn('Otra serie','startFast()','primary','repeat')}${btn('Ajustar','signTab(1)','light')}${btn('Ver mapa','signTab(4)','light')}</div></section>`
 }
 if(z.invalid)return `<section class="panel stack"><h2>Serie en pausa</h2><p>No se midió esta pregunta.</p>${btn('Reanudar','nextFast()','primary')}</section>`;
 return `<section class="panel stack flashCard"><div class="spread"><span class="tiny">${games[q.t]} · ${z.i+1} / ${z.count}</span>${link('Salir','signTab(1)')}</div>
 <div class="clockLine"><div id="latency"></div></div>
 <div class="stack" id="briefCue"><h2>${q.ask}</h2>${q.paper}</div>${exposure&&!q.audioLine&&!r?link('Volver a mirar · sin medir','showCue()'):''}${q.audioLine&&!r?btn('Repetir audio','listenFast()','light','volume'):''}
 <div class="fastChoices">${q.options.map((x,i)=>`<button ${r?'disabled':''} class="${r?x===q.answer?'yes':r.chosen===i?'no':'':''}" onclick="fastAnswer(${i})"><small>${i+1}</small>${x}</button>`).join('')}</div>
 ${r?`<div class="callout" aria-live="polite"><b class="${r.ok?'green':'warn'}">${r.ok?'Bien':'Respuesta · '+q.answer} · ${r.valid?r.ms+' ms':'Sin cronometrar'}${r.goal&&r.ms>r.goal?' · Fuera del objetivo':''}</b>${q.explain}</div>${btn(z.i===z.count-1?'Resultado':'Siguiente · Enter','advanceFast()','primary')}`:`<small>${z.goal?'Objetivo de '+z.goal+' ms':'Sin límite'} · 1 a 4 para contestar</small>`}</section>`
}
document.addEventListener('keydown',e=>{
 if(!flash||flash.finished||e.repeat||e.ctrlKey||e.metaKey||e.altKey||textEntry(e.target)||box.open||document.body.classList.contains('menu'))return;
 if(/^[1-4]$/.test(e.key)){e.preventDefault();fastAnswer(+e.key-1)}
 if(e.key==='Enter'&&flash.result){e.preventDefault();advanceFast()}
});
document.addEventListener('visibilitychange',()=>{if(document.hidden&&flash&&!flash.result){flash.invalid=true;endLine();render()}});
function flashStats(){
 let rows=P.lab.runs;
 return `<section class="panel stack"><div class="spread"><h2>Tu mapa de velocidad</h2><small>${rows.length} respuestas recientes</small></div>${statsFast(rows)}
 <p>Por armadura, se muestran los últimos 20 intentos y la mediana de los aciertos medidos. El tono verde requiere al menos diez intentos y un 90 % de aciertos. Pulsa una casilla para practicar solo esa armadura.</p>
 ${speedLadder(rows)}
 <div class="speedMap">${fifthRange.map(f=>{let r=rows.filter(x=>x.f===f).slice(-20),a=keyInfo(f),m=med(r.filter(x=>x.ok&&x.valid).map(x=>x.ms));return `<button class="${r.length>=10&&rate(r)>=90?'ready':''}" onclick="sigF=${f};fastLevel=5;signTab(1)"><small>${a.tag} · ${a.min} m</small><b>${a.maj}</b><span>${r.length?rate(r)+'%':'—'} · ${m?m+' ms':'—'}</span></button>`}).join('')}</div>
 ${games.slice(0,-1).map((n,t)=>{let r=rows.filter(x=>x.t===t).slice(-30);return r.length?`<div class="spread"><b>${n}</b><small>${rate(r)}% · ${r.length} intentos</small></div>`:''}).join('')}</section>`
}
function resetBuild(){makeSeq=[];makeErrors=0;makeDone=false;refresh()}
function buildData(){
 let a=keyInfo(sigF);return makeKind?scaleList(sigF,sigKind,sigParallel).map(x=>x.name):a.alter
}
function chooseBuild(i){
 let seq=buildData(),choice=buildChoices()[i];if(makeDone)return;
 if(choice!==seq[makeSeq.length]){makeErrors++;$('#buildMsg').textContent='Vuelve a intentarlo. '+(makeKind?'Grado '+(makeSeq.length+1)+' · '+formulas[sigKind].replaceAll('b','♭').replaceAll('#','♯'):keyRule(sigF));return}
 makeSeq.push(choice);makeDone=makeSeq.length===seq.length;if(makeKind){let s=scaleList(sigF,sigKind,sigParallel);playOne(rootM(s[0].p)+s[makeSeq.length-1].v)}refresh()
}
function buildChoices(){
 if(!makeKind)return range(7).flatMap(i=>[-1,1].map(d=>pitchName(i,d)));
 return [...new Set(range(7).flatMap(i=>[-1,0,1].map(d=>pitchName(i,d))).concat(buildData()))]
}
function buildView(){
 let a=keyInfo(sigF),seq=buildData(),notes=scaleList(sigF,sigKind,sigParallel);
 if(makeSeq.some((n,i)=>n!==seq[i])){makeSeq=[];makeDone=false}
 return `<section class="panel stack"><div class="actions">${chip('Colocar signos',!makeKind,'makeKind=0;resetBuild()')}${chip('Formar escala',!!makeKind,'makeKind=1;resetBuild()')}${sigPicker('sigF=+this.value-7;resetBuild()')}
 ${makeKind?sel(family,sigKind,'sigKind=+this.value;resetBuild()','Escala'):''}</div>
 <h2>${makeKind?notes[0].name+' · '+family[sigKind]:a.maj+' mayor · '+a.min+' menor'}</h2>
 <p>${makeKind?'Toca las notas en orden, desde la tónica sin repetir la octava.':'Pon los signos en el orden en que se escriben en la armadura.'}</p>
 ${makeKind?'':signStaff(Math.sign(sigF)*makeSeq.length)}
 <div class="actions">${seq.map((_,i)=>`<span class="pitchToken">${makeSeq[i]||'·'}</span>`).join('')}</div>
 <div id="buildMsg" aria-live="polite">${makeDone?'Completado · Fallos '+makeErrors:!seq.length?'Do mayor no lleva signos. Prueba Sol o Fa.':''}</div>
 <div class="buildKeys">${buildChoices().map((n,i)=>btn(n,'chooseBuild('+i+')','light')).join('')}</div>
 <div class="actions">${btn('Reiniciar','resetBuild()','light','repeat')}${btn('Siguiente tono','sigF=sigF===7?-7:sigF+1;resetBuild()','primary')}${btn('Ver explicación','signTab(0)','light')}</div></section>`
}

function speedLadder(rows){
 let r=rows.filter(x=>x.t===0&&x.valid).slice(-20);
 if(!r.length)return '<small>Completa una serie de Armadura → mayor para ver tu avance hacia medio segundo.</small>';
 return `<div class="stack"><h3>De la lectura al reflejo</h3><small>Armadura → mayor · ${r.length} intentos medidos. Solo cuentan respuestas correctas dentro de cada tiempo.</small>
 <div class="speedMap">${[3000,2000,1000,750,500].map(ms=>{let ok=r.filter(x=>x.ok&&x.ms<=ms).length;return `<button class="${ok>=r.length*.9&&r.length>=10?'ready':''}" onclick="fastKind=0;fastGoal=${speeds.indexOf(ms)};fastLevel=2;fastCount=10;exposure=0;signTab(1)"><small>${ms} ms</small><b>${ok}/${r.length}</b></button>`}).join('')}</div></div>`
}
