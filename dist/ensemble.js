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
 ['Jazz latino',[0,1.5,2.5],[1,2],[0,.75,1.5,2.5,3.5],'Siente los acentos cruzados sin perder los cuatro pulsos.']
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
 return `<div class="actions"><label>Estilo${sel(feels.map(x=>x[0]),feel,'feel=+this.value;swingOn=feel===0||feel===3;refresh()','Estilo')}</label><label>Batería${sel(['Ligera','Normal','Con variaciones'],density,'density=+this.value;refresh()','Batería')}</label>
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
function bandGroove(bar,n,at,dt,mix){
 const j=n%4,b=Math.floor(n/4),[name,kicks,back,keysAt]=feels[feel];
 let fire=(a,fn)=>a.forEach(t=>{if(Math.floor(t)===j)fn(at+(t-j)*dt)});
 fire(keysAt,t=>bar.voicing.forEach((m,i)=>tone(m,t+i*.006,Math.min(dt*1.5,dt*([.66,.46,.29,.67,1.45,.4,.62,1.15,.38][feel])),mix.keys,.127,true)));
 if(bar.line[j]!=null)tone(bar.line[j],at,dt*[4,2,4,1][bassStyle]*.91,mix.bass,.5);
 fire(kicks,t=>tone(35,t,.09,mix.drums,.30,true));
 if(density)fire(feel===5&&b%2?[1,2]:back,t=>{tone(feel===5?85:49,t,.065,mix.drums,.12,true);hat(t,.25,mix.drums)});
 hat(at,j%2?.18:.115,mix.drums);if(density)hat(at+dt*(swingOn?2/3:.5),.08,mix.drums);
 if(density===2&&b%4===3&&j===3)[.25,.75].forEach((x,i)=>tone(50-4*i,at+x*dt,.09,mix.drums,.17,true))
}
