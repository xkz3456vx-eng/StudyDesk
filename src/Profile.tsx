import { ProfileAssistant } from './Tutor'
import { useEffect, useRef, useState, type KeyboardEvent } from 'react'
import { Archive, Check, Download, Eraser, History, Info, Lock, LockOpen, PenLine, Plus, Upload } from 'lucide-react'
import { Modal } from './Modal'
import './profile.css'

type Entry = {
  id: string; section: string; label: string; text: string
  origin: 'declared' | 'verified' | 'observed'; status: 'active' | 'proposed' | 'archived'
  confidence: number | null; source: string; evidence: string[]
  author: 'user' | 'claude' | 'codex'; locked: boolean; version: number; createdAt: string; updatedAt: string
}
type Settings = { learning: boolean; shared: string[]; sections: { key: string; label: string }[] }
type Popup = { kind: 'history'; entry: Entry; rows: (Entry & { action: string; actor: string; at: string })[] }
  | { kind: 'evidence'; entry: Entry; info: Record<string, any> }
  | { kind: 'forget'; entry: Entry } | { kind: 'reset' }

const { call } = window.desk
const who = { user: 'vous', claude: 'Claude', codex: 'Codex' } as const
const actions: Record<string, string> = {
  create: 'Création', update: 'Modification', correct: 'Correction', confirm: 'Confirmation', lock: 'Verrouillage',
  unlock: 'Déverrouillage', restore: 'Restauration', consolidate: 'Archivée (doublon)',
}
const day = (s: string) => new Date(s).toLocaleDateString('fr-FR', { day: 'numeric', month: 'short', year: 'numeric' })
// Questionnaire facultatif : chaque réponse devient une information déclarée, avec son intitulé.
const questions: [string, string][] = [
  ['Âge', 'identity'], ['Parcours scolaire', 'identity'], ['Niveau scolaire', 'studies'], ['Établissement', 'studies'],
  ['Filière', 'studies'], ['Matières étudiées', 'studies'], ['Spécialités', 'studies'], ['Études visées', 'orientation'],
  ['Métier envisagé', 'orientation'], ['Objectifs scolaires', 'goals'], ['Centres d’intérêt', 'interests'],
  ['Motivations', 'interests'], ['Difficultés', 'difficulties'], ['Méthodes de travail', 'methods'],
  ['Préférences pédagogiques', 'preferences'], ['Disponibilités', 'schedule'], ['Échéances importantes', 'schedule'],
]
const tabs = [['categories', 'Catégories'], ['document', 'Document de mémoire'], ['settings', 'Confidentialité']] as const
type Tab = typeof tabs[number][0]

function badge(e: Entry) {
  if (e.origin === 'declared') return <span className="tag">{e.status === 'proposed' ? 'Déclaré via un agent · à confirmer' : 'Déclaré'}</span>
  if (e.origin === 'verified') return <span className="tag verified">Vérifié</span>
  return <span className="tag observed">{e.status === 'proposed' ? 'Observation proposée' : 'Observation confirmée'}
    {e.confidence !== null && ` · confiance ${Math.round(e.confidence * 100)} %`}</span>
}

export default function Profile() {
  const [assistant, setAssistant] = useState(false)
  const [entries, setEntries] = useState<Entry[]>([])
  const [settings, setSettings] = useState<Settings>()
  const [tab, setTab] = useState<Tab>('categories')
  const [query, setQuery] = useState('')
  const [found, setFound] = useState<string[] | null>(null)
  const [archives, setArchives] = useState(false)
  const [editing, setEditing] = useState<{ id: string; text: string; label: string }>()
  const [popup, setPopup] = useState<Popup>()
  const [markdown, setMarkdown] = useState('')
  const [file, setFile] = useState('')
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const tabRefs = useRef<(HTMLButtonElement | null)[]>([])

  async function load() {
    const [list, conf, md, path] = await Promise.all([
      call('profile.list', { includeArchived: true }), call('profile.settings'), call('profile.markdown'), call('profile.file'),
    ])
    setEntries(list.entries); setSettings(conf); setMarkdown(md.markdown); setFile(path)
  }
  useEffect(() => { void load().catch(e => setError(String(e))) }, [])
  useEffect(() => {
    if (!query.trim()) return setFound(null)
    let live = true
    const t = setTimeout(async () => {
      const r = await call('profile.search', { query, includeArchived: true }).catch(() => ({ entries: [] }))
      if (live) setFound(r.entries.map((e: Entry) => e.id))
    }, 150)
    return () => { live = false; clearTimeout(t) }
  }, [query, entries])

  async function run(op: string, args: object) {
    if (busy) return
    setBusy(true); setError('')
    try { await call('profile.' + op, args); setEditing(undefined); setPopup(undefined); await load() }
    catch (e) { setError(String(e)) } finally { setBusy(false) }
  }
  const ref = (e: Entry) => ({ id: e.id, version: e.version })

  // Onglets : la sélection suit le focus, flèches gauche et droite, Début et Fin.
  function keys(e: KeyboardEvent, i: number) {
    const next = ({ ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: tabs.length - 1 } as Record<string, number>)[e.key]
    if (next === undefined) return
    e.preventDefault()
    const j = (next + tabs.length) % tabs.length
    setTab(tabs[j][0]); tabRefs.current[j]?.focus()
  }

  const visible = entries.filter(e => (archives || e.status !== 'archived') && (!found || found.includes(e.id)))
  const learned = visible.filter(e => e.origin === 'observed' && e.status !== 'archived')
  const empty = !entries.some(e => e.status !== 'archived')

  function row(e: Entry) {
    if (editing?.id === e.id) return <li key={e.id} className="entry">
      {/* Editing an AI observation is a correction: it becomes declared and outranks the deduction. */}
      <form className="edit" onSubmit={ev => { ev.preventDefault(); void run(e.origin === 'observed' ? 'correct' : 'update', { ...ref(e), text: editing.text, label: editing.label }) }}>
        <label>Intitulé (facultatif)<input value={editing.label} maxLength={200} onChange={ev => setEditing({ ...editing, label: ev.target.value })} /></label>
        <label>Information<textarea required maxLength={4000} value={editing.text} onChange={ev => setEditing({ ...editing, text: ev.target.value })} /></label>
        <div className="actions"><button type="button" className="btn" onClick={() => setEditing(undefined)}>Annuler</button>
          <button className="btn primary" disabled={busy || !editing.text.trim()}>Enregistrer</button></div>
      </form></li>
    const name = e.label || e.text.slice(0, 40)
    return <li key={e.id} className={'entry ' + e.status}>
      <div className="grow">
        <p>{e.label && <b>{e.label} : </b>}{e.text}</p>
        <small>{badge(e)} {e.status === 'archived' && <span className="tag">Archivée</span>}
          {e.locked && <span className="tag"><Lock size={12} aria-hidden /> Verrouillée</span>}
          {' '}Par {who[e.author]} · {day(e.updatedAt)}{e.source && ' · source : ' + e.source}</small>
      </div>
      <div className="tools">
        {e.status === 'proposed' && <button className="btn" onClick={() => run('confirm', ref(e))}><Check />Confirmer</button>}
        <button className="icon" aria-label={'Modifier « ' + name + ' »'} onClick={() => setEditing({ id: e.id, text: e.text, label: e.label })}><PenLine /></button>
        <button className="icon" aria-label={(e.locked ? 'Déverrouiller « ' : 'Verrouiller « ') + name + ' »'} aria-pressed={e.locked}
          onClick={() => run('lock', { ...ref(e), locked: !e.locked })}>{e.locked ? <Lock /> : <LockOpen />}</button>
        <button className="icon" aria-label={'Historique de « ' + name + ' »'} onClick={async () => setPopup({ kind: 'history', entry: e, rows: (await call('profile.history', { id: e.id })).history })}><History /></button>
        <button className="icon" aria-label={'Origine de « ' + name + ' »'} onClick={async () => setPopup({ kind: 'evidence', entry: e, info: await call('profile.evidence', { id: e.id }) })}><Info /></button>
        {e.status !== 'archived'
          ? <button className="icon" aria-label={'Archiver « ' + name + ' »'} onClick={() => run('update', { ...ref(e), status: 'archived' })}><Archive /></button>
          : <button className="btn" onClick={() => run('update', { ...ref(e), status: 'active' })}>Réactiver</button>}
        <button className="icon danger" aria-label={'Oublier définitivement « ' + name + ' »'} onClick={() => setPopup({ kind: 'forget', entry: e })}><Eraser /></button>
      </div>
    </li>
  }

  function adder(section: string, label: string) {
    return <form className="adder" onSubmit={ev => {
      ev.preventDefault()
      const data = new FormData(ev.currentTarget), form = ev.currentTarget
      void run('add', { section, label: String(data.get('label') || ''), text: String(data.get('text')) }).then(() => form.reset())
    }}>
      <input name="label" maxLength={200} placeholder="Intitulé (facultatif)" aria-label={'Intitulé de la nouvelle information · ' + label} />
      <input name="text" required maxLength={4000} placeholder="Ajouter une information" aria-label={'Nouvelle information · ' + label} />
      <button className="icon" aria-label={'Ajouter à « ' + label + ' »'} disabled={busy}><Plus /></button>
    </form>
  }

  async function introduce(form: HTMLFormElement) {
    const data = new FormData(form)
    const free = String(data.get('presentation') || '').trim()
    setBusy(true); setError('')
    try {
      if (free) await call('profile.add', { section: 'identity', label: 'Présentation', text: free })
      for (const [label, section] of questions) {
        const answer = String(data.get(label) || '').trim()
        if (!answer) continue
        const old = entries.find(e => e.section === section && e.label === label && e.status !== 'archived')
        if (!old) await call('profile.add', { section, label, text: answer })
        else if (old.text !== answer) await call('profile.update', { ...ref(old), text: answer })
      }
      form.reset(); await load()
    } catch (e) { setError(String(e)) } finally { setBusy(false) }
  }

  const sections = settings?.sections ?? []
  return <div className="page profile">
    <h1>Mon profil étudiant</h1>
    <p>Ce que StudyDesk et vos agents savent de vous, pour adapter les explications, les exercices et les conseils. Seules les rubriques partagées sont accessibles aux agents. Vérifiez l’aperçu et le destinataire avant chaque envoi depuis StudyDesk.</p>
    <div className="buttons">
      <input className="find-profile" type="search" aria-label="Rechercher dans le profil" placeholder="Rechercher dans le profil" spellCheck={false} autoCorrect="off" value={query} onChange={e => setQuery(e.target.value)} />
      <button className="btn" aria-expanded={assistant} onClick={() => setAssistant(!assistant)}>Modifier avec l’IA</button>
      <button className="btn" onClick={() => run('consolidate', {})}>Réorganiser</button>
      <button className="btn" onClick={async () => { try { await call('profileExport') } catch (e) { setError(String(e)) } }}><Download />Exporter</button>
      <button className="btn" onClick={async () => { try { if (await call('profileImport')) await load() } catch (e) { setError(String(e)) } }}><Upload />Importer</button>
    </div>
    {assistant && settings && <ProfileAssistant
      key={JSON.stringify([settings.shared, entries.map(e => [e.id,e.version])])}
      sections={sections.filter(s => settings.shared.includes(s.key))}
      entries={entries.filter(e => e.origin === 'declared' && e.status === 'active' && !e.locked)}
      reload={load} />}
    {error && <p role="alert" className="alert">{error}</p>}

    <div role="tablist" aria-label="Vues du profil" className="tabs">
      {tabs.map(([key, label], i) => <button key={key} type="button" role="tab" id={'tab-' + key} ref={el => { tabRefs.current[i] = el }}
        aria-selected={tab === key} tabIndex={tab === key ? 0 : -1} onClick={() => setTab(key)} onKeyDown={e => keys(e, i)}>{label}</button>)}
    </div>

    <div role="tabpanel" aria-labelledby="tab-categories" hidden={tab !== 'categories'}>
      <details className="block intro" open={empty}>
        <summary>Me présenter</summary>
        <form onSubmit={e => { e.preventDefault(); void introduce(e.currentTarget) }}>
          <label>Présentez-vous librement : qui vous êtes, vos études, vos projets, votre façon de travailler.
            <textarea name="presentation" maxLength={4000} /></label>
          <p>Ce texte est enregistré tel quel. Pour le reformuler, utilisez « Modifier avec l’IA ». Vous pouvez aussi répondre aux questions ci-dessous, toutes facultatives.</p>
          <div className="questions">{questions.map(([label]) => <label key={label}>{label}<input name={label} maxLength={4000} /></label>)}</div>
          <div className="actions"><button className="btn primary" disabled={busy}>Enregistrer</button></div>
        </form>
      </details>

      <section className="block">
        <h2>Ce que l’IA a appris sur moi</h2>
        {learned.length ? <ul className="entries">{learned.map(row)}</ul>
          : <p className="empty">Aucune observation. Les observations des agents apparaîtront ici, marquées « proposées » jusqu’à votre confirmation.</p>}
      </section>
      {sections.map(({ key, label }) => {
        const list = visible.filter(e => e.section === key && !(e.origin === 'observed' && e.status !== 'archived'))
        return <section className="block" key={key}>
          <h2>{label}{settings && !settings.shared.includes(key) && <small> · non partagé avec les agents</small>}</h2>
          {list.length ? <ul className="entries">{list.map(row)}</ul> : <p className="empty">Aucune information.</p>}
          {adder(key, label)}
        </section>
      })}
      <label className="check"><input type="checkbox" checked={archives} onChange={e => setArchives(e.target.checked)} />Afficher les informations archivées</label>
    </div>

    <div role="tabpanel" aria-labelledby="tab-document" hidden={tab !== 'document'}>
      <p>Fichier <code>STUDENT_PROFILE.md</code>, rendu de la base locale à chaque modification : {file}</p>
      <pre className="memory" tabIndex={0}>{markdown}</pre>
    </div>

    <div role="tabpanel" aria-labelledby="tab-settings" hidden={tab !== 'settings'}>
      {settings && <>
        <section className="block">
          <label className="check"><input type="checkbox" {...{ switch: '' }} checked={settings.learning}
            onChange={e => run('configure', { learning: e.target.checked })} />Autoriser les agents à proposer des observations sur ma façon de travailler</label>
          <p>Désactivé, aucune nouvelle observation ne peut être ajoutée par un agent. Vos propres informations restent modifiables.</p>
        </section>
        <section className="block">
          <h2>Sections transmises aux agents</h2>
          <p>Par les outils MCP, une section non cochée n’est ni lisible ni modifiable par Claude Code ou Codex. Le fichier <code>STUDENT_PROFILE.md</code> contient toutes les sections : ne le partagez pas avec un agent qui a accès à vos fichiers.</p>
          {sections.map(({ key, label }) => <label className="check" key={key}><input type="checkbox" checked={settings.shared.includes(key)}
            onChange={e => run('configure', { shared: e.target.checked ? [...settings.shared, key] : settings.shared.filter(k => k !== key) })} />{label}</label>)}
        </section>
        <section className="block">
          <h2>Réinitialiser</h2>
          <p>Efface toutes les informations et leur historique. Les informations déjà oubliées restent bloquées.</p>
          <button className="btn danger" onClick={() => setPopup({ kind: 'reset' })}>Réinitialiser mon profil</button>
        </section>
      </>}
    </div>

    {popup && <Modal close={() => setPopup(undefined)} title={{ history: 'Historique', evidence: 'Origine de l’information', forget: 'Oublier définitivement ?', reset: 'Réinitialiser le profil ?' }[popup.kind]}>
      {popup.kind === 'history' ? <ol className="history">{popup.rows.map(h => <li key={h.version + h.action}>
        <div><b>Version {h.version}</b> · {actions[h.action] ?? h.action} par {who[h.actor as Entry['author']] ?? h.actor} · {day(h.at)}</div>
        <p>{h.label && <b>{h.label} : </b>}{h.text}</p>
        {h.version !== popup.entry.version && <button className="btn" onClick={() => run('restore', { ...ref(popup.entry), restoreVersion: h.version })}>Restaurer cette version</button>}
      </li>)}</ol>
        : popup.kind === 'evidence' ? <dl className="evidence">
          <dt>Catégorie</dt><dd>{badge(popup.entry)}</dd>
          <dt>Source</dt><dd>{popup.info.source || 'Non précisée'}</dd>
          <dt>Preuves</dt><dd>{popup.info.evidence.length ? <ul>{popup.info.evidence.map((p: string) => <li key={p}>{p}</li>)}</ul> : 'Aucune'}</dd>
          <dt>Auteurs</dt><dd>{popup.info.actors.map((a: Entry['author']) => who[a] ?? a).join(', ')} · {popup.info.changes} version(s)</dd>
          <dt>Créée le</dt><dd>{day(popup.info.createdAt)}</dd>
        </dl>
          : popup.kind === 'forget' ? <><p>« {popup.entry.text} » sera effacée avec tout son historique, du profil et du fichier de mémoire.
            Les agents ne pourront plus la réintroduire. Les sauvegardes déjà faites la contiennent encore.</p>
            <button className="btn primary" onClick={() => run('forget', ref(popup.entry))}>Oublier</button></>
            : <><p>Toutes les informations du profil et leur historique seront effacés. Exportez le profil avant si vous souhaitez le conserver.</p>
              <button className="btn primary" onClick={() => run('reset', {})}>Réinitialiser</button></>}
    </Modal>}
  </div>
}
