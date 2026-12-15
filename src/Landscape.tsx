export default function Landscape(){
return <svg aria-hidden="true" viewBox="0 0 760 204" preserveAspectRatio="xMaxYMid slice" className="landscape">
<defs>
 <linearGradient id="sky" x2="0" y2="1"><stop stopColor="#b5d8ff"/><stop offset=".7" stopColor="#fcebd5"/></linearGradient>
 <linearGradient id="lake" x2="0" y2="1"><stop stopColor="#afd1ee"/><stop offset="1" stopColor="#76a4d5"/></linearGradient>
 <path id="pine" d="M0 0l-4 12 2-1-6 12 4-2-8 13 5-2-9 13Q0 41 16 45L7 32l5 2-8-13 4 2-6-12 2 1zM-1 44h2v9h-2z"/>
 <g id="forest">{Array.from({length:44},(_,i)=><use key={i} href="#pine" transform={`translate(${i*7} ${-12-Math.sin(i*.4)*4-i*.38}) scale(${.23+(i%7)*.038})`}/>)}</g>
</defs>
<path fill="url(#sky)" d="M0 0h760v204H0z"/>
<circle cx="498" cy="72" r="36" fill="#fff9db"/>
<path fill="#fff" opacity=".62" d="M300 55h125q-8-6-23-5-8-13-25-6-24-21-46 6zM537 32h110l-25-5q-12-13-36-5-13-6-30 6z"/>
<path fill="#a2bcde" d="M0 144l190-84 72 35 86-47 60 41 35-11 60 29 85-54 70 52 102-50v105H0"/>
<path fill="#ecf4fc" d="M300 75l48-27 53 36-34-14 3 6-24-13-22 11 8-8zM550 77l38-24 34 25-32-12-14 9 2-6z"/>
<path fill="#749cd0" d="M0 157L279 81l47 12 37-6 79 32 60-13 87-20 65-42 106 54v60z"/>
<path fill="#4d79b5" d="M0 97l263-27 95 45 64 7 110-16 112-6 116-56v119H0"/>
<path fill="url(#lake)" d="M0 131h760v73H0z"/>
<path fill="#f3f8fc" opacity=".65" d="M430 136h124l-58 2zM456 144h81l-60 2zM313 158h140l-92 2zM510 154h57l-28 2zM552 183h102l-60 2zM432 189h81l-67 2z"/>
<path fill="#335e9b" d="M0 141l225-44 168 41-110 8zM530 143l140-38 90-29v70z"/>
<use href="#forest" transform="translate(550 139) rotate(-12)" fill="#335e9b"/>
<path fill="#173f74" d="M518 204q18-9 66-11 55-25 85-23l91-64v98z"/>
<g fill="#173f74">{Array.from({length:32},(_,i)=><use key={i} href="#pine" transform={`translate(${570+i*6} ${188-i*.96-(i%4+1)*i*.78}) scale(${.29+i*(i%4+1)*.018})`}/>)}</g>
<path fill="white" d="M477 173l16-30v30zM495 150v23h11z"/><path fill="#244975" d="M474 175h35l-5 5h-24z"/>
<path fill="none" stroke="#3b6299" strokeWidth="1.7" strokeLinecap="round" d="M397 31q6-1 9 4 1-6 8-8M423 44q4-1 7 3 1-4 6-5M372 24q4-1 7 3 1-4 6-5"/>
</svg>}
