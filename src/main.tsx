import './bridge'
import './app.css'
import {createRoot} from 'react-dom/client'
import {lazy,Suspense,useState,useEffect,useRef,type ReactNode} from 'react'
import {UserRound,ArrowRight,Plus,ChevronRight,ChevronLeft,Search,PanelLeft,FilePlus2,Upload,PenLine,Trash2,Undo2,Ellipsis,Check,CalendarDays,HardDrive,Clock,BookOpen,Layers3,Link2,ArrowUpRight,CalendarCheck2,NotebookPen,Copy,AlertCircle} from 'lucide-react'
import type {Item,Kind} from './types'
import {kinds,pictos,colors,colorNames,views,type View} from './catalog'
import {Modal,EditForm,type FormSpec} from './Modal'
import Landscape from './Landscape'
import Study from './Study'
import {schoolDay} from './revision'
import logo from './logo.svg'
const Editor=lazy(()=>import('./Editor'))
const Resource=lazy(()=>import('./Resource'))
const MathLab=lazy(()=>import('./MathLab'))
const Profile=lazy(()=>import('./Profile'))
const Agents=lazy(()=>import('./Agents'))
const School=lazy(()=>import('./School'))
const {call}=window.desk
const flush=async()=>!window.flushDocument||await window.flushDocument()
const date=(s:string)=>new Date(s.length===10?s+'T12:00':s).toLocaleDateString('fr-FR',{month:'short',day:'numeric'})
const today=new Date().toLocaleDateString('fr-FR',{weekday:'long',day:'numeric',month:'long',year:'numeric'})
const group:View[][]=[['home','profile','books','notes','exercises','resources'],['studio','math','network','planning','school','progress'],['agents','trash','settings']]
type Route={view:View,id?:string,page?:number}
type Popup='menu'|'search'|'more'|'trash'|'access'|'recover'
function App(){
 const [all,setAll]=useState<Item[]>([])
 const items=all.filter(i=>!i.deleted)
 const [route,setRoute]=useState<Route>({view:'home'})
 const [current,setCurrent]=useState<Item>()
 const {view}=route
 const [back,setBack]=useState<Route[]>([])
 const [popup,setPopup]=useState<Popup>()
 const [form,setForm]=useState<FormSpec>()
 const [notice,setNotice]=useState('')
 const [query,setQuery]=useState('')
 const [results,setResults]=useState<Item[]>([])
 const [collapsed,setCollapsed]=useState(false)
 const [width,setWidth]=useState(218)
 const [theme,setTheme]=useState(localStorage.getItem('theme')||'auto')
 const [accent,setAccent]=useState(localStorage.getItem('accent')||colors[0])
 const [access,setAccess]=useState('')
 const [busy,setBusy]=useState('')
 const [recent,setRecent]=useState<string[]>(JSON.parse(localStorage.getItem('recent')||'[]'))
 const [introduced,setIntroduced]=useState(true)
 const pane=useRef<HTMLElement>(null)
 const lookup=(id?:string|null)=>items.find(i=>i.id===id)
 const subjects=items.filter(i=>i.kind==='subject')
 const children=items.filter(i=>i.parentId===current?.id)
 const history=recent.map(id=>lookup(id)).filter((i):i is Item=>!!i&&!['subject','chapter'].includes(i.kind)).slice(0,5)
 const due=items.filter(i=>!i.done&&['exercise','exam'].includes(i.kind)).sort((a,b)=>(a.due||'9999').localeCompare(b.due||'9999'))
 const review=items.filter(i=>i.kind==='card'&&i.due<=schoolDay()).length
 const ancestor=lookup(current?.parentId)
 const close=()=>{setPopup(undefined);setForm(undefined)}
 const refresh=async()=>setAll(await call('list'))
 async function save(patch:Partial<Item>):Promise<Item>{
  const saved=await call('save',patch)
  await refresh()
  setCurrent(old=>old?.id===saved.id?saved:old)
  return saved
 }
 async function go(to:Route,pop=false){
  if(!await flush())return
  const doc:Item|undefined=to.id?await call('read',{id:to.id}):undefined
  if(doc?.deleted)throw Error('Document dans la corbeille.')
  if(doc)setRecent(r=>[doc.id,...r.filter(x=>x!==doc.id)].slice(0,40))
  if(pop)setBack(b=>b.slice(0,-1))
  else if(route.id!==to.id||view!==to.view)setBack(b=>[...b.slice(-30),route])
  close();setCurrent(doc);setRoute(doc?{...to,view:kinds[doc.kind][2]}:to)
  pane.current?.scrollTo(0,0)
 }
 const show=(v:View)=>go({view:v})
 const open=(id:string,page?:number)=>go({view:'books',id,page})
 const create=(kind:Kind,extra?:Partial<Item>)=>{
  close()
  const parentId=current&&['subject','chapter','lesson','resource'].includes(current.kind)?current.id:current?.parentId
  setForm({kind,parentId,extra})
 }
 async function job(label:string,work:()=>Promise<void>){
  setBusy(label)
  try{await work()}catch(e){setNotice(String(e))}finally{setBusy('');await refresh()}
 }
 async function files(){
  close();if(!await flush())return
  await job('Importation…',async()=>{
   const report:{count:number;firstId:string|null;failed:string[];warnings:string[]}|null=await call('import',{parentId:current&&['chapter','subject','lesson'].includes(current.kind)?current.id:null})
   if(!report)return
   if(report.firstId)await open(report.firstId)
   const {count,failed,warnings}=report
   if(count>1||failed.length||warnings.length){
    const summary=[count===1?'Un document importé.':count+' documents importés.']
    if(failed.length)summary.push('Fichiers non importés ('+failed.length+') — '+failed.join(', ')+'.')
    if(warnings.length)summary.push('Aperçus limités ou indisponibles ('+warnings.length+') — '+warnings.join(', ')+'.')
    setNotice(summary.join(' '))
   }
  })
 }
 async function recycle(item:Item){
  await call(item.deleted?'restore':'trash',{id:item.id,version:item.version})
  await refresh()
  close()
  if(!item.deleted){setCurrent(undefined);setBack([]);setRoute({view:'trash'})}
 }
 async function more(){
  if(await flush())setPopup('more')
 }
 useEffect(()=>{
  const error=(e:PromiseRejectionEvent)=>{e.preventDefault();setNotice(String(e.reason))}
  window.addEventListener('unhandledrejection',error);refresh()
  const off=window.desk.beforeClose(flush)
  return ()=>{off();window.removeEventListener('unhandledrejection',error)}
 },[])
 // Premier lancement : inviter l’élève à se présenter tant que son profil est vide.
 useEffect(()=>{if(view==='home')call('profile.list').then(r=>setIntroduced(r.entries.length>0)).catch(()=>{})},[view])
 useEffect(()=>{
  localStorage.setItem('recent',JSON.stringify(recent))
  localStorage.setItem('theme',theme);localStorage.setItem('accent',accent)
  document.documentElement.dataset.theme=theme
  document.documentElement.style.setProperty('--accent',accent)
 },[theme,accent,recent])
 useEffect(()=>{
  const key=(e:KeyboardEvent)=>{
   if(!e.metaKey&&!e.ctrlKey||popup||form)return
   if(e.key==='k'){e.preventDefault();setPopup('search')}
   if(e.key==='n'){e.preventDefault();create('note')}
  }
  window.addEventListener('keydown',key);return ()=>window.removeEventListener('keydown',key)
 })
 useEffect(()=>{
  if(popup!=='search')return
  let active=true
  const t=setTimeout(async()=>{const r=query.trim()?await call('search',{query}):items.slice(0,8);if(active)setResults(r)},100)
  return ()=>{active=false;clearTimeout(t)}
 },[query,popup,all])
 const rows=(list:Item[],empty='Aucun document pour le moment.',deadline=false)=><div className="rows">{list.length?list.map(i=>{
 const [label,Icon]=kinds[i.kind]
 return <button className="row" key={i.id} onClick={()=>i.deleted?recycle(i):open(i.id)}>
 <span className={'mark '+i.kind}><Icon size={18}/></span><span className="grow"><b>{i.title}</b><small>{lookup(i.parentId)?.title||label}{i.done?' · Terminé':''}</small></span>
 {i.deleted?<><Undo2 size={16}/> Restaurer</>:<><small>{deadline?i.due?date(i.due):'Sans date':date(i.updatedAt)}</small><ChevronRight size={14}/></>}</button>
 }):<div className="empty">{empty}</div>}</div>
 const books=<div className="books">{subjects.map(i=>{
 const I=pictos[i.icon as keyof typeof pictos]||BookOpen
 const subs=items.filter(s=>s.parentId===i.id)
 return <button key={i.id} style={{'--book':i.color||accent} as React.CSSProperties} onClick={()=>open(i.id)} className="book">
 <span className="line"><I size={26}/><small>{i.year}</small></span><strong>{i.title}</strong>
 <small>{subs.find(s=>s.kind==='chapter')?.title||subs.length+' document'+(subs.length>1?'s':'')}</small></button>})}
 <button className="book add" onClick={()=>create('subject')}><Plus size={24}/>Nouveau cahier</button></div>
 function add(kind:Kind,label?:string){
 const [name,I]=kinds[kind]
 return <button className="btn" onClick={()=>create(kind)}><I/>{label||name}</button>
 }
 const upload=<button className="btn" onClick={files}><Upload/>Importer</button>
 function section(title:string,node:ReactNode,target?:View,Icon?:typeof Clock){
 return <section className="block"><div className="line"><h2>{Icon&&<Icon size={20}/>}{title}</h2>{target&&<button className="link" onClick={()=>show(target)}>Tout voir<ArrowRight size={15}/></button>}</div>{node}</section>
 }
 function content(){
 if(current&&current.kind!=='card'){
 const props={item:current,onSave:save}
 if(current.kind==='graph')return <MathLab key={current.id} {...props}/>
 if(current.kind==='resource')return <Resource key={current.id} {...props} initialPage={route.page}
  onTranscript={async patch=>{
   const note=await save(patch)
   await open(note.id)
  }}
  onCopy={version=>job('Ouverture dans l’éditeur…',async()=>{
   const id=await call('officeCopy',{id:current.id,version})
   await open(id)
  })} onExercise={(page,statement)=>create('exercise',{meta:{page,statement:statement||'',sourceId:current.id}})}/>
 if(!['subject','chapter'].includes(current.kind))return <div className="paper">
 {current.meta.sourceId&&lookup(current.meta.sourceId)&&<button className="link" onClick={()=>open(current.meta.sourceId,current.meta.page)}><Link2 size={16}/>{lookup(current.meta.sourceId)?.title} · p. {current.meta.page}</button>}
 <Editor key={current.id} {...props} items={items} onOpen={id=>open(id)}/>
 {section('Documents associés',<>{rows(children)}<div className="buttons">{add('exercise')}{add('note')}{upload}</div></>)}</div>
 const subject=current.kind==='subject'
 const resources=children.filter(i=>i.kind==='resource')
 return <div className="page"><small>{subject?current.year:ancestor?.title}</small><h1>{current.title}</h1>
 <div className="buttons">{subject&&add('chapter')}{add('lesson')}{add('exercise')}{add('note')}{add('graph','Graphique')}{upload}</div>
 {section(subject?'Chapitres':'Cours et exercices',rows(children.filter(i=>subject?i.kind==='chapter':i.kind!=='resource')))}
 {subject&&section('Autres documents',rows(children.filter(i=>!['chapter','resource'].includes(i.kind))))}
 {section('Manuels et ressources',rows(resources,'Importez un manuel ou un autre document.'))}</div>
 }
 if(view==='profile')return <Profile/>
 if(view==='agents')return <Agents/>
 if(view==='school')return <School/>
 if(view==='planning'||view==='progress'||view==='studio')return <Study key={view+route.id} view={view} items={items} cardId={route.id} onOpen={id=>open(id)} onCreate={create} onSave={save}/>
 const filter=(kind:Kind)=>items.filter(i=>i.kind===kind)
 const list=(kind:Kind)=><><div className="buttons">{kind==='resource'?upload:add(kind,'Créer · '+kinds[kind][0])}</div>{rows(filter(kind))}</>
 return <div className="page">{view!=='home'&&<h1>{views[view][0]}</h1>}
 {view==='home'?<>
 <div className="hero"><Landscape/><div className="heroText"><div><CalendarDays size={16}/>{today}</div><h1>Mon espace</h1><p>{due.length?due.length+' travail'+(due.length>1?'x':'')+' en attente':"Aucun devoir en attente"}{review?' · '+review+' cartes à revoir':''}</p></div></div>
 {section('Mes cahiers',subjects.length?books:<div className="welcome"><div className="stack">{[0,1,2].map(n=><span key={n}/>)}</div><div className="grow"><strong>Créez votre premier cahier</strong><p>Regroupez leçons, exercices et manuels par matière.</p></div><button className="btn primary" onClick={()=>create('subject')}><Plus/>Nouveau cahier</button></div>,subjects.length?'books':undefined)}
 {!introduced&&<div className="welcome"><span className="mark"><UserRound/></span><div className="grow"><strong>Présentez-vous à StudyDesk</strong><p>Votre niveau, vos objectifs et votre façon de travailler aideront à adapter l’accompagnement. Tout est facultatif.</p></div><button className="btn primary" onClick={()=>show('profile')}>Me présenter</button></div>}
 {section('Accès rapide',<div className="quick">
 <button onClick={()=>create('note')}><span className="mark note"><NotebookPen/></span>Note rapide<ArrowUpRight/></button>
 <button onClick={files}><span className="mark resource"><Upload/></span>Importer un fichier<ArrowUpRight/></button>
 <button onClick={()=>show('studio')}><span className="mark card"><Layers3/></span>Réviser mes cartes<ArrowUpRight/></button>
 <button onClick={()=>show('profile')}><span className="mark"><UserRound/></span>Mon profil étudiant<ArrowUpRight/></button>
 </div>)}
 <div className="split">{section('Récemment ouverts',rows(history,'Vos derniers documents apparaîtront ici.'),undefined,Clock)}
 {section('À venir',rows(due.slice(0,5),'Aucune échéance prévue.',true),'planning',CalendarCheck2)}</div>
 </>:view==='books'?books:view==='notes'?list('note'):view==='exercises'?list('exercise'):view==='resources'?list('resource'):view==='math'?list('graph'):view==='trash'?rows(all.filter(i=>i.deleted&&(!i.parentId||lookup(i.parentId))),'La corbeille est vide.'):
 view==='network'?<><p>Liens entre vos documents, leurs sources et les leçons associées.</p>
 {items.filter(i=>i.parentId||i.meta.links?.length||i.meta.sourceId).map(i=>{
 const links=new Set([i.parentId,i.meta.sourceId,...(Array.isArray(i.meta.links)?i.meta.links:[])])
 return <div className="edges" key={i.id}><button className="link" onClick={()=>open(i.id)}>{i.title}</button><ArrowRight size={15}/>{Array.from(links).map(id=>lookup(id)&&<button className="btn" key={id} onClick={()=>open(id)}>{lookup(id)?.title}</button>)}</div>})}</>:
 <>{section('Apparence',<div className="buttons">{['auto','light','dark'].map((t,i)=><button key={t} aria-pressed={t===theme} className="btn" onClick={()=>setTheme(t)}>{['Système','Clair','Sombre'][i]}</button>)}</div>)}
 {section('Couleur d’accent',<div className="buttons">{colors.map(c=><button className="swatch" key={c} aria-label={colorNames[c]} aria-pressed={c===accent} style={{background:c}} onClick={()=>setAccent(c)}>{c===accent&&<Check size={18}/>}</button>)}</div>)}
 {section('Profil étudiant',<><p>Vos informations, vos objectifs et ce que les agents ont appris sur vous, avec leur origine et leur historique.</p><div className="buttons"><button className="btn" onClick={()=>show('profile')}><UserRound/>Ouvrir mon profil étudiant</button></div></>)}
 {section('Bibliothèque locale',<><p>La sauvegarde comprend les documents, les versions et les fichiers originaux. Conservez-la dans un emplacement privé.</p><div className="buttons"><button className="btn" onClick={()=>job('Sauvegarde…',async()=>{const path=await call('backup');if(path)setNotice('Sauvegarde créée dans '+path)})}>Sauvegarder</button><button className="btn" onClick={()=>setPopup('recover')}>Restaurer une sauvegarde</button></div></>)}</>}
 </div>
 }
 const nav=(v:View)=>{
 const [name,Icon]=views[v]
 return <button key={v} className={'nav '+(view===v?'active':'')} onClick={()=>show(v)}><Icon size={18}/>{name}{v==='exercises'&&!!due.length&&<small>{due.length}</small>}</button>
 }
 return <div className="shell">
 {!collapsed&&<aside style={{width}}><div className="brand"><img src={logo} alt=""/>StudyDesk <span>AI</span></div>
 <nav>{group[0].map(nav)}<h4>Outils</h4>{group[1].map(nav)}</nav>
 <div className="foot">{group[2].map(nav)}</div>
 <div className="drag" onPointerDown={e=>e.currentTarget.setPointerCapture(e.pointerId)} onPointerMove={e=>{if(e.currentTarget.hasPointerCapture(e.pointerId))setWidth(Math.min(340,Math.max(190,e.clientX)))}}/></aside>}
 <div className="workspace"><header className="top">
 <button className="icon" title="Barre latérale" onClick={()=>setCollapsed(!collapsed)}><PanelLeft/></button>
 <button className="icon" title="Retour" disabled={!back.length} onClick={()=>go(back.at(-1)!,true)}><ChevronLeft/></button>
 <button className="crumb" onClick={()=>show(view)}>{views[view][0]}</button>
 {ancestor&&<><ChevronRight size={14}/><button className="crumb" onClick={()=>open(ancestor.id)}>{ancestor.title}</button></>}
 {current&&<><ChevronRight size={14}/><button className="crumb" onClick={more}>{current.title}</button><button className="icon" title="Options du document" onClick={more}><Ellipsis/></button></>}
 <div className="grow"/><button className="find" onClick={()=>setPopup('search')}><Search size={16}/>Rechercher<kbd>⌘ K</kbd></button>
 <button className="btn primary" onClick={()=>setPopup('menu')}><Plus/>Nouveau</button>
 </header>
 <main ref={pane}><Suspense fallback={<p>Ouverture…</p>}>{content()}</Suspense></main></div>
 {form&&<EditForm spec={form} items={items} close={close} submit={async patch=>{const doc=await save(patch);if(form.base){setCurrent(undefined);await open(doc.id)}else await open(doc.id)}}/>}
 {popup&&<Modal close={close} title={{menu:'Nouveau',search:'Rechercher',more:'Options',trash:'Mettre à la corbeille ?',access:'Accès MCP en lecture',recover:'Restaurer la bibliothèque ?'}[popup]}>
 {popup==='menu'?<div className="menu">{(['subject','chapter','lesson','note','exercise','exam','graph'] as Kind[]).filter(k=>k!=='chapter'||subjects.length).map(k=><div key={k}>{add(k)}</div>)}{upload}</div>:
 popup==='search'?<><input aria-label="Recherche" spellCheck={false} autoCorrect="off" autoCapitalize="none" placeholder="Titre ou contenu…" maxLength={512} value={query} onChange={e=>setQuery(e.target.value)}/>{rows(results,'Aucun résultat')}</>:
 popup==='more'&&current?<div className="menu">
 <button className="btn" onClick={()=>{close();setForm({kind:current.kind,base:current})}}><PenLine/>Modifier ou déplacer</button>
 {current.kind==='note'&&<button className="btn" onClick={()=>create('lesson',{content:current.content,meta:{...current.meta,sourceId:current.id}})}><FilePlus2/>Copier en leçon</button>}
 <button className="btn" onClick={async()=>{setAccess(JSON.stringify(await call('access',{id:current.id})));setPopup('access')}}><Copy/>Arguments MCP</button>
 <button className="btn" onClick={()=>setPopup('trash')}><Trash2/>Corbeille</button></div>:
 popup==='access'?<><p>Arguments à copier dans la configuration du client MCP. Cette autorisation concerne uniquement ce document.</p><textarea readOnly value={access} onFocus={e=>e.target.select()}/></>:
 popup==='trash'&&current?<><p>« {current.title} » et tout son contenu pourront être restaurés.</p><button className="btn primary" onClick={()=>recycle(current)}>Confirmer</button></>:
 <><p>Sélectionnez uniquement une sauvegarde StudyDesk de confiance. La bibliothèque précédente sera conservée sur le disque.</p><button className="btn" onClick={()=>{close();job('Restauration…',async()=>{if(await call('recover')){setRecent([]);setBack([]);setNotice('Bibliothèque restaurée')}})}}>Choisir la sauvegarde</button></>}
 </Modal>}
 {notice&&<Modal title="StudyDesk AI" close={()=>setNotice('')}><p>{notice}</p></Modal>}
 {busy&&<div className="busy" role="status">{busy}</div>}
 </div>
}
createRoot(document.getElementById('root')!).render(<App/>)
