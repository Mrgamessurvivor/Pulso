'use strict';
// One chord per bar. Each root is an index into the major scale of the selected tonic.
const forms=[
 ['ii–V–I mayor',[[1,'m7'],[4,'7'],[0,'maj7'],[0,'maj7']],'Una vuelta son cuatro compases. Descansa sobre el primer grado durante los dos últimos.'],
 ['ii–V–i menor',[[1,'m7♭5'],[4,'7'],[0,'m7'],[0,'m7']],'El segundo grado tiene la quinta rebajada. La tercera del dominante conduce medio tono hacia la tónica menor.'],
 ['I–vi–ii–V',[[0,'maj7'],[5,'m7'],[1,'m7'],[4,'7']],'Enlaza el último dominante con el primer acorde sin interrumpir el pulso.'],
 ['Blues de 12',[0,0,0,0,3,3,0,0,4,3,0,4].map(n=>[n,'7']),'Variante con tres acordes dominantes. El V del último compás prepara el regreso al inicio.']
];
const chordsByType={'m7':[0,3,7,10],'7':[0,4,7,10],'maj7':[0,4,7,11],'m7♭5':[0,3,6,10]};
const bassChoices=['Fundamentales','Raíz y quinta','Notas guía','Walking'];
let formId=0,bassStyle=0,comboLoop=true,swingOn=true,comboMix={keys:62,bass:68,drums:50},comboBus=null;
function nearPitch(m,near,lo=28,hi=49){
 let choices=[];for(let i=lo;i<=hi;i++)if(pc(i)===pc(m))choices.push(i);
 return choices.sort((a,b)=>Math.abs(a-near)-Math.abs(b-near))[0]
}
function bandData(k=key,f=formId,style=bassStyle){
 let names=spelled(k,'Mayor',true),notes=spelled(k,'Mayor',P.letters),guide=41,prev=36;
 let bars=forms[f][1].map(([degree,quality])=>{
  let p=pc(k+scales.Mayor[degree]),root=nearPitch(p,prev,29,43);prev=root;
  let ints=chordsByType[quality],chord=names[degree]+quality;
  let voicing=ints.slice(1).map(m=>nearPitch(p+m,61,54,68)).sort((a,b)=>a-b);
  return {root,ints,chord,name:notes[degree],voicing,degree}
 });
 return bars.map((bar,i)=>{
  let {root,ints}=bar,third=nearPitch(root+ints[1],root+3),fifth=nearPitch(root+ints[2],root+6);
  let next=bars[(i+1)%bars.length].root;
  let voices=[ints[1],ints[3]].map(v=>nearPitch(root+v,guide,32,50));
  guide=i===0?voices[0]:voices.sort((a,b)=>Math.abs(a-guide)-Math.abs(b-guide))[0];
  let last=next+(fifth>=next?1:-1);
  let line=[[root,null,null,null],[root,null,fifth,null],[guide,null,null,null],[root,third,fifth,last]][style];
  let offsets=style===3?[0,2,4,null]:style===2?[pc(guide-root)===ints[1]?2:6]:[0,null,4];
  let labels=line.map((m,j)=>{
   if(m===null||offsets[j]==null)return bassName(m,k);
   let letter=(abc.indexOf(letters[k][0])+bar.degree+offsets[j])%7,delta=pc(m-base[letter]+6)-6;
   return (P.letters?abc:sol)[letter]+(delta<0?'♭':'♯').repeat(Math.abs(delta))
  });
  return {...bar,line,labels}
 })
}
function bandLevel(name,v){
 comboMix[name]=+v;if(comboBus)comboBus[name].gain.setTargetAtTime((name==="bass"?trioBass():v)/100,ac.currentTime,.025);
 let el=$('#mixBand'+name);if(el)el.textContent=v+'%';
 if($('#level'+name))$('#level'+name).value=v
}
function bandStep(n){
 let bars=document.querySelectorAll('[data-band]');bars.forEach((el,i)=>{el.classList.toggle('currentBar',i===Math.floor(n/4));el.querySelectorAll('i').forEach((dot,j)=>dot.classList.toggle('hit',i*4+j===n))});
 if($('#bandStatus'))$('#bandStatus').textContent=n<0?'':`Compás ${Math.floor(n/4)+1} · pulso ${n%4+1}`
}
function bassName(m,k=key){if(m==null)return '–';return spelled(k,'Mayor',P.letters)[scales.Mayor.indexOf(pc(m-k))]||nm(m)}
function comboView(){
 let bars=bandData(),clip=bars.map((b,i)=>`<button class="barCard" data-band="${i}" onclick="listenBar(${i})"><span class="spread"><small>${pad(i+1)}</small><b>${b.chord}</b></span><strong>${b.labels.join(' ')}</strong><span class="barDots"><i></i><i></i><i></i><i></i></span></button>`);
 return `<div class="stack"><section class="panel stack"><div class="spread"><div class="actions">
 <label>Tónica${sel(keys.map((n,i)=>n+' · '+letters[i]),key,"changeKey(+this.value,mode)",'Tónica de la banda')}</label>
 <label>Progresión${sel(forms.slice(0,P.lab.plan.length?5:4).map(f=>f[0]),formId,'formId=+this.value;refresh()','Progresión')}</label>
 <label>Línea de bajo${sel(bassChoices,bassStyle,'bassStyle=+this.value;refresh()','Línea de bajo')}</label></div>${tempoButton()}</div>
 ${bandOptions()}<div class="spread"><span class="tiny">4/4 · ${bars.length} compases</span><span class="meta"><b id="countIn"></b><b id="bandStatus"></b></span></div>
 <div class="barGrid">${clip.join('')}</div>
 <div class="actions">${transport('Tocar con la banda','playBand()')}${chip('Repetir',comboLoop,'comboLoop=!comboLoop;refresh()')}${chip('Swing',swingOn,'swingOn=!swingOn;refresh()')}${btn('Otro tono','changeKey((key+5)%12,mode)','light')}</div>
 <small>Pulsa un compás para escuchar su acorde. En la línea de bajo, cada raya alarga la nota anterior un pulso. La batería marca corcheas rectas o con swing.</small>
 <div class="callout"><strong>${forms[formId][0]} en ${keys[key]}</strong>${forms[formId][2]} ${['Toca una nota al inicio de cada compás y déjala sonar cuatro tiempos.','Cambia a la quinta en el tercer pulso.','Sigue la tercera o la séptima más cercana al cambiar de acorde.','Toca una negra por pulso. La última se acerca por semitono al acorde siguiente.'][bassStyle]}</div></section>
 <section class="panel stack"><div class="spread"><h3>Mezcla</h3>${link('Restaurar','restoreMix()')}</div>
 <div class="trio">${[['bass','Bajo guía'],['keys','Teclas'],['drums','Batería']].map(([k,s])=>`<label class="channel"><span class="spread">${s}<b id="mixBand${k}">${comboMix[k]}%</b></span><input type="range" min="0" max="100" aria-label="${s}" id="level${k}" value="${comboMix[k]}" oninput="bandLevel('${k}',this.value)"></label>`).join('')}</div>
 <div class="actions">${['Escuchar','Tocar yo','Reto'].map((name,i)=>btn(name,'trioMode('+i+')',trioChoice===i?'primary':'light')).join('')}${chip('Diálogo de saxo',trioSax,'toggleSax()')}</div><p id="trioHelp">${trioTip()}</p>
 <details><summary>Créditos de sonido</summary><p>Salamander Grand Piano V3 de Alexander Holm, mapeo de kinwie · <a href="https://github.com/sfzinstruments/SalamanderGrandPiano" target="_blank" rel="noopener">Fuente</a> · <a href="https://creativecommons.org/licenses/by/3.0/" target="_blank" rel="noopener">CC BY 3.0</a>. Virtuosity Drums, D. Smolken y Karoryfer Samples · CC0. Pulso seleccionó, recortó, adaptó canales, normalizó y convirtió las tomas a PCM de 16 bits.</p></details>
 ${formId===0?`<div id="challenge">${toneChallenge()}</div>`:''}</section></div>`
}
function restoreMix(){trioMode(0);bandLevel('bass',68);bandLevel('drums',50);bandLevel('keys',62)}
function listenBar(i){let b=bandData()[i];linePlay([b.voicing],[2],{clean:true,noMark:true,step(){bandStep(4*i)},cleanup(){bandStep(-1)}})}
let metalBuffer;
function hat(at,level,out){
 if(!metalBuffer){
  metalBuffer=ac.createBuffer(1,Math.ceil(ac.sampleRate*.13),ac.sampleRate);let wave=metalBuffer.getChannelData(0),last=0;
  for(let j=0;j<wave.length;j++){let v=Math.random()*2-1;wave[j]=(v-last)*.57;last=v}
 }
 let sample=ac.createBufferSource(),vol=ac.createGain();sample.buffer=metalBuffer;vol.gain.setValueAtTime(level,at);vol.gain.exponentialRampToValueAtTime(.0001,at+.115);sample.connect(vol).connect(out);sample.start(at)
}
function playBand(){
 audio();prepareTrio();trioRound=0;
 let bars=bandData(),beatList=Array(bars.length*4).fill(null),mix;
 linePlay(beatList,[],{count:true,liveTempo:true,loop:comboLoop,clean:true,noMark:true,
 start(){
  mix=comboBus={keys:bus(seqbus),bass:bus(seqbus),drums:bus(seqbus)};
  Object.keys(mix).forEach(k=>mix[k].gain.value=(k==='bass'?trioBass():comboMix[k])/100)
 },
 schedule(n,at,dt){
  if(n===0){trioRound++;mix.bass.gain.setTargetAtTime(trioBass()/100,at,.017)}
  bandGroove(bars[Math.floor(n/4)],n,at,dt,mix)
 },step:bandStep,cleanup(){comboBus=null;bandStep(-1)}})
}
let compareMode=4,compareOpen=false;
function comparePanel(){
 let a=spelled(key,modeNames[mode],P.letters),b=spelled(key,modeNames[compareMode],P.letters);
 const strip=(notes,idx,prefix)=>`<div class="stack"><b>${prefix} · ${keys[key]} · ${modeNames[idx]}</b><div class="compareNotes">${notes.map((n,i)=>`<button class="${a[i]!==b[i]?'diff':''}" onclick="endLine();playOne(${rootM(key)+scales[modeNames[idx]][i]})"><small>${i+1}</small>${n}</button>`).join('')}</div></div>`;
 let delta=a.map((n,i)=>n!==b[i]?`${i+1}º grado de ${n} a ${b[i]}`:'').filter(Boolean);
 return `<section class="panel stack"><div class="spread"><h3>Comparar dos escalas</h3>${chip(compareOpen?'Cerrar':'Comparar',compareOpen,'openCompare()')}</div>
 ${compareOpen?`<label>Segunda escala${sel(modeNames,compareMode,'compareMode=+this.value;refresh()','Segunda escala')}</label>${strip(a,mode,'A')}${strip(b,compareMode,'B')}
 <p>${delta.length?delta.join(' · '):'Elige modos diferentes para ver qué grados cambian.'}</p>
 <div class="actions">${transport('Escuchar A y B','hearModes()')}${btn('Re dórico y Re frigio','compareD()','light')}</div><small>El pedal mantiene la misma tónica durante ambas escalas. Escucha primero la segunda y después la sexta.</small>`:'<p>Conserva la tónica y escucha qué cambia entre dos modos.</p>'}</section>`
}
function compareD(){compareMode=4;changeKey(2,3)}
function openCompare(){compareOpen=!compareOpen;if(compareMode===mode)compareMode=mode===4?3:4;refresh()}
function hearModes(){
 endLine();let pre=!!drone;
 let seq=[mode,compareMode].flatMap(i=>scales[modeNames[i]].concat(12).map(x=>rootM(key)+x));
 if(!drone)startDrone(rootM(key));syncPedal();
 linePlay(seq,[],{bpm:Math.min(120,Math.max(65,P.bpm)),noMark:true,step(n){let cells=document.querySelectorAll('.compareNotes button');cells.forEach((el,j)=>el.classList.toggle('hit',j===(n<8?Math.min(n,6):7+Math.min(n-8,6))&&n%8!==7))},cleanup(){document.querySelectorAll('.compareNotes button').forEach(el=>el.classList.remove('hit'));if(!pre)stopDrone();syncPedal()}})
}
