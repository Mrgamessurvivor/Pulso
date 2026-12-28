'use strict';
function validLab(l){
 let int=(x,b=0,e=1e6)=>Number.isInteger(x)&&x>=b&&x<=e,day=x=>/^\d{4}-\d\d-\d\d$/.test(x),arr=(a,n,f)=>Array.isArray(a)&&a.length<=n&&a.every(f);
 return !!l&&int(l.cal,-250,450)&&int(l.last,0,239)&&l.steps&&typeof l.steps==='object'&&!Array.isArray(l.steps)&&Object.entries(l.steps).every(([i,x])=>String(+i)===i&&int(+i,0,239)&&x&&typeof x==='object'&&Object.entries(x).every(([k,v])=>k==='first'?day(v):k==='bpm'?int(v,35,220):['understood','heard','read','played','mastered','help'].includes(k)&&typeof v==='boolean'))&&
 arr(l.runs,3000,x=>int(x.f,-7,7)&&int(x.kind,0,17)&&int(x.d,0,6)&&int(x.t,0,10)&&int(x.ms,0,60000)&&speeds.includes(x.goal)&&day(x.day)&&typeof x.ok==='boolean'&&typeof x.valid==='boolean')&&
 arr(l.plan,24,x=>Array.isArray(x)&&x.length===2&&int(x[0],0,6)&&int(x[1],0,3))&&
 arr(l.ears,500,x=>day(x.day)&&int(x.id,0,6)&&typeof x.ok==='boolean')&&
 arr(l.attempts,250,x=>day(x.day)&&int(x.bpm,35,220)&&int(x.accuracy,0,100)&&int(x.timing,0,100)&&int(x.bias,-500,500)&&int(x.spread,0,500)&&int(x.school,-1,239)&&int(x.lesson,-1,23))
}
function abortLab(){cancelTake();stopAB();if(flash&&!flash.finished){stopFlash();if(page==='signs')render()}}
function leaveLab(p){
 if(flash)stopFlash();cancelTake();stopAB();if(p!=='stage'){wholeStage=null;takeNumber++}if(p!=='fx')midiLearn=-1
}
function labMounted(){if(page==='signs'&&sigTab===1)startClock()}
window.addEventListener('pagehide',()=>{cancelTake();stopAB()});
document.addEventListener('visibilitychange',()=>{if(document.hidden&&micTake)cancelTake()});
document.addEventListener('click',e=>{
 if(micTake&&e.target?.closest?.('button,select,summary')&&!e.target.closest('#takeCancel,[onclick="finishFree()"]'))cancelTake()
},true);
function openSigns(t=0){sigTab=t;go('signs')}
function launchPad(){
 let recent=P.lab.runs.slice(-20),weak=recent.filter(x=>!x.ok||x.goal&&x.ms>x.goal),a=weak.at(-1);
 return `<section class="launch"><div class="launchArt">${signStaff(a?.f??1)}</div><div class="grow"><span class="tiny">Pulso 3 · Armaduras y escalas</span><h3>${a?'Refuerza '+keyInfo(a.f).maj+' mayor':'¿Qué tonalidad ves?'}</h3><small>${recent.length?rate(recent)+'% de aciertos · '+recent.length+' respuestas recientes':'Lee la clave de Fa y encuentra la tónica.'}</small></div><div class="actions">${btn('Aprender','openSigns()','light')}${btn('Entrenar','suggestSeries()','primary','play')}</div></section>`
}
function suggestSeries(){
 let weak=P.lab.runs.slice(-20).filter(x=>!x.ok||x.goal&&x.ms>x.goal).at(-1);
 if(weak){sigF=weak.f;fastKind=weak.t;fastMode=weak.kind;fastLevel=5}
 else{fastKind=0;fastLevel=0}
 fastCount=5;openSigns(1)
}
function learningPlan(){
 let todo=Object.entries(P.lab.steps).find(([i,x])=>x.played&&x.first<dateKey()&&!x.mastered);
 let a=P.lab.attempts[0],rows=P.lab.runs.slice(-10),b=P.taps[0];
 if(todo)return ['Vuelve a tocar sin pistas · '+schoolList[todo[0]].title,'schoolChoose('+todo[0]+')'];
 if(a&&a.timing<70||b&&b.score<70)return ['Afianza el pulso a un tempo cómodo',"go('rhythm')"];
 if(rows.length&&rate(rows)<90)return ['Repasa la armadura que te costó','suggestSeries()'];
 if(P.mistakes.length)return ['Corrige tus últimas respuestas',"begin('review')"];
 if(P.done.length<24)return ['Continúa con '+course[nextLesson()].name,'go(\'lesson\','+nextLesson()+')'];
 return ['Avanza en la academia','schoolChoose('+Math.max(0,schoolList.findIndex((l,i)=>!studyStatus(i)[3]))+')']
}
function labProgress(){
 let a=P.lab.attempts.slice(0,8),h=P.lab.ears.slice(0,30),r=P.lab.runs.slice(-30),total=schoolList.map((l,i)=>studyStatus(i)),m=learningPlan();
 return `<section class="panel stack"><span class="tiny">Práctica y autonomía</span><h2>Tu siguiente paso</h2><div>${btn(m[0],m[1],'primary','play')}</div>
 ${['Comprensión','Reconocimiento','Lectura','Ejecución','Recuerdo otro día'].map((n,j)=>{let v=total.filter(s=>s[j]).length;return `<div><div class="spread"><b>${n}</b><small>${v} / 240</small></div>${track(100*v/240)}</div>`}).join('')}
 <p>Las habilidades de Academia se marcan a mano. Una toma medida puede acreditar ejecución. El progreso de Mi ruta corresponde a los quizzes de teoría.</p>
 <div class="numbers3"><div><small>Oído</small><b>${h.length?rate(h)+'%':'—'}</b></div><div><small>Armaduras</small><b>${r.length?rate(r)+'%':'—'}</b></div><div><small>Notas con bajo</small><b>${a.length?Math.round(a.reduce((s,x)=>s+x.accuracy,0)/a.length)+'%':'—'}</b></div></div>
 <small>Últimos 30 retos de oído y armaduras y 8 tomas medidas. Una raya indica que faltan datos.</small>
 ${a.map(x=>`<div class="spread"><small>${x.day} · ${x.bpm} BPM</small><b>${x.accuracy}% notas · ${x.timing}% tiempo</b></div>`).join('')}
 <div class="actions">${btn('Ver mapa de velocidad','openSigns(4)','light','signs')}${btn('Solo oído',"go('ear')",'light','ear')}</div></section>`
}
