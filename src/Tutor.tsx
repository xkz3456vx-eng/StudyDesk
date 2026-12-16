import { useState } from 'react'
import './tutor.css'

type Target = {
  id: string
  label: string
  model?: string
  baseUrl?: string
  local: boolean
}
type Preview = {
  data: Record<string, unknown>
  private: boolean
  targets: Target[]
}
type Result = { agent: string; hints: string[] }

export function RequestForm({
  args,
  flush,
}: {
  args: Record<string, unknown>
  flush?: () => Promise<boolean>
}) {
  const [preview, setPreview] = useState<Preview>()
  const [target, setTarget] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [reply, setReply] = useState<Result>()
  const [shown, setShown] = useState(1)

  async function run(send: boolean) {
    setBusy(true)
    setError('')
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
          Voir avant envoi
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
                      {t.local ? 'Local' : 'En ligne'} · {t.label} {t.model} {t.baseUrl}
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
      {reply && (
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
    </>
  )
}

export function Tutor({ id, flush }: { id: string; flush: () => Promise<boolean> }) {
  const [approach, setApproach] = useState('')
  return (
    <details className="sd-tutor">
      <summary>Aide guidée avec l’IA</summary>
      <label>
        Quelle démarche avez-vous essayée ?
        <textarea rows={3} value={approach} onChange={(e) => setApproach(e.target.value)} />
      </label>
      {approach.trim() && <RequestForm key={approach} args={{ id, approach }} flush={flush} />}
    </details>
  )
}
