import { useState } from 'react'
import './tutor.css'

type Target = {
  id: string
  label: string
  effort?: string
  model?: string
  baseUrl?: string
  local: boolean
}
type Preview = {
  data: Record<string, unknown>
  private: boolean
  targets: Target[]
}
type Result = {
  requested?: string
  reported?: string
  agent: string
  hints?: string[]
  recommendation?: string
  proposal?: {
    text: string
    source: string
    evidence?: string[]
    confidence?: number
  }
}

export function RequestForm({
  args,
  flush,
  reload,
}: {
  args: Record<string, unknown>
  flush?: () => Promise<boolean>
  reload?: () => Promise<void>
}) {
  const [preview, setPreview] = useState<Preview>()
  const [target, setTarget] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [reply, setReply] = useState<Result>()
  const [review, setReview] = useState<{original: Preview; agentId: string; text: string}>()
  const [shown, setShown] = useState(1)

  const [saved, setSaved] = useState(false)
  async function confirm() {
    setBusy(true)
    setError('')
    try {
      await window.desk.call('profile.acceptSuggestion', { ...reply?.proposal, confirm: true })
      setReply(undefined)
      setSaved(true)
      await reload?.()
    } catch (e) {
      setError(String(e))
    } finally {
      setBusy(false)
    }
  }

  async function run(send: boolean) {
    setBusy(true)
    setError('')
    setSaved(false)
    try {
      if (flush && !(await flush())) throw new Error('Enregistrez le document avant de continuer.')
      if (send) {
        const response = await window.desk.call('ai.send', {
          ...args,
          preview,
          target,
          consent: true,
        })
        setReply(response)
        if (!args.review && preview) setReview({
          original: preview, agentId: target,
          text: response.hints?.join('\n') ?? response.recommendation ?? response.proposal?.text,
        })
        setShown(1)
        setPreview(undefined)
      } else {
        const next: Preview = await window.desk.call('ai.preview', args)
        setPreview(next)
        setTarget(next.targets[0]?.id ?? '')
        setReply(undefined)
      }
    } catch (e) {
      setError(String(e))
      setPreview(undefined)
    } finally {
      setBusy(false)
    }
  }

  return (
    <>
      {!preview && (
        <button className="btn" type="button" disabled={busy} onClick={() => run(false)}>
          {!!args.review ? 'Préparer une relecture' : 'Voir avant envoi'}
        </button>
      )}
      {preview && (
        <fieldset disabled={busy}>
          <legend>Contenu à transmettre</legend>
          <pre>{JSON.stringify(preview.data, null, 2)}</pre>
          {preview.private && (
            <p>Document privé. Vérifiez que le modèle du serveur local fonctionne hors ligne.</p>
          )}
          {preview.targets.length ? (
            <>
              <label>
                Destinataire
                <select value={target} onChange={(e) => setTarget(e.target.value)}>
                  {preview.targets.map((t) => (
                    <option key={t.id} value={t.id}>
                      {t.local ? 'Local' : 'En ligne'} · {t.label} · {t.model || 'modèle par défaut'} {t.baseUrl}
                      {t.effort && ' · effort ' + ({low:'faible',medium:'moyen',high:'élevé',xhigh:'maximal',max:'maximal'} as Record<string,string>)[t.effort]}
                    </option>
                  ))}
                </select>
              </label>
              <button className="btn" type="button" onClick={() => run(true)}>
                J’autorise cet envoi
              </button>
            </>
          ) : (
            <p>Aucun modèle compatible. Choisissez un agent principal ou de secours dans « Agents IA ».</p>
          )}
          <button type="button" className="btn" onClick={() => setPreview(undefined)}>
            Annuler
          </button>
        </fieldset>
      )}
      {busy && <p role="status">Demande en cours…</p>}
      {error && <p role="alert">{error}</p>}
      {saved && <p role="status">Information confirmée dans le profil.</p>}
      {reply && <p>Modèle demandé · {reply.requested || 'par défaut'}<br />
        Modèle communiqué par le fournisseur · {reply.reported || 'non précisé'}</p>}
      {reply?.recommendation && (
        <p role="status">
          {args.review ? 'Relecture de' : 'Conseil de'} {reply.agent} · {reply.recommendation}
        </p>
      )}
      {reply?.proposal && (
        <div aria-live="polite">
          <strong>Proposition de {reply.agent}</strong>
          <p>{reply.proposal.text}</p>
          {reply.proposal.evidence && (
            <>
              <p>Hypothèse sur vos méthodes · confiance initiale de 40 % sur un seul travail.</p>
              <blockquote>{reply.proposal.evidence[0]}</blockquote>
            </>
          )}
          <button type="button" className="btn" disabled={busy} onClick={confirm}>
            Confirmer dans mon profil
          </button>
          <button type="button" className="btn" disabled={busy} onClick={() => setReply(undefined)}>
            Refuser
          </button>
        </div>
      )}
      {reply?.hints && (
        <div aria-live="polite">
          <strong>Indices de {reply.agent}</strong>
          <ol>
            {reply.hints.slice(0, shown).map((text, i) => (
              <li key={i}>{text}</li>
            ))}
          </ol>
          {shown < reply.hints.length && (
            <button type="button" className="btn" onClick={() => setShown(shown + 1)}>
              Indice suivant
            </button>
          )}
        </div>
      )}
      {reply && review && (!reply.hints || shown === reply.hints.length) && (
        <fieldset><legend>Deuxième avis</legend>
          <RequestForm args={{...args, review}} flush={flush} />
        </fieldset>
      )}
    </>
  )
}

export function Tutor({ id, flush }: { id: string; flush: () => Promise<boolean> }) {
  const [subject, setSubject] = useState('guide')
  const [approach, setApproach] = useState('')
  const [personalize, setPersonalize] = useState(false)
  return (
    <details className="sd-tutor">
      <summary>Aide guidée avec l’IA</summary>
      <label>Type d’exercice
        <select value={subject} onChange={e => setSubject(e.target.value)}>
          <option value="guide">Général</option><option value="math">Mathématiques</option>
          <option value="writing">Rédaction</option><option value="correction">Correction</option>
        </select>
      </label>
      <label>
        Quelle démarche avez-vous essayée ?
        <textarea rows={3} value={approach} onChange={(e) => setApproach(e.target.value)} />
      </label>
      <label>
        <input type="checkbox" checked={personalize} onChange={(e) => setPersonalize(e.target.checked)} />
        Adapter les indices à mon profil partagé
      </label>
      {approach.trim() && (
        <RequestForm
          key={JSON.stringify([subject, approach, personalize])}
          args={{ id, approach, personalize, subject }}
          flush={flush}
        />
      )}
    </details>
  )
}

export function ProfileAssistant({
  sections,
  entries,
  reload,
}: {
  sections: { key: string; label: string }[]
  entries: { id: string; text: string; section: string; version: number }[]
  reload: () => Promise<void>
}) {
  const [instruction, setInstruction] = useState('')
  const [section, setSection] = useState(sections[0]?.key ?? '')
  const [entryId, setEntryId] = useState('')
  const [local, setLocal] = useState(true)
  const [recommend, setRecommend] = useState(false)
  const entry = entries.find((e) => e.id === entryId && e.section === section)
  const args = recommend
    ? { task: 'recommend', private: local }
    : {
        task: 'profile',
        section,
        id: entry?.id,
        version: entry?.version,
        instruction,
        private: local,
      }
  if (!sections.length) return <p>Choisissez une rubrique partagée dans Confidentialité.</p>
  return (
    <section className="sd-tutor">
      <label>
        Demande
        <select
          value={recommend ? 'recommend' : 'profile'}
          onChange={(e) => setRecommend(e.target.value === 'recommend')}
        >
          <option value="profile">Ajouter ou reformuler une déclaration</option>
          <option value="recommend">Recevoir un conseil selon mes objectifs</option>
        </select>
      </label>
      {!recommend && (
        <>
          <label>
            Rubrique
            <select
              value={section}
              onChange={(e) => {
                setSection(e.target.value)
                setEntryId('')
              }}
            >
              {sections.map((s) => (
                <option key={s.key} value={s.key}>
                  {s.label}
                </option>
              ))}
            </select>
          </label>
          <label>
            Déclaration
            <select value={entryId} onChange={(e) => setEntryId(e.target.value)}>
              <option value="">Nouvelle information</option>
              {entries
                .filter((e) => e.section === section)
                .map((e) => (
                  <option key={e.id} value={e.id}>
                    {e.text}
                  </option>
                ))}
            </select>
          </label>
          <label>
            Que voulez-vous ajouter ou changer ?
            <textarea value={instruction} onChange={(e) => setInstruction(e.target.value)} />
          </label>
        </>
      )}
      <label>
        <input type="checkbox" checked={local} onChange={(e) => setLocal(e.target.checked)} /> Demande privée
        · modèles locaux uniquement
      </label>
      {(recommend || instruction.trim()) && (
        <RequestForm key={JSON.stringify(args)} args={args} reload={reload} />
      )}
    </section>
  )
}
