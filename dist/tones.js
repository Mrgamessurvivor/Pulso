'use strict';
const fourths=[0,5,10,3,8,1,6,11,4,9,2,7];
function toneChallenge(compact=false){
 let count=Object.values(P.tones).filter(x=>x.length>=3).length;
 return `<section class="panel stack"><div class="spread"><h2>Reto de los 12 tonos</h2><span class="green bold">${count} / 12</span></div>${track(count/12*100)}
 <p>Empieza en Do y avanza por cuartas. En cada tono toca las fundamentales del ii–V–I con el ciclo mayor. Registra cada vuelta que completes a tiempo y sin detenerte. Busca tres por tono.</p>
 <div class="tonegrid">${fourths.map(k=>{
 let takes=P.tones[k]||[];
 return `<button class="chord ${!compact&&k===key?'active':''}" onclick="jumpTone(${k})"><strong>${nm(k)} ${takes.length>=3?ico('check',16):''}</strong><small>${takes.length>=3?takes.at(-1).bpm+' BPM':takes.length+' de 3'}</small></button>`
 }).join('')}</div>
 ${compact?'<small>Selecciona un tono para abrir su ejercicio en Armonía.</small>':`<div class="actions">${btn('Registrar vuelta en '+keys[key],'logTone()','primary','check')}${btn('Tempo','metronome()','light','metro')}${P.tones[key]?.length?link('Deshacer última','undoTone()'):''}</div><small>Registro manual · Se guarda el tempo seleccionado. ${P.tones[key]?.length?'Última vuelta a '+P.tones[key].at(-1).bpm+' BPM.':''}</small>`}
 </section>`
}
function jumpTone(k){if(page==='combo'){changeKey(k,mode);return}key=k;mode=0;size=4;selected=0;go('harmony');$('#cyclePanel').scrollIntoView({block:'start'})}
function updateTones(){let existing=$('#challenge');if(existing)existing.innerHTML=toneChallenge(false)}
function logTone(){(P.tones[key]??=[]).push({bpm:P.bpm,day:dateKey()});save();updateTones();notify('Vuelta registrada · '+keys[key]+' mayor')}
function undoTone(){P.tones[key]?.pop();save();updateTones()}
