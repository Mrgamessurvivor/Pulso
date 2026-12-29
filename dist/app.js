'use strict';
const $=s=>document.querySelector(s),mount=$('#view'),box=$('#dialog');
const paths={
 signs:'M7 2 4 22 M17 2 14 22 M2 10 22 6 M2 18 22 14',school:'M2 8 12 3 22 8 12 13Z M6 11v6l6 4 6-4v-6 M22 8v8',stage:'M2 12h4l3-9 5 18 3-9h5',desk:'M3 4h18M3 8h18M3 12h18M3 16h18M3 20h18M14 14V2M14 14a3 2 0 1 1-6 0 3 2 0 1 1 6 0',
 rhythm:'M3 13h3l3-9 5 16 3-10 2 3h2',combo:'M3 9v6m4-9v12m5-15v18m5-14v10m4-8v6',help:'M5 4h14v16H5zM9 9h6m-6 4h4',
 tuner:'M4 18a9 9 0 1 1 16 0M12 14l4-6M6 12h1m10 0h1M12 6v1M9 18h6',home:'M3 10L12 3l9 7v10a1 1 0 0 1-1 1h-5v-7H9v7H4a1 1 0 0 1-1-1Z',
 route:'M8 5a2.5 2.5 0 1 1-5 0 2.5 2.5 0 1 1 5 0M8 5h9a4 4 0 1 1 0 8H7a3 3 0 1 0 0 6h9M21 19a2.5 2.5 0 1 1-5 0 2.5 2.5 0 1 1 5 0',
 quiz:'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M9.3 9a2.8 2.8 0 1 1 4.3 2.4c-1.6 1-1.6 1.4-1.6 2.5M12 17h.01',
 progress:'M4 20v-7m5 7V8m6 12V4m5 16V10',
 neck:'M3 5h18v14H3zM8 5v14m7-14v14M3 10h18M3 14h18',
 score:'M9 17V5l12-2v12M9 9l12-2M9 17a3.5 3 0 1 1-7 0 3.5 3 0 1 1 7 0m12-2a3.5 3 0 1 1-7 0 3.5 3 0 1 1 7 0',
 ear:'M6 10a6.7 6.7 0 1 1 11 5c-3 2-2 6.5-6 6.5a4 4 0 0 1-4-3.5m2-8a3.5 3.5 0 0 1 7 0m-7 0c0 2 3 1 3 4a2 2 0 0 1-2 2',
 harmony:'M9 5v9m6-9v9M3 4h18v16H3zM8 4v6h2V4m4 0v6h2V4M9 14v6m6-6v6',
 fx:'M5 3v6m0 4v8M12 3v11m0 4v3M19 3v3m0 4v11M2 9h6v4H2zM9 14h6v4H9zM16 6h6v4h-6z',
 gear:'M9.5 3l.6-1h3.8l.6 2 2.3 1.4 2-.4 2 3.5-1.4 1.6v3.8l1.4 1.6-2 3.5-2-.4-2.3 1.4-.6 2h-3.8l-.6-2-2.3-1.4-2 .4-2-3.5 1.4-1.6v-3.8L3.2 8.5l2-3.5 2 .4L9.5 4zM15.5 12a3.5 3.5 0 1 1-7 0 3.5 3.5 0 1 1 7 0',
 volume:'M3 9h4l5-4v14l-5-4H3zM16 9q3 3 0 6M19 6q6 6 0 12',
 mute:'M3 9h4l5-4v14l-5-4H3zM16 9l6 6m0-6-6 6',
 metro:'M4 20L9 4h5l6 16zM7 15h10m-6 3 9-15m-4 3 3 2',
 clock:'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 7v5l3 2',menu:'M3 6h18M3 12h18M3 18h18',close:'M6 6l12 12M18 6 6 18',
 play:'M6 4q0-1 1-.5l13 8q.8.5 0 1l-13 8q-1 .5-1-.5z',stop:'M5 5h14v14H5z',check:'M4 12l5 5L20 6',
 repeat:'M4 10V7a2 2 0 0 1 2-2h12l-2-2m2 2-2 2M20 14v3a2 2 0 0 1-2 2H6l2 2m-2-2 2-2',
 book:'M12 6Q7 3 2 5v14q5-2 10 1 5-3 10-1V5q-5-2-10 1v14',star:'M12 2l2.6 7.4L22 12l-7.4 2.6L12 22l-2.6-7.4L2 12l7.4-2.6z',
 headphones:'M3 15v-3a9 9 0 0 1 18 0v3M3 14h4v7H5a2 2 0 0 1-2-2zm18 0h-4v7h2a2 2 0 0 0 2-2z'
};
function ico(name,size=20){return `<svg aria-hidden="true" width="${size}" height="${size}" viewBox="0 0 24 24" fill="${['stop','play'].includes(name)?'currentColor':'none'}" stroke="currentColor" stroke-linejoin="round" stroke-linecap="round" stroke-width="1.8"><path d="${paths[name]}"/></svg>`}
const labels={signs:'Armaduras y escalas',school:'Academia',stage:'Toca y escucha',desk:'Atril',home:'Inicio',rhythm:'Ritmo',combo:'Banda de jazz',help:'Guía y fuentes',route:'Mi ruta',quiz:'Quizzes',progress:'Progreso',neck:'Diapasón',score:'Partituras',harmony:'Armonía',ear:'Oído musical',fx:'Pedalera',tuner:'Afinador',lesson:'Lección',metro:'Metrónomo'};
const btn=(s,act,c='',ic='',attr='')=>`<button class="btn ${c}" onclick="${act}" ${attr}>${ic?ico(ic,17):''}${s}</button>`;
const iconBtn=(name,title,act,c='')=>`<button class="ico ${c}" aria-label="${title}" title="${title}" onclick="${act}">${ico(name)}</button>`;
const link=(s,act)=>`<button class="link" onclick="${act}">${s}</button>`;
const sel=(a,v,act,title)=>`<select aria-label="${title}" onchange="${act}">${a.map((t,i)=>`<option value="${i}" ${v==i?'selected':''}>${t}</option>`).join('')}</select>`;
const chip=(s,state,act)=>`<button class="chip ${state?'on':''}" aria-pressed="${!!state}" onclick="${act}">${s}</button>`;
const pad=n=>String(n).padStart(2,'0'),dateKey=(d=new Date())=>[d.getFullYear(),pad(d.getMonth()+1),pad(d.getDate())].join('-');
const escapeHTML=x=>String(x).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;');
const blank=()=>({strings:6,letters:false,volume:58,bpm:60,accent:'one',fx:[{on:false,v:45},{on:false,v:35},{on:false,v:25}],done:[],current:0,tones:{},study:{},taps:[],daily:{},seen:[],seconds:{},mistakes:[],stats:{},journal:[],goal:15,lab:newLab()});
function newLab(){return {runs:[],steps:{},music:[],cal:0,attempts:[],last:0,ears:[],plan:[],review:[],favorites:[]}}
const storage='pulso.escuela.v3';
let P=blank(),local=true;try{Object.assign(P,JSON.parse(localStorage.getItem(storage)||localStorage.getItem('pulso.escuela.v1')||'{}'))}catch{local=false}
let page='home',lid=P.current,toastID,nowQuiz=null,contextLesson=null;
function save(){
 try{localStorage.setItem(storage,JSON.stringify(P));local=true;return true}
 catch{local=false;notify('No hay almacenamiento disponible. Exporta tu progreso antes de cerrar.');return false}
}
function notify(s){$('#toast').textContent=s;clearTimeout(toastID);toastID=setTimeout(()=>$('#toast').textContent='',3300)}
const percent=()=>Math.round(P.done.length/24*100),track=n=>`<div class="track"><div style="width:${Math.min(100,n)}%"></div></div>`;
const nextLesson=()=>P.done.includes(P.current)?course.findIndex((_,i)=>!P.done.includes(i)):P.current;
const dayTime=key=>Math.floor((P.seconds[key]||0)/60);
let lastCheck=Date.now();function timer(){
 let now=Date.now(),dt=Math.min(6,(now-lastCheck)/1000);lastCheck=now;
 if(document.hidden||page==='home'||page==='progress'||page==='route'||now-sessionMark>180000&&!metID&&!playing&&!drone&&!micStream)return;
 let day=dateKey();P.seconds[day]=(P.seconds[day]||0)+dt;save()
}
setInterval(timer,5000);window.addEventListener('pagehide',()=>{timer();silence()});
document.addEventListener('pointerdown',()=>sessionMark=Date.now());
document.addEventListener('keydown',e=>{sessionMark=Date.now();if(e.key==='Escape'){abortLab();silence();menu(false);syncPedal()}if(!box.open&&!document.body.classList.contains("menu")&&nowQuiz&&/^[1-4]$/.test(e.key)&&!e.repeat)$('#opt'+(Number(e.key)-1))?.click()});
function menu(show){if(show){stopMic();if(flash&&!flash.result){flash.invalid=true;endLine();render()}}document.body.classList.toggle('menu',show)}
function drawHeader(){
 const nav=l=>`<nav>${l.map(k=>`<button class="navbtn ${(page==='lesson'?'route':page)===k?'active':''}" onclick="go('${k}')">${ico(k,21)}${labels[k]}</button>`).join('')}</nav>`;
 $('#rail').innerHTML=`<div class="rail-logo spread"><button class="brand" onclick="go('home')"><svg viewBox="0 0 512 512" aria-hidden="true"><rect x="8" y="8" width="496" height="496" rx="112" fill="#16120e" stroke="#3a3128" stroke-width="9"/><g fill="#ece2cf"><rect x="92" y="250" width="40" height="90" rx="20"/><rect x="164" y="189" width="40" height="212" rx="20"/><rect x="236" y="150" width="40" height="290" rx="20"/><rect x="308" y="219" width="40" height="152" rx="20"/><rect x="380" y="250" width="40" height="90" rx="20"/></g><circle cx="256" cy="106" r="27" fill="#dfb155"/></svg>Pulso</button>${iconBtn('close','Cerrar menú','menu(false)','mobile')}</div>
 <div class="group">Estudio</div>${nav(['home','signs','school','stage','route','quiz','progress'])}<div class="group b">Herramientas</div>${nav(['neck','score','desk','rhythm','harmony','combo','ear','fx','tuner'])}
 <div class="spacer"></div><button class="navbtn guideLink" onclick="go('help')">${ico('help',17)}Guía y fuentes</button><button class="user" onclick="settings()"><span class="avatar">EP</span><span class="grow">Enmanuel<small>Bajo de ${P.strings} cuerdas</small></span>${ico('gear',18)}</button>`;
 let day=new Date().toLocaleDateString('es-ES',{weekday:'long',day:'numeric',month:'long'});
 $('#bar').innerHTML=`${iconBtn('menu','Abrir menú','menu(true)','mobile')}<div class="grow"><h1>${page==='home'?'Hola, Enmanuel<span class="green">.</span>':labels[page]}</h1>${page==='home'?`<small class="date">${day[0].toUpperCase()+day.slice(1)}</small>`:''}</div>
 <button class="tool" id="metroBtn" onclick="metronome()" title="Metrónomo" aria-label="Metrónomo, ${P.bpm} BPM">${ico('metro')}<span><span id="bpm">${P.bpm}</span><span class="bpm"> BPM</span></span></button>
 ${iconBtn(P.volume?'volume':'mute','Volumen','volumeBox()','volumeBtn')}${iconBtn('gear','Ajustes','settings()','headsettings')}`
}
function modal(title,html){
 if(flash&&!flash.result){flash.invalid=true;endLine();render()}
 menu(false);box.innerHTML=`<div class="stack"><div class="spread"><h2>${title}</h2>${iconBtn('close','Cerrar','box.close()')}</div>${html}</div>`;box.showModal()
}
box.addEventListener('click',e=>{if(e.target===box){let r=box.getBoundingClientRect();if(e.clientX<r.left||e.clientX>r.right||e.clientY<r.top||e.clientY>r.bottom)box.close()}});
function settings(){
 stopMic();
 modal('Tu estudio',`<label>Instrumento · de grave a agudo${sel(['4 cuerdas · E A D G','5 cuerdas · B E A D G','6 cuerdas · B E A D G C'],P.strings-4,'','Bajo')}</label>
 <label>Notas en las herramientas${sel(['Do Re Mi','C D E'],+P.letters,'','Notación')}</label>
 <label>Meta diaria${sel([5,10,15,20,30,45,60,90].map(x=>x+' minutos'),[5,10,15,20,30,45,60,90].indexOf(P.goal),'','Meta')}</label>
 <p class="meta">Las lecciones explican las dos formas de nombrar las notas. Los símbolos de acordes usan letras.</p>${btn('Guardar ajustes','applySettings()','primary')}`)
}
function applySettings(){
 let [s,l,g]=[...box.querySelectorAll('select')].map(el=>+el.value);
 singleString=0;P.strings=4+s;P.letters=!!l;P.goal=[5,10,15,20,30,45,60,90][g];let ok=save();box.close();drawHeader();if(!nowQuiz){stopMic();endLine();render()}if(ok)notify('Ajustes guardados')
}
function volumeBox(){
 modal('Volumen',`<div class="spread"><span>Sonido del estudio</span><b id="vol">${P.volume}%</b></div><input aria-label="Volumen" type="range" value="${P.volume}" oninput="P.volume=+this.value;$('#vol').textContent=this.value+'%';fxUpdate();save();drawHeader()">${btn('Probar sonido','playOne(36)','primary','volume')}`)
}
function metronome(){
 stopMic();taps=[];if(page==="rhythm")endLine();
 modal('Metrónomo',`<div class="spread"><button class="ico" onclick="setBpm(P.bpm-1)" aria-label="Bajar tempo">−</button><b class="num" id="metNum">${P.bpm} BPM</b><button class="ico" onclick="setBpm(P.bpm+1)" aria-label="Subir tempo">+</button></div><input aria-label="Pulsos por minuto" id="speed" type="range" min="35" max="220" value="${P.bpm}" oninput="setBpm(this.value)">
 <div class="meter"><i></i><i></i><i></i><i></i></div><label>Acento en 4/4${sel(['Primer tiempo','Tiempos 2 y 4','Sin acento'],['one','even','off'].indexOf(P.accent),"P.accent=['one','even','off'][this.value];save()",'Acento')}</label>
 ${btn(metID?'Detener metrónomo':'Iniciar metrónomo','metroToggle()','primary','','id="toggleMetro"')}
 <div class="actions">${btn("Marcar el pulso","tapTempo()","light")}${btn("60 BPM","setBpm(60)","light")}${btn("90 BPM","setBpm(90)","light")}</div><small>La banda sigue el nuevo tempo. Los demás ejercicios lo usan al volver a empezar. Esc detiene el sonido.</small>`)
}
let taps=[];
function tapTempo(){let now=performance.now();if(taps.length&&now-taps.at(-1)>1800)taps=[];taps.push(now);taps=taps.slice(-6);if(taps.length>1)setBpm(60000*(taps.length-1)/(now-taps[0]));else $('#metNum').textContent='Otra vez'}
function setBpm(v){P.bpm=Math.max(35,Math.min(220,Math.round(v)));if($('#metNum'))$('#metNum').textContent=P.bpm+' BPM';if($('#bpm'))$('#bpm').textContent=P.bpm;if($('#speed'))$('#speed').value=P.bpm;document.querySelectorAll('[data-tempo]').forEach(el=>el.textContent=P.bpm+' BPM');save()}
function go(p,i,fromLesson=false){
 timer();leaveLab(p);silence();if(p!=='tuner'||fromLesson)readMic=null;if(p!=='score')resetDrill();menu(false);if(box.open)box.close();page=p;nowQuiz=null;sessionMark=Date.now();
 if(!fromLesson)contextLesson=null;
 if(p==='tuner'&&fromLesson)contextLesson=lid;if(p==='lesson'){lid=i??P.current;P.current=lid;if(!P.seen.includes(lid))P.seen.push(lid);save()}
 drawHeader();render();window.scrollTo(0,0)
}
function render(){
 let content=({signs:signView,school:schoolView,stage:stageView,desk:deskView,home,route,help:helpView,combo:comboView,rhythm:rhythmView,lesson:lessonView,quiz:quizzes,neck:neckView,score:scoreView,harmony:harmonyView,ear:earView,fx:fxView,tuner:tunerView,progress})[page]();
 mount.innerHTML=(contextLesson!=null?`<div class="lead">${link('Volver a la lección · '+course[contextLesson].name,'go(\'lesson\','+contextLesson+')')}</div>`:'')+content;
 if(page==='score'&&drill)trackPaper(drillStep);
 labMounted()
}
function art(n){
 let spark=(x,y,r)=>`<path d="M${x} ${y-r}q0 ${r} ${r} ${r}q-${r} 0 -${r} ${r}q0-${r} -${r}-${r}q${r} 0 ${r}-${r}Z"/>`;
 const rep=(num,fn)=>Array.from({length:num},(_,i)=>fn(i)).join('');
 let shape=[
 `<g transform="rotate(-16 90 74)">${rep(5,i=>`<path d="M-4 ${59+10*i}Q42 ${30+10*i} 88 ${60+10*i}T193 ${57+10*i}" fill="none" stroke="currentColor" stroke-width="1.35"/>`)}<path d="M50 86V24l69-6v70h-6V36l-57 4v46z"/><ellipse cx="39" cy="86" rx="17" ry="12" transform="rotate(-14 39 86)"/><ellipse cx="102" cy="89" rx="17" ry="12" transform="rotate(-14 102 89)"/></g>${spark(32,34,10)}${spark(130,97,8)}`,
 `<g transform="rotate(-15 80 70)" fill="none" stroke="currentColor">${rep(8,i=>`<ellipse cx="92" cy="73" rx="${35+i*5}" ry="${24+i*5}" stroke-width=".8" opacity="${.55-i*.05}"/>`)}${rep(22,i=>{let h=[7,16,29,19,8,19,52,70,42,16,40,89,72,31,16,30,52,37,18,11,18,7][i];return `<path d="M${17+i*7} ${73-h/2}v${h}" stroke-width="4" stroke-linecap="round"/>`})}</g>${spark(37,24,9)}${spark(135,100,7)}`,
 `<g transform="rotate(14 90 55)">${rep(7,i=>`<rect x="${28+i*3}" y="${25-i*3}" width="85" height="110" rx="13" fill="#222126" stroke="currentColor" stroke-width="1.8"/>`)}<rect x="46" y="7" width="85" height="110" rx="12"/><path d="M73 45c0-20 33-21 33-2 0 13-17 12-17 24" fill="none" stroke="#242125" stroke-width="10" stroke-linecap="round"/><circle cx="89" cy="84" r="6" fill="#242125"/></g>${spark(29,29,10)}${spark(147,86,11)}`
 ][n];
 return `<svg aria-hidden="true" class="art" viewBox="0 0 162 130" fill="currentColor">${shape}</svg>`
}
function days(){
 let date=new Date(),dow=(date.getDay()+6)%7;date.setDate(date.getDate()-dow);
 let all=0,html=['L','M','X','J','V','S','D'].map((c,i)=>{let m=dayTime(dateKey(date));all+=m;date.setDate(date.getDate()+1);return `<div class="day ${i===dow?'today':''} ${m>=P.goal?'done':''}" title="${m} minutos">${c}<span>${m>=P.goal?ico('check',17):m||''}</span></div>`}).join('');
 return `<div class="spread"><h3>Esta semana</h3><span class="meta">${ico('clock',16)} ${all} min</span></div><div class="days">${html}</div><small>Hoy llevas <b class="green">${dayTime(dateKey())} de ${P.goal} min</b></small>`
}
function home(){
 let i=nextLesson(),done=i<0;if(done)i=23;let l=course[i],idx=Math.floor(i/4);
 return `<section class="hero"><img src="pulso.png" alt="" class="heroart"><div class="herotext"><div class="row"><span class="tag">Nivel ${idx+1}</span><span class="meta">${done?'Teoría completada':'Lección '+(i+1)+' de 24'}</span></div><h2 class="display">${l.name}</h2><p>${l.sub}</p><div class="actions">${btn(done?'Repasar':P.seen.includes(i)?'Continuar lección':'Empezar lección',`go('lesson',${i})`,'dark','play')}<span class="meta">${ico('clock',17)}${l.min} min</span></div></div></section>
 ${launchPad()}${reviewStrip()}
 <div class="spread heading"><h2>Práctica rápida</h2>${link('Ver mi ruta',"go('route')")}</div>
 <div class="trio">${[['Leer notas','Clave de Fa','lav',"begin('read')"],['Entrenar oído',P.done.length<4?'Sube o baja':'Intervalos','sky',P.done.length<4?"begin('dir')":"begin('interval')"],['Quiz rápido','5 preguntas','ora',"begin('quick')"]].map(([s,t,c,a],j)=>`<button class="quick" style="--tone:var(--${c})" onclick="${a}">${art(j)}<span><span class="cardtitle">${s}</span><small>${t}</small></span><span class="symbol">${ico('play',16)}</span></button>`).join('')}</div>
 ${todayPanel(i)}<div class="stats"><section class="panel"><div class="spread"><h3>Mi ruta</h3>${link('Ver progreso',"go('progress')")}</div>
 <button class="row" onclick="go('route')"><span class="mini">${ico('book',22)}</span><span class="grow"><small>Nivel ${idx+1}</small><br><b>${blocks[idx]}</b></span><span class="green bold">${percent()}%</span></button>
 <div>${track(percent())}<small style="display:block;margin-top:9px">${P.done.length} de 24 quizzes de lección</small></div></section><section class="panel">${days()}</section></div>
 ${!local?'<p class="warn">El navegador no permite guardar. Exporta tu avance desde Progreso.</p>':''}`
}
function route(){
 return `<div class="panel stack lead"><div class="spread"><h2>Bajo y armonía jazz</h2><b class="green">${P.done.length} / 24</b></div>${track(percent())}<p>Ve a tu ritmo. Escucha el ejemplo, tócalo tres veces sin perder el pulso y contesta las dos preguntas. Puedes entrar en cualquier nivel.</p></div>
 <div class="grid">${blocks.map((s,i)=>`<section class="panel"><div class="tiny">Nivel ${i+1}</div><h2 style="margin:7px 0 9px">${s}</h2>${course.slice(i*4,i*4+4).map((l,j)=>{let id=i*4+j,d=P.done.includes(id);return `<button class="item ${d?'done':nextLesson()===id?'current':''}" onclick="go('lesson',${id})"><span class="mini">${d?ico('check'):pad(id+1)}</span><span class="grow"><b>${l.name}</b><small>${l.min} min · ${d?'Teoría superada':nextLesson()===id?'Tu siguiente paso':'Práctica y quiz'}</small></span>${ico('play',16)}</button>`}).join('')}</section>`).join('')}</div>`
}
function transport(text,action){
 return btn(text,action,'primary','play','data-start')+btn('Detener','endLine()','light hidden','stop','data-stop')
}
function lessonView(){
 let l=course[lid],line=lessonNotes(lid).line,music=lid>=4;
 return `<div class="stack"><div class="spread">${link('Mi ruta',"go('route')")}<small>Nivel ${Math.floor(lid/4)+1} · Lección ${lid+1} de 24</small></div>
 <section class="panel stack"><div class="tiny">${blocks[Math.floor(lid/4)]}</div><h1>${l.name}</h1><p class="intro">${l.info}</p>
 ${music?score(line,l.dur,true,true,{touch:true,sharp:lid===21,pos:lessonNotes(lid).positions}):`<div class="notes">${line.map((m,i)=>`<button class="note" data-step="${i}" onclick="endLine();playOne(${m})"><small>${lid?'Pulso '+(i+1):'Cuerda '+(line.length-i)}</small><strong>${keys[pc(m)]} · ${letters[pc(m)]}</strong><small>${lid?lessonNotes(lid).positions[i]:'Al aire'}</small></button>`).join('')}</div>`}
 <div class="actions">${transport('Escuchar ejemplo','demoLesson()')}${btn('Tocar en bucle','demoLesson(true)','light','repeat','data-start')}${tempoButton()}<span class="green" id="countIn"></span></div>
  <small>${music?'Pulsa una nota para oírla. Debajo verás cuerda/traste. El 0 indica cuerda al aire.':lid?'Debajo de cada nota verás cuerda y traste. Toca cada tarjeta para escuchar.':'Toca cada tarjeta para escuchar una cuerda. Las letras son otro nombre para la misma nota.'}</small>
 <div class="callout"><strong>Ahora tú</strong>${l.task}</div>
 <div class="actions">${btn(labels[l.tool],'openTool()','',l.tool)}${btn('Practicar con mi bajo','trainLesson()','light','tuner')}${lessonExtra()}</div>
 <details><summary>¿En qué me fijo?</summary><p>${checkpoints[lid]}</p></details><div>${btn('Medir con el bajo','lessonStage()','light','stage')}</div><div id="takes">${takesView()}</div>
 <div class="spread rule">${btn('Hacer el quiz','begin(\'lesson\',lid)','primary','quiz')}<small>${P.done.includes(lid)?'Teoría superada':'2 preguntas de teoría'}</small></div></section></div>`
}
function openTool(){
 let t=course[lid].tool;if(t==='metro'){metronome();return}
 contextLesson=lid;if(t==='neck'){key=lid===8?2:0;mode=0;filter='scale';nameOn=true}if(t==='score'){readId=({4:0,5:1,6:2,7:3,20:5})[lid]||0;readLine=null}
 if(t==='harmony'){compareOpen=false;key=lid===18?2:[11,21].includes(lid)?9:0;mode=lid===18?3:lid===11?1:lid===21?2:0;size=lid<14?3:4;selected=0}
 go(t,null,true)
}

function textEntry(el){return !!el?.closest?.('textarea,input:not([type=range]),[contenteditable=true]')}
for(const kind of ['selectstart','copy','dragstart'])document.addEventListener(kind,e=>{
 if(!textEntry(e.target)&&!(kind==='copy'&&(e.target===document||e.target===document.body)&&textEntry(document.activeElement)))e.preventDefault()
});
document.addEventListener('keydown',e=>{
 if((e.ctrlKey||e.metaKey)&&['a','c'].includes(e.key.toLowerCase())&&!textEntry(e.target))e.preventDefault()
});
