import {useEffect,useRef,useState,type ReactNode} from 'react'
import {X,Check} from 'lucide-react'
import type {Item,Kind} from './types'
import {colors,colorNames,kinds,pictos,pictoNames} from './catalog'
export function Modal({title,children,close}:{title:string,children:ReactNode,close:()=>void}){
 const ref=useRef<HTMLDialogElement>(null)
 useEffect(()=>{ref.current?.showModal();ref.current?.querySelector('input')?.focus()},[])
 return <dialog className="dialog" ref={ref} onCancel={e=>{e.preventDefault();close()}} aria-label={title}>
 <div className="line"><h2>{title}</h2><button className="icon" aria-label="Fermer" onClick={close}><X/></button></div>{children}</dialog>
}
export type FormSpec={kind:Kind,base?:Item,parentId?:string|null,extra?:Partial<Item>}
export function EditForm({spec,items,close,submit}:{spec:FormSpec,items:Item[],close:()=>void,submit:(v:Partial<Item>)=>Promise<void>}){
 const {kind,base}=spec
 const [title,setTitle]=useState(base?.title||'')
 const [color,setColor]=useState(base?.color||colors[items.filter(i=>i.kind==='subject').length%colors.length])
 const [icon,setIcon]=useState(base?.icon||'Notebook')
 const [busy,setBusy]=useState(false)
 const [error,setError]=useState('')
 const yr=new Date().getFullYear()-(new Date().getMonth()<7?1:0)
 const parents=items.filter(i=>i.id!==base?.id&&(i.kind==='subject'||(kind!=='chapter'&&(i.kind==='chapter'||i.kind==='lesson'||i.kind==='resource'&&kind==='exercise'))))
 const parent=parents.find(i=>i.id===(base?.parentId??spec.parentId))?.id||''
 const subject=kind==='subject'
 return <Modal title={base?'Modifier · '+kinds[kind][0]:subject?'Nouveau cahier':'Créer · '+kinds[kind][0]} close={close}>
 <form onSubmit={async e=>{
 e.preventDefault()
 if(busy)return
 const d=new FormData(e.currentTarget)
 setBusy(true)
 try{await submit({kind,...base&&{id:base.id,version:base.version},title:title.trim(),parentId:String(d.get('parent')||'')||null,...subject&&{icon,color,year:String(d.get('year'))},...spec.extra})}
 catch(e){setError(String(e));setBusy(false)}
 }}>
 <label>{subject?'Matière':'Titre'}<input required maxLength={150} value={title} onChange={e=>setTitle(e.target.value)} placeholder={subject?'Ex. Physique-chimie':'Donnez un titre'}/></label>
 {subject?<><label>Année scolaire<input name="year" maxLength={64} defaultValue={base?.year||yr+' – '+(yr+1)}/></label>
 <div>Couleur</div><div className="choices">{colors.map(c=><button type="button" className="swatch" key={c} aria-label={colorNames[c]} aria-pressed={c===color} style={{background:c}} onClick={()=>setColor(c)}>{c===color&&<Check size={16}/>}</button>)}</div>
 <div>Pictogramme</div><div className="choices">{Object.entries(pictos).map(([k,I])=><button key={k} type="button" className="icon" aria-label={pictoNames[k as keyof typeof pictos]} aria-pressed={icon===k} onClick={()=>setIcon(k)}><I/></button>)}</div></>:<label>Emplacement<select name="parent" defaultValue={parent} required={kind==='chapter'}>
 <option value="">{kind==='chapter'?'Choisir un cahier':'Sans classement'}</option>
 {parents.map(i=><option key={i.id} value={i.id}>{items.find(p=>p.id===i.parentId)?.title || i.year || kinds[i.kind][0]} · {i.title}</option>)}
 </select></label>}
 {error&&<p role="alert">{error}</p>}
 <div className="actions"><button type="button" className="btn" onClick={close}>Annuler</button><button disabled={busy||!title.trim()} className="btn primary">{base?'Enregistrer':subject?'Créer le cahier':'Créer'}</button></div>
 </form></Modal>
}
