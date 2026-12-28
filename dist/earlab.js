'use strict';
let chordFocus=0,stretch=0,flip=0,jazzCase=0;
const extensionLabels=['Séptima','Novena','Oncena','Trecena'];
const casesJazz=[
 ['ii–V–I',[[2,3,7,10],[7,4,7,10],[0,4,7,11]],'El ii prepara el V. La tercera del V sube un semitono hasta la tónica.'],
 ['Dominante secundario',[[2,4,7,10],[7,4,7,10],[0,4,7,11]],'Eleva la tercera del ii. Ahora empuja al V como su propio dominante.'],
 ['Sustitución tritonal',[[2,3,7,10],[1,4,7,10],[0,4,7,11]],'Sustituye V7 por ♭II7. Sus notas guía comparten las mismas alturas y el bajo desciende por semitonos.'],
 ['Intercambio modal',[[5,4,7,11],[5,3,7,10],[0,4,7,11]],'Prueba IVmaj7 y después iv7 de la tonalidad menor paralela. Escucha la tercera que desciende.'],
 ['Rearmonización',[[0,4,7,11],[9,4,7,10],[2,3,7,10],[7,4,7,10],[0,4,7,11]],'Sustituye una tónica larga con I, VI7, ii, V e I. El VI7 introduce una nueva tensión antes del ii.']
];
function jazzData(){
 let s=keyInfo(sigF).pitches,notes=range(4+stretch).map(i=>s[(chordFocus+2*i)%7]);
 let r=48+notes[0].p,line=notes.map((t,i)=>r+[0,4,7,10,14,17,21][i]+pc(t.p-r-[0,4,7,10,14,17,21][i]+6)-6);
 let bass=nearPitch(notes[flip].p,36),progression=casesJazz[jazzCase][1].map(([u,h,g,b])=>{
 let m=pc(s[0].p+u),slot=({0:0,1:1,2:1,5:3,7:4,9:5})[u],letter=mod7(s[0].j+slot),name=pitchName(letter,pc(m-base[letter]+6)-6,true)+(h===3?'m7':b===11?'maj7':'7');
 return {name,line:[nearPitch(m,36),...([h,g,b].map(x=>nearPitch(m+x,60,52,69)))],guide:[h,b].map(x=>nearPitch(m+x,55,48,63))}
 });
 let prev=progression[0].guide[0];for(let p of progression){prev=p.lead=p.guide.sort((a,b)=>Math.abs(a-prev)-Math.abs(b-prev))[0]}
 return {line,notes,bass,progression}
}
function jazzView(){
 let x=jazzData(),a=keyInfo(sigF);
 return `<section class="panel stack"><div class="spread"><h2>Construye el acorde</h2>${sigPicker()}</div>
 <p>En ${a.maj} mayor toma una nota sí y otra no. Cuenta más allá de la octava para encontrar 9, 11 y 13.</p>
 <div class="actions">${sel(['I','ii','iii','IV','V','vi','viiø'],chordFocus,'chordFocus=+this.value;refresh()','Grado')}${sel(extensionLabels,stretch,'stretch=+this.value;refresh()','Extensión')}${sel(['Raíz en el bajo','Tercera en el bajo','Quinta en el bajo','Séptima en el bajo'],flip,'flip=+this.value;refresh()','Bajo')}</div>
 <div class="scaleGrid">${x.notes.map((n,i)=>`<button class="scaleCell ${i===flip?'colorNote':''}" data-step="${i}" onclick="playOne(${x.line[i]})"><small>${2*i+1}</small><b>${n.name}</b><small>+${x.line[i]-x.line[0]} st</small></button>`).join('')}</div>
 <div class="actions">${transport('Arpegio','linePlay(jazzData().line)')}${btn('Acorde con bajo','playStack()','light','volume')}</div>
 <p>El bajo violeta indica la inversión. Aquí apilamos todas las terceras para oír sus tensiones. Al acompañar, elige las que encajen con la melodía.</p></section>
 <section class="panel stack"><h2>Colores del jazz</h2><div class="actions">${casesJazz.map(([n],i)=>chip(n,jazzCase===i,'jazzCase='+i+';refresh()')).join('')}</div>
 <p>${casesJazz[jazzCase][2]}</p><div class="actions">${x.progression.map((t,i)=>`<button class="note" data-step="${i}" onclick="linePlay([jazzData().progression[${i}].line],[2])"><b>${t.name}</b><small>Guía · ${nm(t.lead)}</small></button>`).join('')}</div>
 <div class="actions">${transport('Escuchar cambios','jazzPlay(false)')}${btn('Solo voces guía','jazzPlay(true)','light','volume')}</div></section>`
}
function jazzPlay(guide){let p=jazzData().progression;linePlay(p.map(x=>guide?x.lead:x.line),p.map(()=>2))}
function playStack(){let x=jazzData();linePlay([[x.bass,...x.line]],[3])}
const allIntervals=['2ª menor','2ª mayor','3ª menor','3ª mayor','4ª justa','Tritono','5ª justa','6ª menor','6ª mayor','7ª menor','7ª mayor','Octava'];
let earMode=0,earTask=null,dictation=[],earCorrect=null;
const earNames=['12 intervalos','Inversiones','Tonalidad','Progresiones','Tensiones','Dictado de notas','Dictado de ritmo'];
function earGenerate(id){
 let r=36+pick(range(8)),n=Math.floor(Math.random()*4),a,line,pool,d=[],why='',targets=[];
 if(id===0){let i=pick(range(12));pool=allIntervals;a=i;line=[r,r+(i+1)*pick([1,-1])];why=(i+1)+' semitonos. Escucha primero la dirección.'}
 if(id===1){pool=['Fundamental','Primera','Segunda','Tercera'];a=n;let tones=[0,4,7,11].map(x=>r+x);line=[[...tones.slice(n),...tones.slice(0,n).map(x=>x+12)]];d=[3];why='En el bajo suena la '+['fundamental','tercera','quinta','séptima'][n]+' del maj7.'}
 if(id===2){a=pick(range(12));pool=keys;let x=chordData(a,'Mayor');line=[1,4,0].map(i=>x[i].m);d=[2,2,3];why='El último acorde es '+x[0].name+'.'}
 if(id===3){a=n;pool=forms.slice(0,4).map(t=>t[0]);line=bandData(pc(r),n,0).map(b=>b.voicing);d=line.map(()=>1.5);why='Sigue las raíces en '+keys[pc(r)]+'.'}
 if(id===4){pool=['maj7','maj9','maj7 con 11','maj7 con 13'];a=n;line=[(n?[0,4,7,11,[0,14,17,21][n]]:[0,4,7,11]).map(x=>x+r)];d=[3];why=n?'La nota añadida está a '+[0,14,17,21][n]+' semitonos.':'Solo suenan 1, 3, 5 y 7.'}
 if(id===5){pool=base.map(nm);targets=range(4).map(()=>pick(range(7)));line=targets.map(i=>36+base[i]);a=0}
 if(id===6){a=n;pool=['1 · 1 · 1 · 1','2 · 1 · 1','1 · ½ · ½ · 2','½ · ½ · 1 · 1 · 1'];d=[[1,1,1,1],[2,1,1],[1,.5,.5,2],[.5,.5,1,1,1]][a];line=d.map(()=>33);why='Cada número representa la duración en pulsos.'}
 return {id,a,pool,line,d,why,targets,options:id===5?range(7):shuffle([a,...shuffle(range(pool.length).filter(i=>i!==a)).slice(0,3)])}
}
function earPanel(){
 let e=earTask;
 return `<section class="panel stack"><span class="tiny">Laboratorio auditivo</span><h2>Primero escucha, después toca</h2>
 <div class="actions">${earNames.map((n,i)=>chip(n,earMode===i,'earMode='+i+';earTask=null;refresh()')).join('')}</div>
 <p>${['Mide la distancia sin importar si sube o baja.','Encuentra el sonido más grave del acorde maj7.','Parte de una referencia de Do y escucha dónde reposa la cadencia.','Identifica el recorrido de los acordes.','¿Qué se añade al acorde maj7?','Canta las cuatro notas de Do mayor y escribe su orden.','Cuenta la duración de cada ataque en cuatro tiempos.'][earMode]}</p>
 <div class="actions">${btn(e?'Nueva prueba':'Comenzar','askEar()','primary','play')}${e?btn('Repetir','earRepeat()','light','volume'):''}${earMode===2?btn('Referencia Do','playOne(36)','light'):''}</div>
 ${e?`<div class="actions">${e.options.map(i=>btn(e.pool[i],'selectEar('+i+')','light','',earCorrect!==null?'disabled':'')).join('')}</div>
 ${earMode===5?`<div class="spread"><b>${dictation.map(i=>e.pool[i]).join(' · ')||'—'}</b>${earCorrect===null?link('Deshacer','dictation.pop();refresh()'):''}</div>`:''}
 ${earCorrect===null?'':`<div class="callout"><b class="${earCorrect?'green':'warn'}">${earCorrect?'Correcto':'Solución'} · ${earMode===5?e.targets.map(i=>e.pool[i]).join(' · '):e.pool[e.a]}</b>${e.why}</div>`}
 ${earMode===5?btn('Responder con mi bajo','echoStage()','light','stage'):''}`:''}</section>`
}
function askEar(){earTask=earGenerate(earMode);dictation=[];earCorrect=null;refresh();earRepeat()}
function earRepeat(){let e=earTask;linePlay(e.line,e.d,{bpm:80,clean:true,noMark:true})}
function selectEar(i){
 if(earCorrect!==null)return;let e=earTask;
 if(e.id===5){dictation.push(i);if(dictation.length<4){render();return}earCorrect=dictation.join()===e.targets.join()}
 else earCorrect=i===e.a;
 P.lab.ears.unshift({id:e.id,ok:earCorrect,day:dateKey()});P.lab.ears=P.lab.ears.slice(0,500);save();refresh()
}
function echoStage(){setStage({line:earTask.line,name:'Eco · dictado',from:'ear'});stageBlind=true;render()}
