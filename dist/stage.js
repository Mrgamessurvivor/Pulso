'use strict';
let stage={name:'La y Re · Primer cambio',line:[33,33,33,33,38,38,38,38],d:Array(8).fill(1),meter:'4/4',ties:[],f:0},stageResult=null,stageDevice='',devices=[],takeNumber=0,micTake=null,takeURL=[],takeAudio=null,takeLoop=false,stageQuiet=false,stageClick=true,stageBlind=false,stageN=0;
function setStage(info){if(info.name!=='Cambio aislado')wholeStage=null;stage={ties:[],f:0,meter:'4/4',...info};stage.d=stage.line.map((_,i)=>info.d?.[i]||1);stageResult=null;stageBlind=false;go('stage')}
function deskStage(){setStage({...deskSlice(),from:'desk'})}
function schoolStage(){let l=schoolList[schoolId];setStage({line:l.line,d:l.dur,name:l.title,f:fifthsFor(l.k),school:schoolId,from:'school'})}
function lessonStage(){setStage({name:course[lid].name,line:lessonNotes(lid).line,d:course[lid].dur,lesson:lid,from:'lesson'})}
function starter(i){
 let n=+i;stageN=n;let s=[[33,33,33,33,38,38,38,38],[33,38,33,38],[36,38,40,41,43,45,47,48],[38,43,36,36],[31,36,41,41],[33,null,33,33,38,null,38,38]][n];
 setStage({name:starterNames[n],line:s,d:n===3||n===4?[4,4,4,4]:[],f:n===4?-1:0})
}
const starterNames=['La y Re · Primer cambio','Alternar cuerdas','Escala de Do','ii–V–I en Do','ii–V–I en Fa','Cortes y silencios'];
function stageView(){
 const t=stage;
 return `<div class="stack"><section class="panel stack">
 <div class="spread"><h2>${escapeHTML(t.name)}</h2>${tempoButton()}</div>
 <div class="actions">${wholeStage?btn('Volver a la frase','setStage(wholeStage)','light'):''}${sel(['Cambiar ejercicio',...starterNames],0,'if(+this.value)starter(+this.value-1)','Ejercicio')}
 ${t.from?link('Volver',t.from==='lesson'?'go(\'lesson\','+t.lesson+')':"go('"+t.from+"')"):''}
 ${chip('Ocultar notas',stageBlind,'stageBlind=!stageBlind;refresh()')}${chip('Clic',stageClick,'stageClick=!stageClick;refresh()')}</div>
 ${stageBlind?'<p>Escucha la frase y repítela de memoria.</p>':score(t.line,t.d,true,true,{...t,touch:true})}
 <div class="actions">${transport('Escuchar modelo','modelStage()')}${btn('Grabar y evaluar','captureTake("grade")'.replaceAll('"',"'"),'primary','stage','data-start')}${btn('Cancelar toma','cancelTake()','light hidden','stop','id="takeCancel"')}<b id="countIn"></b></div>
 <div class="callout" id="takeNotice" aria-live="polite">Usa auriculares y entrada limpia. Espera la cuenta, toca una nota por ataque y deja una pequeña separación entre dos notas iguales. Practica de 45 a 90 BPM para empezar.</div>
 <div id="takeReport">${reportTake()}</div>
 <details class="noPrint"><summary>Entrada y calibración</summary>
 <p>Conecta tu interfaz o micrófono. Si usas una HX Stomp XL, selecciona su entrada USB si está disponible. Elige una señal limpia, sin ecos. La calibración estima el desfase combinado del dispositivo y tu reacción al pulso.</p>
 <div class="actions">${btn('Buscar entradas','findDevices()','light')}<span id="deviceList">${deviceSelect()}</span></div>
 <label>Compensación en ms <b id="lag">${P.lab.cal}</b><input type="range" min="-250" max="450" value="${P.lab.cal}" oninput="P.lab.cal=+this.value;$('#lag').textContent=this.value;save()"></label>
 <div class="actions">${btn('Calibrar · 8 negras','calibrateTake()','light')}${btn('Restablecer','P.lab.cal=0;save();refresh()','light')}</div><small>Tras cuatro clics de entrada toca La al aire ocho veces al mismo tiempo que el metrónomo. Repite si el resultado varía mucho.</small></details>
 <small>El análisis es local y aproximado. Puede confundir octavas o ataques ligados. No detecta qué dedo o cuerda usaste. Solo se guardan las estadísticas. Las dos últimas tomas quedan disponibles hasta cerrar o recargar.</small></section>
 <section class="panel stack"><div class="spread"><h3>Mis tomas · A / B</h3>${chip('Bucle',takeLoop,'toggleLoopTake()')}</div>
 <div id="takesAB" class="stack">${takeTiles()}</div>
 <div class="actions">${btn('Grabar libre · 30 s','captureTake(\'free\')','light','volume')}${btn('Finalizar toma libre','finishFree()','light')}${btn('Parar reproducción','stopAB()','light','stop')}</div>
 <p>Graba dos versiones, compáralas y deja una en bucle para tocar encima. Descarga las que quieras conservar.</p></section></div>`
}
function stepTargets(t,dt){
 let x=0,a=[];t.line.forEach((m,i)=>{if(m!=null&&!t.ties.includes(i-1))a.push({m,i,at:x,len:t.d[i]*dt});x+=t.d[i]*dt});return a
}
function scoreStage(t,events,dt,cal=0){
 let wanted=stepTargets(t,dt),margin=Math.min(.23,.245*dt),used=new Set(),result=[];
 for(let w of wanted){
  let near=events.map((e,j)=>({...e,j,gap:e.at-cal/1000-w.at})).filter(e=>!used.has(e.j)&&Math.abs(e.gap)<=margin).sort((a,b)=>Math.abs(a.gap)-Math.abs(b.gap))[0];
  if(near)used.add(near.j);
  result.push({...w,got:near?.m??null,hit:near?.m===w.m,delta:near?Math.round(1000*near.gap):null,cents:near?.cents??null})
 }
 let reliable=events.filter(x=>x.m!=null);
 if(!wanted.length||!reliable.length||reliable.length<events.length*.45)return null;
 let hits=result.filter(x=>x.hit),offsets=result.filter(x=>x.delta!=null).map(x=>x.delta),extra=events.length-used.size,bias=med(offsets);
 return {result,bias,extra,accuracy:Math.round(100*hits.length/(result.length+extra)),timing:Math.round(100*offsets.filter(v=>Math.abs(v)<=Math.min(margin*1000,80)).length/(result.length+extra)),spread:med(offsets.map(v=>Math.abs(v-bias))),intonation:med(hits.map(x=>Math.abs(x.cents))),matched:hits.length}
}
function audioEvents(data,sr,begin,length){
 // Detect attack transients with 10 ms RMS blocks, then estimate the fundamental after the attack.
 let hop=Math.round(sr*.01),energy=[];
 for(let i=0;i+hop<data.length;i+=hop){let v=0;for(let j=i;j<i+hop;j++)v+=data[j]*data[j];energy.push(Math.sqrt(v/hop))}
 let peak=Math.max(...energy);if(peak<.005)return [];
 let floor=Math.max(.003,peak*.08),found=[],last=-100,env=0;
 for(let i=0;i<energy.length;i++){
  let v=energy[i],t=i*hop/sr-begin;
  if(t>=-.22&&t<=length+.1&&i-last>=10&&v>=floor&&(env<floor*.72||v>env*1.75)){
    let start=(i+1)*hop,len=Math.floor(sr*.145),chunk=data.subarray(start,start+len);
    if(chunk.length>sr*.07){let out=detectBass(chunk,sr);found.push({at:t,m:out?.m??null,cents:out?.cents??null});last=i}
  }
  env=Math.max(v,env*.82)
 }return found
}
function modelStage(){
 stopAB();linePlay(stage.line,stage.d,{count:true,click:stageClick,ties:stage.ties,beats:stage.meter==='4/4'?4:3,step:trackPaper})
}
function deviceSelect(){return sel(['Predeterminada',...devices.map((x,i)=>escapeHTML(x.label||'Entrada '+(i+1)))],1+devices.findIndex(x=>x.deviceId===stageDevice),"stageDevice=devices[this.value-1]?.deviceId||''",'Entrada de audio')}
async function findDevices(){
 let stream;try{stream=await navigator.mediaDevices.getUserMedia({audio:true});devices=(await navigator.mediaDevices.enumerateDevices()).filter(x=>x.kind==='audioinput');if($('#deviceList'))$('#deviceList').innerHTML=deviceSelect()}
 catch{notify('No se pudo acceder a las entradas. Revisa el permiso de audio.')}finally{stream?.getTracks().forEach(t=>t.stop())}
}
function takeMsg(s){if($('#takeNotice'))$('#takeNotice').textContent=s}
function stopAB(){if(takeAudio)takeAudio.pause();takeAudio=null}
function cancelTake(){
 takeNumber++;let r=micTake;micTake=null;if(!r)return;
 clearTimeout(r.timeout);if(r.rec?.state==='recording')r.rec.stop();r.stream?.getTracks().forEach(t=>t.stop());endLine();takeMsg('Toma cancelada.');$('#takeCancel')?.classList.add('hidden')
}
function finishFree(){if(micTake?.kind==='free')micTake.rec?.stop()}
function calibrateTake(){captureTake('cal')}
async function captureTake(kind){
 cancelTake();stopAB();silence();let a=audio(),token=++takeNumber,parts=[],t=kind==='cal'?{line:Array(8).fill(33),d:Array(8).fill(1),ties:[],meter:'4/4'}:stage;
 let bpm=kind==='cal'?72:P.bpm,dt=60/bpm,length=t.d.reduce((a,b)=>a+b,0)*dt;
 if(kind==='grade'&&(length>95||!t.line.some(m=>m!=null))){takeMsg('Selecciona un fragmento con notas de hasta 95 segundos en el atril.');return}
 let r=micTake={kind};takeMsg('Esperando la entrada de audio…');
 try{
  if(!window.MediaRecorder||!navigator.mediaDevices?.getUserMedia)throw Error();
  let stream=await navigator.mediaDevices.getUserMedia({audio:{echoCancellation:false,autoGainControl:false,noiseSuppression:false,...stageDevice?{deviceId:{exact:stageDevice}}:{}}});
  if(token!==takeNumber||page!=='stage'||document.hidden){stream.getTracks().forEach(t=>t.stop());return}
  r.stream=stream;let rec=r.rec=new MediaRecorder(stream);rec.ondataavailable=e=>{if(e.data.size)parts.push(e.data)};
  rec.onerror=()=>{if(token===takeNumber){cancelTake();takeMsg('La grabación se interrumpió. Vuelve a elegir la entrada.')}};
  rec.onstop=async()=>{
   stream.getTracks().forEach(t=>t.stop());clearTimeout(r.timeout);if(token!==takeNumber)return;
   micTake=null;$('#takeCancel')?.classList.add('hidden');endLine();
   try{
    let blob=new Blob(parts,{type:rec.mimeType}),buf=await a.decodeAudioData(await blob.arrayBuffer());
    if(token!==takeNumber||page!=='stage')return;
    let data=buf.getChannelData(0),sr=buf.sampleRate;
    if(kind!=='cal'){
     takeURL.unshift({url:URL.createObjectURL(blob),ext:rec.mimeType.includes('mp4')?'m4a':rec.mimeType.includes('ogg')?'ogg':'webm',seconds:buf.duration});
     if(takeURL.length>2)URL.revokeObjectURL(takeURL.pop().url);$('#takesAB').innerHTML=takeTiles()
    }
    if(kind==='free'){takeMsg('Toma libre lista. Reprodúcela abajo.');return}
    let events=audioEvents(data,sr,r.begin,length);
    if(kind==='cal'){
     let gaps=events.map(v=>1000*(v.at-Math.round(v.at/dt)*dt)).filter(v=>Math.abs(v)<360);
     if(gaps.length<6||med(gaps.map(v=>Math.abs(v-med(gaps))))>65){takeMsg('No se obtuvo un pulso estable. Repite la calibración.');return}
     P.lab.cal=Math.max(-250,Math.min(450,med(gaps)));save();render();takeMsg('Calibración guardada · '+P.lab.cal+' ms');return
    }
    let report=scoreStage(t,events,dt,P.lab.cal);
    if(!report){takeMsg('No hay suficientes notas claras para puntuar. Comprueba el nivel de entrada y apaga las demás cuerdas.');return}
    stageResult={...report,bpm};let score={accuracy:report.accuracy,timing:report.timing,bpm,day:dateKey(),bias:report.bias,spread:report.spread,lesson:t.lesson??-1,school:t.school??-1};
    P.lab.attempts.unshift(score);P.lab.attempts=P.lab.attempts.slice(0,250);
    if(score.accuracy>=90&&score.timing>=85&&t.school!=null){let v=P.lab.steps[t.school]??={};v.played=true;v.first??=dateKey();v.bpm=bpm;v.help=!stageBlind}
    save();$('#takeReport').innerHTML=reportTake();takeMsg('Toma analizada. Escucha la grabación para comprobar el resultado.')
   }catch{takeMsg('No se pudo analizar el audio. Prueba una toma más larga o cambia de navegador.')}
  };
  rec.start();let startAt=a.currentTime;$('#takeCancel')?.classList.remove('hidden');
  const finish=()=>{if(rec.state==='recording')rec.stop()};
  if(kind==='free'){takeMsg('Grabando · máximo 30 segundos');r.timeout=setTimeout(finish,30000);return}
  takeMsg(kind==='cal'?'Tras la cuenta, toca La en cada uno de los ocho clics.':'Grabando. Espera la cuenta de entrada y toca.');
  linePlay(t.line.map(()=>null),t.d,{click:stageClick||kind==='cal',bpm,count:true,beats:t.meter==='4/4'?4:3,step:trackPaper,
    start(at){r.begin=at-startAt;r.timeout=setTimeout(finish,1000*(r.begin+length+.28))}})
 }catch{if(token===takeNumber){cancelTake();takeMsg('No se pudo grabar. Permite el micrófono en un navegador compatible o practica con el modelo.')}}
}
function reportTake(){
 let r=stageResult;if(!r)return '';
 let bad=r.result.find(x=>!x.hit||Math.abs(x.delta)>80);
 return `<div class="stack"><div class="numbers3"><div><small>Notas</small><b>${r.accuracy}%</b></div><div><small>A tiempo</small><b>${r.timing}%</b></div><div><small>Desfase mediano</small><b>${r.bias} ms</b></div></div>
 <small>${r.bpm} BPM · Dispersión ${r.spread} ms · ${r.extra} ataques extra · Afinación ${r.matched?r.intonation+' cents de error mediano':'sin estimar'}</small>
 <div class="actions">${r.result.map(x=>`<div class="pitchToken ${x.hit&&Math.abs(x.delta)<=80?'green':'warn'}">${nm(x.m)}<small>${x.delta===null?'sin ataque':x.got==null?'incierto':nm(x.got)+' · '+x.delta+' ms'}</small></div>`).join('')}</div>
 <p>${bad?'Repasa el ataque '+(r.result.indexOf(bad)+1)+' en '+positions(bad.m)+'. '+(bad.hit?(bad.delta<0?'Se adelantó.':'Llegó tarde.'):'Escucha primero la nota objetivo.'):'Revisa el final de cada sonido y repite sin pistas.'}</p><div class="actions">${bad?btn('Aislar el cambio','isolateStage('+bad.i+')','light'):''}${btn('Repetir a '+Math.max(35,r.bpm-5)+' BPM','slowStage()','light')}</div></div>`
}
let wholeStage=null;
function isolateStage(i){
 let t=stage,a=Math.max(0,i-1),b=i+2;wholeStage=t;setStage({...t,name:'Cambio aislado',line:t.line.slice(a,b),d:t.d.slice(a,b),school:null,lesson:null,from:null,ties:[]})
}
function slowStage(){P.bpm=Math.max(35,stageResult.bpm-5);save();drawHeader();modelStage()}
function takeTiles(){return takeURL.map((x,i)=>`<div class="spread"><b>${i?'B · Anterior':'A · Última'} · ${x.seconds.toFixed(1)} s</b>${btn('Oír','playAB('+i+')','light','play')}<a href="${x.url}" download="Pulso-${i?'B':'A'}.${x.ext}">Guardar</a></div>`).join('')||'<p>Aquí aparecerán tus grabaciones.</p>'}
function toggleLoopTake(){takeLoop=!takeLoop;if(takeAudio)takeAudio.loop=takeLoop;render()}
function playAB(i){cancelTake();silence();stopAB();takeAudio=new Audio(takeURL[i].url);takeAudio.loop=takeLoop;takeAudio.volume=P.volume/100;takeAudio.play().catch(()=>notify('No se pudo reproducir la toma.'))}
