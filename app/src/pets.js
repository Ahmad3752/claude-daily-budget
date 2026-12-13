// Pet drawings: an original cartoon cat and a potted plant, drawn as SVG for an energy level 0..1.
const MOODS=[
  {name:'Full of energy',say:'Full tank. Let\u2019s build something!'},
  {name:'Chilling',say:'Doing fine.'},
  {name:'Getting sleepy',say:'Maybe pace yourself a bit\u2026'},
  {name:'Exhausted',say:'So tired. Save the rest for tomorrow?'},
  {name:'Fainted',say:'Out of energy. See you after midnight.'}
];
const hex=h=>[1,3,5].map(i=>parseInt(h.slice(i,i+2),16));
const mix=(a,b,t)=>{const A=hex(a),B=hex(b);return'#'+A.map((v,i)=>Math.round(v+(B[i]-v)*t).toString(16).padStart(2,'0')).join('')};
const clamp=(v,a,b)=>Math.max(a,Math.min(b,v));
const f1=v=>(Math.round(v*10)/10).toFixed(1);
const moodOf=e=>e>=.75?0:e>=.5?1:e>=.25?2:e>0?3:4;
const INK='#2b2433';

function face(m,pink){
  let eyes,mouth;
  if(m===0)eyes=`<g class="blink"><ellipse cx="84" cy="92" rx="7" ry="9" fill="${INK}"/><ellipse cx="116" cy="92" rx="7" ry="9" fill="${INK}"/><circle cx="86.5" cy="88.5" r="2.6" fill="#fff"/><circle cx="118.5" cy="88.5" r="2.6" fill="#fff"/></g>`;
  else if(m===1)eyes=`<g class="blink"><ellipse cx="84" cy="93" rx="6" ry="7" fill="${INK}"/><ellipse cx="116" cy="93" rx="6" ry="7" fill="${INK}"/><circle cx="86" cy="90.5" r="2" fill="#fff"/><circle cx="118" cy="90.5" r="2" fill="#fff"/></g>`;
  else if(m===2)eyes=`<path d="M77 92 A7 7 0 0 0 91 92 Z M109 92 A7 7 0 0 0 123 92 Z" fill="${INK}"/><path d="M75 91.5 H93 M107 91.5 H125" stroke="${INK}" stroke-width="2.6" stroke-linecap="round"/>`;
  else if(m===3)eyes=`<path d="M77 94 Q84 97 91 94 M109 94 Q116 97 123 94" stroke="${INK}" stroke-width="3" fill="none" stroke-linecap="round"/><path d="M78 100 Q84 102 90 100 M110 100 Q116 102 122 100" stroke="${INK}" stroke-opacity=".25" stroke-width="2" fill="none" stroke-linecap="round"/>`;
  else eyes=`<path d="M78 87 L90 99 M90 87 L78 99 M110 87 L122 99 M122 87 L110 99" stroke="${INK}" stroke-width="3.2" stroke-linecap="round"/>`;
  if(m===0)mouth=`<path d="M91 105 Q100 118 109 105 Z" fill="${INK}"/><path d="M95.5 110 Q100 115 104.5 110 Q100 108 95.5 110 Z" fill="${pink}"/>`;
  else if(m===1)mouth=`<path d="M93 106 Q96.5 110 100 106 Q103.5 110 107 106" stroke="${INK}" stroke-width="2.4" fill="none" stroke-linecap="round"/>`;
  else if(m===2)mouth=`<ellipse cx="100" cy="109" rx="4" ry="5" fill="${INK}"/>`;
  else if(m===3)mouth=`<path d="M93 108 Q96.5 105.5 100 108 Q103.5 110.5 107 108" stroke="${INK}" stroke-width="2.4" fill="none" stroke-linecap="round"/>`;
  else mouth=`<path d="M92 106 H108" stroke="${INK}" stroke-width="2.6" stroke-linecap="round"/><path d="M99 106 v5 a4 4 0 0 0 8 0 v-5 Z" fill="${pink}"/>`;
  if(m<4)eyes=`<g class="look">${eyes}</g>`;
  const nose=`<path d="M96.5 99 L103.5 99 L100 103 Z" fill="${pink}"/>`;
  const cheeks=m<2?`<ellipse cx="71" cy="103" rx="6.5" ry="3.8" fill="${pink}" opacity=".6"/><ellipse cx="129" cy="103" rx="6.5" ry="3.8" fill="${pink}" opacity=".6"/>`:'';
  return eyes+nose+mouth+cheeks;
}

function extras(m,acc){
  if(m===0)return`<path class="tw" transform="translate(152 56)" d="M0 -7 L2 -2 L7 0 L2 2 L0 7 L-2 2 L-7 0 L-2 -2 Z" fill="${acc}"/><path class="tw" style="animation-delay:.7s" transform="translate(48 66) scale(.7)" d="M0 -7 L2 -2 L7 0 L2 2 L0 7 L-2 2 L-7 0 L-2 -2 Z" fill="#ffd65a"/>`;
  if(m===2)return`<g class="zz" fill="#fff" font-family="Fredoka,sans-serif" font-weight="600"><text x="138" y="62" font-size="16">z</text><text x="150" y="50" font-size="12">z</text></g>`;
  if(m===3)return`<path d="M135 64 q6 9 0 12.5 q-6 -3.5 0 -12.5 Z" fill="#8fd3ff"/>`;
  if(m===4){const s='d="M0 -6 L1.8 -1.8 L6 0 L1.8 1.8 L0 6 L-1.8 1.8 L-6 0 L-1.8 -1.8 Z" fill="#ffd65a"';return`<g class="spin"><path transform="translate(76 52)" ${s}/><path transform="translate(124 52)" ${s}/><path transform="translate(100 34)" ${s}/></g>`}
  return'';
}

function cat(e){
  const m=moodOf(e),t=1-e;
  const fur=mix('#f7efe3','#a8a29f',t),shade=mix('#e2d4bf','#8b8582',t),pink=mix('#f4a3a0','#b49c9a',t),stripe=mix('#e9b98c','#9a918c',t);
  const drop=t*9+(m===4?10:0),tilt=m===4?-14:-t*6;
  const td=m===4?'0s':(0.7+t*3.3).toFixed(2)+'s';
  const ry=(40-t*4).toFixed(1);
  const legL=m===0
    ?`<g class="wave"><path d="M68 142 Q52 126 57 108" stroke="${fur}" stroke-width="17" stroke-linecap="round" fill="none"/><circle cx="57" cy="106" r="3" fill="${pink}"/></g>`
    :`<ellipse cx="80" cy="187" rx="13" ry="8" fill="${fur}" stroke="${shade}" stroke-width="2"/>`;
  return`<svg viewBox="28 16 170 186" xmlns="http://www.w3.org/2000/svg" style="--td:${td};--bd:${(2.4+t*2.5).toFixed(1)}s" aria-hidden="true">
  <ellipse cx="102" cy="194" rx="56" ry="6.5" fill="#000" opacity=".28"/>
  <g class="${m===4?'':'tail'}"><path d="M136 170 C172 168 184 130 164 104" stroke="${fur}" stroke-width="13" stroke-linecap="round" fill="none"/><path d="M166 112 C170 108 169 104 164 104" stroke="${stripe}" stroke-width="13" stroke-linecap="round" fill="none"/></g>
  <g class="${m===4?'':'breathe'}">
    <ellipse cx="100" cy="152" rx="46" ry="${ry}" fill="${fur}"/>
    <ellipse cx="100" cy="160" rx="26" ry="26" fill="#fffaf2" opacity="${(0.75-t*.4).toFixed(2)}"/>
    ${legL}<ellipse cx="120" cy="187" rx="13" ry="8" fill="${fur}" stroke="${shade}" stroke-width="2"/>
    <g transform="translate(0 ${drop.toFixed(1)}) rotate(${tilt.toFixed(1)} 100 92)">
      <path d="M64 74 L70 30 L98 58 Z M136 74 L130 30 L102 58 Z" fill="${fur}"/>
      <path d="M70 66 L73 40 L90 57 Z M130 66 L127 40 L110 57 Z" fill="${pink}"/>
      <ellipse cx="100" cy="92" rx="44" ry="38" fill="${fur}"/>
      <path d="M92 56 Q100 62 108 56 M95 63 Q100 67 105 63" stroke="${stripe}" stroke-width="3" fill="none" stroke-linecap="round"/>
      <path d="M68 100 L48 96 M68 105 L48 108 M132 100 L152 96 M132 105 L152 108" stroke="${INK}" stroke-opacity=".3" stroke-width="1.6" stroke-linecap="round"/>
      ${face(m,pink)}
    </g>
  </g>
  ${extras(m,'#ff7a45')}
  </svg>`;
}

function plant(e){
  const m=moodOf(e),t=1-e;
  const leaf=t<.5?mix('#4fb35e','#b9a63c',t*2):mix('#b9a63c','#8a6a3e',(t-.5)*2);
  const stemC=mix('#3e8f4b','#7d6740',t);
  const bend=t*30+(m===4?26:0),tipX=100+bend,tipY=62+t*34+(m===4?52:0);
  const droop=-28+t*75;
  const L='d="M0 0 C8 -11 26 -11 33 0 C26 9 8 9 0 0 Z"';
  const lv=(x,y,a,flip)=>`<path transform="translate(${x} ${y}) ${flip?'scale(-1 1) ':''}rotate(${a})" ${L} fill="${leaf}"/>`;
  let top='';
  if(m<=1)top=[0,72,144,216,288].map(a=>`<circle cx="${(tipX+8*Math.cos(a*Math.PI/180)).toFixed(1)}" cy="${(tipY+8*Math.sin(a*Math.PI/180)).toFixed(1)}" r="6.5" fill="#ff8fb1"/>`).join('')+`<circle cx="${tipX}" cy="${tipY}" r="5.5" fill="#ffd65a"/>`;
  else if(m===2)top=`<ellipse cx="${tipX}" cy="${tipY}" rx="5" ry="7" fill="#e07a9a"/>`;
  const leaves=m===4
    ?lv(70,146,8,false)+lv(132,146,8,true)
    :lv(100,124,droop,false)+lv(100,124,droop,true)+lv(100+bend*.35,100+t*12,droop-6,false)+lv(100+bend*.35,100+t*12,droop-6,true);
  return`<svg viewBox="28 16 170 186" xmlns="http://www.w3.org/2000/svg" style="--td:${(1.6+t*3).toFixed(1)}s" aria-hidden="true">
  <ellipse cx="100" cy="195" rx="46" ry="6" fill="#000" opacity=".28"/>
  <g class="${m===4?'':'sway'}"><path d="M100 146 C100 118 ${100+bend*.3} 96 ${tipX} ${tipY}" stroke="${stemC}" stroke-width="6" fill="none" stroke-linecap="round"/>${leaves}${top}</g>
  <path d="M66 150 H134 L126 193 H74 Z" fill="#d6744a"/><path d="M110 150 H134 L126 193 H112 Z" fill="#c2643d"/>
  <rect x="61" y="140" width="78" height="14" rx="5" fill="#e98b5d"/>
  <g transform="translate(100 174) scale(.5) translate(-100 -98)">${face(m,'#f4a3a0')}</g>
  ${extras(m,'#ff7a45').replace(/translate\(76 52\)/,'translate(80 120)').replace(/translate\(124 52\)/,'translate(120 120)').replace(/translate\(100 34\)/,'translate(100 106)').replace('class="spin"','class="spin" style="transform-origin:100px 118px"')}
  </svg>`;
}


function candle(e){
  const m=moodOf(e),t=1-e;
  const h=m===4?24:Math.round(28+e*84);          // melts down as energy drops
  const top=182-h;
  const wax=mix('#fff3dc','#e9dccb',t),side=mix('#f3dcb4','#d6c6b0',t),pool=mix('#fff9ee','#efe5d6',t);
  const s=(0.55+e*0.6).toFixed(2);               // flame size
  const drip=(n,x,len)=>`<path d="M${x-4} ${top+2} q0 ${len} 4 ${len} q4 0 4 -${len} Z" fill="${pool}"/>`;
  const drips=drip(1,82,10+t*18)+drip(2,113,6+t*26);
  const flame=m===4
    ?`<g class="zz" stroke="#bdb6c4" stroke-width="3" fill="none" stroke-linecap="round"><path d="M100 ${top-8} q-6 -8 0 -16 q6 -8 0 -16"/><path d="M104 ${top-14} q-5 -7 0 -14 q5 -7 0 -14" opacity=".6"/></g>`
    :`<circle cx="100" cy="${top-26}" r="${(22*s).toFixed(1)}" fill="#ffd65a" opacity="${(0.10+e*0.12).toFixed(2)}"/>
      <g transform="translate(100 ${top-7}) scale(${s})"><g class="flick" style="--fd:${(0.18+t*0.5).toFixed(2)}s">
        <path d="M0 -40 C14 -22 15 -6 0 2 C-15 -6 -14 -22 0 -40 Z" fill="#ff9a3c"/>
        <path d="M0 -26 C8 -15 8 -5 0 0 C-8 -5 -8 -15 0 -26 Z" fill="#ffd65a"/>
        <path d="M0 -12 C3 -8 3 -3 0 -1 C-3 -3 -3 -8 0 -12 Z" fill="#fff6d8"/></g></g>`;
  const fy=top+Math.max(h*0.5,16);
  const extra=m===0?extras(0,'#ff7a45').replace(/translate\(152 56\)/,`translate(140 ${top-30})`).replace(/translate\(48 66\)/,`translate(60 ${top-14})`)
    :m===2?`<g class="zz" fill="#fff" font-family="Segoe UI,sans-serif" font-weight="700"><text x="128" y="${top-4}" font-size="16">z</text><text x="140" y="${top-16}" font-size="12">z</text></g>`
    :m===3?`<path d="M128 ${top+10} q6 9 0 12.5 q-6 -3.5 0 -12.5 Z" fill="#8fd3ff"/>`:'';
  return`<svg viewBox="28 16 170 186" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
  <ellipse cx="100" cy="195" rx="54" ry="6" fill="#000" opacity=".28"/>
  <ellipse cx="100" cy="188" rx="50" ry="9" fill="#b98f52"/><ellipse cx="100" cy="184" rx="44" ry="7" fill="#d9b06a"/>
  <path d="M74 ${top} V182 Q100 190 126 182 V${top} Z" fill="${wax}"/>
  <path d="M112 ${top} V184 Q120 183 126 182 V${top} Z" fill="${side}"/>
  ${drips}
  <ellipse cx="100" cy="${top}" rx="26" ry="6.5" fill="${pool}"/>
  <path d="M100 ${top} v-8" stroke="#3a3040" stroke-width="2.6" stroke-linecap="round"/>
  ${flame}
  <g transform="translate(100 ${fy}) scale(.46) translate(-100 -98)">${face(m,'#f4a3a0')}</g>
  ${extra}
  </svg>`;
}

const PETS={cat,plant,candle};
