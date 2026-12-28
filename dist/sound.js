'use strict';
let fxRack=null,fxParams=[0,0,0,0,0,0,0,0,0,0,0],fxDelay=null,midiIn=null,assigned=[64,65,66],midiLearn=-1,droneVoice=0;
const tonePresets=[['Limpio',0,0,0,0,0,0,0,0,0,0,0],['Jazz',1,2,0,-2,-4,4,0,10,1,0,0],['Funk',3,0,-3,3,3,9,10,4,2,0,0],['Soul',2,3,0,-1,-3,16,6,6,1,0,0],['Ambient',0,-2,0,2,1,5,16,34,0,2,2]];
function wireFX(){
 if(!ac.createBiquadFilter||!ac.createConvolver||!ac.createWaveShaper){dry.connect(comp);return}
 let eq=[70,180,500,1600,4600].map(h=>{let f=ac.createBiquadFilter();f.type='peaking';f.frequency.value=h;f.Q.value=1;return f});
 let drive=ac.createWaveShaper(),cab=ac.createBiquadFilter(),conv=ac.createConvolver(),room=ac.createGain(),buf=ac.createBuffer(2,Math.ceil(ac.sampleRate*1.6),ac.sampleRate);
 for(let ch=0;ch<2;ch++){let v=buf.getChannelData(ch);for(let i=0;i<v.length;i++)v[i]=(Math.random()*2-1)*(1-i/v.length)**3}
 conv.buffer=buf;cab.type='lowpass';cab.Q.value=.5;
 eq.reduce((a,b)=>a.connect(b),dry).connect(drive).connect(cab).connect(comp);comp.connect(conv).connect(room).connect(master);
 fxRack={eq,drive,cab,room}
}
function setRack(){
 if(!fxRack)return;
 let a=ac.currentTime,k=fxParams[5]*.12;
 fxRack.eq.forEach((x,i)=>x.gain.setTargetAtTime(fxParams[i],a,.02));
 fxRack.drive.curve=k?Float32Array.from(range(512),i=>Math.tanh((1+k)*(i/255.5-1))/Math.sqrt(1+k)):null;
 fxRack.cab.frequency.setTargetAtTime([20000,3000,6400][fxParams[8]],a,.03);
 fxRack.room.gain.setTargetAtTime(fxParams[7]/120,a,.02);
 fxDelay?.delayTime.setTargetAtTime([.33,30/P.bpm,45/P.bpm,60/P.bpm][fxParams[9]],a,.035);
 droneVoice=fxParams[10]
}
function rackParam(i,v){fxParams[i]=+v;droneVoice=fxParams[10];setRack();let out=$('#rack'+i);if(out)out.textContent=v+(i<5?' dB':'%')}
function rackPreset(i){
 fxParams=tonePresets[i].slice(1);droneVoice=fxParams[10];P.fx=[[0,0,0],[43,0,0],[60,12,0],[45,8,0],[35,37,24]][i].map(x=>({on:x>0,v:x||30}));fxUpdate();save();render()
}
function effectsPanel(){
 return `<section class="panel stack"><div class="spread"><h2>Sonido del bajo virtual</h2>${tempoButton()}</div>
 <div class="actions">${tonePresets.map((x,i)=>btn(x[0],'rackPreset('+i+')','light')).join('')}</div>
 <div class="fields3">${['70 Hz','180 Hz','500 Hz','1,6 kHz','4,6 kHz','Overdrive','Octava inferior','Reverb'].map((n,i)=>`<label class="channel"><span class="spread">${n}<b id="rack${i}">${fxParams[i]}${i<5?' dB':'%'}</b></span><input type="range" min="${i<5?-9:0}" max="${i<5?9:80}" value="${fxParams[i]}" oninput="rackParam(${i},this.value)"></label>`).join('')}</div>
 <div class="actions">${[['Amplificador',['Directo','Cálido','Brillante']],['Delay',['330 ms','Corchea','Corchea con punto','Negra']],['Pedal sostenido',['Redondo','Puro','Con quinta']]].map(([n,a],i)=>`<label>${n}${sel(a,fxParams[8+i],'rackParam('+(8+i)+',this.value)',n)}</label>`).join('')}</div>
 <small>Activa Delay arriba para escuchar las repeticiones. Los ajustes de esta sección duran hasta cerrar el archivo. El pedal sostenido se aplica al siguiente inicio en Armonía o Armaduras.</small>
 ${btn('Abrir looper y tomas',"go('stage')",'light','stage')}</section>
 <section class="panel stack"><h3>Control de pie · MIDI</h3>
 <p>La conexión es opcional. Asigna tres mensajes CC del controlador. Pulso no envía cambios de programa ni modifica tu equipo.</p>
 <div class="actions">${btn(midiIn?'Desconectar':'Conectar entrada MIDI','toggleMidi()','light')}<span id="midiInfo" aria-live="polite">${midiIn?'Escuchando controles':'Desconectado'}</span></div>
 <div class="actions">${['Tocar / parar','Tempo −5','Tempo +5'].map((n,i)=>btn(n+' · CC '+assigned[i],'learnMidi('+i+')','light')).join('')}</div></section>`
}
async function toggleMidi(){
 if(midiIn){for(let x of midiIn.inputs.values())x.onmidimessage=null;midiIn=null;midiLearn=-1;render();return}
 try{let access=await navigator.requestMIDIAccess({sysex:false});if(!access.inputs.size)throw Error();midiIn=access;for(let input of midiIn.inputs.values())input.onmidimessage=midiEvent;render()}
 catch{notify('No hay entrada MIDI disponible. Revisa el permiso y conecta el controlador por USB.')}
}
function learnMidi(i){if(!midiIn)return notify('Conecta una entrada MIDI primero.');midiLearn=i;$('#midiInfo').textContent='Pulsa el interruptor que quieras asignar.'}
function midiEvent(e){
 let [cmd,cc,val]=e.data;if((cmd&240)!==176||val<64)return;
 if(midiLearn>=0){let prev=assigned.indexOf(cc);if(prev>=0)assigned[prev]=assigned[midiLearn];assigned[midiLearn]=cc;midiLearn=-1;if(page==='fx')render();return}
 if(micTake||flash||box.open)return;
 let i=assigned.indexOf(cc);if(i===0){if(playing){endLine();return}
 let play={combo:playBand,desk:playDesk,stage:modelStage,lesson:demoLesson,score:readPlay,school:schoolId>=0?schoolPlay:null,harmony:cycle,fx:()=>linePlay([33,40,45,null],[],{loop:true})};play[page]?.()}
 if(i>0){P.bpm=Math.max(35,Math.min(220,P.bpm+(i===1?-5:5)));save();drawHeader();setRack();document.querySelectorAll('[data-tempo]').forEach(el=>el.textContent=P.bpm+' BPM');notify(P.bpm+' BPM · para la próxima entrada')}
}
