'use strict';
// Original practice grooves. Positions in quarter-note beats, one chord per measure.
const feels=[
 ['Jazz swing',[0,2],[1,3],[0,1.67,2.5],'Cuenta las negras y escucha la respuesta de las teclas.'],
 ['Bossa nova',[0,1.5,2,3.5],[1,2.5],[0,1.5,2.5,3.5],'Alterna la raíz y la quinta con una pulsación ligera.'],
 ['Funk',[0,.75,2.5,3.25],[1,3],[.5,1.75,2.5,3.75],'Toca corto y deja espacio en el segundo pulso.'],
 ['Blues',[0,2,2.67],[1,3],[0,1.67,3],'Canta el shuffle antes de añadir notas de paso.'],
 ['Neo soul',[0,1.75,2.5],[1,3],[0,2.75],'Sostén los cambios y escucha la séptima.'],
 ['Salsa',[0,2.5],[0,1.5,3],[.5,1.5,2.5,3.5],'Marca el 2 y medio y el 4. La percusión alterna dos compases.'],
 ['Gospel',[0,1.5,2,3.5],[1,3],[0,1.5,2,3.5],'Apoya los cambios de acorde con la batería.'],
 ['Rock',[0,2,2.5],[1,3],[0,2],'Prueba negras uniformes y después divide cada pulso en dos.'],
 ['Jazz latino',[0,1.5,2.5],[1,2],[0,.75,1.5,2.5,3.5],'Siente los acentos cruzados sin perder los cuatro pulsos.'],
 ['Balada con escobillas',[0,2],[1,3],[0,2.5],'Escucha el barrido de la caja y deja respirar el acorde.']
];
let feel=0,density=1,editDegree=0,editQuality=0;
const chordKinds=Object.keys(chordsByType);
function restoreChart(){
 let item=['Mi progresión',P.lab.plan.length?P.lab.plan.map(x=>[x[0],chordKinds[x[1]]]):[[0,'maj7']],'Un acorde por compás. Sigue la progresión por grados al cambiar el tono.'];
 forms[4]=item
}
restoreChart();
function editChart(action,i){
 if(action==='add'&&P.lab.plan.length<24)P.lab.plan.push([editDegree,editQuality]);
 if(action==='remove')P.lab.plan.splice(i,1);
 if(action==='copy')P.lab.plan=forms[Math.min(formId,3)][1].map(([n,q])=>[n,chordKinds.indexOf(q)]);
 restoreChart();formId=P.lab.plan.length?4:0;save();refresh();if($('#editor'))$('#editor').open=true
}
function bandOptions(){
 let roots=spelled(key,'Mayor',true);
 return `<div class="actions"><label>Estilo${sel(feels.map(x=>x[0]),feel,'feel=+this.value;swingOn=feel===0||feel===3||feel===9;refresh()','Estilo')}</label><label>Batería${sel(['Ligera','Normal','Con variaciones'],density,'density=+this.value;refresh()','Batería')}</label>
 ${btn('Practicar esta línea','bandStage()','light','stage')}</div><small>${feels[feel][4]} Las líneas siguen el ejercicio elegido. El estilo modifica las teclas y la percusión.</small>
 <details id="editor"><summary>Crear mi progresión · ${P.lab.plan.length} / 24</summary><p>Elige la raíz de la escala y el tipo de acorde. Pulsa un acorde guardado para retirarlo. La progresión se transporta con la tónica.</p>
 <div class="actions">${P.lab.plan.map(([u,v],i)=>btn((i+1)+' · '+roots[u]+chordKinds[v]+' ×',"editChart('remove',"+i+")",'light')).join('')}</div>
 <div class="actions">${sel(roots,editDegree,'editDegree=+this.value','Raíz')}${sel(chordKinds,editQuality,'editQuality=+this.value','Tipo')}
 ${btn('Añadir',"editChart('add')",'primary','',P.lab.plan.length>=24?'disabled':'')}${formId<4?btn('Usar esta progresión como base',"editChart('copy')",'light'):''}</div></details>`
}
function bandStage(){
 let bars=bandData(),line=[],d=[];
 bars.forEach(b=>b.line.forEach(m=>{if(m==null)d[d.length-1]++;else{line.push(m);d.push(1)}}));
 setStage({name:forms[formId][0]+' · '+bassChoices[bassStyle],line,d,from:'combo',f:fifthsFor(key)})
}
function liteGroove(bar,n,at,dt,mix){
 const j=n%4,b=Math.floor(n/4),[name,kicks,back,keysAt]=feels[feel];
 let fire=(a,fn)=>a.forEach(t=>{if(Math.floor(t)===j)fn(at+(t-j)*dt)});
 fire(keysAt,t=>bar.voicing.forEach((m,i)=>tone(m,t+i*.006,Math.min(dt*1.5,dt*([.66,.46,.29,.67,1.45,.4,.62,1.15,.38,1.65][feel])),mix.keys,.127,true)));
 if(bar.line[j]!=null)tone(bar.line[j],at,dt*[4,2,4,1][bassStyle]*.91,mix.bass,.5);
 fire(kicks,t=>tone(35,t,.09,mix.drums,.30,true));
 if(density)fire(feel===5&&b%2?[1,2]:back,t=>{tone(feel===5?85:49,t,.065,mix.drums,.12,true);hat(t,.25,mix.drums)});
 hat(at,j%2?.18:.115,mix.drums);if(density)hat(at+dt*(swingOn?2/3:.5),.08,mix.drums);
 if(density===2&&b%4===3&&j===3)[.25,.75].forEach((x,i)=>tone(50-4*i,at+x*dt,.09,mix.drums,.17,true))
}

// The portable build uses the same licensed PCM takes as Windows.
const recordedParts=[];
let trioChoice=0,trioRound=0,trioSax=false;
const recordedBank=[];
function trioBass(){return trioChoice===1?0:Math.max(0,comboMix.bass-(trioChoice===2?Math.max(0,trioRound-1)*17:0))}
function trioTip(){
 if(trioSax)return 'El saxo propone dos compases y deja dos para tu respuesta.';
 if(trioChoice===1)return 'Tú llevas el bajo. Elige Escuchar para recuperar la guía.';
 if(trioChoice===2)return 'El bajo guía baja de volumen en cada vuelta. Activa Repetir y mantén el pulso.';
 return 'Escucha la banda y elige Tocar yo para ocupar el lugar del bajista.'
}
function trioMode(i){
 trioChoice=i;trioRound=comboBus?1:0;
 if(comboBus)comboBus.bass.gain.setTargetAtTime(trioBass()/100,ac.currentTime,.017);
 const el=$('#trioHelp');if(el)el.textContent=trioTip();
 document.querySelectorAll('[data-click^="trioMode"]').forEach((b,j)=>{
  b.classList.toggle('primary',j===i);b.classList.toggle('light',j!==i);b.setAttribute('aria-pressed',j===i)
 })
}
function toggleSax(){
 trioSax=!trioSax;let el=$('#trioHelp');if(el)el.textContent=trioTip();
 const b=document.querySelector('[data-click="toggleSax()"]');
 if(b){b.classList.toggle('on',trioSax);b.setAttribute('aria-pressed',trioSax)}
}
function prepareTrio(){
 if(recordedBank.length)return;
 for(const encoded of recordedParts){
  let bytes=typeof Uint8Array.fromBase64==='function'?Uint8Array.fromBase64(encoded):Uint8Array.from(atob(encoded),x=>x.charCodeAt(0));
  let view=new DataView(bytes.buffer);
  for(let pos=0;pos<bytes.length;){
   const [kind,note,variant,channels]=bytes.subarray(pos,pos+4);
   const rate=view.getUint32(pos+4,true),frames=view.getUint32(pos+8,true);
   const pcm=new Int16Array(bytes.buffer,pos+12,frames*channels);
   recordedBank.push({kind,note,variant,rate,frames,channels,pcm});
   pos+=12+frames*channels*2;
  }
 }
}
function recordedHit(kind,note,variant,at,len,amp,pan,out){
 let best,dist=Infinity;
 for(const s of recordedBank){
  if(s.kind!==kind)continue;
  let d=16*Math.abs(s.note-note)+Math.abs(s.variant-variant);
  if(d<dist){dist=d;best=s}
 }
 if(!best)return;
 if(!best.buffer){
  best.buffer=ac.createBuffer(best.channels,best.frames,best.rate);
  for(let j=0;j<best.channels;j++){
   const ch=best.buffer.getChannelData(j);
   for(let i=0;i<ch.length;i++)ch[i]=best.pcm[i*best.channels+j]/32768
  }
 }
 const src=ac.createBufferSource(),gain=ac.createGain(),st=ac.createStereoPanner();
 src.buffer=best.buffer;src.playbackRate.value=2**((note-best.note)/12);st.pan.value=pan;
 gain.gain.setValueAtTime(amp,at);
 if(len>0)gain.gain.setTargetAtTime(0,at+len,kind===2?.046:.015);
 src.connect(gain).connect(st).connect(out);src.start(at);if(len>0)src.stop(at+len+.26)
}
function bandGroove(bar,n,at,dt,mix){
 if(!recordedBank.length)return liteGroove(bar,n,at,dt,mix);
 const j=n%4,b=Math.floor(n/4),[,kicks,back,keysAt]=feels[feel],brush=feel===9,latin=feel===5||feel===8;
 const r=b+trioRound;
 const swing=swingOn?Math.max(.53,Math.min(.7,.69-(60/dt-80)*.0012)):.5;
 function fire(times,fn){for(const t of times)if(Math.floor(t)===j){const f=t-j;fn(at+dt*(swingOn&&f>=.49&&f<=.68?swing:f))}}
 const drum=(id,t,g,p,v)=>recordedHit(id,60,v,t,0,g,p,mix.drums);
 fire(kicks,t=>drum(3,t,swingOn?.235:.4,0,(r+j)%3));
 if(density)fire(feel===5&&b%2?[1,2]:back,t=>drum(brush?10:latin?12:4,t,swingOn?.19:.31,-.13,(r+j)%(latin?2:3)));
 if(brush&&j%2===0)drum(11,at,.18,-.12,(r+j/2)%2);
 if(swingOn){
  drum(feel===0&&b%4===2&&j===0?6:5,at,brush?.095:j%2?.20:.16,.23,(r+j)%4);
  if(j%2&&density){drum(9,at,.2,-.25,r%2);drum(5,at+dt*swing,.115,.25,(r+j+1)%4)}
 }else{
  drum(7,at,.18,-.25,(r+j)%3);
  if(density)drum(j===3&&b%2?8:7,at+dt*.5,.13,-.24,(r+j+1)%2);
  if(latin&&density)fire([.75,2.5,3.5],t=>drum(13,t,.2,.24,(r+j)%2))
 }
 if(density===2&&b%4===3&&j===3){drum(4,at+dt*.25,.105,-.1,0);drum(4,at+dt*.75,.19,-.1,1)}
 const horn=trioSax&&(b+(trioRound-1)*forms[formId][1].length)%4<2;
 if(horn&&j<3)recordedHit(14,bar.voicing[b%2?2-j:j],0,at,dt*.86,.27,.16,mix.keys);
 fire(keysAt,t=>{
  if((horn&&j>0)||(feel===0&&b%4===1&&j===1))return;
  bar.voicing.forEach((m,i)=>recordedHit(2,m,+(!brush&&(r+i+j)%4===0),t+i*.005,dt*[.78,.42,.32,.64,1.52,.4,.64,.89,.38,1.65][feel],horn?.15:.215,-.08+(m-62)*.012,mix.keys))
 });
 if(bar.line[j]!=null)recordedHit([2,4,5,6,7].includes(feel)?1:0,bar.line[j],(r+j)%2,at,dt*[4,2,4,1][bassStyle]*.9,[.51,.43,.43,.37][bassStyle],0,mix.bass)
}
