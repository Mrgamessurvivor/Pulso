'use strict';
(()=>{

 const root=document.documentElement,rail=$('#rail'),bar=$('#bar'),finder=$('#finder'),fly=$('#flyout');
 const mobile=matchMedia('(max-width: 980px)'),reduce=matchMedia('(prefers-reduced-motion: reduce)');
 const legacy={menu,go,render,schoolView,modal,begin};
 const n2=i=>String(i).padStart(2,'0'),esc=escapeHTML;
 const act=(key,fn)=>controls.set(key,fn);
 Object.assign(paths,{
  sun:'M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5',
  moon:'M21 14A9.5 9.5 0 0 1 10 3a9.4 9.4 0 1 0 11 11Z',
  search:'M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0Zm-2 5 6 6',
  arrow:'m9 6 6 6-6 6',back:'m15 6-6 6 6 6',
  more:'M5 12h.3M12 12h.3M19 12h.3',
  explore:'M3 3h7v7H3ZM14 3h7v7h-7ZM3 14h7v7H3ZM14 14h7v7h-7Z',
  saved:'M6 21V5a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v16l-6-4Z',
  print:'M6 8V3h12v5M6 17H3V8h18v9h-3M6 14h12v7H6ZM17 11h1',
  select:'m8 9 4-4 4 4M8 15l4 4 4-4',
  pick:'M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Zm2 9 3 3 7-7',
  piano:'M4 4h16v16H4ZM9 4v9m6-9v9M8 4v8h2V4m4 0v8h2V4M9 13v7m6-7v7'
 });
 const themeIcon=()=>root.dataset.theme==='dark'?'moon':'sun';
 const themeTitle=()=>root.dataset.theme==='dark'?'Activar modo claro':'Activar modo oscuro';
 function setTheme(mode){
  root.dataset.theme=mode;
  $('meta[name="theme-color"]').content=mode==='light'?'#fafafc':'#1e1e1e';
  const b=$('#theme-button');
  if(b){b.innerHTML=ico(themeIcon(),18);b.title=themeTitle();b.setAttribute('aria-label',b.title)}
 }
 let busy=false;
 async function switchTheme(){
  if(busy)return;
  const mode=root.dataset.theme==='dark'?'light':'dark',rect=$('#theme-button').getBoundingClientRect();
  const change=()=>{setTheme(mode);try{localStorage.setItem('pulso.theme',mode)}catch{}};
  if(!document.startViewTransition||reduce.matches||document.hidden)return change();
  busy=true;
  const x=rect.left+rect.width/2,y=rect.top+rect.height/2;
  const r=Math.ceil(Math.hypot(Math.max(x,innerWidth-x),Math.max(y,innerHeight-y))*1.1);
  try{
   const vt=document.startViewTransition(change);
   await vt.ready;
   root.animate({clipPath:[`circle(0px at ${x}px ${y}px)`,`circle(${r}px at ${x}px ${y}px)`]}, {duration:460,easing:'cubic-bezier(.22,1,.36,1)',pseudoElement:'::view-transition-new(root)'});
   await vt.finished;
  }catch{change()}finally{busy=false}
 }
 window.addEventListener('storage',e=>{if(e.key==='pulso.theme')setTheme(e.newValue==='dark'?'dark':'light')});
 act('theme',switchTheme);
 const isDrawer=()=>document.body.classList.contains('menu');
 function adapt(){
  const open=mobile.matches&&isDrawer();
  rail.inert=mobile.matches&&!open;
  $('main').inert=open;
  if(open){rail.setAttribute('role','dialog');rail.setAttribute('aria-modal','true')}
  else{rail.removeAttribute('role');rail.removeAttribute('aria-modal')}
  bar.querySelector('.mobile')?.setAttribute('aria-expanded',String(open));
 }
 menu=function(show){
  const was=isDrawer();
  legacy.menu(Boolean(show&&mobile.matches));
  adapt();
  if(show&&mobile.matches)rail.querySelector('.mobile')?.focus();
  else if(was)bar.querySelector('.mobile')?.focus({preventScroll:true});
 };
 mobile.addEventListener('change',()=>menu(false));
 drawHeader=function(){
  const current=page==='lesson'?'route':page==='school'&&schoolId<0?'school':page;
  const nav=(k,t=labels[k],action=`go('${k}')`,active=k===current)=>`<button class="navbtn ${active?'active':''}" ${active?'aria-current="page"':''} data-click="${action}">${ico(k,17)}${t}</button>`;
  rail.setAttribute('aria-label','Navegación');
  rail.innerHTML=`<div class="rail-logo spread"><button class="brand" data-click="go('home')" aria-label="Pulso, inicio"><img src="pulso.svg" width="32" height="32" alt="">Pulso</button>${iconBtn('close','Cerrar menú','menu(false)','mobile')}</div>
   <nav aria-label="Estudio"><div class="group">Estudio</div>${nav('home')}${nav('route')}${nav('school','Academia','academy')}${nav('saved','Mi práctica','saved',false)}
   <div class="group">Herramientas</div>${nav('stage')}${nav('score')}${nav('explore','Explorar','find',!['home','route','school','stage','score','progress','help'].includes(current))}</nav>
   <div class="spacer"></div><nav aria-label="Cuenta">${nav('progress')}${nav('help')}</nav>
   <button class="user" data-click="settings()" aria-label="Ajustes"><span class="avatar">${ico('gear',16)}</span><span class="grow">Ajustes<small>Bajo de ${P.strings} cuerdas</small></span></button>`;
  bar.innerHTML=`${iconBtn('menu','Abrir menú','menu(true)','mobile')}<h1 class="grow" tabindex="-1">${page==='lesson'?'Mi ruta':labels[page]}</h1>
  <button class="tool find-tool" aria-label="Buscar en Pulso" aria-keyshortcuts="Control+k Meta+k" title="Buscar en Pulso (Ctrl + K)" data-click="find">${ico('search',17)}<span>Buscar</span><kbd>Ctrl K</kbd></button>
  <button class="tool" id="metroBtn" data-click="metronome()" title="Metrónomo" aria-label="Metrónomo, ${P.bpm} BPM">${ico('metro',17)}<span><span id="bpm">${P.bpm}</span><span class="bpm"> BPM</span></span></button>
  ${iconBtn(P.volume?'volume':'mute','Volumen','volumeBox()','volumeBtn')}
  <button class="ico" id="theme-button" data-click="theme" title="${themeTitle()}" aria-label="${themeTitle()}">${ico(themeIcon(),18)}</button>`;
  document.title=`${labels[page]} · Pulso`;
  adapt();
 };
 home=function(){
  const i=nextLesson(),finished=i<0,index=finished?course.length-1:i,l=course[index];
  const cards=[['signs','Armaduras','Tonos y escalas',"go('signs')"],['score','Leer notas','Clave de Fa',"begin('read')"],['ear','Oído musical',P.done.length<4?'Sube o baja':'Intervalos',P.done.length<4?"begin('dir')":"begin('interval')"],['quiz','Quiz rápido','5 preguntas',"begin('quick')"]];
  return `<section class="cover"><div class="cover-art" aria-hidden="true"></div><div class="cover-copy">
  <div class="kicker">Mi ruta <i></i> ${finished?'Ruta completada':`Lección ${n2(index+1)} de ${course.length}`}</div>
  <h2>${l.name}</h2><p>${l.sub}</p>
  <div class="actions">${btn(finished?'Repasar':P.seen.includes(index)?'Continuar':'Empezar',`go('lesson',${index})`,'primary','play')}<span class="meta">${ico('clock',15)}${l.min} min</span></div>
  </div></section>
  <div class="spread section-title"><h2>Práctica rápida</h2>${link('Explorar todo','find')}</div>
  <div class="shortcuts">${cards.map(([ic,name,info,code])=>`<button data-click="${code}"><span class="shortcut-art">${ico(ic,21)}</span><span class="grow"><strong>${name}</strong><small>${info}</small></span>${ico('arrow',15)}</button>`).join('')}</div>
  <div class="spread section-title"><h2>Tu progreso</h2>${link('Ver progreso',"go('progress')")}</div>
  <div class="summary-grid">
   <button class="panel overview" data-click="go('route')"><span class="spread"><strong>${blocks[Math.floor(index/4)]}</strong><span class="green bold">${percent()}%</span></span><span class="thin-track"><span style="width:${percent()}%"></span></span><small>${P.done.length} de ${course.length} lecciones superadas</small></button>
   <section class="panel overview">${days()}</section>
  </div>${reviewStrip()}${!local?'<p class="warn">El navegador no permite guardar. Exporta tu avance desde Progreso.</p>':''}`;
 };
 lessonView=function(){
  const l=course[lid],notes=lessonNotes(lid);
  return `<div class="stack"><div class="spread"><button class="link" data-click="go('route')">${ico('back',15)}Todas las lecciones</button><small>Lección ${n2(lid+1)} de ${course.length}</small></div>
   <section class="panel stack lesson-panel"><div><div class="tiny">${blocks[Math.floor(lid/4)]}</div><h1>${l.name}</h1></div><p class="intro">${l.info}</p>
   ${score(notes.line,l.dur,true,true,{touch:true,sharp:lid===21,pos:notes.positions})}
   <div class="actions">${transport('Escuchar ejemplo','demoLesson()')}${btn('Practicar con mi bajo','trainLesson()','light','tuner')}${iconBtn('more','Opciones de práctica','lesson-more','dots')}<span class="green" id="countIn" aria-live="polite"></span></div>
   <small>Pulsa una nota para escucharla. Debajo verás la cuerda y el traste. El 0 indica cuerda al aire.</small>
   <div class="callout"><strong>Ahora tú</strong>${l.task}</div>
   <details><summary>¿En qué me fijo?</summary><p>${checkpoints[lid]}</p><div class="actions">${btn(labels[l.tool],'openTool()','',l.tool)}${lessonExtra()}</div></details>
   <div id="takes">${takesView()}</div>
   <div class="spread rule">${btn('Hacer el quiz',"begin('lesson',lid)",'light','quiz')}<small>${P.done.includes(lid)?'Teoría superada':'2 preguntas de teoría'}</small></div></section></div>`;
 };
 act('lesson-more',function(){popup(this,[['repeat','Tocar en bucle',()=>demoLesson(true)],['stage','Medir con el bajo',lessonStage],['metro','Metrónomo',metronome],[course[lid].tool,labels[course[lid].tool],openTool]])});


 const norm=s=>String(s).normalize('NFD').replace(/\p{M}/gu,'').toLowerCase().replace(/[^a-z0-9]+/g,' ').trim();
 const entry=(id,type,num,title,group,info,extra='')=>{
  const words=norm([title,group,info,extra,num].join(' '));
  return {id,type,num,title,group,info,words,compact:words.replaceAll(' ','')};
 };
 const topics=['route','school','stage','signs','score','quiz','neck','harmony','ear','desk','rhythm','metro','combo','fx','tuner','progress','help'];
 const hints={route:'24 lecciones',school:'240 prácticas',stage:'Tocar y grabar',signs:'Tonos y escalas',score:'Lectura en clave de Fa',quiz:'Repaso y memoria',neck:'Notas y posiciones',harmony:'Acordes e intervalos',ear:'Reconocimiento auditivo',desk:'Lectura y tablatura',rhythm:'Pulso y subdivisión',metro:'Tempo y clic',combo:'Acompañamiento',fx:'Sonido y efectos',tuner:'Afinación del bajo',progress:'Metas y actividad',help:'Guía de estudio'};
 const tools=topics.map(k=>entry(k,'tool','',labels[k],hints[k],''));
 const lessons=course.map((l,i)=>entry('l'+i,'lesson',i+1,l.name,blocks[Math.floor(i/4)],l.task,`Lección ${n2(i+1)} L-${n2(i+1)} ${l.sub} ${l.info}`));
 const practices=schoolList.map((l,i)=>entry('a'+i,'academy',i+1,l.title+' · '+l.name,l.group,l.task,`Academia A-${String(i+1).padStart(3,'0')} Práctica ${i+1} ${l.tip}`));
 const records=[...tools,...lessons,...practices],byId=new Map(records.map(r=>[r.id,r]));
 const storageKey='pulso.practica.v1';
 let saved=new Set();
 try{saved=new Set(JSON.parse(localStorage.getItem(storageKey)||'[]').filter(k=>byId.has(k)&&byId.get(k).type!=='tool'))}catch{}
 function saveGroup(ids,remove){
  const next=new Set(saved);
  for(const id of ids)remove?next.delete(id):next.add(id);
  try{localStorage.setItem(storageKey,JSON.stringify([...next]))}catch{notify('No se pudo guardar en el navegador.');return false}
  saved=next;
  notify(remove?'Se quitó de Mi práctica':'Guardado en Mi práctica');
  return true;
 }
 function filtered(items,value){
  const q=norm(value);
  if(!q)return items;
  const parts=q.split(' '),s=parts.join('');
  return items.filter(r=>parts.every(p=>r.words.includes(p))||r.compact.includes(s));
 }
 const queries={route:'',school:'',saved:'',all:''};
 function collection(type){
  return `<div class="collection" data-scope="${type}"><div class="querybar">
    <div class="searchfield">${ico('search',17)}<input type="search" aria-label="Filtrar resultados" placeholder="${({all:'Buscar herramientas, lecciones y prácticas',route:'Buscar entre las 24 lecciones',school:'Buscar por tema o número',saved:'Buscar en Mi práctica'})[type]}" value="${esc(queries[type])}" autocomplete="off" maxlength="120"><button class="clear" aria-label="Borrar búsqueda" hidden>${ico('close',14)}</button></div>
    ${type==='all'?'':`<button class="btn light multi" aria-label="Seleccionar ejercicios" aria-pressed="false">${ico('pick',16)}<span>Seleccionar</span></button>`}</div>
    <div class="countline"><span role="status"></span></div><div class="batch" hidden></div><div class="results"></div></div>`;
 }
 function startRow(r){
  dismiss();
  if(finder.open)finder.close();
  if(r.type==='lesson')go('lesson',r.num-1);
  else if(r.type==='academy')schoolChoose(r.num-1);
  else if(r.id==='school'){schoolId=-1;go('school')}
  else if(r.id==='metro')metronome();
  else go(r.id);
 }
 const pendingPrint=$('#paper-copy');
 function printRows(ids){
  const rows=ids.map(id=>byId.get(id)).filter(Boolean);
  if(!rows.length)return;
  pendingPrint.innerHTML=`<h1>Pulso · Mi práctica</h1>${rows.map(r=>`<article><small>${r.type==='lesson'?'Lección':'Práctica'} ${r.num} · ${esc(r.group)}</small><h2>${esc(r.title)}</h2><p>${esc(r.info)}</p></article>`).join('')}`;
  document.body.classList.add('print-list');
  window.print();
 }
 window.addEventListener('afterprint',()=>{pendingPrint.replaceChildren();document.body.classList.remove('print-list')});
 function initList(el){
  const type=el.dataset.scope,find=s=>el.querySelector(s),input=find('input'),clear=find('.clear'),multi=find('.multi'),batch=find('.batch'),out=find('.results');
  let selected=new Set(),limit=50,selecting=false,shown=[];
  function actions(){
   batch.hidden=!selecting;
   if(!selecting)return;
   const all=shown.length&&selected.size===shown.length;
   batch.innerHTML=`<button class="link" data-list="all" ${shown.length?'':'disabled'}>${all?'Deseleccionar':'Seleccionar todo'}</button>
    <small role="status">${selected.size} en selección</small>
    <button class="btn primary" data-list="save" ${selected.size?'':'disabled'}>${type==='saved'?'Quitar':'Guardar en Mi práctica'}</button>
    <button class="ico" aria-label="Imprimir selección" title="Imprimir selección" data-list="print" ${selected.size?'':'disabled'}>${ico('print',17)}</button>`;
  }
  function refreshList(){
   const source=type==='route'?lessons:type==='school'?practices:type==='saved'?[...saved].map(id=>byId.get(id)):input.value.trim()?records:tools;
   shown=filtered(source,input.value);
   clear.hidden=!input.value;
   find('.countline span').textContent=`${shown.length} ${shown.length===1?'resultado':'resultados'}${shown.length>limit?' · '+limit+' visibles':''}`;
   if(multi){
    multi.setAttribute('aria-pressed',String(selecting));multi.setAttribute('aria-label',selecting?'Terminar selección':'Seleccionar ejercicios');
    multi.querySelector('span').textContent=selecting?'Listo':'Seleccionar';
   }
   actions();
   out.innerHTML=shown.slice(0,limit).map(r=>{
    const tool=r.type==='tool',isLesson=r.type==='lesson',idx=r.num-1;
    const completed=isLesson?P.done.includes(idx):!tool&&studyStatus(idx).every(Boolean);
    const status=tool?'':completed?'Superada':isLesson?(P.seen.includes(idx)?'En curso':course[idx].min+' min'):studyStatus(idx).filter(Boolean).length+' / 5';
    const num=tool?ico(r.id,17):isLesson?n2(r.num):String(r.num).padStart(3,'0');
    const group=tool?r.group:(type==='route'||type==='school'?'':isLesson?'Lección · ':'Práctica · ')+r.group;
    return `<div class="record ${tool?'destination':''}" data-id="${r.id}">
     <button class="row-main" ${selecting?`role="checkbox" aria-checked="${selected.has(r.id)}"`:''}>
      <span class="row-no">${selecting?ico('check',13):num}</span>
      <span class="row-name">${esc(r.title)}</span><span class="row-sub">${esc(group)}</span>
      <span class="row-status ${completed?'passed':''}">${tool?ico('arrow',14):status}</span></button>
      ${tool||selecting?'':`<button class="ico dots" aria-haspopup="menu" title="Más opciones" aria-label="Opciones de ${esc(r.title)}">${ico('more',18)}</button>`}</div>`;
   }).join('')+(shown.length>limit?'<button class="link more-rows" data-list="more">Mostrar más</button>':'')+
   (!shown.length?`<div class="empty">${ico('search',22)}<strong>${type==='saved'&&!saved.size?'Aún no has guardado ejercicios':'Sin coincidencias'}</strong><p>${type==='saved'&&!saved.size?'En Mi ruta o Academia, abre el menú de una fila y elige «Guardar en Mi práctica».':'Prueba con otro título, tema o número.'}</p></div>`:'');
  }
  input.oninput=()=>{queries[type]=input.value;selected.clear();limit=50;refreshList();out.scrollTop=0};
  clear.onclick=()=>{input.value='';input.oninput();input.focus()};
  if(multi)multi.onclick=()=>{selecting=!selecting;selected.clear();refreshList()};
  el.addEventListener('click',e=>{
   const op=e.target.closest('[data-list]')?.dataset.list;
   if(op==='all'){
    selected=selected.size===shown.length?new Set():new Set(shown.map(r=>r.id));
    refreshList();find('[data-list="all"]')?.focus({preventScroll:true});
   }else if(op==='save'){
    if(saveGroup([...selected],type==='saved')){selected.clear();selecting=false;refreshList();multi.focus({preventScroll:true})}
   }else if(op==='print')printRows([...selected]);
   else if(op==='more'){const last=limit;limit+=50;refreshList();out.children[last]?.querySelector('button')?.focus()}
   const row=e.target.closest('.record');
   if(!row)return;
   const r=byId.get(row.dataset.id);
   if(selecting){
    selected.has(r.id)?selected.delete(r.id):selected.add(r.id);
    row.querySelector('button').setAttribute('aria-checked',String(selected.has(r.id)));
    actions();return;
   }
   const more=e.target.closest('.dots');
   if(!more){startRow(r);return}
   const exists=saved.has(r.id);
   popup(more,[['book','Abrir',()=>startRow(r)],
    ['saved',exists?'Quitar de Mi práctica':'Guardar en Mi práctica',()=>{
     if(saveGroup([r.id],exists)&&type==='saved'){refreshList();input.focus({preventScroll:true})}
    }],
    ...(r.type==='lesson'?[['quiz','Hacer el quiz',()=>{finder.close();begin('lesson',r.num-1)}]]:[]),
    ['print','Imprimir ejercicio',()=>printRows([r.id])]]);
  });
  input.onkeydown=e=>{
   if(e.key==='Enter'&&!e.isComposing){e.preventDefault();find('.row-main')?.click()}
   if(e.key==='ArrowDown'){e.preventDefault();find('.row-main')?.focus()}
  };
  refreshList();
 }
 route=()=>collection('route');
 schoolView=()=>schoolId<0?collection('school'):legacy.schoolView();
 function search(mode){
  if(box.open||finder.open)return;
  dismiss();menu(false);
  if(flash&&!flash.result){flash.invalid=true;endLine();render()}
  if(mode==='all')queries.all='';
  finder.innerHTML=`<div class="spread"><h2 id="finder-head">${mode==='all'?'Explorar Pulso':'Mi práctica'}</h2>${iconBtn('close','Cerrar','end-find')}</div>${collection(mode)}`;
  initList(finder.querySelector('.collection'));
  finder.showModal();finder.querySelector('input').focus();
 }
 act('find',()=>search('all'));act('saved',()=>search('saved'));
 act('end-find',()=>finder.close());act('academy',()=>{schoolId=-1;go('school')});
 finder.addEventListener('click',e=>{if(e.target===finder&&!inside(finder,e))finder.close()});
 function inside(el,e){let r=el.getBoundingClientRect();return e.clientX>=r.left&&e.clientX<=r.right&&e.clientY>=r.top&&e.clientY<=r.bottom}


 let anchor=null;
 function dismiss(focus=false){
  if(!anchor)return;
  const prev=anchor;anchor=null;prev.setAttribute('aria-expanded','false');
  fly.hidden=true;fly.replaceChildren();
  if(fly.parentNode!==document.body)document.body.append(fly);
  if(focus&&prev.isConnected)prev.focus({preventScroll:true});
 }
 function popup(button,items,index=-1){
  const same=button===anchor;
  dismiss();if(same||!items.length)return;
  const list=index>=0;
  anchor=button;button.setAttribute('aria-expanded','true');
  (button.closest('dialog')||document.body).append(fly);
  fly.hidden=false;
  fly.setAttribute('role',list?'listbox':'menu');
  fly.setAttribute('aria-label',button.getAttribute('aria-label')||'Opciones');
  fly.innerHTML=items.map(([ic,label],i)=>`<button role="${list?'option':'menuitem'}" ${list?`aria-selected="${i===index}"`:''} tabindex="-1">${ic?ico(ic,16):''}<span>${esc(label)}</span>${list&&i===index?ico('check',15):''}</button>`).join('');
  let r=button.getBoundingClientRect(),space=innerHeight-r.bottom;
  fly.style.minWidth=`${Math.min(innerWidth-24,list?r.width:174)}px`;
  fly.style.maxHeight=`${Math.min(330,Math.max(96,Math.max(space,r.top)-16))}px`;
  const w=fly.offsetWidth,h=fly.offsetHeight;
  fly.style.left=Math.max(8,Math.min(innerWidth-w-8,list?r.left:r.right-w))+'px';
  fly.style.top=Math.max(8,Math.min(innerHeight-h-8,space>=h+8?r.bottom+4:r.top-h-4))+'px';
  [...fly.children].forEach((b,i)=>b.onclick=e=>{e.stopPropagation();dismiss(true);items[i][2]()});
  const active=fly.children[Math.max(0,index)]||fly.firstChild;
  active.focus({preventScroll:true});fly.scrollTop=active.offsetTop-h/2;
 }
 for(const d of [box,finder])d.addEventListener('close',()=>{if(anchor&&d.contains(anchor))dismiss()});
 document.addEventListener('pointerdown',e=>{if(anchor&&!fly.contains(e.target)&&!anchor.contains(e.target))dismiss()},true);
 document.addEventListener('scroll',e=>{if(anchor&&e.target!==fly)dismiss()},true);
 window.addEventListener('resize',()=>dismiss());
 document.addEventListener('keydown',e=>{
  if(anchor){
   e.stopImmediatePropagation();
   if(e.key==='Escape'){e.preventDefault();dismiss(true);return}
   if(e.key==='Tab'){dismiss(true);return}
   const options=[...fly.children],i=options.indexOf(document.activeElement);
   const j=({ArrowDown:(i+1)%options.length,ArrowUp:(i+options.length-1)%options.length,Home:0,End:options.length-1})[e.key];
   if(j!==undefined){e.preventDefault();options[j].focus()}
   else if(e.key.length===1&&e.key!==' '){
    [...options.slice(i+1),...options.slice(0,i+1)].find(b=>norm(b.textContent).startsWith(norm(e.key)))?.focus()
   }
   return;
  }
  if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='k'){
   e.preventDefault();e.stopImmediatePropagation();search('all');return;
  }
  if(isDrawer()&&e.key==='Tab'){
   const items=[...rail.querySelectorAll('button:not(:disabled)')].filter(b=>b.getClientRects().length);
   if(e.shiftKey&&document.activeElement===items[0]){e.preventDefault();items.at(-1)?.focus()}
   else if(!e.shiftKey&&document.activeElement===items.at(-1)){e.preventDefault();items[0]?.focus()}
  }
  if(isDrawer()&&e.key==='Escape'){e.preventDefault();e.stopImmediatePropagation();menu(false);return}
  if(finder.open||box.open||isDrawer()||e.target.matches('input[type=search]')){
   if(e.key==='Escape'&&e.target.matches('input[type=search]')&&e.target.value){
    e.preventDefault();e.target.value='';e.target.oninput();
   }
   if(finder.open||box.open||isDrawer()||!['Enter','ArrowDown'].includes(e.key))e.stopPropagation();
   if(finder.open&&e.target.matches('input[type=search]')&&['Enter','ArrowDown'].includes(e.key))e.target.onkeydown(e);
  }
 },true);
 // Los selectores conservan los valores y eventos usados por los ejercicios.
 const replacements=new WeakMap();
 function enhanceSelect(sel){
  let b=replacements.get(sel);
  if(!b){
   b=document.createElement('button');b.className='pick';b.type='button';
   b.setAttribute('aria-haspopup','listbox');b.setAttribute('aria-expanded','false');
   sel.hidden=true;sel.after(b);replacements.set(sel,b);
   function choose(){
    const choices=[...sel.options].filter(opt=>!opt.disabled);
    popup(b,choices.map(opt=>['',opt.textContent,()=>{
     if(opt.selected)return;
     opt.selected=true;enhanceSelect(sel);
     sel.dispatchEvent(new Event('change',{bubbles:true}));
    }]),Math.max(0,choices.indexOf(sel.selectedOptions[0])));
   }
   b.onclick=e=>{e.preventDefault();choose()};
   b.onkeydown=e=>{if(['ArrowDown','ArrowUp'].includes(e.key)){e.preventDefault();choose()}};
   sel.addEventListener('change',()=>enhanceSelect(sel));
  }
  const title=sel.getAttribute('aria-label')||'Elegir',name=sel.selectedOptions[0]?.textContent||title;
  b.innerHTML=`<span>${esc(name)}</span>${ico('select',14)}`;
  b.setAttribute('aria-label',title+', '+name);b.title=name;b.disabled=sel.disabled;
 }
 const observe=new MutationObserver(records=>{
  for(const r of records){
   if(r.target.matches?.('select'))enhanceSelect(r.target);
   for(const node of r.addedNodes){
    if(node.nodeType!==1)continue;
    if(node.matches('select'))enhanceSelect(node);
    node.querySelectorAll('select').forEach(enhanceSelect);
   }
  }
 });
 for(const container of [box,mount])observe.observe(container,{subtree:true,childList:true,attributes:true,attributeFilter:['disabled']});
 modal=function(title,html){
  dismiss();legacy.modal(title,html);
  const head=box.querySelector('h2');
  if(head){head.id='dialog-head';box.setAttribute('aria-labelledby',head.id)}
 };
 function arrangeScore(){
  const panel=mount.querySelector('.panel');
  const start=panel?.querySelector('[data-click="readPlay()"]')?.parentElement;
  const modes=panel?.querySelector('[data-click="switchDrill()"]')?.parentElement;
  const hints=panel?.querySelector('.chip')?.parentElement;
  const generate=panel?.querySelector('[data-click="generateReading()"]');
  if(!start||!modes||!hints||!generate||drill)return;
  const extra=document.createElement('details');
  extra.className='read-options';
  extra.innerHTML='<summary>Opciones de lectura</summary><div class="stack"></div>';
  const content=extra.lastElementChild;
  const generator=generate.parentElement.nextElementSibling;
  if(generator&&generator!==hints)content.append(generator);
  content.append(hints,modes);
  const tools=document.createElement('div');tools.className='actions';
  for(const b of [...start.children])if(!b.hasAttribute('data-start')&&!b.hasAttribute('data-stop'))tools.append(b);
  content.append(tools);
  const instrument=modes.querySelector('[data-click="readInstrument()"]');
  if(instrument)start.append(instrument);
  panel.append(extra);
 }
 render=function(){
  dismiss();
  legacy.render();
  const listing=mount.querySelector('.collection');
  if(listing)initList(listing);
  if(page==='score')arrangeScore();
 };
 go=function(...args){
  if(finder.open)finder.close();
  legacy.go(...args);
  bar.querySelector('h1').focus({preventScroll:true});
  if(!reduce.matches)mount.animate([{opacity:0.5,transform:'translateY(3px)'},{opacity:1,transform:'none'}],{duration:180,easing:'ease-out'});
 };
 drawHeader();render();

})();