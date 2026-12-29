'use strict';
let ac,master,dry,comp,chorus,echo,feedback,lfo,wet,seqbus,busMetro,drone,metID,metTime,beat=0,playing=false,runID,seqTimers=[],sessionMark=0;
function audio(){
 if(!ac){
  ac=new (window.AudioContext||window.webkitAudioContext)();
  const gain=v=>{let g=ac.createGain();g.gain.value=v;return g};
  master=gain(P.volume/100);const limiter=ac.createDynamicsCompressor();limiter.threshold.value=-9;limiter.ratio.value=8;master.connect(limiter).connect(ac.destination);
  dry=gain(1);comp=ac.createDynamicsCompressor();comp.attack.value=.012;comp.release.value=.18;comp.connect(master);wireFX();
  chorus=ac.createDelay();chorus.delayTime.value=.019;lfo=ac.createOscillator();lfo.frequency.value=.75;lfo.connect(gain(.0035)).connect(chorus.delayTime);lfo.start();
  wet=gain(0);comp.connect(chorus).connect(wet).connect(master);
  let delay=fxDelay=ac.createDelay(2);delay.delayTime.value=.33;echo=gain(0);feedback=gain(.28);comp.connect(delay).connect(echo).connect(master);delay.connect(feedback).connect(delay);
  fxUpdate()
 }
 if(ac.state==='suspended')ac.resume();
 sessionMark=Date.now();return ac
}
function fxUpdate(){
 if(!ac)return;
 setRack();let at=ac.currentTime,f=P.fx,level=i=>f[i].on?f[i].v/100:0;
 comp.threshold.setTargetAtTime(-36*level(0),at,.03);comp.ratio.setTargetAtTime(1+8*level(0),at,.03);
 wet.gain.setTargetAtTime(level(1)*.72,at,.03);echo.gain.setTargetAtTime(level(2)*.63,at,.03);
 feedback.gain.setTargetAtTime(f[2].on?.32:0,at,.03);master.gain.setTargetAtTime(P.volume/100,at,.02)
}
function tone(m,at,len,out,level=.32,soft=false){
 if(m==null)return;
 let hz=440*2**((m-69)/12),s=ac.createGain(),g=s.gain;
 g.setValueAtTime(.0001,at);g.exponentialRampToValueAtTime(level,at+.012);
 g.exponentialRampToValueAtTime(level*(soft?.68:.38),at+Math.min(.46,len*.72));g.exponentialRampToValueAtTime(level*(soft?.54:.16),at+len);g.exponentialRampToValueAtTime(.0001,at+len+.075);
 s.connect(out);
 if(!soft&&fxParams[6]&&out!==comboBus?.bass){let sub=ac.createOscillator(),sg=ac.createGain();sub.frequency.value=hz/2;sg.gain.value=fxParams[6]/140;sub.connect(sg).connect(s);sub.start(at);sub.stop(at+len+.1)}
 (soft?[.7,.24,.07]:[.67,.36,.21,.09,.05]).forEach((v,i)=>{
  let o=ac.createOscillator(),a=ac.createGain();o.frequency.value=hz*(i+1);
  a.gain.setValueAtTime(v,at);if(i&&!soft)a.gain.exponentialRampToValueAtTime(.002,at+len/(1+i*.45));
  o.connect(a).connect(s);o.start(at);o.stop(at+len+.105)
 })
}
function playOne(m){let a=audio();tone(m,a.currentTime+.01,1.15,dry)}
function tick(at,accent,out){
 let o=ac.createOscillator(),g=ac.createGain();o.frequency.value=accent?1320:850;g.gain.setValueAtTime(accent?.15:.085,at);g.gain.exponentialRampToValueAtTime(.0001,at+.06);o.connect(g).connect(out);o.start(at);o.stop(at+.07)
}
function bus(target){let b=ac.createGain();b.connect(target);return b}
function fade(b){if(!b)return;let t=ac.currentTime;b.gain.cancelScheduledValues(t);b.gain.setTargetAtTime(0,t,.009);setTimeout(()=>b.disconnect(),140)}
function metroStop(){
 clearInterval(metID);metID=null;fade(busMetro);busMetro=null;$('#metroBtn')?.classList.remove('on');
 if($('#toggleMetro'))$('#toggleMetro').textContent='Iniciar metrónomo';
 document.querySelectorAll('.meter i').forEach(x=>x.classList.remove('hit'))
}
function metroToggle(){
 if(metID){metroStop();return}
 stopMic();audio();endLine();beat=0;metTime=ac.currentTime+.03;busMetro=bus(master);
 const pump=()=>{
 while(metTime<ac.currentTime+.12){
  if(metTime<ac.currentTime-.1)metTime=ac.currentTime;
  let n=beat%4,target=busMetro;
  tick(metTime,P.accent==='even'?n%2===1:P.accent==='one'&&n===0,busMetro);
  setTimeout(()=>{if(metID&&busMetro===target){document.querySelectorAll('.meter i').forEach((x,i)=>x.classList.toggle('hit',i===n));$('#metroBtn')?.classList.toggle('on',n%2===0)}},Math.max(0,(metTime-ac.currentTime)*1000));
  beat++;metTime+=60/P.bpm
 }};
 metID=setInterval(pump,30);pump();if($('#toggleMetro'))$('#toggleMetro').textContent='Detener metrónomo'
}
function clearMarks(){
 document.querySelectorAll('[data-step].hit,.fret.lit,.now').forEach(e=>e.classList.remove('hit','lit','now'))
}
let cleanLine=null;
function endLine(){
 let release=cleanLine;cleanLine=null;if(release)release();
 clearInterval(runID);seqTimers.forEach(clearTimeout);seqTimers=[];fade(seqbus);seqbus=null;
 playing=false;clearMarks();if($('#countIn'))$('#countIn').textContent='';document.querySelectorAll('[data-stop]').forEach(b=>b.classList.add('hidden'));document.querySelectorAll('[data-start]').forEach(b=>b.classList.remove('hidden'))
}
function linePlay(line,dur=[],opt={}){
 stopMic();audio();setRack();metroStop();endLine();playing=true;seqbus=bus(opt.clean?master:dry);cleanLine=opt.cleanup||null;
 document.querySelectorAll('[data-stop]').forEach(b=>b.classList.remove('hidden'));document.querySelectorAll('[data-start]').forEach(b=>b.classList.add('hidden'));
 let at=ac.currentTime+.055,index=opt.count?-(opt.beats||4):0,elapsed=0,group=seqbus,dt=60/(opt.bpm||P.bpm);
 const later=(fn,t)=>{const id=setTimeout(()=>{seqTimers=seqTimers.filter(x=>x!==id);if(group===seqbus)fn()},Math.max(0,(t-ac.currentTime)*1000));seqTimers.push(id)};
 function pump(){
  if(group!==seqbus)return;
  while(at<ac.currentTime+.17){
   if(at<ac.currentTime-.1)at=ac.currentTime+.01;
   if(index===line.length){
    if(opt.loop){index=0;elapsed=0}else{clearInterval(runID);later(()=>{opt.complete?.();endLine()},at+.06);return}
   }
   if(opt.liveTempo)dt=60/P.bpm;
   let n=index,beatLen=dur[n]||1,ms=line[n],chord=Array.isArray(ms);
   if(n<0)tick(at,n===-(opt.beats||4),group);
   else{
    if(opt.schedule)opt.schedule(n,at,dt,group);else if(chord)ms.forEach(m=>tone(m,at,dt*beatLen*.98,group,.16,true));else if(!opt.ties?.includes(n-1))tone(ms,at,dt*(beatLen+(opt.ties?.includes(n)?dur[n+1]:0))*.96,group,.38,!!opt.clean);
    if(opt.click)for(let j=0;j<beatLen;j++)if(Number.isInteger(elapsed+j))tick(at+dt*j,P.accent==='even'?(elapsed+j)%2===1:P.accent==='one'&&(elapsed+j)%(opt.beats||4)===0,group);
    elapsed+=beatLen;
   }
   later(()=>{clearMarks();if(!opt.noMark)document.querySelectorAll('[data-step="'+n+'"]'+(opt.cycle?'[data-cycle]':':not([data-cycle])')).forEach(x=>x.classList.add(x.tagName.toLowerCase()==='g'?'now':'hit'));
     if(opt.step)opt.step(n);if(opt.fret)document.querySelectorAll('[data-midi="'+ms+'"]').forEach(x=>x.classList.add('lit'));
     if($('#countIn'))$('#countIn').textContent=n<0?'Entrada · '+(1+(opt.beats||4)+n):'';
   },at);
   at+=dt*beatLen;index++;
  }
 }
 opt.start?.(at+(opt.count?(opt.beats||4):0)*dt,dt);runID=setInterval(pump,28);pump()
}
function stopDrone(){if(drone){let d=drone;fade(d.g);d.o.forEach(o=>o.stop(ac.currentTime+.2));drone=null}}
function startDrone(m){
 audio();stopDrone();let g=bus(master),o=[];g.gain.value=.0001;g.gain.linearRampToValueAtTime(.105,ac.currentTime+.24);
 ([[1,2,3],[1],[1,1.5,2]][droneVoice]).forEach(k=>{let osc=ac.createOscillator(),amp=ac.createGain();osc.frequency.value=440*2**((m-69)/12)*k;amp.gain.value=1/k**2;osc.connect(amp).connect(g);osc.start();o.push(osc)});drone={g,o}
}
function silence(){stopMic();endLine();metroStop();stopDrone()}
