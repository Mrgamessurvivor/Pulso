'use strict';
// Spelling is carried as a diatonic index and an alteration, independent of playback pitch.
const range=n=>Array.from({length:n},(_,i)=>i),mod7=n=>(n%7+7)%7;
const fifthRange=range(15).map(i=>i-7),orderSharp=[3,0,4,1,5,2,6],orderFlat=orderSharp.slice().reverse();
const majorOffsets=[0,2,4,5,7,9,11],family=['Mayor','Menor natural','Menor armónica','Menor melódica','Dórico','Frigio','Lidio','Mixolidio','Locrio','Mayor pentatónica','Menor pentatónica','Blues menor','Lidio dominante','Alterada','Dórico ♭2','Lidio aumentado','Mixolidio ♭6','Locrio ♮2'];
const formulas=['1 2 3 4 5 6 7','1 2 b3 4 5 b6 b7','1 2 b3 4 5 b6 7','1 2 b3 4 5 6 7','1 2 b3 4 5 6 b7','1 b2 b3 4 5 b6 b7','1 2 3 #4 5 6 7','1 2 3 4 5 6 b7','1 b2 b3 4 b5 b6 b7','1 2 3 5 6','1 b3 4 5 b7','1 b3 4 b5 5 b7','1 2 3 #4 5 6 b7','1 b2 b3 b4 b5 b6 b7','1 b2 b3 4 5 6 b7','1 2 3 #4 #5 6 7','1 2 3 4 5 b6 b7','1 2 b3 4 b5 b6 b7'];
const relativeStart=[0,5,5,5,1,2,3,4,6,0,5,5,3,4,6,0,1,2];
const glyph=d=>(d<0?'♭':'♯').repeat(Math.abs(d)),pitchName=(j,d,eng=P.letters)=>(eng?abc:sol)[mod7(j)]+glyph(d);
function keyInfo(f,eng=P.letters){
 let index=mod7(f*4),acc=Array(7).fill(0),marks=(f<0?orderFlat:orderSharp).slice(0,Math.abs(f));
 marks.forEach(n=>acc[n]=Math.sign(f));
 let pitches=range(7).map(i=>{let j=mod7(index+i);return {j,d:acc[j],p:pc(base[j]+acc[j]),name:pitchName(j,acc[j],eng)}});
 return {f,index,marks,acc,alter:marks.map(i=>pitchName(i,acc[i],eng)),pitches,maj:pitches[0].name,min:pitches[5].name,tag:f?Math.abs(f)+glyph(Math.sign(f)):'0'}
}
function scaleList(f,kind=0,parallel=false,eng=P.letters){
 const key=keyInfo(f),tonic=key.pitches[parallel?0:relativeStart[kind]];
 return formulas[kind].split(' ').map(x=>{
  let degree=+x.at(-1)-1,j=mod7(tonic.j+degree),v=majorOffsets[degree]+(x[0]==='b'?-1:x[0]==='#'?1:0),p=pc(tonic.p+v),d=pc(p-base[j]+6)-6;
  return {j,d,p,v,name:pitchName(j,d,eng),deg:x.replace('b','♭').replace('#','♯'),degree}
 })
}
function keyRule(f){
 let a=keyInfo(f),b=a.alter;
 return (f>0?'Último sostenido '+b.at(-1)+'. Sube un semitono y pasa a la siguiente letra. Llegas a '+a.maj+'.':f===0?'Sin alteraciones, empieza por '+a.maj+' mayor.':f===-1?'Un único bemol, '+b[0]+', indica '+a.maj+' mayor. Memoriza esta excepción.':'El penúltimo bemol es '+b.at(-2)+'. Esa es la tónica mayor.')+' Su relativa menor empieza en el sexto grado, '+a.min+'.'
}
function clefPath(x,y){return `<g transform="translate(${x} ${y-36})" fill="#151a1d"><path d="M4 1C4-12 28-14 28 0C28 15 13 27 1 33C12 24 21 13 21 0C21-11 7-11 6-2A5 5 0 1 1 4 1Z"/><circle cx="33" cy="-6" r="2.2"/><circle cx="33" cy="6" r="2.2"/></g>`}
function signatureMarks(f,x,y){
 return (f<0?[2,5,1,4,0,3,-1]:[6,3,7,4,1,5,2]).slice(0,Math.abs(f)).map((n,i)=>`<g transform="translate(${x+17*i} ${y-n*6})" fill="#151a1d">${f<0?'<path d="M0 -16H1.6V-2C10-10 15 1 0 6ZM1.5 4C9-1 6-6 1.5 0Z" fill-rule="evenodd"/>':'<path d="M2-11v24m6-26v24" fill="none" stroke="#151a1d" stroke-width="1.3"/><path d="M0-4l10-3v3L0-1ZM0 4l10-3v3L0 7Z"/>'}</g>`).join('')
}
function signStaff(f){
 let a=keyInfo(f);
 return `<svg class="sigPaper" role="img" aria-label="Clave de Fa · ${a.alter.join(', ')||'sin alteraciones'}" viewBox="0 0 270 106"><g stroke="#353937">${range(5).map(i=>`<path d="M12 ${74-12*i}h246"/>`).join('')}</g>${clefPath(22,74)}${signatureMarks(f,77,74)}<path d="M241 26v48" stroke="#353937"/></svg>`
}
let sigF=0,sigKind=0,sigParallel=false,sigTab=0,explorerDir=0,maskScale=false;
function sigPicker(action='sigF=+this.value-7;changeScale()',f=sigF){
 return sel(fifthRange.map(i=>{let k=keyInfo(i);return k.tag+' · '+k.maj+' / '+k.min+' m'}),f+7,action,'Armadura')
}
function signTabs(){
 return `<div class="actions sigNav">${['Entender','Entrenar','Construir','Armonizar','Resultados'].map((s,i)=>chip(s,i===sigTab,'signTab('+i+')')).join('')}</div>`
}
function signTab(i){maskScale=false;makeSeq=[];makeErrors=0;makeDone=false;stopFlash();silence();sigTab=i;render();window.scrollTo(0,0)}
function signView(){
 return `<div class="stack">${flash?'':signTabs()}${[explorer,flashView,buildView,jazzView,flashStats][sigTab]()}</div>`
}
function keyWheel(){
 let nodes=[0,1,2,3,4,5,6,-5,-4,-3,-2,-1];
 return `<div class="wheel"><div class="wheelMid"><small>Quintas</small><b>${keyInfo(sigF).tag}</b><small>↶ ♭　♯ ↷</small></div>${nodes.map((f,i)=>{
 let a=i*Math.PI/6,alt=({5:-7,6:-6,'-5':7})[f],v=alt===sigF?alt:f,info=keyInfo(v);
 return `<button style="left:${50+41*Math.sin(a)}%;top:${50-41*Math.cos(a)}%" onclick="sigF=${v===sigF&&alt!=null?(v===f?alt:f):v};changeScale()" class="${v===sigF?'chosen':''}" aria-label="${info.maj} mayor, ${info.min} menor"><b>${info.maj}</b><small>${info.min} m</small></button>`
 }).join('')}</div>`
}
function exploreLine(){
 let notes=scaleList(sigF,sigKind,sigParallel),r=rootM(notes[0].p),line=notes.map(t=>t.v+r).concat(r+12);
 return explorerDir===1?line.reverse():explorerDir===2?line.concat(line.slice(0,-1).reverse()):line
}
function explorer(){
 let a=keyInfo(sigF),notes=scaleList(sigF,sigKind,sigParallel),r=rootM(notes[0].p),seq=notes.map(t=>t.name),iv=notes.map(t=>t.v),rel=sigParallel?'La tónica se mantiene. Las notas que cambian frente a la armadura aparecen en violeta.':'Partimos de la armadura. El número sobre cada nota es su grado respecto a la escala mayor de su propia tónica.';
 if(maskScale)return `<section class="panel stack"><h2>¿Mayor y relativa menor?</h2>${signStaff(sigF)}<p>Piensa en ambas tónicas sin mirar el círculo.</p>${btn('Ver solución','maskScale=false;refresh()','primary')}</section>`;
 return `<div class="grid"><section class="panel stack">
 <div class="spread"><h3>Círculo de quintas</h3>${sigPicker()}</div>${keyWheel()}
 <small>Gira a la derecha para añadir un sostenido. En Si, Sol♭/Fa♯ y Re♭, vuelve a pulsar para alternar la escritura.</small>
 </section><section class="panel stack"><div class="spread"><span class="tiny">Armadura · clave de Fa</span>${chip(maskScale?'Revelar':'Ocultar respuesta',maskScale,'maskScale=!maskScale;refresh()')}</div>
 ${signStaff(sigF)}
 <div><h2>${maskScale?'¿Mayor y relativa menor?':a.maj+' mayor · '+a.min+' menor'}</h2><p>${maskScale?'Piensa en la respuesta y pulsa Mostrar.':keyRule(sigF)}</p></div>
 <div class="actions">${maskScale?btn('Mostrar','maskScale=false;refresh()','primary'):a.alter.map(n=>`<span class="pitchToken">${n}</span>`).join('')||'<span class="pitchToken">Sin alteraciones</span>'}</div>
 <div class="actions">${btn('Practicar ahora','signTab(1)','primary','play') }${btn('Construir','signTab(2)','light')}</div></section></div>
 <section class="panel stack"><div class="spread"><div><span class="tiny">Laboratorio de escalas</span><h2>${notes[0].name} · ${family[sigKind]}</h2></div>
 ${sel(family,sigKind,'sigKind=+this.value;changeScale()','Tipo de escala')}</div>
 <div class="actions">${chip('Desde la armadura',!sigParallel,'sigParallel=false;changeScale()')}${chip('Misma tónica',sigParallel,'sigParallel=true;changeScale()')}</div>
 <div class="scaleGrid">${notes.map((t,i)=>`<button class="scaleCell ${t.d!==a.acc[t.j]?'colorNote':''}" data-step="${i}" onclick="endLine();playOne(${r+t.v})"><small>${t.deg}</small><b>${t.name}</b><small>+${(iv[i+1]??12)-t.v} st</small></button>`).join('')}</div>
 <p>${rel} Abajo ves los semitonos hasta la siguiente nota. ${sigKind===3?'En jazz usamos la misma menor melódica al subir y bajar. En la versión clásica habitual se baja con la menor natural.':''}</p>
 <div class="actions">${sel(['Subir','Bajar','Ida y vuelta'],explorerDir,'explorerDir=+this.value;refresh()','Dirección')}
 ${transport('Escuchar','listenScale()')}${btn(drone?'Quitar pedal':'Pedal de '+notes[0].name,'explorePedal()','light','volume') }${btn('Al atril','scaleToDesk()','light','score') }${tempoButton()}</div>
 ${mapNeck(notes)}</section>
 <section class="panel stack"><h3>Dos órdenes para memorizar</h3><p>♯　Fa · Do · Sol · Re · La · Mi · Si<br>♭　Si · Mi · La · Re · Sol · Do · Fa</p>
 <p>Una armadura indica qué notas se alteran por defecto en todas las octavas. Mayor y menor relativa la comparten. Busca qué nota funciona como reposo antes de decidir la tonalidad. En Em, la m indica un acorde menor. En E♭, el bemol baja la nota Mi un traste.</p>
 <div class="actions">${btn('Oír Em y después Mi♭','linePlay([[40,43,47],39],[3,2])','light','volume') }${btn('Comparar Re dórico y frigio','compareOpen=true;compareMode=4;key=2;mode=3;go("harmony")'.replaceAll('"',"'"),'light')}</div></section>`
}
function changeScale(){stopDrone();refresh()}
function explorePedal(){endLine();if(drone)stopDrone();else startDrone(rootM(scaleList(sigF,sigKind,sigParallel)[0].p));render()}
function listenScale(){
 let l=exploreLine(),n=scaleList(sigF,sigKind,sigParallel);
 linePlay(l,[],{noMark:true,step(i){document.querySelectorAll('.scaleCell').forEach((el,j)=>el.classList.toggle('hit',n[j].p===pc(l[i])))}})
}
function mapNeck(notes){
 return `<div class="fretwrap"><div class="neck">${range(13).map(i=>`<div class="fretno">${i||'Aire'}</div>`).join('')}${openStrings().slice().reverse().map((m,i)=>range(13).map(f=>{
 let t=notes.find(t=>t.p===pc(m+f));return `<button aria-label="${nm(m)} traste ${f}" onclick="endLine();playOne(${m+f})" class="fret ${!t?'off':!t.v?'root':''}" style="--w:${1+i*.45}px"><span>${t?.name||''}</span></button>`
 }).join('')).join('')}</div></div>`
}
