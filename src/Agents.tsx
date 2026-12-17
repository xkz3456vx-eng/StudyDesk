import { useEffect, useId, useState } from 'react'
import { ArrowDown, ArrowUp, CircleCheck, CircleAlert, CircleDashed, ExternalLink, KeyRound, LogIn, Monitor, Plus, RefreshCw, Trash2, Zap } from 'lucide-react'
import { Modal } from './Modal'
import './agents.css'

type Test = { ok: boolean; at: string; ms: number; model?: string } | null
type CliState = { id: 'claude' | 'codex'; name: string; version: string; installed: boolean; lastTest: Test }
type Conn = { id: string; kind: 'anthropic' | 'openai'; label: string; baseUrl: string; model: string; hasKey: boolean; local: boolean; lastTest: Test }
type Local = { name: string; baseUrl: string; running: boolean; models: string[] }
type Choice = { model: string; effort: string }
type Routing = { models?: Record<string, Record<string, Choice>>; choice?: Choice & { name: string; scope: string }; primary?: string; verifier?: string; fallback?: string[]; privateLocalOnly: boolean }
type Status = { cli: CliState[]; connections: Conn[]; local: Local[]; testPrompt: string; routing: Routing }
type Note = { ok: boolean; text: string }

const { call } = window.desk
// Adresses publiques des services. Modifiables avant l’enregistrement ;
// « Charger les modèles » vérifie l’adresse et la clé.
const presets: { name: string; kind: Conn['kind']; baseUrl: string }[] = [
  { name: 'Anthropic (Claude)', kind: 'anthropic', baseUrl: 'https://api.anthropic.com' },
  { name: 'OpenAI', kind: 'openai', baseUrl: 'https://api.openai.com/v1' },
  { name: 'Mistral', kind: 'openai', baseUrl: 'https://api.mistral.ai/v1' },
  { name: 'Google Gemini', kind: 'openai', baseUrl: 'https://generativelanguage.googleapis.com/v1beta/openai' },
  { name: 'Groq', kind: 'openai', baseUrl: 'https://api.groq.com/openai/v1' },
  { name: 'OpenRouter', kind: 'openai', baseUrl: 'https://openrouter.ai/api/v1' },
  { name: 'DeepSeek', kind: 'openai', baseUrl: 'https://api.deepseek.com' },
  { name: 'xAI', kind: 'openai', baseUrl: 'https://api.x.ai/v1' },
  { name: 'Autre service compatible OpenAI', kind: 'openai', baseUrl: 'https://' },
]
const when = (t: NonNullable<Test>) => new Date(t.at).toLocaleString('fr-FR', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' })
// Identifiers, not prose: no autocorrection (Modern Web Guidance, forms).
const ident = { autoCorrect: 'off', autoCapitalize: 'none', spellCheck: false } as const

function state(t: Test, fallback: string) {
  if (t?.ok) return <span className="state ok"><CircleCheck size={15} aria-hidden />Connecté · testé le {when(t)}</span>
  if (t) return <span className="state bad"><CircleAlert size={15} aria-hidden />Échec du test du {when(t)}</span>
  return <span className="state"><CircleDashed size={15} aria-hidden />{fallback}</span>
}

const tasks = {
  default: 'Par défaut', guide: 'Exercice général', math: 'Mathématiques', writing: 'Rédaction',
  correction: 'Correction', profile: 'Profil', observe: 'Analyse du travail', recommend: 'Conseils', review: 'Vérification',
}
function ModelSettings({ name, choices, save, busy }: {
  name: CliState['id']; choices?: Record<string, Choice>; save: (patch: Partial<Routing>) => Promise<boolean>; busy: boolean
}) {
  const [scope, setScope] = useState('default')
  const current = choices?.[scope]
  const defaults = scope !== 'default' ? choices?.default : undefined
  return <fieldset disabled={busy} className="model-settings">
    <legend>Modèle et raisonnement</legend>
    <label>Tâche<select value={scope} onChange={e => setScope(e.target.value)}>
      {Object.entries(tasks).map(([id, label]) => <option key={id} value={id}>{label}</option>)}
    </select></label>
    <form key={JSON.stringify([scope, current])} onSubmit={e => {
      e.preventDefault()
      const fields = new FormData(e.currentTarget)
      void save({ choice: { name, scope, model: String(fields.get('model')).trim(), effort: String(fields.get('effort')) } })
    }}>
      <label>Identifiant du modèle<input id={`model-${name}`} name="model" maxLength={120} {...ident} defaultValue={current?.model}
        placeholder={defaults?.model || 'Choix du fournisseur'} /></label>
      <label>Effort de raisonnement<select name="effort" defaultValue={current?.effort || ''}>
        <option value="">{scope === 'default' ? 'Choix du fournisseur' : 'Réglage par défaut'}</option>
        <option value="low">Faible</option><option value="medium">Moyen</option><option value="high">Élevé</option>
        <option value={name === 'codex' ? 'xhigh' : 'max'}>Maximal</option>
      </select></label>
      <button className="btn" type="submit">Enregistrer pour cette tâche</button>
    </form>
    <small>Un champ vide reprend le réglage par défaut. Les niveaux disponibles dépendent du modèle et de votre abonnement.</small>
  </fieldset>
}

export default function Agents() {
  const [status, setStatus] = useState<Status>()
  const [busy, setBusy] = useState('')
  const [notes, setNotes] = useState<Record<string, Note>>({})
  const [models, setModels] = useState<Record<string, string[]>>({})
  const [preset, setPreset] = useState(0)
  const [remove, setRemove] = useState<Conn>()
  const ids = { form: useId(), preset: useId(), label: useId(), url: useId(), key: useId(), help: useId() }

  async function refresh() {
    try { setStatus(await call('ai.status')) }
    catch (e) { setNotes(n => ({ ...n, status: { ok: false, text: String(e) } })) }
  }
  useEffect(() => { void refresh() }, [])

  async function run(key: string, op: string, args: object, done?: (r: any) => string) {
    setBusy(key)
    try {
      const r = await call('ai.' + op, args)
      if (done) setNotes(n => ({ ...n, [key]: { ok: true, text: done(r) } }))
      return true
    } catch (e) {
      setNotes(n => ({ ...n, [key]: { ok: false, text: String(e) } }))
      return false
    } finally {
      await refresh()
      setBusy('')
    }
  }
  const reply = (r: { reply: string; ms: number; reported?: string }) => `Réponse reçue en ${(r.ms / 1000).toFixed(1)} s : « ${r.reply} » · Modèle communiqué par le fournisseur — ${r.reported || "non précisé"}`
  const note = (key: string) => notes[key] && <p className={'result ' + (notes[key].ok ? 'ok' : 'bad')} role="status">{notes[key].text}</p>

  async function loadModels(c: Conn) {
    setBusy('models' + c.id)
    try {
      const list: string[] = await call('ai.models', { id: c.id })
      setModels(m => ({ ...m, [c.id]: list }))
      setNotes(n => ({ ...n, ['test' + c.id]: { ok: true, text: `${list.length} modèle(s) disponible(s) : choisissez-en un.` } }))
    } catch (e) {
      setNotes(n => ({ ...n, ['test' + c.id]: { ok: false, text: String(e) } }))
    } finally { setBusy('') }
  }

  function connection(c: Conn) {
    const list = models[c.id]
    const pick = 'modele-' + c.id
    const save = (model: string) => run('test' + c.id, 'save', { id: c.id, kind: c.kind, label: c.label, baseUrl: c.baseUrl, model }, () => 'Modèle enregistré : cliquez sur « Tester ».')
    return <article key={c.id} className="card">
      <h3>{c.label} <small>{c.local ? 'sur ce Mac' : 'service distant'} · {c.baseUrl}</small></h3>
      {state(c.lastTest, c.model ? 'Pas encore testé' : 'Choisissez un modèle')}
      <div className="row-form">
        <label htmlFor={pick}>Modèle</label>
        {list?.length
          ? <select id={pick} value={c.model} onChange={e => save(e.target.value)}>
              {!c.model && <option value="">Choisir…</option>}{list.map(m => <option key={m}>{m}</option>)}</select>
          : <input id={pick} key={c.model} defaultValue={c.model} placeholder="Nom du modèle" {...ident} enterKeyHint="done"
              onKeyDown={e => { if (e.key === 'Enter') void save(e.currentTarget.value.trim()) }}
              onBlur={e => { if (e.currentTarget.value.trim() !== c.model) void save(e.currentTarget.value.trim()) }} />}
        <button className="btn" disabled={!!busy} onClick={() => loadModels(c)}>{busy === 'models' + c.id ? 'Chargement…' : 'Charger les modèles'}</button>
      </div>
      <div className="buttons">
        <button className="btn primary" disabled={!!busy || !c.model} onClick={() => run('test' + c.id, 'test', { id: c.id }, reply)}><Zap />{busy === 'test' + c.id ? 'Test en cours…' : 'Tester'}</button>
        <button className="btn" onClick={() => setRemove(c)}><Trash2 />Supprimer</button>
      </div>
      {note('test' + c.id)}
    </article>
  }

  // Every agent StudyDesk can use: installed CLIs and saved connections.
  const agents = [
    ...(status?.cli.filter(c => c.installed).map(c => ({ id: 'cli:' + c.id, label: c.name + ' (abonnement)', ok: !!c.lastTest?.ok })) ?? []),
    ...(status?.connections.map(c => ({ id: c.id, label: c.label + (c.local ? ' (sur ce Mac)' : ' (clé API)'), ok: !!c.lastTest?.ok })) ?? []),
  ]
  const name = (id?: string) => agents.find(a => a.id === id)?.label ?? 'aucun'
  const routing = status?.routing
  const fallback = routing?.fallback ?? []
  const setRouting = (patch: Partial<Routing>) => run('routing', 'setRouting', patch, () => 'Choix enregistré.')
  const move = (i: number, d: number) => {
    const next = [...fallback]; const [x] = next.splice(i, 1); next.splice(i + d, 0, x); void setRouting({ fallback: next })
  }
  const choice = routing && <section className="block">
    <h2>Choix de l’agent</h2>
    <p>L’agent principal répond par défaut. Pour l’aide guidée, vous pouvez choisir un agent de secours avant chaque envoi. La relecture par un second agent nécessite votre accord. Préférez des agents marqués « testé ».</p>
    <div className="card">
      <div className="row-form">
        <label htmlFor={ids.form + '-p'}>Agent principal</label>
        <select id={ids.form + '-p'} value={routing.primary ?? ''} onChange={e => setRouting({ primary: e.target.value })}>
          <option value="">Choisir…</option>{agents.map(a => <option key={a.id} value={a.id}>{a.label}{a.ok ? ' · testé' : ''}</option>)}</select>
      </div>
      <div className="row-form">
        <label htmlFor={ids.form + '-v'}>Agent de vérification</label>
        <select id={ids.form + '-v'} value={routing.verifier ?? ''} onChange={e => setRouting({ verifier: e.target.value })}>
          <option value="">Aucun</option>{agents.map(a => <option key={a.id} value={a.id}>{a.label}{a.ok ? ' · testé' : ''}</option>)}</select>
      </div>
      <h3>Ordre de secours</h3>
      {fallback.length ? <ol className="steps">{fallback.map((id, i) => <li key={id}>{name(id)}
        <button className="icon" aria-label={'Monter « ' + name(id) + ' »'} disabled={i === 0} onClick={() => move(i, -1)}><ArrowUp /></button>
        <button className="icon" aria-label={'Descendre « ' + name(id) + ' »'} disabled={i === fallback.length - 1} onClick={() => move(i, 1)}><ArrowDown /></button>
        <button className="icon" aria-label={'Retirer « ' + name(id) + ' » de l’ordre de secours'} onClick={() => setRouting({ fallback: fallback.filter(f => f !== id) })}><Trash2 /></button>
      </li>)}</ol> : <p>Aucun agent de secours.</p>}
      <div className="buttons">{agents.filter(a => a.id !== routing.primary && !fallback.includes(a.id)).map(a =>
        <button key={a.id} className="btn" onClick={() => setRouting({ fallback: [...fallback, a.id] })}><Plus />{a.label}</button>)}</div>
      <p>Les documents privés sont réservés aux modèles locaux. Vérifiez que le serveur local fonctionne hors ligne.</p>
      {note('routing')}
    </div>
  </section>

  const p = presets[preset]
  return <div className="page agents">
    <h1>Agents IA</h1>
    <p>Trois façons de connecter une IA à StudyDesk. Chaque test envoie la phrase « {status?.testPrompt ?? 'Réponds uniquement par le mot OK.'} », sans aucun cours ni information personnelle (Claude Code et Codex y ajoutent leurs propres consignes).
      L’aide guidée des exercices utilise ces connexions avec votre accord.</p>
    {note('status')}
    <button className="btn" onClick={() => { setBusy('status'); void refresh().finally(() => setBusy('')) }} disabled={!!busy}><RefreshCw />Vérifier à nouveau</button>
    <div className="buttons">
      {status?.cli.map(c => (
        <button key={c.id} type="button" className="btn" disabled={!!busy}
          onClick={() => {
            const field = document.getElementById(`model-${c.id}`)
            field?.scrollIntoView({ block: 'center' })
            field?.focus({ preventScroll: true })
          }}>
          Modèle de {c.name}
        </button>
      ))}
    </div>
    {choice}

    <section className="block">
      <h2>1. Claude Code et Codex, avec votre abonnement</h2>
      <p>Connectez-vous une seule fois dans la fenêtre officielle du fournisseur : StudyDesk ne voit jamais votre mot de passe. Cliquez ensuite sur « Tester ».</p>
      <div className="cards">{status?.cli.map(c => <article key={c.id} className="card">
        <h3>{c.name} {c.version && <small>version {c.version}</small>}</h3>
        <ModelSettings name={c.id} choices={routing?.models?.[c.id]} busy={!!busy}
          save={patch => run('choice' + c.id, 'setRouting', patch, () => 'Réglage enregistré.')} />
        {note('choice' + c.id)}
        {!c.installed ? <>
          <span className="state bad"><CircleAlert size={15} aria-hidden />Non installé sur ce Mac</span>
          <p>Installez-le en suivant la page officielle, puis cliquez sur « Vérifier à nouveau ».</p>
          <button className="btn" onClick={() => run('open' + c.id, 'open', { target: c.id })}><ExternalLink />Page d’installation officielle</button>
        </> : <>
          {state(c.lastTest, 'Réglage par défaut non testé')}
          <ol className="steps">
            <li>Si vous n’êtes pas connecté : « Se connecter » ouvre le Terminal sur la commande officielle. Suivez ses instructions dans le navigateur.</li>
            <li>« Tester » utilise le réglage par défaut enregistré.</li>
          </ol>
          <div className="buttons">
            <button className="btn" disabled={!!busy} onClick={() => run('test' + c.id, 'cliLogin', { name: c.id }, () => 'Terminal ouvert. Terminez la connexion, puis cliquez sur « Tester ».')}><LogIn />Se connecter</button>
            <button className="btn primary" disabled={!!busy} onClick={() => run('test' + c.id, 'cliTest', { name: c.id }, reply)}><Zap />{busy === 'test' + c.id ? 'Test en cours…' : 'Tester'}</button>
          </div>
        </>}
        {note('test' + c.id) || note('open' + c.id)}
      </article>)}</div>
    </section>

    <section className="block">
      <h2>2. Clés API, pour n’importe quel fournisseur</h2>
      <p>Claude ou tout service compatible OpenAI (OpenAI, Mistral, Gemini, Groq, OpenRouter, DeepSeek…). La clé est rangée dans le Trousseau macOS et n’est plus jamais affichée.</p>
      {status?.connections.filter(c => !c.local).map(connection)}
      <form className="card add" aria-labelledby={ids.form} onSubmit={async e => {
        e.preventDefault()
        const form = e.currentTarget, d = new FormData(form)
        const ok = await run('add', 'save', { kind: p.kind, label: d.get('label'), baseUrl: d.get('url'), key: d.get('key') },
          () => 'Clé enregistrée. Cliquez sur « Charger les modèles », choisissez-en un, puis « Tester ».')
        if (ok) form.reset()
      }}>
        <h3 id={ids.form}><KeyRound size={17} aria-hidden /> Ajouter une clé API</h3>
        <label htmlFor={ids.preset}>Fournisseur</label>
        <select id={ids.preset} value={preset} onChange={e => setPreset(Number(e.target.value))}>{presets.map((x, i) => <option key={x.name} value={i}>{x.name}</option>)}</select>
        <label htmlFor={ids.label}>Nom de la connexion</label>
        <input id={ids.label} name="label" key={'l' + preset} defaultValue={p.name.split(' (')[0]} required maxLength={80} />
        <label htmlFor={ids.url}>Adresse de l’API</label>
        <input id={ids.url} name="url" key={'u' + preset} type="url" defaultValue={p.baseUrl} required {...ident} />
        <label htmlFor={ids.key}>Clé API{p.kind === 'anthropic' ? '' : ' (facultative pour un service sans clé)'}</label>
        <input id={ids.key} name="key" type="password" required={p.kind === 'anthropic'} maxLength={400} aria-describedby={ids.help} {...ident} />
        <small id={ids.help}>Créez la clé sur le site du fournisseur, puis collez-la ici.</small>
        <div className="actions"><button className="btn primary" disabled={!!busy}><Plus />Enregistrer</button></div>
        {note('add')}
      </form>
    </section>

    <section className="block">
      <h2>3. Modèles locaux, sur ce Mac et sans Internet</h2>
      <p>Ollama et LM Studio font tourner des modèles sur le Mac : rien ne sort de l’ordinateur. Lancez l’application, téléchargez-y un modèle, puis cliquez sur « Vérifier à nouveau ».</p>
      <div className="cards">{status?.local.map(l => {
        const added = status.connections.some(c => c.baseUrl === l.baseUrl)
        return <article key={l.name} className="card">
          <h3><Monitor size={17} aria-hidden /> {l.name}</h3>
          {l.running ? <>
            <span className="state ok"><CircleCheck size={15} aria-hidden />Serveur détecté · {l.models.length} modèle(s)</span>
            {added ? <p>Déjà ajouté ci-dessous.</p>
              : l.models.length ? <button className="btn" disabled={!!busy}
                  onClick={() => run('local' + l.name, 'save', { kind: 'openai', label: l.name, baseUrl: l.baseUrl, model: l.models[0] }, () => 'Ajouté. Testez-le ci-dessous.')}><Plus />Ajouter</button>
              : <p>Aucun modèle disponible : téléchargez-en un dans {l.name}.</p>}
          </> : <>
            <span className="state"><CircleDashed size={15} aria-hidden />Non détecté : application fermée ou non installée</span>
            <button className="btn" onClick={() => run('local' + l.name, 'open', { target: l.name === 'Ollama' ? 'ollama' : 'lmstudio' })}><ExternalLink />Site officiel</button>
          </>}
          {note('local' + l.name)}
        </article>
      })}</div>
      {status?.connections.filter(c => c.local).map(connection)}
    </section>

    <section className="block">
      <h2>Outils StudyDesk pour les agents</h2>
      <p>Le serveur MCP local donne aux agents un accès en lecture aux documents que vous désignez, et au profil étudiant si vous l’autorisez (documentation : <code>docs/mcp.md</code>).</p>
    </section>

    {remove && <Modal title="Supprimer la connexion ?" close={() => setRemove(undefined)}>
      <p>« {remove.label} » sera retirée{remove.hasKey ? ' et sa clé effacée du Trousseau' : ''}. La clé reste valable chez le fournisseur : révoquez-la sur son site si besoin.</p>
      <button className="btn primary" onClick={() => { const c = remove; setRemove(undefined); void run('test' + c.id, 'remove', { id: c.id }) }}><Trash2 />Supprimer</button>
    </Modal>}
  </div>
}
