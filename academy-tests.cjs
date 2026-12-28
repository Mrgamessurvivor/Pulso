'use strict';
module.exports=function academy(){
 const test=()=>{};
 assert.equal(schoolList.length,240);
 assert.equal(keyInfo(-7,true).maj,'C♭');assert.equal(keyInfo(7,true).maj,'C♯');
 assert.equal(keyInfo(-7,true).min,'A♭');assert.equal(keyInfo(7,true).min,'A♯');
 assert.equal(keyInfo(0,true).min,'A');
 assert.equal(keyInfo(6,true).alter.join(' '),'F♯ C♯ G♯ D♯ A♯ E♯');
 assert.equal(keyInfo(-6,true).alter.join(' '),'B♭ E♭ A♭ D♭ G♭ C♭');
 assert.equal(scaleList(0,4,false,true).map(x=>x.name).join(),'D,E,F,G,A,B,C');
 assert.equal(scaleList(0,5,false,true).map(x=>x.name).join(),'E,F,G,A,B,C,D');
 assert.equal(scaleList(0,2,false,true)[6].name,'G♯');
 assert.equal(scaleList(7,2,false,true)[6].name,'G♯♯');
 assert.equal(scaleList(-7,0,false,true)[3].name,'F♭');
 for(let en of [true,false]){
  P.letters=en;
  for(let f of fifthRange){
   sigF=f;let a=keyInfo(f);
   assert.equal(a.alter.length,Math.abs(f));assert.equal(a.pitches[0].p,pc(7*f));assert.equal(a.pitches[5].p,pc(7*f-3));
   assert.equal(a.pitches.map(t=>pc(t.p-a.pitches[0].p)).join(),majorOffsets.join());
   for(let k of range(family.length)){
    for(let parallel of [true,false]){
     let line=scaleList(f,k,parallel);
     assert.equal(line.length,new Set(line.map(n=>n.p)).size);
     assert(line.every(x=>x.p===pc(base[x.j]+x.d)));
     for(let x of line)assert.equal(x.v,pc(x.p-line[0].p));
    }
    for(let t of [5,6,7])for(let d=0;d<7;d++){let q=sigQuestion(f,t,k,d);assert(q.answer);assert.equal(q.options.length,4);assert(q.options.includes(q.answer));assert.equal(new Set(q.options).size,4)}
   }
   for(let t of range(11))for(let j=0;j<7;j++){
    let q=sigQuestion(f,t,0,j);assert(q.answer);assert.equal(q.options.length,4);assert(q.options.includes(q.answer));
   }
   for(let j of range(7))for(let m of range(4)){chordFocus=j;stretch=m;flip=m;let x=jazzData();assert.equal(x.line.length,4+m);assert(x.line.every((v,i)=>pc(v)===x.notes[i].p))}
   for(let m=23;m<=60;m++){let info=paperNote(m,{f}),s=info.step+4;assert.equal((Math.floor(s/7)+2)*12+base[mod7(s)]+(info.acc==='♭'?-1:info.acc==='♯'?1:0),m)}
  }
 }
 P=blank();assert(validLab(P.lab));assert(!validLab({...P.lab,cal:99999}));assert(!validLab({...P.lab,plan:[[1020,2]]}));
 for(let p of ['home','stage','signs','desk','school','progress','fx','combo','ear'])go(p);
 go('signs');for(let t of range(5))signTab(t);
 signTab(0);for(let i of range(18)){sigKind=i;sigF=i%15-7;refresh();scaleToDesk();go('signs')}
 for(let i of [0,1]){makeKind=i;signTab(2);resetBuild();for(let n of buildData())chooseBuild(buildChoices().indexOf(n));assert(makeDone)}
 for(let k of range(games.length)){
  fastKind=k;fastCount=5;fastLevel=2;signTab(1);startFast();
  for(let j=0;j<5;j++){let q=flash.q;flash.start=11845;fastAnswer(q.options.indexOf(q.answer));assert.equal(flash.result.ms,500);assert(flash.result.ok);advanceFast()}
  assert(flash.finished);stopFlash()
 }
 assert.equal(P.lab.runs.length,60);assert.equal(med([215,505,300,700]),403);assert(validLab(P.lab));signTab(4);
 fastKind=0;fastCount=5;signTab(1);startFast();
 for(let i=0;i<5;i++){flash.start=11900;let r=flash.q.options.indexOf(flash.q.answer);fastAnswer(i===3?(r+1)%4:r);advanceFast()}
 assert(flash.finished);practiceMisses();assert.equal(flash.count,1);assert.equal(flash.goal,0);stopFlash();
 for(let s of [4,5,6]){
  P.strings=s;go('school');
  for(let [i,l] of schoolList.entries()){
   let quiz=schoolQuiz(i);assert.equal(new Set(quiz.options).size,4);assert(quiz.options[quiz.answer]);assert(l.line.length>0);assert(l.line.every(m=>m==null||positions(m)),l.title+' '+s+' '+l.line);
   let beats=l.dur.length?l.dur.reduce((u,v)=>u+v,0):l.line.length;
   assert.equal(beats%4,0);schoolChoose(i);schoolMask=false;refresh();
   if(s===4){checkSchool(schoolQuiz(i).answer);assert(studyStatus(i)[0]);schoolStage();go('school')}
  }
  go('desk');for(let meter of meters)for(let j of range(4)){
   desk.meter=meter;deskLevel=j;generateDesk();assert.equal(deskBars().length,4);
   assert.equal(desk.d.reduce((n,v)=>n+v,0),meter==='4/4'?16:12);
   let tt=stepTargets(desk,1);assert.equal(tt.length,desk.line.length-desk.ties.length);
   singleString=1;generateDesk();assert(fingering(desk.line).every(x=>x&&x.i===0));singleString=0
  }
 }
 const midi=new Uint8Array([77,84,104,100,0,0,0,6,0,0,0,1,0,96,77,84,114,107,0,0,0,12,0,144,33,90,96,128,33,0,0,255,47,0]);
 assert.equal(parseMidi(midi.buffer).line[0],33);assert.throws(()=>parseMidi(new ArrayBuffer(8)));
 assert.throws(()=>normalizeEvents([{m:33,at:0,len:3},{m:41,at:1,len:2}],'4/4'));
 let ideal={line:[33,33,38,38],ties:[],d:[1,1,1,1]};
 for(let sr of [44100,48000]){
  let data=new Float32Array(sr*5);
  for(let [j,m] of ideal.line.entries()){
   let hz=440*2**((m-69)/12);
   for(let i=0;i<sr*.55;i++)data[Math.round(sr*(.25+j))+i]=.2*Math.sin(2*Math.PI*hz*i/sr)
  }
  let events=audioEvents(data,sr,.25,4),score=scoreStage(ideal,events,1);
  assert.equal(events.length,4);assert.equal(score.accuracy,100);assert.equal(score.timing,100);
  events[1].m=34;events[3].at+=.1;let bad=scoreStage(ideal,events,1);assert.equal(bad.accuracy,75);assert.equal(bad.timing,75);
  assert.equal(scoreStage(ideal,[],1),null);
 }
 go('ear');
 for(earMode=0;earMode<7;earMode++){askEar();if(earMode===5)earTask.targets.forEach(x=>selectEar(x));else selectEar(earTask.a);assert(earCorrect)}
 go('combo');editChart('add');assert.equal(formId,4);editChart('remove',0);assert.equal(formId,0);
 for(feel=0;feel<9;feel++){refresh();playBand();endLine()}
 for(let i=0;i<5;i++){go('fx');rackPreset(i);playOne(36)}
 for(let k of range(6)){starter(k);modelStage();endLine()}
 assert(validLab(P.lab));save();go('progress');
 assert.equal(textEntry({closest:()=>({})}),true);assert.equal(textEntry({closest:()=>null}),false);
 console.log('PASS v3 | 15 signatures, 18 scales, 12 series types, 240 guided practices on three bass tunings, 3 meters, MIDI, synthetic attack timing, 7 ear modes, 9 grooves, FX and storage.');
};
