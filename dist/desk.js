'use strict';
const meters=['4/4','3/4','6/8'];
let desk={name:'Primera lectura',line:[33,33,38,38,43,38,33,28],d:Array(8).fill(1),meter:'4/4',ties:[],f:0},deskFirst=0,deskLast=1,tabOn=true,showDesk=true,zone=0,singleString=0,deskLoop=false,deskLevel=0;
function setDesk(name,line,d=[],meter='4/4',f=0,extra={}){
 desk={name,line,d:line.map((_,i)=>d[i]||1),meter,f,ties:[],...extra};deskFirst=0;deskLast=deskBars().length-1;singleString=0;zone=0;go('desk')
}
function deskBars(){
 let starts=[],t=0,n=desk.meter==='4/4'?4:3;
 desk.d.forEach((v,i)=>{if(t>=n)t=0;if(!t)starts.push(i);t+=v});return starts
}
function deskSlice(){
 let bars=deskBars(),i=bars[deskFirst],j=bars[deskLast+1]??desk.line.length;
 return {...desk,line:desk.line.slice(i,j),d:desk.d.slice(i,j),ties:desk.ties.filter(k=>k>=i&&k<j-1).map(x=>x-i),volta:desk.volta&&i===0&&j===desk.line.length}
}
function scaleToDesk(){
 let notes=scaleList(sigF,sigKind,sigParallel),line=exploreLine(),spell={};line.forEach(m=>spell[m]=notes.find(n=>n.p===pc(m)));
 while(line.length%4)line.push(null);
 setDesk(notes[0].name+' · '+family[sigKind],line,[],'4/4',sigF,{spell})
}
function readingDesk(){let [n,l,d,k]=reading();setDesk(n,l,d,'4/4',k==null?0:fifthsFor(k))}
function classDesk(){let l=schoolList[schoolId];setDesk(l.title,l.line,l.dur,'4/4',fifthsFor(l.k))}
function generateDesk(){
 let {meter,f}=desk,notes=keyInfo(f).pitches,unit=meter==='4/4'?4:3,strings=openStrings().slice().reverse(),pool=[];
 for(let m=strings.at(-1);m<=strings[0]+12;m++)if(notes.some(x=>x.p===pc(m))&&candidates(m).length)pool.push(m);
 if(!pool.length){notify('Cambia la zona del diapasón.');return}
 let line=[],d=[],ties=[],idx=Math.floor(pool.length/2);
 for(let bar=0;bar<4;bar++){
 let ds=unit===3?(deskLevel===0?[1,1,1]:meter==='6/8'?[.5,.5,.5,.5,.5,.5]:[1.5,.5,1]):deskLevel===0?[1,1,1,1]:deskLevel===1?[1.5,.5,1,1]:[.5,.5,1,1,1];
 ds.forEach((v,i)=>{
   idx=Math.min(pool.length-1,Math.max(0,idx+pick(deskLevel?[-2,-1,1,2]:[-1,1])));
   if(deskLevel===2&&i===2){ties.push(line.length-1);line.push(line.at(-1))}else line.push(pool[idx]);d.push(v)
 })
 }
 if(deskLevel===3){let n=line.length/4;line.splice(2*n,n,...line.slice(0,n))}
 desk={name:['Paso a paso','Subdivisión','Ligaduras','Dos finales'][deskLevel],line,d,meter,f,ties,volta:deskLevel===3};deskFirst=0;deskLast=3;refresh()
}
function candidates(m){
 return openStrings().slice().reverse().map((s,i)=>({s,i,f:m-s})).filter(x=>x.f>=0&&x.f<=15&&(!singleString||singleString===x.i+1)&&(!zone||x.f>=(zone-1)*4&&x.f<=zone*4+1))
}
function fingering(line){
 const route=[];let previous;
 for(let m of line){
  if(m==null){route.push(null);continue}
  let cost=x=>previous?Math.abs(previous.f-x.f)+.85*Math.abs(previous.i-x.i)+x.f*.05:x.f;
  let best=candidates(m).sort((a,b)=>cost(a)-cost(b))[0];route.push(best||null);if(best)previous=best
 }
 return route
}
function tabLine(s,route){
 return `<div class="tabWrap">${openStrings().slice().reverse().map((n,j)=>`<div class="tabRow"><b>${nm(n)}</b>${route.map((x,i)=>`<span data-step="${i}" style="flex:${s.d[i]}">${x?.i===j?x.f:'·'}</span>`).join('')}</div>`).join('')}</div>`
}
function deskView(){
 const bars=deskBars().map((_,i)=>'Compás '+(i+1)),a=deskSlice(),r=fingering(a.line),bad=r.some((x,i)=>!x&&a.line[i]!=null);
 return `<section class="panel stack"><div class="spread"><div><span class="tiny">Lectura · ${a.meter}</span><h2>${escapeHTML(desk.name)}</h2></div>${tempoButton()}</div>
 <details class="noPrint"><summary>Generar otro ejercicio</summary><div class="actions">
 ${sigPicker("desk.f=+this.value-7;generateDesk()",desk.f)}${sel(meters,meters.indexOf(desk.meter),'desk.meter=meters[+this.value];generateDesk()','Compás')}
 ${sel(['Por grados','Subdivisión y puntillo','Ligaduras','Primera y segunda casilla'],deskLevel,'deskLevel=+this.value;generateDesk()','Figura')}
 ${btn('Generar cuatro compases','generateDesk()','primary','repeat')}</div>
 <p>En 6/8 agrupa tres corcheas y otras tres. El tempo indica negras por minuto. En Dos finales toca el primer compás y la primera casilla, vuelve al inicio y pasa a la segunda casilla. La pantalla desarrolla esa repetición en cuatro compases.</p></details>
 <div class="actions"><label>Desde${sel(bars,deskFirst,'deskFirst=+this.value;deskLast=Math.max(deskLast,deskFirst);refresh()','Desde')}</label>
 <label>Hasta${sel(bars,deskLast,'deskLast=+this.value;deskFirst=Math.min(deskFirst,deskLast);refresh()','Hasta')}</label>
 ${sel(['Todas las cuerdas',...openStrings().slice().reverse().map((s,i)=>(i+1)+' · '+nm(s))],singleString,'singleString=+this.value;refresh()','Cuerda')}
 ${sel(['Zona libre','Trastes 0–5','Trastes 4–9','Trastes 8–13'],zone,'zone=+this.value;refresh()','Zona')}</div>
 <div class="actions">${chip('Nombres',showDesk,'showDesk=!showDesk;refresh()')}${chip('TAB',tabOn,'tabOn=!tabOn;refresh()')}${chip('Bucle',deskLoop,'deskLoop=!deskLoop;refresh()')}${btn('Sin ayudas','showDesk=false;tabOn=false;refresh()','light')}</div>
 ${score(a.line,a.d,showDesk,showDesk,{...a,pos:r.map(x=>x?nm(x.s)+' · '+x.f:'–'),touch:true})}
 ${tabOn?tabLine(a,r):''}
 ${bad?'<small class="warn">Hay notas fuera de la posición elegida. Amplía la zona o genera otra lectura.</small>':''}
 <div class="actions">${transport('Interpretar','playDesk()')}${btn('Tocar con el bajo','deskStage()','light','stage')}${btn('Imprimir / PDF','window.print()','light')}<b id="countIn"></b></div>
 <details class="noPrint"><summary>Importar MIDI o MusicXML</summary>
 <p>Selecciona un ejercicio monofónico propio. Admite .mid de una línea y .xml o .musicxml sin comprimir, con una parte y un compás constante. Usa alturas reales para MIDI. En MusicXML puedes bajar la octava escrita para bajo eléctrico. Se leen notas y silencios sencillos hasta corcheas, sin tresillos ni acordes simultáneos.</p>
 <label><input type="checkbox" id="octXml" checked> MusicXML escrito una octava por encima</label>
 <input type="file" accept=".xml,.musicxml,.mid,.midi" onchange="loadDesk(this)"><p id="importMsg" role="status"></p></details></section>`
}
function playDesk(){
 let s=deskSlice();linePlay(s.line,s.d,{loop:deskLoop,beats:s.meter==='4/4'?4:3,ties:s.ties,step(i){trackPaper(i);let el=$('.tabRow [data-step="'+i+'"]');if(el?.parentElement?.parentElement)el.parentElement.parentElement.scrollLeft=el.offsetLeft-150},count:true,click:true})
}
function demand(v){if(!v)throw Error('Formato no compatible')}
function normalizeEvents(events,meter,f=0){
 demand(meters.includes(meter)&&events.length>0&&events.length<=256&&Number.isInteger(f)&&Math.abs(f)<=7);
 let line=[],d=[],unit=meter==='4/4'?4:3,t=0;
 function add(m,v){demand([.5,1,1.5,2,3,4].includes(v)&&v+t%unit<=unit);line.push(m);d.push(v);t+=v}
 for(let x of events){
  let at=Math.round(x.at*2)/2,len=Math.max(.5,Math.round(x.len*2)/2);
  demand(Number.isFinite(x.at)&&Math.abs(x.at-at)<.125&&at>=t&&at<256&&Number.isInteger(x.m)&&x.m>=23&&x.m<=62&&x.len>0);
  while(t<at)add(null,at-t>=1&&t%unit<unit-.5?1:.5);
  add(x.m,len)
 }
 demand(t<=256);return {line,d,meter,f}
}
function parseXML(xml,down){
 demand(!/<!ENTITY/i.test(xml));let doc=new DOMParser().parseFromString(xml,'application/xml');
 demand(doc.documentElement.localName==='score-partwise'&&doc.querySelectorAll('part').length===1&&!doc.querySelector('parsererror, backup, forward, chord, grace, time-modification, tie, repeat'));
 let num=(n,q,d)=>Number(n.querySelector(q)?.textContent??d),division=1,meter='',f=null,t=0,events=[];
 for(let bar of doc.querySelectorAll('measure')){
  division=num(bar,'divisions',division);demand(division>0);
  if(bar.querySelector('beats')){let v=num(bar,'beats')+'/'+num(bar,'beat-type');demand(!meter||v===meter);meter=v}
  if(bar.querySelector('fifths')){let x=num(bar,'fifths');demand(f===null||f===x);f=x}
  for(let n of bar.querySelectorAll('note')){
   let len=num(n,'duration')/division;demand(len>0&&Number.isInteger(len*2));
   if(!n.querySelector('rest')){
    let j=abc.indexOf(n.querySelector('step')?.textContent);demand(j>=0);
    events.push({at:t,len,m:12*(num(n,'octave')+(down?0:1))+base[j]+num(n,'alter',0)})
   }t+=len
  }
 }
 return normalizeEvents(events,meter||'4/4',f||0)
}
function parseMidi(bytes){
 let view=new DataView(bytes),i=0,b=()=>view.getUint8(i++),u16=()=>b()*256+b(),u32=()=>u16()*65536+u16();
 function vlq(){let n=0;for(let j=0;j<4;j++){let x=b();n=n*128+(x&127);if(x<128)return n}throw Error()}
 demand(u32()===0x4d546864&&u32()===6&&u16()<=1);let tracks=u16(),ppq=u16(),events=[],meter='',f=null;
 demand(ppq&&ppq<32768&&tracks<=64);
 for(let tr=0;tr<tracks;tr++){
  demand(u32()===0x4d54726b);let len=u32(),end=i+len,t=0,status=0,active=null;demand(end<=view.byteLength);
  while(i<end){
   t+=vlq();let x=b();if(x<128){demand(status);i--;x=status}
   if(x===255){let type=b(),size=vlq();if(type===88){let v=view.getUint8(i)+'/'+(2**view.getUint8(i+1));demand(!meter||meter===v);meter=v}
    if(type===89){let n=view.getInt8(i);demand(f===null||f===n);f=n}i+=size;continue}
   if(x===240||x===247){let skip=vlq();i+=skip;continue}
   demand(x<240);status=x;let a=b(),cmd=x>>4;if(cmd===12||cmd===13)continue;let y=b();
   if(cmd===9&&y){demand(!active);active={at:t/ppq,m:a}}
   if((cmd===8||cmd===9&&!y)&&active){demand(active.m===a);events.push({...active,len:t/ppq-active.at});active=null}
  }demand(!active&&i===end)
 }
 return normalizeEvents(events.sort((a,b)=>a.at-b.at),meter||'4/4',f||0)
}
async function loadDesk(el){
 let f=el.files[0];if(!f)return;
 try{
  demand(f.size<=1500000);let out=/\.midi?$/i.test(f.name)?parseMidi(await f.arrayBuffer()):parseXML(await f.text(),$('#octXml').checked);
  if(page==='desk')setDesk(f.name,out.line,out.d,out.meter,out.f)
 }catch{if($('#importMsg'))$('#importMsg').textContent='No pude leer esa línea. Usa una parte monofónica, sin ligaduras ni repeticiones escritas, de hasta 256 pulsos. Se conserva la partitura actual.'}
 finally{el.value=''}
}
