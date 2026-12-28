'use strict';
// Pitch detection for isolated notes. A short windowed average reduces the
// sample rate before comparing shifted copies with a normalized difference.
function detectBass(raw,rate){
 let skip=Math.max(1,Math.round(rate/12000)),sr=rate/skip,n=Math.floor(raw.length/skip),x=new Float32Array(n);
 let power=0;for(let i=0;i<n;i++){let sum=0;for(let j=0;j<skip;j++)sum+=raw[i*skip+j];x[i]=sum/skip;power+=x[i]*x[i]}
 if(power/n<.000012)return null;
 let hi=Math.min(Math.floor(sr/26),Math.floor(n/3)),lo=Math.floor(sr/350),win=n-hi;
 let diff=new Float32Array(hi+1),total=0;
 for(let lag=1;lag<=hi;lag++){
  let d=0;for(let i=0;i<win;i++){let a=x[i]-x[i+lag];d+=a*a}
  total+=d;diff[lag]=total>0?d*lag/total:1;
  if(lag>lo+1&&diff[lag-1]<.115&&diff[lag]>diff[lag-1]&&diff[lag-2]>=diff[lag-1]){
   let l=diff[lag-2],v=diff[lag-1],r=diff[lag],dx=.5*(l-r)/(l-2*v+r||1);
   let hz=sr/(lag-1+dx),note=69+12*Math.log2(hz/440),m=Math.round(note);
   return {hz,m,cents:Math.round(100*(note-m))}
  }
 }
 return null
}
let micStream=null,sourceMic,analyser,monitorTimer,micVersion=0,targets=[],targetIndex=0,guided=false;
function stopMic(){
 ++micVersion;clearInterval(monitorTimer);
 if(micStream)micStream.getTracks().forEach(t=>t.stop());micStream=null;
 if(sourceMic)sourceMic.disconnect();sourceMic=null;analyser=null;
 if($('#micToggle'))$('#micToggle').textContent='Activar micrófono';
 if($('#detected'))$('#detected').textContent='—';
 if($('#micDetail'))$('#micDetail').textContent='Micrófono apagado';
 if($('#needle'))$('#needle').style.left='50%'
}
function trainLesson(){go('tuner',null,true)}
function targetName(m){
 return guided?paperNote(m,{key:readMic?.[3],sharp:contextLesson===21}).name:nm(m)
}
function targetPos(i){
 return guided&&[1,8].includes(contextLesson)?lessonNotes(contextLesson).positions[i]:positions(targets[i])
}
function tunerView(){
 guided=contextLesson!=null||!!readMic;targets=readMic?readMic[1].filter(n=>n!==null):guided?(contextLesson===0?openStrings():course[contextLesson].line.filter(n=>n!==null)):openStrings();
 targetIndex=0;
 return `<div class="stack"><div class="panel stack">${readMic?link('Volver a mi partitura','returnReading()'):''}<div class="spread"><h2>${guided?'Toca nota por nota':'Afina tu bajo'}</h2><span class="meta">La4 = 440 Hz</span></div>
 <p>${guided?'Sigue las notas en orden, sin preocuparte por el ritmo. Toca una nota limpia y sostenla. Descansa entre dos notas iguales.':'Toca una sola cuerda al aire. Apaga las demás y deja sonar la nota. La aguja en el centro indica que estás afinado.'}</p>
 <div class="notes targetList">${targets.map((m,i)=>`<button class="note ${guided&&i===0?'active':''}" id="goal${i}" onclick="reference(${i})"><strong>${targetName(m)}${Math.floor(m/12)-1}</strong><small>${guided?targetPos(i):(440*2**((m-69)/12)).toFixed(1)+' Hz'}</small></button>`).join('')}</div>
 <small>Antes de activar el micrófono, pulsa cualquier nota para escuchar su referencia. Los números junto a las notas indican la octava que suena.</small>
 <div class="callout" id="target">${guided?'1 de '+targets.length+' · Busca '+targetName(targets[0])+' · '+targetPos(0):'Elige una cuerda o usa la detección automática.'}</div>
 <div class="stack" style="text-align:center"><div class="num" id="detected">—</div>
 <div style="position:relative;height:13px;border-radius:18px;background:linear-gradient(90deg,#995335,#44464a 36%,#94c44b 46%,#94c44b 54%,#44464a 64%,#995335)"><i id="needle" style="position:absolute;left:50%;top:-6px;width:4px;border-radius:4px;height:25px;background:white;transition:left .09s"></i></div>
 <div class="spread"><small>Grave</small><small>Afinado</small><small>Agudo</small></div><div id="micDetail" class="muted">Micrófono apagado</div></div>
 <div class="actions">${btn('Activar micrófono','micToggle()','primary','','id="micToggle"')}${guided?btn('Reiniciar ejercicio','stopMic();render()','light'):''}</div></div>
 <section class="panel stack"><h3>Con tu instrumento</h3><p>Usa un micrófono o selecciona tu interfaz de audio como entrada del navegador. Al activarlo, el sonido se analiza en tu dispositivo. No se graba ni se envía. Pulsa Esc para detenerlo.</p>
 <p>La detección estima altura y afinación. Puede confundir octavas si hay ruido o suenan varias cuerdas. No evalúa ritmo, digitación ni silencios. Si no das permiso, puedes comparar las referencias de oído.</p></section></div>`
}
function reference(i){
 stopMic();playOne(targets[i]);if(!guided)$('#target').textContent='Referencia · '+nm(targets[i])+' · '+(440*2**((targets[i]-69)/12)).toFixed(2)+' Hz'
}
async function micToggle(){
 if(micStream){stopMic();return}
 silence();let ticket=++micVersion;
 if(!navigator.mediaDevices?.getUserMedia){$('#micDetail').textContent='El navegador no permite acceder al micrófono aquí. Usa las notas de referencia.';return}
 try{
  let a=audio();$('#micDetail').textContent='Esperando permiso…';
  let stream=await navigator.mediaDevices.getUserMedia({audio:{echoCancellation:false,autoGainControl:false,noiseSuppression:false}});
  if(ticket!==micVersion||page!=='tuner'||document.hidden){stream.getTracks().forEach(t=>t.stop());return}
  micStream=stream;sourceMic=a.createMediaStreamSource(stream);analyser=a.createAnalyser();analyser.fftSize=a.sampleRate>64000?16384:8192;sourceMic.connect(analyser);
  let data=new Float32Array(analyser.fftSize),hits=0,hold=false,last=null;
  $('#micToggle').textContent='Apagar micrófono';
  monitorTimer=setInterval(()=>{
   if(page!=='tuner'||!micStream){stopMic();return}
   analyser.getFloatTimeDomainData(data);let r=detectBass(data,a.sampleRate);
   if(!r){$('#micDetail').textContent='Toca una nota por separado';$('#detected').textContent='—';hold=false;hits=0;return}
   $('#detected').textContent=(guided&&targets[targetIndex]===r.m?targetName(r.m):nm(r.m))+(Math.floor(r.m/12)-1);
   $('#needle').style.left=(50+r.cents*.96)+'%';
   $('#micDetail').textContent=r.hz.toFixed(1)+' Hz · '+(r.cents>0?'+':'')+r.cents+' cents · '+(Math.abs(r.cents)<=5?'Afinado':r.cents>0?'Un poco agudo':'Un poco grave');
   if(guided&&targetIndex<targets.length){
    if(r.m!==last)hold=false;
    if(!hold&&r.m===targets[targetIndex]&&Math.abs(r.cents)<=25)hits++;else hits=0;
    if(hits>=4){
     $('#goal'+targetIndex).classList.remove('active');$('#goal'+targetIndex).classList.add('hit');targetIndex++;hits=0;hold=true;last=r.m;
     if(targetIndex===targets.length){$('#target').textContent='¡Secuencia completa! Vuelve al ejercicio y repítelo con metrónomo.';stopMic();return}
     let current=$('#goal'+targetIndex);current.classList.add('active');
     let frame=current.parentElement;frame.scrollLeft=current.offsetLeft-frame.clientWidth/2+current.offsetWidth/2;
     $('#target').textContent=(targetIndex+1)+' de '+targets.length+' · Busca '+targetName(targets[targetIndex])+' · '+targetPos(targetIndex)
    }
   }
  },95)
 }catch{if(ticket===micVersion){stopMic();$('#micDetail').textContent='No pude abrir la entrada. Comprueba el permiso o usa las notas de referencia.'}}
}
document.addEventListener('visibilitychange',()=>{if(document.hidden){stopMic();if(page==='rhythm'&&beatRound){endLine();notify('Reinicia la prueba para medir una vuelta completa.')}}});
