// Target frame for the 2.0 look. Everything here is a bake-time technique:
// layered sprites, multiply grading, silhouettes cast as shadows, strip
// reflections. No shader is needed at run time.
const W=1600,H=1000;
const LIGHTS={
 dusk:{sky:['#4a5f8c','#9c86a0','#e8a68a','#f7cf9a'],sun:[395,392,'#fff0c4',34],amb:'#e9b394',shade:'#6a5b86',haze:'#eeb496',sea:['#e0a58c','#7d7f9a','#2d4866','#1c3350'],lit:.9,lamp:1,shadow:'#3a2f55',sh:.34,sk:1.5,cloud:['#f9c9a4','#a27f9b'],stars:0},
 noon:{sky:['#5f9cc4','#8fbfd6','#c4dfe2','#eef0e0'],sun:[300,92,'#fffbe6',30],amb:'#fff8ea',shade:'#93a8c4',haze:'#cfe3e6',sea:['#a9d0d6','#5fa3b4','#2f7690','#1d5670'],lit:0,lamp:0,shadow:'#2b3f5c',sh:.28,sk:.45,cloud:['#ffffff','#c3d6e2'],stars:0},
 night:{sky:['#0f1a36','#1b2d50','#2f4768','#4e6580'],sun:[430,72,'#f3efd9',20],amb:'#5c76a8',shade:'#1f2c55',haze:'#3a5376',sea:['#466180','#274161','#152a49','#0b1a33'],lit:1,lamp:1,shadow:'#070d20',sh:.4,sk:.5,cloud:['#4d6484','#2a3e60'],stars:1}};
const hx=c=>[1,3,5].map(i=>parseInt(c.slice(i,i+2),16));
const mix=(a,b,t)=>{a=hx(a);b=hx(b);return '#'+a.map((v,i)=>Math.round(v+(b[i]-v)*t).toString(16).padStart(2,'0')).join('')};
const al=(c,a)=>{const[r,g,b]=hx(c);return `rgba(${r},${g},${b},${a})`};
function rng(s){return()=>{s|=0;s=s+0x6D2B79F5|0;let t=Math.imul(s^s>>>15,1|s);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296}}
function drawHarbour(cv,name){
 const L=LIGHTS[name],S=cv.width/W,R=rng(7);
 const mk=()=>{const c=document.createElement('canvas');c.width=cv.width;c.height=cv.height;const x=c.getContext('2d');x.scale(S,S);return x};
 const G=cv.getContext('2d');G.setTransform(S,0,0,S,0,0);
 const poly=(g,p,f)=>{g.beginPath();p.forEach((q,i)=>i?g.lineTo(q[0],q[1]):g.moveTo(q[0],q[1]));g.closePath();g.fillStyle=f;g.fill()};
 const lin=(g,x0,y0,x1,y1,...c)=>{const l=g.createLinearGradient(x0,y0,x1,y1);c.forEach((k,i)=>l.addColorStop(i/(c.length-1),k));return l};
 const rad=(g,x,y,r,c,a)=>{const l=g.createRadialGradient(x,y,0,x,y,r);l.addColorStop(0,al(c,a));l.addColorStop(.35,al(c,a*.38));l.addColorStop(1,al(c,0));g.fillStyle=l;g.fillRect(x-r,y-r,2*r,2*r)};
 const put=(l,g=G)=>{g.save();g.setTransform(1,0,0,1,0,0);g.drawImage(l.canvas,0,0);g.restore()};
 // grade a layer: light from the left, cool shade to the right and down, air with depth
 const grade=(g,depth)=>{g.save();g.globalCompositeOperation='source-atop';g.globalCompositeOperation='multiply';
  const t=mk();put(g,t);t.globalCompositeOperation='source-in';t.fillStyle=lin(t,0,200,W,900,L.amb,mix(L.amb,L.shade,.5));t.fillRect(0,0,W,H);put(t,g);
  g.globalCompositeOperation='source-atop';g.fillStyle=al(L.haze,depth);g.fillRect(0,0,W,H);g.restore()};
 // brush texture inside a shape's own pixels
 const daub=(g,x,y,w,h,c,n,a,r)=>{g.save();g.globalCompositeOperation='source-atop';for(let i=0;i<n;i++){g.fillStyle=al(c,a*R());g.beginPath();g.ellipse(x+R()*w,y+R()*h,r*(1+R()*3),r*(.3+R()*.5),(R()-.5)*.3,0,7);g.fill()}g.restore()};
 const lampsAt=[];
 const cut=g=>{g.save();g.globalCompositeOperation='destination-out';g.fillStyle='#000';g.fillRect(0,692,W,H);g.restore()};

 // ---- sky
 G.fillStyle=lin(G,0,0,0,440,...L.sky);G.fillRect(0,0,W,H);
 if(L.stars)for(let i=0;i<150;i++){G.fillStyle=al('#f4f0dc',.25+R()*.6);G.beginPath();G.arc(R()*W,(R()**1.5)*340,.5+R()*1.1,0,7);G.fill()}
 const[sx,sy,sc,sr]=L.sun;rad(G,sx,sy,name=='dusk'?430:260,sc,name=='night'?.25:.75);
 G.fillStyle=sc;G.beginPath();G.arc(sx,sy,sr,0,7);G.fill();
 const cloud=(cx,cy,w,h,a)=>{const g=mk();g.filter=`blur(${3*S}px)`;for(let i=0;i<34;i++){const u=R()*2-1,v=(1-u*u);const x=cx+u*w,y=cy-R()*h*v,r=h*(.22+.42*v*R());g.fillStyle=L.cloud[1];g.beginPath();g.ellipse(x,y+r*.25,r*1.9,r*.8,0,0,7);g.fill();}
  g.globalCompositeOperation='source-atop';for(let i=0;i<30;i++){const u=R()*2-1;g.fillStyle=al(L.cloud[0],.5);g.beginPath();g.ellipse(cx+u*w,cy-h*.6-(1-u*u)*h*.35,h*.7,h*.32,0,0,7);g.fill()}
  G.globalAlpha=a;put(g);G.globalAlpha=1};
 cloud(560,150,250,44,.72);cloud(1010,86,300,36,.6);cloud(180,250,190,24,.6);cloud(730,300,220,15,.6);
 // ---- open sea
 const HZ=430;G.fillStyle=lin(G,0,HZ,0,H,...L.sea);G.fillRect(0,HZ,W,H-HZ);
 // ---- far headland + lighthouse
 let g=mk();const curve=(g,pts,f)=>{g.beginPath();g.moveTo(...pts[0]);for(let i=1;i<pts.length-1;i++){const m=[(pts[i][0]+pts[i+1][0])/2,(pts[i][1]+pts[i+1][1])/2];g.quadraticCurveTo(...pts[i],...m)}g.lineTo(...pts.at(-1));g.lineTo(pts.at(-1)[0],H);g.lineTo(pts[0][0],H);g.closePath();g.fillStyle=f;g.fill()};
 g.save();g.beginPath();g.rect(0,0,W,HZ+2);g.clip();curve(g,[[380,432],[520,400],[700,352],[900,330],[1200,300],[1600,240]],'#7f9486');curve(g,[[0,398],[60,392],[130,404],[190,428],[230,434]],'#8a9a8c');g.restore();grade(g,.62);put(g);
 g=mk();curve(g,[[455,694],[520,640],[590,560],[660,470],[770,384],[930,300],[1120,226],[1330,170],[1500,150],[1600,158]],'#6e8f62');
 daub(g,620,140,1000,330,'#4d7250',420,.34,11);daub(g,620,140,1000,330,'#b3bd76',260,.28,9);
 // field hedges on the far slope
 g.globalCompositeOperation='source-atop';g.strokeStyle='#45664a';g.lineWidth=5;[[900,330,1500,190],[1040,400,1600,260],[1180,215,1330,330],[1420,170,1540,300]].forEach(p=>{g.beginPath();g.moveTo(p[0],p[1]);g.quadraticCurveTo((p[0]+p[2])/2,(p[1]+p[3])/2+18,p[2],p[3]);g.stroke()});g.globalCompositeOperation='source-over';
 grade(g,.3);cut(g);put(g);
 const windows=[];
 const win=(g,x,y,w,h,lit)=>{g.fillStyle='#efe6d4';g.fillRect(x-1.6,y-1.6,w+3.2,h+3.2);g.fillStyle=lin(g,x,y,x+w,y+h,'#5b7288','#2f4256');g.fillRect(x,y,w,h);g.fillStyle='#efe6d4';g.fillRect(x+w/2-.7,y,1.4,h);g.fillRect(x,y+h*.45,w,1.3);g.fillStyle='rgba(40,30,40,.35)';g.fillRect(x-2.5,y+h+1.6,w+5,2);if(lit)windows.push([x,y,w,h])};
 const WALL=['#efe3cc','#e2c9a6','#d98f74','#e9d9b4','#a9bfc0','#f1ece0','#c9a07c','#d7b8a4'],ROOF=['#a8503c','#8d4437','#56687a','#7a5a4b','#b5653f','#4c5b66'];
 const house=(g,x,b,w,h,o={})=>{const wall=o.wall||WALL[R()*WALL.length|0],roof=o.roof||ROOF[R()*ROOF.length|0],rh=o.rh||w*(.5+R()*.18),t=b-h,gable=o.gable??R()<.5;
  // contact shade on the ground
  g.fillStyle='rgba(45,40,60,.3)';g.beginPath();g.ellipse(x+w*.56,b+1,w*.62,h*.05+2,0,0,7);g.fill();
  const ch=(cx,cy)=>{g.fillStyle='#8a5644';g.fillRect(cx,cy,w*.1,rh*.55);g.fillStyle='rgba(40,25,45,.35)';g.fillRect(cx+w*.06,cy,w*.04,rh*.55);g.fillStyle='#5f3d35';g.fillRect(cx-1.5,cy-3,w*.1+3,4)};
  ch(x+w*(gable?.7:.16),t-rh*.92);
  g.fillStyle=lin(g,x,0,x+w,0,mix(wall,'#ffffff',.16),wall,mix(wall,'#5b4a66',.26));g.fillRect(x,t,w,h);
  if(gable)poly(g,[[x,t+1],[x+w/2,t-rh],[x+w,t+1]],lin(g,x,0,x+w,0,mix(wall,'#ffffff',.14),mix(wall,'#5b4a66',.24)));
  // weathering, plinth
  for(let i=0;i<w*h/160;i++){g.fillStyle=al('#6d5a55',.05+R()*.07);g.fillRect(x+R()*w*.93,t+R()*h*.94,2+R()*w*.07,1+R()*2)}
  g.fillStyle=al('#4b4152',.3);g.fillRect(x,b-h*.07,w,h*.07);
  const e=w*.07;
  if(gable){ // two roof planes seen on edge
   poly(g,[[x-e,t+e*.8],[x+w/2,t-rh-e*.5],[x+w/2,t-rh+w*.09],[x-e*.3,t+e*1.7]],mix(roof,'#ffd9a8',.22));
   poly(g,[[x+w+e,t+e*.8],[x+w/2,t-rh-e*.5],[x+w/2,t-rh+w*.09],[x+w+e*.3,t+e*1.7]],mix(roof,'#2a2140',.28));
   g.fillStyle='rgba(45,32,60,.22)';poly(g,[[x,t+e*1.9],[x+w/2,t-rh+w*.1],[x+w,t+e*1.9],[x+w,t+e*2.9],[x+w/2,t-rh+w*.17],[x,t+e*2.9]],'rgba(45,32,60,.2)');
   if(w>34)win(g,x+w*.42,t-rh*.36,w*.16,w*.2,R()<.6);
  }else{ // roof slope facing us, tiled
   const rp=[[x-e,t+e*.7],[x+w*.1,t-rh*.82],[x+w*.9,t-rh*.82],[x+w+e,t+e*.7]];poly(g,rp,lin(g,x,t-rh,x+w,t,mix(roof,'#ffd9a8',.26),roof,mix(roof,'#2a2140',.3)));
   g.save();g.beginPath();rp.forEach((q,i)=>i?g.lineTo(...q):g.moveTo(...q));g.clip();const st=Math.max(3.2,w*.055);for(let y=t-rh*.82;y<t+e;y+=st){g.strokeStyle='rgba(40,22,40,.26)';g.lineWidth=.9;g.beginPath();g.moveTo(x-e,y);g.lineTo(x+w+e,y);g.stroke();for(let k=x-e;k<x+w+e;k+=st*1.25)if(R()<.4){g.fillStyle=al(R()<.5?'#ffd9b0':'#2c1c33',.16);g.fillRect(k+(((y/st)|0)%2)*st*.6,y+.5,st*1.1,st-1)}}g.restore();
   g.fillStyle='rgba(45,32,60,.26)';g.fillRect(x,t+e*.7,w,h*.07);
   if(w>58&&R()<.7){const dx=x+w*.38,dw=w*.24,dy=t-rh*.12;g.fillStyle=wall;g.fillRect(dx,dy-dw*.7,dw,dw*.75);poly(g,[[dx-3,dy-dw*.66],[dx+dw/2,dy-dw*1.25],[dx+dw+3,dy-dw*.66]],mix(roof,'#2a2140',.12));win(g,dx+dw*.25,dy-dw*.55,dw*.5,dw*.45,R()<.7)}
  }
  const cols=Math.max(2,Math.round(w/27)),fl=Math.max(1,Math.round(h/44)),dc=o.shop?-1:(R()*cols|0);
  for(let f=0;f<fl;f++)for(let c=0;c<cols;c++){const cw=w/cols,wx=x+cw*(c+.5),fy=t+h*(f+.2)/fl,wh=h/fl*.44;
   if(f==fl-1&&c==dc){const dh=Math.min(h/fl*.74,h*.8);g.fillStyle='#efe6d4';g.fillRect(wx-cw*.22,b-dh-2,cw*.44,dh+2);g.fillStyle=['#2f5b62','#7a3a35','#34507a','#56663c'][R()*4|0];g.fillRect(wx-cw*.17,b-dh,cw*.34,dh);g.fillStyle='#c9b9a0';g.fillRect(wx-cw*.28,b-2,cw*.56,3)}
   else if(!(o.shop&&f==fl-1)){win(g,wx-cw*.17,fy,cw*.34,wh,R()<.62);if(w>70&&R()<.45){for(let i=0;i<9;i++){g.fillStyle=['#5d7d4a','#486a42','#d2605a','#e7b0a4'][R()*4|0];g.beginPath();g.arc(wx-cw*.18+R()*cw*.36,fy+wh+1-R()*3,1.8,0,7);g.fill()}}}}
  if(o.shop){const sh=h/fl*.62,sy=b-sh-4;g.fillStyle=o.shop;g.fillRect(x+w*.04,sy-19,w*.92,sh+23);g.fillStyle='#f0e6d2';g.font=`600 ${Math.min(13,w*.1)}px "LXGW WenKai","Noto Serif SC",serif`;g.textAlign='center';g.fillText(o.sign||'',x+w/2,sy-4);win(g,x+w*.1,sy+4,w*.34,sh*.68,true);win(g,x+w*.72,sy+4,w*.2,sh*.68,true);g.fillStyle=mix(o.shop,'#1a1426',.45);g.fillRect(x+w*.5,sy+4,w*.16,sh);
   const n=8,aw=w*1.02/n,ay=sy+2;for(let i=0;i<n;i++){poly(g,[[x-w*.01+i*aw,ay],[x-w*.01+(i+1)*aw,ay],[x-w*.03+(i+1)*aw*1.03,ay+15],[x-w*.03+i*aw*1.03,ay+15]],i%2?'#f2e8d5':o.awn||'#b94f43');}g.fillStyle='rgba(40,28,55,.2)';g.fillRect(x+w*.02,ay+15,w*.96,8)}
 };
 const tree=(g,x,b,r,c='#5b7f52')=>{g.fillStyle='rgba(40,38,55,.26)';g.beginPath();g.ellipse(x+r*.5,b,r*1.1,r*.2,0,0,7);g.fill();g.strokeStyle='#5e4a40';g.lineWidth=r*.17;g.beginPath();g.moveTo(x,b);g.quadraticCurveTo(x+r*.1,b-r*.6,x-r*.03,b-r*1.2);g.stroke();
  for(const[k,a]of[[mix(c,'#22304a',.42),1],[c,.95],[mix(c,'#f2d98a',.42),.85]]){const n=k==c?26:20,off=k==c?0:(k==mix(c,'#22304a',.42)?r*.2:-r*.24);for(let i=0;i<n;i++){const u=R()*6.28,d=Math.sqrt(R())*r*(off<0?.62:.86);g.fillStyle=al(k,a);g.beginPath();g.ellipse(x+Math.cos(u)*d+off,b-r*1.55+Math.sin(u)*d*.86+off,r*.23*(.6+R()),r*.17*(.6+R()),R()*3,0,7);g.fill()}}};
 // ---- the town climbs the hill: five terraces, each its own layer of air
 const smoke=[];
 [[1010,336,.4,.24,46],[900,398,.52,.17,52],[800,470,.66,.11,60],[720,560,.84,.05,72]].forEach(([x0,y0,k,air,step],n)=>{
  const g=mk(),slope=.13-.022*n,base=x=>y0-(x-x0)*slope;
  curve(g,[[x0-190,base(x0)+190],[x0-110,base(x0)+70],[x0-30,base(x0)+10],[x0+140,base(x0+140)],[1300,base(1300)],[1620,base(1620)]],['#7c9a63','#7a965f','#73905b','#6c8a57'][n]);
  daub(g,x0-100,base(1600)-10,W-x0+100,260,'#4c6d47',150,.3,10);daub(g,x0-100,base(1600)-10,W-x0+100,260,'#c0c07a',90,.25,8);
  for(let x=x0+20;x<1600;){const w=step*(1+R()*.55)*1.02,h=(66+R()*46)*k*1.12;if(R()<.17){tree(g,x+w*.4,base(x)+4,24*k+R()*8,R()<.3?'#a98a45':undefined);x+=w*.75;continue}
   house(g,x,base(x+w/2)+5,w,h);if(R()<.4)smoke.push([x+w*.2,base(x)-h-w*.6,k]);x+=w+(R()<.5?1:9*k)}
  // terrace wall
  g.strokeStyle='#b7a793';g.lineWidth=7*k;g.beginPath();g.moveTo(x0-20,base(x0)+13);g.lineTo(1620,base(1620)+13);g.stroke();g.strokeStyle='rgba(60,45,65,.35)';g.lineWidth=2;g.beginPath();g.moveTo(x0-20,base(x0)+13+4*k);g.lineTo(1620,base(1620)+13+4*k);g.stroke();
  for(let x=x0;x<1620;x+=14+R()*26)if(R()<.6){g.fillStyle=mix('#4e7049','#a7ab62',R());g.beginPath();g.ellipse(x,base(x)+10+R()*6,7*k+R()*8*k,5*k+R()*4*k,0,0,7);g.fill()}
  grade(g,air*(name=='noon'?.9:1.1));lights(g);cut(g);put(g)});
 function lights(g){for(const[x,y,w,h]of windows.splice(0)){if(!L.lit)continue;g.fillStyle=lin(g,x,y,x,y+h,'#ffe3a0','#f6a850');g.globalAlpha=L.lit;g.fillRect(x,y,w,h);g.fillStyle='rgba(120,60,30,.55)';g.fillRect(x+w/2-.7,y,1.4,h);g.fillRect(x,y+h*.45,w,1.3);g.globalAlpha=1;g.save();g.globalCompositeOperation='screen';rad(g,x+w/2,y+h/2,w*2.4+4,'#ffab4e',.42);g.restore()}}
 for(const[x,y,k]of smoke){G.save();G.filter=`blur(${3*S}px)`;for(let i=0;i<9;i++){G.fillStyle=al(mix(L.cloud[0],L.haze,.4),.2*(1-i/10));G.beginPath();G.ellipse(x+i*i*.7*k,y-i*11*k,(3+i*2)*k,(3+i*1.7)*k,0,0,7);G.fill()}G.restore()}
 // ---- point with the lighthouse, left
 g=mk();poly(g,[[70,560],[96,512],[150,494],[215,490],[268,506],[300,540],[330,566],[200,580]],'#8a8074');daub(g,60,485,280,100,'#4c4652',130,.4,8);daub(g,60,485,280,60,'#d9c7a5',60,.4,7);
 g.fillStyle='#6f8b58';g.beginPath();g.ellipse(182,496,62,11,0,0,7);g.fill();
 {const lx=182,b=494,t=300;poly(g,[[lx-25,b],[lx-15,t],[lx+15,t],[lx+25,b]],lin(g,lx-25,0,lx+25,0,'#fffaf0','#efe4d2','#a79aa6'));[[.2,.36],[.56,.72]].forEach(([a,c])=>{const q=v=>[25-10*v,b-(b-t)*v],[wa,ya]=q(a),[wc,yc]=q(c);poly(g,[[lx-wa,ya],[lx-wc,yc],[lx+wc,yc],[lx+wa,ya]],lin(g,lx-25,0,lx+25,0,'#cf5c48','#b04538','#743040'))});g.fillStyle='#3f3c4c';g.fillRect(lx-22,t-6,44,7);g.fillStyle='#58636f';g.fillRect(lx-11,t-32,22,26);g.strokeStyle='#3f3c4c';g.lineWidth=1.5;for(let i=-20;i<=20;i+=8){g.beginPath();g.moveTo(lx+i,t-6);g.lineTo(lx+i,t-16);g.stroke()}g.beginPath();g.moveTo(lx-21,t-16);g.lineTo(lx+21,t-16);g.stroke();g.fillStyle='#a8483c';g.beginPath();g.moveTo(lx-15,t-32);g.quadraticCurveTo(lx,t-54,lx+15,t-32);g.fill();g.fillStyle='#3b3340';g.fillRect(lx-5,b-22,10,22);win(g,lx-4,b-70,8,12,true);win(g,lx-4,b-130,7,11,true)}
 house(g,215,500,46,28,{wall:'#f1ece0',roof:'#8d4437',gable:false});
 grade(g,.17);lights(g);put(g);
 if(L.lit){G.save();G.globalCompositeOperation='screen';rad(G,182,282,110,'#ffd98a',.95);const b=G.createLinearGradient(182,282,760,215);b.addColorStop(0,al('#ffe9b0',name=='night'?.5:.3));b.addColorStop(1,al('#ffe9b0',0));poly(G,[[182,280],[780,170],[780,268],[182,285]],b);G.restore()}
 // ---- quay: the front street
 g=mk();const Q=690,E=800;
 poly(g,[[470,Q-8],[1600,Q-30],[1600,E+4],[430,E],[404,E-20]],lin(g,0,Q,0,E,'#cbb596','#d8c5a6'));
 daub(g,404,Q-30,1200,130,'#8f7a6c',170,.2,9);daub(g,404,Q-30,1200,130,'#f3e4c4',150,.3,8);
 g.save();g.globalCompositeOperation='source-atop';g.strokeStyle='rgba(90,70,75,.2)';g.lineWidth=1;for(let r=0;r<9;r++){const y=Q+2+r*r*1.35+r*2;g.beginPath();g.moveTo(400,y);g.lineTo(1600,y-14+r*1.6);g.stroke();for(let x=400+(r%2)*20;x<1600;x+=26+r*5){g.beginPath();g.moveTo(x,y-(x-400)*.011);g.lineTo(x-4,y+3+r*2.6-(x-400)*.011);g.stroke()}}g.restore();
 // quay wall
 poly(g,[[404,E-20],[430,E],[1600,E+4],[1600,E+52],[432,E+48],[406,E+16]],lin(g,0,E,0,E+52,'#a8957f','#6b5e63'));g.fillStyle='#e6d6b8';poly(g,[[402,E-21],[430,E-3],[1600,E],[1600,E+8],[430,E+6],[402,E-13]],'#e6d6b8');
 for(let r=0;r<3;r++)for(let x=434+(r%2)*22;x<1600;x+=40+R()*14){g.fillStyle=al(R()<.5?'#3d3447':'#e8d3ae',.08+R()*.12);g.fillRect(x,E+10+r*13,36,11)}
 for(let x=440;x<1600;x+=7){g.fillStyle=al(mix('#3f5a45','#26394a',R()),.55);g.fillRect(x,E+38+R()*5,7,14)}
 grade(g,0);put(g);
 // ---- front row of shops, on the quay
 g=mk();const b=x=>Q+4-(x-470)*.018;
 house(g,560,b(560),132,122,{wall:'#f1ece0',roof:'#56687a',gable:true,shop:'#2f4d63',sign:'锚 酒 馆',awn:'#d9a441',rh:78});
 house(g,700,b(700),104,92,{wall:'#d98f74',roof:'#8d4437',gable:false});
 house(g,836,b(836),142,104,{wall:'#e9d9b4',roof:'#a8503c',gable:false,shop:'#7a3a35',sign:'海 港 面 包 房',awn:'#b94f43'});
 tree(g,1012,b(1012)+4,40);
 house(g,1060,b(1060),96,128,{wall:'#a9bfc0',roof:'#4c5b66',gable:true});
 house(g,1160,b(1160),128,96,{wall:'#efe3cc',roof:'#b5653f',gable:false});
 house(g,1318,b(1318),150,134,{wall:'#f1ece0',roof:'#7a5a4b',gable:true,shop:'#4b6350',sign:'船 具 铺',awn:'#4b6350',rh:92});
 house(g,1476,b(1476),140,104,{wall:'#c9a07c',roof:'#8d4437',gable:false});
 g.fillStyle='rgba(50,38,62,.2)';poly(g,[[560,b(560)],[1600,b(1600)],[1600,b(1600)+16],[575,b(560)+14]],'rgba(50,38,62,.24)');
 grade(g,0);lights(g);put(g);
 // ---- props and people; every one casts its own silhouette
 const cast=(draw,x,y)=>{const s=mk();draw(s);const t=mk();t.save();t.transform(1,0,-L.sk,-.3,x+L.sk*y-0,y*1.3);t.translate(-x,0);put2(s,t);t.restore();function put2(a,q){q.save();q.scale(1/S,1/S);q.drawImage(a.canvas,0,0);q.restore()}
  t.globalCompositeOperation='source-in';t.fillStyle=L.shadow;t.fillRect(0,0,W,H);G.save();G.globalAlpha=L.sh;G.filter=`blur(${1.2*S}px)`;G.beginPath();G.rect(404,Q-20,W,E-Q+20);G.clip();put(t);G.restore();
  grade(s,0);put(s)};
 const lamp=(x,y,h=120)=>{cast(g=>{g.strokeStyle='#34384a';g.lineWidth=4;g.beginPath();g.moveTo(x,y);g.lineTo(x,y-h);g.stroke();g.fillStyle='#34384a';g.fillRect(x-7,y-7,14,7);g.fillRect(x-5,y-h*.45,10,3);poly(g,[[x-7,y-h],[x+7,y-h],[x+10,y-h-20],[x-10,y-h-20]],'#dfe3da');poly(g,[[x-13,y-h-19],[x+13,y-h-19],[x,y-h-30]],'#34384a')},x,y);lampsAt.push([x,y-h-10,y])};
 [500,812,1036,1300,1560].forEach(x=>lamp(x,722-(x-470)*.012));
 // people: about six heads tall, weight on one leg, drawn with curves
 const person=(x,y,h,o)=>{const f=o.f||1;cast(g=>{g.save();g.translate(x,y);g.scale(f*h/100,h/100);g.lineCap=g.lineJoin='round';const sk=o.skin||'#d9a17c',co=o.coat,dk=mix(co,'#241a38',.34),lt=mix(co,'#ffe2b0',.28),pn=o.pants||'#3b4256';
   const limb=(p,w,c)=>{g.strokeStyle=c;g.lineWidth=w;g.beginPath();g.moveTo(...p[0]);g.quadraticCurveTo(...p[1],...p[2]);g.stroke()};
   const sit=o.sit,by=sit?20:0;g.translate(0,by);
   if(sit){limb([[-3,-40],[14,-42],[17,-22]],8.5,mix(pn,'#111524',.3));limb([[17,-22],[17,-12],[18,-22]],7,pn);limb([[1,-40],[17,-40],[20,-20]],8.5,pn)}
   else{limb([[3,-44],[6,-24],[o.walk?14:5,-3]],8,mix(pn,'#111524',.35));limb([[-3,-44],[-5,-24],[o.walk?-12:-4,-3]],8.4,pn);g.fillStyle='#2b2632';[[o.walk?16:7,-2],[o.walk?-10:-2,-1.5]].forEach(q=>{g.beginPath();g.ellipse(q[0],q[1],5.5,2.6,0,0,7);g.fill()})}
   // far arm
   limb(o.armB||[[7,-71],[13,-60],[10,-48]],6,dk);
   // coat
   g.beginPath();g.moveTo(-6,-77);g.bezierCurveTo(-13,-74,-12,-60,-12,o.skirt?-28:-40);g.quadraticCurveTo(0,o.skirt?-23:-36,12,o.skirt?-28:-40);g.bezierCurveTo(12,-60,13,-74,6,-77);g.closePath();g.fillStyle=co;g.fill();
   g.save();g.clip();g.fillStyle=al('#241a38',.3);g.beginPath();g.ellipse(13,-54,9,32,.1,0,7);g.fill();g.fillStyle=al('#ffe9bf',.34);g.beginPath();g.ellipse(-12,-62,5,20,.1,0,7);g.fill();if(o.apron){g.fillStyle='#f3ead8';g.fillRect(-1,-66,11,40)}if(o.strap){g.strokeStyle='#6d4632';g.lineWidth=2;g.beginPath();g.moveTo(-9,-76);g.lineTo(11,-48);g.stroke()}g.restore();
   if(o.scarf){limb([[-6,-78],[0,-74],[7,-78]],5.4,o.scarf);limb([[4,-76],[8,-70],[6,-63]],4,o.scarf)}else limb([[0,-80],[1,-78],[1,-76]],5,mix(sk,'#5a3040',.2));
   // near arm + hand
   const A=o.arm||[[-8,-72],[-14,-60],[-10,-47]];limb(A,6.4,mix(co,'#ffe2b0',.1));g.fillStyle=sk;g.beginPath();g.arc(A[2][0],A[2][1],2.9,0,7);g.fill();
   // head, turned three-quarter to its right
   g.fillStyle=mix(sk,'#4a2438',.22);g.beginPath();g.ellipse(-3,-87,2,2.8,0,0,7);g.fill();g.fillStyle=sk;g.beginPath();g.ellipse(1,-88,7.4,8.6,0,0,7);g.fill();g.save();g.clip();g.fillStyle=al('#e0604a',.24);g.beginPath();g.arc(5,-85,2.6,0,7);g.fill();g.fillStyle=al('#4a2438',.15);g.beginPath();g.ellipse(-6,-84,5,9,0,0,7);g.fill();g.restore();
   g.fillStyle=mix(sk,'#b5503c',.3);g.beginPath();g.ellipse(8.2,-87,1.8,1.5,0,0,7);g.fill();g.fillStyle='#2a1d28';[[2.6,-89],[6.4,-89]].forEach(q=>{g.beginPath();g.ellipse(q[0],q[1],.85,1.25,0,0,7);g.fill()});g.strokeStyle='#7a3a3a';g.lineWidth=.9;g.beginPath();g.moveTo(3.4,-83.6);g.quadraticCurveTo(5,-82.4,6.6,-84);g.stroke();
   const hr=o.hair||'#3a2a2c';g.fillStyle=hr;g.beginPath();g.moveTo(8,-92);g.bezierCurveTo(8,-101,-9,-101,-8,-88);if(o.long)g.bezierCurveTo(-11,-78,-9,-72,-5,-72);g.bezierCurveTo(-3,-80,-4,-88,-1,-92);g.quadraticCurveTo(4,-91,8,-92);g.fill();if(o.bun){g.beginPath();g.arc(-7,-97,3.8,0,7);g.fill()}
   if(o.beard){g.fillStyle=o.beard;g.beginPath();g.moveTo(-3,-86);g.quadraticCurveTo(-1,-74,5,-76);g.quadraticCurveTo(9,-79,8,-84.5);g.quadraticCurveTo(4,-86,-3,-86);g.fill()}
   if(o.hat=='cap'){g.fillStyle=o.hc;g.beginPath();g.moveTo(-8,-92);g.bezierCurveTo(-9,-101,8,-101,8,-92);g.closePath();g.fill();g.fillStyle=mix(o.hc,'#1a1428',.3);g.beginPath();g.ellipse(9,-92,5,1.5,.1,0,7);g.fill()}
   if(o.hat=='brim'){g.fillStyle=o.hc;g.beginPath();g.ellipse(0,-93,13,2.6,-.06,0,7);g.fill();g.beginPath();g.moveTo(-7,-93);g.bezierCurveTo(-7,-103,7,-103,7,-93);g.fill();g.fillStyle=mix(o.hc,'#1a1428',.4);g.fillRect(-7,-95.5,14,1.8)}
   if(o.hat=='knit'){g.fillStyle=o.hc;g.beginPath();g.moveTo(-8,-91);g.bezierCurveTo(-9,-103,8,-103,8,-91);g.closePath();g.fill();g.fillStyle=mix(o.hc,'#fff2d8',.3);g.fillRect(-8.6,-93,17,3)}
   if(o.hold)o.hold(g);g.restore()},x,y)};
 const crate=(x,y,w,h,c='#b08558')=>cast(g=>{g.fillStyle=lin(g,x,0,x+w,0,mix(c,'#ffe5b8',.25),c,mix(c,'#2e2040',.3));g.fillRect(x,y-h,w,h);g.strokeStyle='rgba(60,35,40,.5)';g.lineWidth=1.2;for(let i=1;i<4;i++){g.beginPath();g.moveTo(x,y-h*i/4);g.lineTo(x+w,y-h*i/4);g.stroke()}g.fillStyle=mix(c,'#ffe5b8',.4);g.fillRect(x-1,y-h-2,w+2,3)},x,y);
 crate(1210,752,34,26);crate(1246,753,28,20,'#9a7350');crate(1218,727,26,20,'#c39a68');
 // bench, a couple sitting
 cast(g=>{g.strokeStyle='#8a5a3e';g.lineCap='round';[[690,-34],[690,-27],[690,-18]].forEach(([x,d],i)=>{g.lineWidth=i==2?6:4;g.beginPath();g.moveTo(x,748+d);g.lineTo(x+98,747+d);g.stroke()});g.strokeStyle='#3a3b48';g.lineWidth=3.4;[[698],[780]].forEach(([x])=>{g.beginPath();g.moveTo(x,748);g.lineTo(x+2,712);g.moveTo(x+9,748);g.lineTo(x+6,730);g.stroke()})},690,748);
 person(716,748,92,{coat:'#4f6f80',sit:1,skin:'#c98d68',beard:'#e8e2d8',hat:'cap',hc:'#5c4a48',pants:'#4a4650'});
 person(752,748,86,{coat:'#b5574d',sit:1,hair:'#d8d3cc',bun:1,skin:'#e3b391',scarf:'#ecd9a6',f:-1,skirt:0});
 person(906,744,96,{coat:'#c9a04a',hat:'brim',hc:'#d8bb6a',skin:'#8a5a42',beard:'#3a2a2c',arm:[[-8,-72],[-18,-66],[-13,-54]]});
 person(950,750,90,{coat:'#5d7a66',f:-1,hair:'#6b3b2c',long:1,skin:'#e9bd9c',skirt:1,arm:[[-8,-72],[-19,-70],[-22,-84]],scarf:'#d9694f'});
 person(870,762,94,{coat:'#e8dcc4',apron:1,hair:'#6b4a3a',bun:1,skin:'#d9a17c',skirt:1,pants:'#5b4c52'});
 person(1118,756,60,{coat:'#d06a78',hair:'#2e2126',skin:'#7a4c3a',walk:1,strap:1,skirt:1,long:1});
 person(1156,752,97,{coat:'#3f5670',hat:'knit',hc:'#b5533f',skin:'#c98d68',beard:'#6e4a35',walk:1,arm:[[-8,-72],[-14,-62],[-22,-54]]});
 person(1420,752,96,{coat:'#7a5d86',f:-1,hair:'#bcb6b0',skin:'#e3b391',hat:'cap',hc:'#3f5670',hold:g=>{g.strokeStyle='#6d4632';g.lineWidth=2;g.beginPath();g.moveTo(-10,-48);g.lineTo(-13,0);g.stroke()}});
 // bunting between two lamps
 {const s=mk();s.strokeStyle='#4a4250';s.lineWidth=1.3;const P=(t)=>[812+224*t,592+Math.sin(t*Math.PI)*24-3*t];s.beginPath();for(let t=0;t<=1.001;t+=.05)s[t?'lineTo':'moveTo'](...P(t));s.stroke();for(let i=0;i<13;i++){const[a,c]=P((i+.25)/13),[d,e]=P((i+.8)/13);poly(s,[[a,c],[d,e],[(a+d)/2+2,(c+e)/2+17]],['#c9574a','#f0e2c4','#3f6478','#d9a441'][i%4])}grade(s,0);put(s)}
 // ---- pier + boats
 const boat=(x,y,k,c,mast)=>{const s=mk();s.save();s.translate(x,y);s.scale(k,k);if(mast){s.strokeStyle='#6a4a3c';s.lineWidth=3;s.beginPath();s.moveTo(4,-14);s.lineTo(6,-128);s.stroke();s.lineWidth=1;s.beginPath();s.moveTo(6,-126);s.lineTo(66,-20);s.moveTo(6,-126);s.lineTo(-52,-18);s.stroke();s.beginPath();s.moveTo(2,-30);s.quadraticCurveTo(-10,-70,3,-112);s.lineTo(6,-30);s.fillStyle='#e9d9b8';s.fill();s.fillStyle=mast;s.beginPath();s.moveTo(9,-112);s.quadraticCurveTo(38,-66,50,-32);s.lineTo(9,-30);s.fill()}
   else{s.fillStyle='#efe3cc';s.fillRect(-24,-36,30,22);s.fillStyle='#4c6274';s.fillRect(-20,-32,9,9);s.fillRect(-7,-32,9,9);s.fillStyle='#8d4437';s.fillRect(-27,-40,36,5);s.strokeStyle='#6a4a3c';s.lineWidth=2.5;s.beginPath();s.moveTo(16,-14);s.lineTo(18,-66);s.stroke()}
   s.beginPath();s.moveTo(-62,-18);s.quadraticCurveTo(0,-8,70,-26);s.quadraticCurveTo(60,4,38,8);s.lineTo(-44,8);s.quadraticCurveTo(-60,0,-62,-18);s.fillStyle=lin(s,0,-20,0,8,c,mix(c,'#1c1730',.5));s.fill();s.strokeStyle='#f0e4cb';s.lineWidth=3;s.beginPath();s.moveTo(-62,-18);s.quadraticCurveTo(0,-8,70,-26);s.stroke();s.restore();grade(s,0);put(s)};
 // reflections first need the finished scene; boats are drawn into it, then mirrored
 const refl=(yb,x0,x1,hgt,a)=>{const src=document.createElement('canvas');src.width=cv.width;src.height=cv.height;src.getContext('2d').drawImage(cv,0,0);G.save();for(let i=0;i<hgt;i+=2){const d=i/hgt,wob=Math.sin(i*.42)*(1+d*7)+Math.sin(i*.17+2)*d*6;G.globalAlpha=a*(1-d)**1.1;const sy=yb-i*1.5-3;if(sy<0)break;G.drawImage(src,x0*S,sy*S,(x1-x0)*S,3*S,x0+wob,yb+i,x1-x0,2.2)}G.restore()};
 refl(E+51,432,1600,150,.62);refl(566,60,335,120,.45);
 // glitter road under the sun
 G.save();G.globalCompositeOperation='screen';for(let i=0;i<240;i++){const d=R(),y=HZ+4+d*d*(H-HZ),w=(6+d*46)*(.4+R());G.fillStyle=al(sc,(name=='night'?.22:.42)*(1-d*.6)*R());G.fillRect(sx+(R()-.5)*(30+d*250)-w/2,y,w,1+d*2)}G.restore();
 for(let i=0;i<230;i++){const d=R(),y=HZ+6+d*(H-HZ);if(y<E+56&&(70+d*0,true)){}const x=R()*W;if(x>400&&y<E+54||x<340&&y<575)continue;const w=8+d*52*R();G.fillStyle=al(R()<.5?L.sea[0]:L.sea[3],.12+.2*R());G.beginPath();G.ellipse(x,y,w,.8+d*1.5,0,0,7);G.fill()}
 // pier
 {const s=mk();for(let i=0;i<6;i++){const x=150+i*52;s.fillStyle='#5a463f';s.fillRect(x,752,8,96-i*2);s.fillStyle='rgba(255,220,170,.25)';s.fillRect(x,752,2.4,90)}
  poly(s,[[128,742],[430,748],[430,776],[120,764]],lin(s,0,742,0,776,'#c79f74','#9a7350'));poly(s,[[120,764],[430,776],[430,786],[120,773]],'#6a4c40');s.strokeStyle='rgba(70,40,42,.4)';for(let x=132;x<430;x+=11){s.beginPath();s.moveTo(x,742);s.lineTo(x-4,768);s.stroke()}grade(s,0);put(s);refl(850,110,434,70,.35)}
 boat(300,872,.95,'#2f5f73','#c9574a');refl(880,232,372,100,.5);
 boat(1010,902,.92,'#b04a3c');refl(910,945,1082,60,.5);
 person(186,760,88,{coat:'#d9a441',hat:'brim',hc:'#d9a441',skin:'#c98d68',beard:'#e8e2d8',f:-1,arm:[[-8,-70],[-18,-62],[-22,-66]],hold:g=>{g.strokeStyle='#5a463f';g.lineWidth=1.6;g.beginPath();g.moveTo(-20,-64);g.quadraticCurveTo(-52,-104,-76,-96);g.stroke();g.lineWidth=.5;g.beginPath();g.moveTo(-76,-96);g.lineTo(-78,10);g.stroke()}});
 // ---- lamplight: glow, pool on the ground, broken path on the water
 if(L.lamp){G.save();G.globalCompositeOperation='screen';for(const[x,y,b]of lampsAt){rad(G,x,y,88,'#ffbe62',.95);G.save();G.translate(x,b+6);G.scale(1,.2);rad(G,0,0,130,'#ffb055',.62);G.restore();for(let i=0;i<24;i++){const q=E+56+i*5.4,w=(5+R()*24)*(1-i/40);G.fillStyle=al('#ffc26a',(1-i/24)*.5);G.fillRect(x-w/2+(R()-.5)*10,q,w,2)}}
  [[628,720],[907,718],[1392,712]].forEach(([x,y])=>{G.save();G.translate(x,y);G.scale(1,.24);rad(G,0,0,120,'#ffae50',.6);G.restore()});G.restore()}
 // gulls
 G.strokeStyle=name=='night'?'#9fb0c4':'#fbf3e4';G.lineWidth=2.2;G.lineCap='round';[[470,250,12],[520,228,9],[430,214,8]].forEach(([x,y,r])=>{G.beginPath();G.moveTo(x-r,y-r*.35);G.quadraticCurveTo(x-r*.4,y-r*.7,x,y);G.quadraticCurveTo(x+r*.45,y-r*.75,x+r,y-r*.25);G.stroke()});
 // paper grain and a quiet vignette over everything, once
 {const n=document.createElement('canvas');n.width=n.height=256;const q=n.getContext('2d'),d=q.createImageData(256,256);for(let i=0;i<d.data.length;i+=4){const v=128+(R()-.5)*74;d.data[i]=d.data[i+1]=d.data[i+2]=v;d.data[i+3]=255}q.putImageData(d,0,0);G.save();G.globalCompositeOperation='soft-light';G.globalAlpha=.42;G.fillStyle=G.createPattern(n,'repeat');G.fillRect(0,0,W,H);G.restore();
  const v=G.createRadialGradient(W*.5,H*.48,H*.55,W*.5,H*.5,H*1.05);v.addColorStop(0,al(L.shadow,0));v.addColorStop(1,al(L.shadow,.36));G.fillStyle=v;G.fillRect(0,0,W,H)}
}
