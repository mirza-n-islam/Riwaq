'use strict';
/* ---- shared by the desktop and the phone: atmospheres, daily picks, smart collections, reflections ---- */
const tg=x=>x._g||(x._g=(x.tags+' '+x.title+(/^(Islamic|Arabic)/.test(x.cat)?' '+x.cat:'')).toLowerCase()),has=(x,...k)=>k.some(q=>tg(x).includes(q)),shr=(x,...k)=>k.reduce((a,q)=>a+((x.co||{})[q]||0),0);
const isNight=x=>has(x,'night','star','milky','aurora','crescent','galaxy')||shr(x,'black','navy')>62;
const NATURE=/^(Desert|Mountains|Sea|Forests)/,BUILT=/^(Mosques|Arches)/,PRAY='Lamps & Prayer',skyN=x=>x.cat==='Moon & Sky'&&has(x,'moon','star','aurora');
/* the categories of 1.2 and before, for choices that were saved with them */
const OLDC={'Sacred Architecture':x=>BUILT.test(x.cat),'Painted Light':x=>has(x,'painting'),'Nature & Serenity':x=>NATURE.test(x.cat),'Celestial':x=>skyN(x),'Minimal & Abstract':x=>has(x,'minimal'),'Seasonal Collections':x=>has(x,'winter','spring','snow'),'Jaynamaz':x=>has(x,'prayer rug')},inCat=c=>OLDC[c]||(x=>x.cat===c);
const AT={Quiet:x=>has(x,'mist','fog','calm','still','quiet','soft','haze','moon','snow','frost')?2:has(x,'lake','minimal','cloud')?1:0,Minimal:x=>has(x,'minimal')?2:0,Cinematic:x=>(has(x,'milky','aurora','storm','gorge','canyon','summit','peak','range','waterfall','cliff','domes','sunset','stars')?2:0)+(isNight(x)?1:0),Nature:x=>NATURE.test(x.cat)?2:0,Architectural:x=>BUILT.test(x.cat)||has(x,'arch','mosque','dome','courtyard','screen')?2:0,Warm:x=>shr(x,'red','gold','brown','rose','cream')>=55?2:0,Cool:x=>shr(x,'blue','navy','teal','violet','green')>=55?2:0};
const ATN=Object.keys(AT);
/* the part of the day a picture suits */
const PT={fajr:x=>has(x,'dawn','fajr','first light','sunrise','before sunrise','rising mist')&&!has(x,'stars'),morning:x=>!isNight(x)&&!has(x,'sunset','dusk','evening','moon','maghrib','calligraphy','geometry')&&has(x,'morning','green','sky','lake','meadow','garden','sea','flower','spring','clouds','forest'),maghrib:x=>has(x,'sunset','dusk','maghrib','evening','amber','rose sky'),night:x=>isNight(x)&&!has(x,'calligraphy','geometry')};
const PTN={fajr:['Fajr','Soft dawn'],morning:['Morning','Natural light'],maghrib:['Maghrib','Sunset colors'],night:['Night','Dark and quiet']};
const SETS={water:['By still water','Lakes, shores and slow rivers',x=>has(x,'lake','water','shore','sea','river')&&!isNight(x)],mist:['Mist and rain','For slow mornings',x=>has(x,'mist','fog','rain','haze')],domes:['Domes and courtyards','Stone, shade and open sky',x=>BUILT.test(x.cat)],isha:['After Isha','Dark skies, easy on the eyes',x=>skyN(x)],empty:['Almost nothing','For a desktop full of icons',x=>AT.Minimal(x)>0],green:['Green places','Forests, moss and open hills',x=>shr(x,'green')>=30&&!x.cat.startsWith('Islamic')&&!x.cat.startsWith('Arabic')],snow:['Snow and silence','White hills and frozen lakes',x=>has(x,'snow','winter','ice','frost')],desert:['Desert light','Sand, stone and long shadows',x=>has(x,'desert','dune','sand','canyon')],words:['Words to keep','One word, set with care',x=>x.cat.startsWith('Arabic')],pattern:['Quiet geometry','Tile, plaster and carved wood',x=>x.cat.startsWith('Islamic')],prayer:['A place to pray','Rugs, lamps and window light',x=>x.cat===PRAY],moon:['Under the moon','Crescents and moonlit water',x=>has(x,'moon','crescent')]};
const DAYS={ramadan:['Ramadan',x=>has(x,'crescent','moon','lamp','lantern','night')&&!has(x,'aurora')||x.cat===PRAY],lastten:['Last ten nights',x=>isNight(x)&&(skyN(x)||BUILT.test(x.cat))||x.id==='dua'],eidfitr:['Eid al-Fitr',x=>has(x,'garden','flower','spring','gold','white')&&!isNight(x)||has(x,'praise')],dhulhijja:['First days of Dhul Hijjah',x=>has(x,'kaaba')||has(x,'desert','dune','sand','mountain')&&!isNight(x)&&!has(x,'snow','winter')],arafah:['Day of ‘Arafah',x=>has(x,'desert','dune','sand')||x.id==='dua'],eidadha:['Eid al-Adha',x=>has(x,'kaaba')||has(x,'garden','flower','gold','desert','praise')&&!isNight(x)],ashura:['Ashura',x=>has(x,'sea','water','lake')&&!isNight(x)],white:['White days',x=>has(x,'full moon','moon')],jumuah:['Jumu‘ah',x=>BUILT.test(x.cat)&&!isNight(x)||has(x,'prayer rug')]};
const EX4={morning:['Morning Calm','Soft light and open air to begin the day.',x=>PT.morning(x)||PT.fajr(x)],friday:['Friday Serenity','Domes, courtyards and a place to pray.',x=>DAYS.jumuah[1](x)],evening:['Evening Reflection','The colors that follow the sun down.',x=>PT.maghrib(x)&&!has(x,'geometry')],night:['Night of Stillness','Moon, stars and very little else.',x=>PT.night(x)&&skyN(x)]};
/* the same number always gives the same order */
const mixUp=(l,seed)=>{let a=(seed*2654435761)>>>0;const r=()=>{a=(a+0x6D2B79F5)>>>0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296;},o=[...l];for(let i=o.length-1;i>0;i--){const j=Math.floor(r()*(i+1));[o[i],o[j]]=[o[j],o[i]];}return o;};
const dayNo=()=>Math.floor(wall()/864e5);
/* which atmosphere suits this moment: Friday until sunset, then the hour */
const airNow=()=>{const t=hm(),p=Object.fromEntries(facts().pr||[]),f=wall().getUTCDay()===5;if(t<(p.Fajr||'05:00')||t>=(p.Isha||'19:30'))return'night';if(f&&t<(p.Maghrib||'18:00'))return'friday';return t<(p.Asr||'16:00')?'morning':'evening';};
const airSet=(k,n=8)=>mixUp(W.filter(x=>!x.own&&EX4[k][2](x)),dayNo()*4+Object.keys(EX4).indexOf(k)).slice(0,n);
/* collections that fill themselves */
const SMART=[['Color',CK.slice(1).map(([k,n,c])=>['color:'+k,n,c,x=>((x.co||{})[k]||0)>=40])],['Resolution',[['size:5k','5K','',x=>big(x)>=14.5e6],['size:4k','4K','',x=>big(x)>=8.2e6&&big(x)<14.5e6],['size:2k','2K','',x=>big(x)>=3.6e6&&big(x)<8.2e6],['size:fhd','Full HD','',x=>big(x)>=2e6&&big(x)<3.6e6]]],['Subject',[['sub:arch','Architecture','',x=>AT.Architectural(x)>0],['sub:nature','Nature','',x=>AT.Nature(x)>0],['sub:sky','Night sky','',x=>skyN(x)],['sub:pattern','Geometry and words','',x=>x.cat.startsWith('Islamic')||x.cat.startsWith('Arabic')]]],['Time of day',Object.keys(PTN).map(k=>['time:'+k,PTN[k][0],'',PT[k]])]];
const big=x=>(x.res||'').split('×').map(n=>parseInt(n)||0).reduce((a,b)=>a*b,1);
const SM=Object.fromEntries(SMART.flatMap(g=>g[1].map(q=>[q[0],q])));
const rgb=c=>[1,3,5].map(i=>parseInt(c.slice(i,i+2),16)),far=(a,b)=>{const p=rgb(a),q=rgb(b),m=(p[0]+q[0])/2,d=p.map((v,i)=>v-q[i]);return Math.sqrt((2+m/256)*d[0]*d[0]+4*d[1]*d[1]+(2+(255-m)/256)*d[2]*d[2]);};
const alike=(a,b)=>Object.entries(a.co||{}).reduce((n,[k,v])=>n+Math.min(v,(b.co||{})[k]||0),0)+(a.cat===b.cat?26:0)+a.tags.split(',').filter(t=>tg(b).includes(t.trim())).length*7;
/* every kind of group a page can open, best match first */
const setList=(k,s)=>{const id=k.slice(k.indexOf(':')+1);
if(k==='all')return[...W];if(k==='fav')return W.filter(x=>s.fav[x.id]);
if(k.startsWith('col:'))return((s.cols[+id]||{}).ids||[]).map(i=>W.find(x=>x.id===i)).filter(Boolean);
if(k.startsWith('like:')){const a=W.find(x=>x.id===id);return a?W.filter(x=>x!==a).map(x=>[alike(a,x),x]).sort((p,q)=>q[0]-p[0]).slice(0,36).map(p=>p[1]):[];}
if(k.startsWith('near:'))return W.map(x=>[Math.min(...(x.cs||[]).map(c=>far(c,id)),999),x]).filter(p=>p[0]<70).sort((p,q)=>p[0]-q[0]).slice(0,60).map(p=>p[1]);
if(k.startsWith('air:'))return airSet(id,24);
if(k.startsWith('cat:'))return W.filter(inCat(id));
const f=SETS[k]?SETS[k][2]:SM[k]?SM[k][3]:k.startsWith('day:')?DAYS[id][1]:()=>false;return W.filter(x=>!x.own&&f(x));};
const setName=(k,s)=>{const id=k.slice(k.indexOf(':')+1);return k.startsWith('cat:')?id:k==='all'?'All wallpapers':k==='fav'?'Favorites':k.startsWith('col:')?((s&&s.cols[+id])||{name:'A collection'}).name:k.startsWith('like:')?'Similar to '+((W.find(x=>x.id===id)||{}).title||''):k.startsWith('near:')?'Close to '+id:SETS[k]?SETS[k][0]:SM[k]?SM[k][1]:k.startsWith('day:')?DAYS[id][0]:EX4[id][0];};
/* ---- how the wallpaper changes by itself. The wallpaper service follows the same rules, in state.rs ---- */
const EVERY=[[30,'30 minutes'],[60,'Hour'],[360,'6 hours'],[1440,'Day']];
const turned=(l,n)=>{const i=l.length?(n||0)%l.length:0;return[...l.slice(i),...l.slice(0,i)];};
const playIds=s=>{let l=setList(s.src,s);if(!l.length)l=W;l=l.map(x=>x.id);return turned(s.t.shuffle?mixUp(l,s.seed||1):l,s.step);};
const momIds=(s,k)=>s.mom[k]&&W.some(x=>x.id===s.mom[k])?[s.mom[k]]:turned(mixUp(W.filter(x=>!x.own&&!x.cat.startsWith('Islamic')&&PT[k](x)),7).slice(0,14).map(x=>x.id),s.step);
const dayIds=k=>mixUp(W.filter(x=>!x.own&&DAYS[k][1](x)),3).slice(0,30).map(x=>x.id);
const partNow=()=>{const t=hm(),l=(facts().mo||[]).filter(q=>q[1]<=t);return l.length?l[l.length-1][0]:'night';};
/* the day of the Islamic calendar that is changing the wallpaper today, if any */
const RAM=['ramadan','lastten'],dayUsed=(s,k)=>RAM.includes(k)?!!s.t.ram:!!s.t.cal&&s.days[k]!==0,CALD=Object.keys(DAYS).filter(k=>!RAM.includes(k));
const dayOn=s=>{const o=facts().occ;return o&&dayUsed(s,o[0])&&dayIds(o[0]).length?o:null;};
/* the pictures for those days, as the wallpaper service wants them */
const seasonsOf=s=>Object.fromEntries(Object.keys(DAYS).filter(k=>dayUsed(s,k)).map(k=>[k,dayIds(k)]));
const nowId=(s,n)=>{const nth=s.t.mirror?0:(n||1)-1,at=(l,i)=>l[(((i+nth)%l.length)+l.length)%l.length],o=dayOn(s);
if(o)return at(dayIds(o[0]),o[1]);
if(s.way==='list'){const l=playIds(s);if(l.length)return at(l,Math.floor(wall()/6e4/s.every));}
if(s.way==='day'){const l=momIds(s,partNow());if(l.length)return at(l,dayNo()+719163);}
return s.t.mirror?s.on[1]:s.on[n||1]||s.on[1];};
/* settings saved by version 1.0, in today's shape */
const spot=p=>({x:{l:0,c:500,r:1000}[p[1]],y:{t:0,m:500,b:1000}[p[0]],al:{l:'left',c:'center',r:'right'}[p[1]]});
const wNew=(p,o)=>({on:1,...spot(p),sc:100,op:0,tr:0,...o});
const wGrow=g=>{const n={};return Object.fromEntries(Object.entries(g).map(([k,z])=>{if(z.x!==undefined)return[k,z];const p=z.p||'mc',i=n[p]=(n[p]??-1)+1,q=spot(p);return[k,{on:z.on?1:0,...q,y:q.y===1000?q.y-i*170:q.y+i*170,sc:z.sz===1?80:z.sz===3?122:100,op:z.st==='panel'?74:0}];}));};
/* a wallpaper that left the library also leaves the saved lists, and one that was showing gives way to the first of the shelf */
const here=i=>/^own\d/.test(i)||W.some(w=>w.id===i);
const tidy=o=>{const put=m=>Object.fromEntries(Object.entries(m).map(([k,v])=>[k,typeof v==='string'&&v&&!here(v)?W[0].id:v]));if(o.on&&typeof o.on==='object')o.on=put(o.on);if(o.mom)o.mom=put(o.mom);if(o.fav)o.fav=Object.fromEntries(Object.entries(o.fav).filter(([k])=>here(k)));if(o.cols)o.cols=o.cols.map(c=>({...c,ids:c.ids.filter(here)}));if(o.id&&!here(o.id))o.id=W[0].id;return o;};
/* what version 1.1 put in Favorites and Collections by itself. Nobody chose it, so it goes */
const GIVEN='putra g_midnight starriver goldendesert mirrorvalley foglines sakina rippledune highmeadow shore quietshore'.split(' '),GIVENC=['Quiet mornings','Ramadan nights','For writing','Green places','Almost nothing'],GIVENI='greenmorning shore quietshore highmeadow starriver moonlake g_midnight sakina goldendesert softhorizon g_emerald dusk foglines mirrorvalley redpath putra zayedcourt rippledune'.split(' ');
const ungive=o=>{if(o.v12)return o;const f=Object.keys(o.fav||{}).filter(k=>o.fav[k]);if(f.length&&f.every(k=>GIVEN.includes(k)))o.fav={};
if(o.cols){const left=o.cols.filter(c=>!(GIVENC.includes(c.name)&&c.ids.every(i=>GIVENI.includes(i))));if(String(o.src).startsWith('col:')){const c=o.cols[+o.src.slice(4)],i=left.indexOf(c);o.src=i<0?'all':'col:'+i;}o.cols=left;}
if(o.src==='fav'&&!Object.values(o.fav||{}).some(Boolean))o.src='all';
if(o.tl==='pk')o.tl='en';if(o.t&&o.t.ram===undefined)o.t={...o.t,ram:o.t.cal&&(!o.days||o.days.ramadan!==0)?1:0};
const z=o.wg&&Object.values(o.wg).find(q=>q&&q.font);if(z&&!o.fw)o.fw=z.font;o.v12=1;return o;};
const grow=u=>{const o={...u};if(u.wg)o.wg=wGrow(u.wg);if(!u.way&&u.slots){const z=u.slots.map(x=>x[0]);if(u.t&&u.t.day){o.way='day';o.mom={fajr:z[1],morning:z[2],maghrib:z[4],night:z[5]};}else if(u.rot&&u.rot.length){const i=(u.cols||[]).findIndex(c=>c.ids.join()===u.rot.join());o.way='list';o.src=i<0?'fav':'col:'+i;o.every=60;}}delete o.slots;delete o.rot;return tidy(ungive(o));};
/* every sourced text once, with the topics and moods it belongs to */
const RL_=(()=>{const m=new Map();const add=(g,l,kind)=>l.forEach(v=>{const id=v.ref;if(!m.has(id))m.set(id,{...v,id,topics:[],moods:[],days:[],mood:g});m.get(id)[kind].push(g);});Object.entries(LB).forEach(([g,l])=>add(g,l,'topics'));Object.entries(MD).forEach(([g,l])=>add(g,l,'moods'));Object.entries(CD).forEach(([g,l])=>add(g,l,'days'));return[...m.values()];})();
const TOP=Object.keys(LB);
const bare=t=>t.normalize('NFD').replace(/[̀-ًͯ-ٰٟۖ-ࣰۭ-ࣲـ]/g,'').replace(/[ٱأإآ]/g,'ا').replace(/ى/g,'ي').replace(/[‘’'`-]/g,'').toLowerCase();
const seek=(v,q)=>{const t=v._t||(v._t=bare([v.ar,v.en,v.bn,v.ref,...v.topics,...v.moods].join(' ')));return bare(q).split(/\s+/).every(k=>t.includes(k));};
const copyOf=(v,s)=>v.ar+'\n\n'+say(v,s).en+'\n\n'+v.ref+'. '+say(v,s).src+(v.gr?'. '+v.gr+' according to HadeethEnc.com':'')+(say(v,s).note?'\n\n'+say(v,s).note:'');
/* on a day of the Islamic calendar the reflection is one that names the day */
const today4=s=>{const o=facts().occ,l=o&&CD[o[0]];return l&&dayOn(s)?l[o[1]%l.length]:RL_.filter(v=>v.topics.length)[dayNo()%RL_.filter(v=>v.topics.length).length];};

/* ---- how a widget is shown ---- */
/* with large text the words are bigger, stand on a panel and are never see-through */
const seen=(z,s)=>s.t.big?{...z,sc:Math.min(200,Math.round(z.sc*1.25)),op:Math.max(65,z.op),tr:0}:{...z,tr:z.tr||0};
/* in Ramadan mode two widgets come and go by themselves, unless the person already has them */
const guests=(s,g)=>{if(!s.t.ram)return{soon:[],month:[]};const taken=Object.values(g).filter(z=>z.on).map(z=>z.x+' '+z.y),p=['tr','br','bl','tl','tc','bc','mr','ml'].find(k=>{const q=spot(k);return!taken.includes(q.x+' '+q.y);})||'tr',z=k=>g[k]&&g[k].on?[]:[{...wNew(p,{op:40}),kind:k}];return{soon:z('ramadan'),month:z('fasting')};};
const FA=[['amiri','Amiri Quran'],['scheherazade','Scheherazade']],FB=[['tiro','Tiro'],['hind','Hind Siliguri'],['noto','Noto Serif']],FW=[['classic','Riwaq'],['serif','Playfair'],['garamond','Garamond'],['sans','Inter'],['figtree','Figtree']];
/* what the prayer and fasting widgets say */
const times=s=>{const f=facts(),t=hm(),i=f.pr.findIndex(x=>x[1]>t),n=f.pr[i<0?0:i]||['',''],q=(f.fast||[]).length?f.fast:[['','']],late=t>=q[0][1],z=late&&q[1]||q[0];return{np:{n:n[0],t:tt(s,n[1])},prs:f.pr.map((x,k)=>({n:x[0],t:tt(s,x[1]),on:k===(i<0?0:i)?1:0})),paAll:s.pa==='all',paOne:s.pa!=='all',fst:{a:tt(s,z[0]),b:tt(s,z[1]),d:late?'Tomorrow':'Today'}};};
const PA=[['next','Next one'],['all','All five']];
/* ---- the questions of the first start, asked again from Settings whenever the person wants ---- */
const TASTE=[['nature','Nature','gp_mossbridge',x=>NATURE.test(x.cat)],['mosque','Mosques','gp_hillburgundy',x=>BUILT.test(x.cat)||/mosque|courtyard|dome|minaret/.test(x.tags)],['night','Night sky','gp_silvermoon',x=>skyN(x)||/stars|moon/.test(x.tags)],['paint','Paintings','gp_lavenderdome',x=>has(x,'painting')],['pattern','Patterns','gp_rosettes',x=>/^Islamic Geometry|^Arabic Calligraphy/.test(x.cat)],['plain','Simple and empty','gp_blushmoon',x=>has(x,'minimal')]];
const tasteOn=s=>TASTE.filter(q=>(s.taste||{})[q[0]]),liked=(s,x)=>{const l=tasteOn(s);return!l.length||l.some(q=>q[3](x));},likedFirst=(s,l)=>[...l.filter(x=>liked(s,x)),...l.filter(x=>!liked(s,x))];
const tasteSet=(s,S)=>TASTE.map(([k,n,id])=>({n,label:n,t:(W.find(x=>x.id===id)||W[0]).t,on:!!(s.taste||{})[k],pick:()=>S(p=>({taste:{...p.taste,[k]:(p.taste||{})[k]?0:1}}))}));
/* the wallpaper for a mood, from the kinds the person likes */
const firstFor=s=>{const l=board(s.mood,'any','');const q=l.filter(x=>liked(s,x));return q.find(x=>/^(pl|gp)_/.test(x.id))||q[0]||l[0]||W[0];};
/* draws the person's photo as they chose: zoom, place, darker or softer */
function drawPhoto(cv,p,e,w,h){const g=cv.getContext('2d');cv.width=w;cv.height=h;const k=Math.max(w/p.naturalWidth,h/p.naturalHeight)*e.z/100,sw=w/k,sh=h/k,sx=(p.naturalWidth-sw)*e.x/100,sy=(p.naturalHeight-sh)*e.y/100;g.imageSmoothingQuality='high';
if(e.b){const t=document.createElement('canvas'),n=Math.max(18,Math.round(w/(1+e.b*w/9000)));t.width=n;t.height=Math.max(10,Math.round(n*h/w));const q=t.getContext('2d');q.imageSmoothingQuality='high';q.drawImage(p,sx,sy,sw,sh,0,0,t.width,t.height);const u=document.createElement('canvas');u.width=Math.min(w,t.width*3);u.height=Math.min(h,t.height*3);const o=u.getContext('2d');o.imageSmoothingQuality='high';o.drawImage(t,0,0,u.width,u.height);g.drawImage(u,0,0,w,h);}else g.drawImage(p,sx,sy,sw,sh,0,0,w,h);
if(e.d){g.fillStyle='rgba(4,12,10,'+e.d/100+')';g.fillRect(0,0,w,h);}}
/* six themes to begin with. The rest are in Appearance */
/* the fonts step shows an ayah with both meanings, so that every font can be seen */
const fontV=(s,v)=>{const l=vlist(s),q=l.find(x=>x.k!=='Hadith'&&x.bn)||RL_.filter(x=>x.k!=='Hadith'&&x.bn&&brief(x)).map(x=>say(x,s))[0]||v,o=RL_.find(x=>x.id===q.ref)||q;return s.tl==='bn'?{...q,twoE:o.en}:{...q,twoB:o.bn};};
const setupLogos=(s,S,l)=>l.map(i=>({...logo({...s,icon:i,glow:0}),n:i===1?'Original':LGC[i][0],on:s.icon===i,pick:()=>S({icon:i})}));
const fontRow=(s,S,l,k)=>l.map(([v,n])=>({v,n,on:s[k]===v,pick:()=>S({[k]:v})}));
const setupThemes=(s,S)=>[...THL,...GTL].map(h=>{const k=h.id;return{n:h.label,pvb:h.bgi||h.bg,sf:h.sf,tx:h.tx,ac:h.ac,on:s.theme===k,pick:()=>S({theme:k,accent:'theme'})};});
