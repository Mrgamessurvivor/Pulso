'use strict';
const beatPatterns=[
 ['Negras',[0,1,2,3],'Un toque por clic. Cuenta uno, dos, tres, cuatro.'],
 ['Solo 2 y 4',[1,3],'Marca el 1 y el 3 con el pie. Toca solo en el 2 y el 4.'],
 ['Corcheas',[0,.5,1,1.5,2,2.5,3,3.5],'Di «uno y dos y tres y cuatro y». Da un toque por sílaba.'],
 ['Con silencios',[0,.5,2,2.5,3],'Dos toques en el primer pulso, silencio en el segundo, dos en el tercero y uno en el cuarto.'],
 ['Swing',[0,2/3,1,1+2/3,2,2+2/3,3,3+2/3],'Divide cada pulso en tres partes y toca la primera y la tercera. Es una aproximación al swing.'],
 ['Pulso interno',[0,1,2,3],'El clic desaparece durante el segundo y el cuarto compás. Mantén el pulso cuando falte.']
];
let beatType=0,beatRound=null;
function beatGrid(){
 let pts=beatPatterns[beatType][1],div=beatType===4?3:2;
 return `<div class="beatGrid">${[0,1,2,3].map(i=>`<div class="beatColumn" id="beat${i}"><b>${i+1}</b><div>${Array.from({length:div},(_,j)=>`<i class="${pts.some(v=>Math.abs(v-i-j/div)<.001)?'sound':''}"></i>`).join('')}</div></div>`).join('')}</div>`
}
function rhythmView(){
 return `<div class="stack"><section class="panel stack"><div class="spread"><div><span class="tiny">Cuatro compases · 4/4</span><h2>Encuentra el pulso</h2></div>${tempoButton()}</div>
 <div class="actions">${beatPatterns.map((p,i)=>chip(p[0],beatType===i,`beatType=${i};refresh()`)).join('')}</div>
 <p>${beatPatterns[beatType][2]}</p>${beatGrid()}
 <div class="spread"><small>Un toque por cada marca verde.</small><b class="green" id="countIn"></b></div>
 <div class="actions">${btn('Oír patrón','startBeat(true)','light','volume','data-start')}${transport('Empezar prueba','startBeat(false)')}<span id="roundLabel" aria-live="polite"></span></div>
 <button id="pad" class="tapPad" disabled onpointerdown="if(event.button===0)strike()" onclick="if(event.detail===0)strike()">${ico('rhythm',31)}<b>Toca aquí</b><small>O pulsa la barra espaciadora</small></button>
 <div id="beatResult" aria-live="polite" class="stack"><small>Espera los cuatro clics de entrada. El resultado mide tus toques en pantalla o teclado. La latencia del dispositivo puede influir. Si puedes, usa auriculares con cable.</small></div>
 </section>${tapHistory()}</div>`
}
function scoreTaps(want,got,unit){
 let margin=Math.min(.14,.23*unit),hits=[],extra=0,j=0;
 for(let t of want){
  while(j<got.length&&got[j]<t-margin){j++;extra++}
  if(j<got.length&&got[j]<=t+margin){hits.push(Math.round((got[j++]-t)*1000))}
  else hits.push(null)
 }
 extra+=got.length-j;
 let good=hits.filter(n=>n!=null),rate=good.length/(want.length+extra),bias=good.length?Math.round(good.reduce((a,b)=>a+b,0)/good.length):0;
 return {score:Math.round(rate*100),bias,hits,extra,hit:good.length,margin:Math.round(margin*1000)}
}
function beatMark(n){
 for(let i=0;i<4;i++)$('#beat'+i)?.classList.toggle('pulse',i===n%4&&n>=0);
 if($('#roundLabel'))$('#roundLabel').textContent=n<0?'':`Compás ${Math.floor(n/4)+1} de 4`
}
function strike(){
 let r=beatRound;if(!r||r.preview||!ac||ac.currentTime<r.begin-.14||ac.currentTime>=r.begin+16*r.unit)return;
 const n=ac.currentTime-r.begin;if(n-(r.got.at(-1)??-1)<.047)return;
 r.got.push(n);sessionMark=Date.now();let el=$('#pad');el?.classList.add('tapped');setTimeout(()=>el?.classList.remove('tapped'),78)
}
document.addEventListener('keydown',e=>{
 if(page==='rhythm'&&beatRound&&!beatRound.preview&&e.code==='Space'&&!box.open&&!document.body.classList.contains('menu')){
 e.preventDefault();if(!e.repeat)strike()
 }
});
function startBeat(preview){
 silence();let t=beatType,pts=beatPatterns[t][1],bpm=P.bpm;
 $('#beatResult').innerHTML='';let r={preview,got:[],bpm,type:t};beatRound=r;
 linePlay(Array(preview?4:16).fill(null),[],{count:!preview,bpm,clean:true,
  start(at,dt){r.begin=at;r.unit=dt;r.want=Array.from({length:4},(_,j)=>pts.map(n=>(4*j+n)*dt)).flat();$('#pad').disabled=preview},
  schedule(n,at,dt,out){
   if(preview){for(let p of pts)if(Math.floor(p)===n)tone(33,at+(p-n)*dt,.16*dt,out,.43)}
   if(preview||t!==5||Math.floor(n/4)%2===0)tick(at,n%4===0,out)
  },
  step(n){if(!preview&&t===5&&n>=0&&Math.floor(n/4)%2)beatMark(-1);else beatMark(n)},
  complete(){if(!preview)finishBeat(r)},
  cleanup(){beatRound=null;beatMark(-1);if($('#pad'))$('#pad').disabled=true}
 })
}
function finishBeat(r){
 let {hits,extra,bias,score,hit,margin}=scoreTaps(r.want,r.got,r.unit);
 if(r.got.length){P.taps.unshift({score,bias,bpm:r.bpm,type:r.type,day:dateKey()});P.taps=P.taps.slice(0,200);save()}
 let hint=!r.got.length?'No detecté toques. Pulsa «Empezar prueba» y usa el botón grande después de la entrada.':score<65?'Reduce el tempo cinco puntos y di la cuenta en voz alta.':Math.abs(bias)>45?(bias>0?'Tocas un poco tarde. Anticipa el movimiento del dedo.':'Tiendes a adelantarte. Deja que termine cada pulso.'):score>=90?'Muy estable. Prueba el ejercicio de pulso interno.':'Mantén el tempo y practica las marcas que faltaron.';
 $('#beatResult').innerHTML=`<div class="spread"><h2>${score}% de aciertos</h2><b>${hit} de ${hits.length} · ${extra} extra</b></div>
 <div class="tapStrip">${hits.map((v,i)=>`<span class="${v===null?'miss':Math.abs(v)>45?'edge':'exact'}" title="Toque ${i+1}">${v===null?'×':(v>0?'+':'')+v}</span>`).join('')}</div>
 <small>Milisegundos por toque. Un signo negativo indica adelanto, uno positivo indica retraso y × indica que faltó el toque. Margen de ±${margin} ms. Los toques extra reducen la puntuación.</small><div class="callout">${hint}</div><div class="actions">${btn('Repetir','startBeat(false)','primary','repeat')}${btn('Bajar 5 BPM','slowerBeat()','light')}</div>`;
 if($('#history'))$('#history').outerHTML=tapHistory()
}
function slowerBeat(){P.bpm=Math.max(35,P.bpm-5);save();drawHeader();refresh()}
function tapHistory(){
 return `<section class="panel stack" id="history"><div class="spread"><h3>Últimos intentos de ritmo</h3>${page==='progress'?link('Entrenar',"go('rhythm')"):''}</div>${P.taps.length?P.taps.slice(0,4).map(t=>`<div class="spread"><span><b>${beatPatterns[t.type][0]}</b><br><small>${t.day} · ${t.bpm} BPM</small></span><b class="green">${t.score}%</b></div>`).join(''):'<p>Aquí verás tus resultados después de la primera prueba con toques.</p>'}</section>`
}
