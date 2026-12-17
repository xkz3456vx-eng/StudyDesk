import { useEffect, useRef, useState, type ClipboardEvent } from 'react'
import { CalendarDays, CircleAlert, ClipboardList, GraduationCap, ImageUp, LogIn, LogOut, QrCode, RefreshCw } from 'lucide-react'
import { Modal } from './Modal'
import './agents.css'
import './school.css'

type Platform = 'ed' | 'pronote'
type Lesson = { start: string; end?: string; subject: string; teacher: string; room: string; cancelled: boolean; status?: string }
type Homework = { due: string; subject: string; text: string; done: boolean; test: boolean }
type Grade = { date?: string; subject: string; title: string; value: string; outOf: string; coefficient?: string; classAverage?: string; period: string }
type Data = { student: { name: string; classe: string; school: string }; lessons: Lesson[]; homework: Homework[]; grades: Grade[]; syncedAt: string }
type Status = { accounts: Partial<Record<Platform, { identifiant?: string; url?: string; name?: string; lastSync?: string }>>; data: Partial<Record<Platform, Data>> }
type Step = { state: 'question'; question: string; choices: string[] } | { state: 'totp' } | null

const { call } = window.desk
const names: Record<Platform, string> = { ed: 'École Directe', pronote: 'Pronote' }
const day = (d: string) => new Date(d.slice(0, 10) + 'T12:00').toLocaleDateString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long' })
const time = (d?: string) => d?.slice(11, 16) ?? ''
const when = (d?: string) => (d ? new Date(d).toLocaleString('fr-FR', { dateStyle: 'short', timeStyle: 'short' }) : '')

function readImage(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const r = new FileReader()
    r.onload = () => resolve(String(r.result).split(',')[1] ?? '')
    r.onerror = () => reject(new Error('Image illisible.'))
    r.readAsDataURL(file)
  })
}

export default function School() {
  const [status, setStatus] = useState<Status>({ accounts: {}, data: {} })
  const submitting = useRef(false)
  const [busy, setBusy] = useState<string>('')
  const [error, setError] = useState('')
  const [step, setStep] = useState<Step>(null)
  const [choice, setChoice] = useState(-1)
  const [method, setMethod] = useState<'qr' | 'password'>('qr')
  const [image, setImage] = useState<{ name: string; data: string } | null>(null)
  const [leave, setLeave] = useState<Platform>()
  const [shown, setShown] = useState<Platform>('ed')

  async function load() {
    const s = (await call('school.status')) as Status
    setStatus(s)
    if (!s.data[shown] && s.data.pronote) setShown('pronote')
  }
  useEffect(() => { void load().catch((e) => setError(String(e))) }, [])

  async function run(key: Platform, op: string, args: object = {}) {
    if (submitting.current) return false
    submitting.current = true
    setBusy(key)
    setError('')
    try {
      const result = await call('school.' + op, args)
      if (key === 'ed') {
        setChoice(-1)
        if (result?.state === 'question' || result?.state === 'totp') {
          setStep(result)
          return true
        }
        setStep(null)
      }
      if (op.startsWith('pronote') || op === 'edLogin' || op === 'edAnswer' || op === 'edTotp') {
        setShown(key)
      }
      await load()
      return true
    } catch (e) {
      setError(String(e))
      if (key === 'ed') {
        // Le moteur consomme chaque question une seule fois, même en cas d’échec.
        setStep(null)
        setChoice(-1)
        // Le compte peut déjà être enregistré si seule la synchronisation a échoué.
        // Relire le statut local sans écraser l’erreur ni refaire de requête distante.
        await load().catch(() => {})
      }
      return false
    } finally {
      submitting.current = false
      setBusy('')
    }
  }

  function form(e: React.FormEvent<HTMLFormElement>) {
    e.preventDefault()
    return Object.fromEntries(new FormData(e.currentTarget)) as Record<string, string>
  }

  async function paste(e: ClipboardEvent) {
    const file = [...e.clipboardData.files].find((f) => f.type.startsWith('image/'))
    if (!file) return
    e.preventDefault()
    setImage({ name: 'Capture collée', data: await readImage(file) })
  }

  const ed = status.accounts.ed, pronote = status.accounts.pronote
  const data = status.data[shown]
  const connected = (['ed', 'pronote'] as Platform[]).filter((p) => status.accounts[p])
  const today = new Date().toISOString().slice(0, 10)
  const lessonsByDay: [string, Lesson[]][] = []
  for (const l of data?.lessons ?? []) {
    const d = l.start.slice(0, 10)
    const last = lessonsByDay.at(-1)
    if (last?.[0] === d) last[1].push(l)
    else lessonsByDay.push([d, [l]])
  }

  return <div className="page agents school">
    <h1>Vie scolaire</h1>
    <p>StudyDesk se connecte directement à École Directe et à Pronote pour afficher ton emploi du temps, tes devoirs et tes notes. Lecture seule : rien n’est modifié sur ton compte. Les données restent sur ce Mac et ne sont transmises à aucune IA. Le mot de passe et les jetons sont gardés dans le Trousseau macOS.</p>
    <p className="state"><CircleAlert />Ces deux services n’ont pas d’API officielle : une mise à jour de leur site peut interrompre la connexion jusqu’à une mise à jour de StudyDesk.</p>
    {error && <p role="alert" className="alert">{error}</p>}

    <div className="cards">
      <section className="card" aria-labelledby="ed-title">
        <h3 id="ed-title"><GraduationCap />École Directe</h3>
        {ed && !step ? <>
          <p>Connecté : <b>{ed.name || ed.identifiant}</b>{ed.lastSync && <> · synchronisé le {when(ed.lastSync)}</>}</p>
          <div className="buttons">
            <button className="btn primary" disabled={!!busy} onClick={() => run('ed', 'sync', { platform: 'ed' })}><RefreshCw />{busy === 'ed' ? 'Synchronisation…' : 'Synchroniser'}</button>
            <button className="btn" onClick={() => setLeave('ed')}><LogOut />Déconnecter</button>
          </div>
        </> : !step && <form onSubmit={(e) => { void run('ed', 'edLogin', form(e)) }}>
          <label htmlFor="ed-id">Identifiant</label>
          <input id="ed-id" name="identifiant" autoComplete="username" autoCorrect="off" autoCapitalize="off" spellCheck={false} required />
          <label htmlFor="ed-pw">Mot de passe</label>
          <input id="ed-pw" name="motdepasse" type="password" autoComplete="current-password" required />
          <button className="btn primary" disabled={!!busy}><LogIn />{busy === 'ed' ? 'Connexion…' : 'Se connecter'}</button>
        </form>}
        {step?.state === 'question' && <form onSubmit={(e) => { e.preventDefault(); if (choice >= 0) void run('ed', 'edAnswer', { choice }) }}>
          <fieldset disabled={!!busy}>
            <legend>École Directe vérifie que c’est bien toi : {step.question}</legend>
            {step.choices.map((c, i) => <label key={i} className="choice"><input type="radio" name="choix" checked={choice === i} onChange={() => setChoice(i)} />{c}</label>)}
          </fieldset>
          <p className="state">Une seule tentative : en cas d’erreur, le compte peut être bloqué un moment.</p>
          <div className="buttons">
            <button className="btn primary" disabled={choice < 0 || !!busy}>{busy === 'ed' ? 'Vérification…' : 'Valider'}</button>
            <button type="button" className="btn" disabled={!!busy} onClick={() => run('ed', 'edCancel')}>Annuler</button>
          </div>
        </form>}
        {step?.state === 'totp' && <form onSubmit={(e) => { const v = form(e); void run('ed', 'edTotp', v) }}>
          <label htmlFor="ed-totp">Code de ton application d’authentification</label>
          <input id="ed-totp" name="code" inputMode="numeric" autoComplete="one-time-code" pattern="[0-9]{6}" required />
          <button className="btn primary" disabled={!!busy}>Valider</button>
          <button type="button" className="btn" disabled={!!busy} onClick={() => run('ed', 'edCancel')}>Annuler</button>
        </form>}
      </section>

      <section className="card" aria-labelledby="pronote-title">
        <h3 id="pronote-title"><QrCode />Pronote</h3>
        {pronote ? <>
          <p>Connecté : <b>{pronote.name}</b>{pronote.lastSync && <> · synchronisé le {when(pronote.lastSync)}</>}</p>
          <form className="buttons" onSubmit={(e) => { const v = form(e); void run('pronote', 'sync', { platform: 'pronote', pin: v.pin }) }}>
            <button className="btn primary" disabled={!!busy}><RefreshCw />{busy === 'pronote' ? 'Synchronisation…' : 'Synchroniser'}</button>
            {/PIN/.test(error) && <input name="pin" aria-label="Code PIN de sécurité Pronote" placeholder="Code PIN" inputMode="numeric" autoComplete="off" />}
            <button type="button" className="btn" onClick={() => setLeave('pronote')}><LogOut />Déconnecter</button>
          </form>
        </> : <>
          <div role="radiogroup" aria-label="Méthode de connexion Pronote" className="buttons">
            <label className="choice"><input type="radio" checked={method === 'qr'} onChange={() => setMethod('qr')} />QR code (conseillé, marche avec un ENT)</label>
            <label className="choice"><input type="radio" checked={method === 'password'} onChange={() => setMethod('password')} />Identifiant et mot de passe</label>
          </div>
          {method === 'qr' ? <form onSubmit={(e) => { const v = form(e); if (image) void run('pronote', 'pronoteQr', { image: image.data, pin: v.pin }).then((ok) => ok && setImage(null)) }}>
            <ol className="steps">
              <li>Ouvre Pronote dans ton navigateur et clique sur l’icône QR code (« Connexion à l’application mobile »).</li>
              <li>Choisis un code à 4 chiffres : le QR code s’affiche, il reste valable 10 minutes.</li>
              <li>Capture-le avec ⌃⇧⌘4 puis colle-le ci-dessous (⌘V), ou choisis une image.</li>
            </ol>
            <div className="drop" tabIndex={0} role="button" aria-label="Zone où coller la capture du QR code" onPaste={paste}>
              <ImageUp />{image ? image.name : 'Clique ici puis colle la capture (⌘V)'}
            </div>
            <label className="btn file">Choisir une image<input type="file" accept="image/png,image/jpeg" onChange={async (e) => { const f = e.target.files?.[0]; if (f) setImage({ name: f.name, data: await readImage(f) }) }} /></label>
            <label htmlFor="pr-pin">Code à 4 chiffres choisi dans Pronote</label>
            <input id="pr-pin" name="pin" inputMode="numeric" pattern="[0-9]{4}" maxLength={4} autoComplete="off" required />
            <button className="btn primary" disabled={!image || !!busy}><LogIn />{busy === 'pronote' ? 'Connexion…' : 'Se connecter'}</button>
          </form> : <form onSubmit={(e) => { const v = form(e); void run('pronote', 'pronoteLogin', v) }}>
            <label htmlFor="pr-url">Adresse de ton Pronote (page élève)</label>
            <input id="pr-url" name="url" type="url" placeholder="https://…index-education.net/pronote/eleve.html" autoCorrect="off" spellCheck={false} required />
            <label htmlFor="pr-id">Identifiant</label>
            <input id="pr-id" name="identifiant" autoComplete="username" autoCorrect="off" autoCapitalize="off" spellCheck={false} required />
            <label htmlFor="pr-pw">Mot de passe</label>
            <input id="pr-pw" name="motdepasse" type="password" autoComplete="current-password" required />
            <label htmlFor="pr-sec">Code PIN de sécurité (seulement si Pronote en demande un)</label>
            <input id="pr-sec" name="pin" inputMode="numeric" autoComplete="off" />
            <p className="state">Le mot de passe sert une seule fois : StudyDesk l’échange aussitôt contre un jeton et ne le garde pas. Si ton lycée passe par un ENT, utilise le QR code.</p>
            <button className="btn primary" disabled={!!busy}><LogIn />{busy === 'pronote' ? 'Connexion…' : 'Se connecter'}</button>
          </form>}
        </>}
      </section>
    </div>

    {data && <section className="block school-data" aria-label={'Données ' + names[shown]}>
      {connected.length > 1 && <div role="radiogroup" aria-label="Source" className="buttons">
        {connected.map((p) => <label key={p} className="choice"><input type="radio" checked={shown === p} onChange={() => setShown(p)} />{names[p]}</label>)}
      </div>}
      <p className="state">{[data.student.name, data.student.classe, data.student.school].filter(Boolean).join(' · ')} — données du {when(data.syncedAt)}</p>
      <div className="split">
        <div>
          <h2><CalendarDays />Emploi du temps</h2>
          {!lessonsByDay.length && <p>Aucun cours sur les 14 prochains jours.</p>}
          {lessonsByDay.map(([d, list]) => <div key={d} className="day">
            <h3>{day(d)}</h3>
            <ul>{list.map((l, i) => <li key={i} className={l.cancelled ? 'cancelled' : ''}>
              <span className="hour">{time(l.start)}{l.end && '–' + time(l.end)}</span> <b>{l.subject || 'Cours'}</b>
              {(l.room || l.teacher) && <small> · {[l.room, l.teacher].filter(Boolean).join(' · ')}</small>}
              {l.cancelled && <small className="tag"> annulé</small>}{!l.cancelled && l.status && <small className="tag"> {l.status}</small>}
            </li>)}</ul>
          </div>)}
        </div>
        <div>
          <h2><ClipboardList />Devoirs</h2>
          {!data.homework.length && <p>Aucun devoir dans les 14 prochains jours.</p>}
          <ul className="homework">{data.homework.map((h, i) => <li key={i} className={h.done ? 'done' : ''}>
            <div><b>{h.subject}</b> <small>pour {h.due === today ? 'aujourd’hui' : day(h.due)}</small>{h.test && <small className="tag"> contrôle</small>}{h.done && <small className="tag"> fait</small>}</div>
            {h.text && <p>{h.text}</p>}
          </li>)}</ul>
          <h2><GraduationCap />Dernières notes</h2>
          {!data.grades.length && <p>Aucune note pour le moment.</p>}
          <table className="grades">
            <thead><tr><th scope="col">Date</th><th scope="col">Matière</th><th scope="col">Note</th><th scope="col">Classe</th></tr></thead>
            <tbody>{data.grades.slice(0, 30).map((g, i) => <tr key={i}>
              <td>{g.date ? new Date(g.date + 'T12:00').toLocaleDateString('fr-FR') : ''}</td>
              <td>{g.subject}{g.title && <small> · {g.title}</small>}</td>
              <td><b>{g.value}</b>{g.outOf && g.outOf !== '20' ? '/' + g.outOf : ''}{g.coefficient && g.coefficient !== '1' && <small> (coef. {g.coefficient})</small>}</td>
              <td>{g.classAverage ?? ''}</td>
            </tr>)}</tbody>
          </table>
        </div>
      </div>
    </section>}

    {leave && <Modal title={'Déconnecter ' + names[leave] + ' ?'} close={() => setLeave(undefined)}>
      <p>Les données affichées et les accès enregistrés dans le Trousseau seront effacés de ce Mac. Ton compte {names[leave]} n’est pas modifié.</p>
      <button className="btn primary" onClick={() => { const p = leave; setLeave(undefined); void run(p, 'disconnect', { platform: p }) }}><LogOut />Déconnecter</button>
    </Modal>}
  </div>
}
