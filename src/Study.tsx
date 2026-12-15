import { useEffect, useState } from 'react'
import { ArrowUpRight, CalendarDays, Download, Check, ChevronRight, CircleCheck, Layers3, Pencil, Plus, RotateCcw } from 'lucide-react'
import type { Item, Kind } from './types'
import { agendaSection, needsPractice, offsetDay, schedule, schoolDay, quizOptions } from './revision'
import type { Rating } from './revision'
import {QuizChoices} from './QuizChoices'
import './study.css'

type Props = {
  view: 'studio' | 'planning' | 'progress'
  items: Item[]
  cardId?: string
  onOpen: (id: string) => void
  onSave: (patch: Partial<Item>) => Promise<Item>
  onCreate: (kind: Kind) => void
}
const headings = {studio: 'Studio', planning: 'Planning', progress: 'Progression'}
const ratings = [[1, 'Oublié'], [3, 'Difficile'], [4, 'Bien'], [5, 'Facile']] as const
const longDate = new Intl.DateTimeFormat('fr-FR', {day:'numeric', month:'long', year:'numeric'})
const shortDate = new Intl.DateTimeFormat('fr-FR', {weekday:'short', day:'numeric'})
const formatDate = (day: string) => longDate.format(new Date(day + 'T12:00'))
const byDue = (a: Item, b: Item) => (a.due || '9999').localeCompare(b.due || '9999') || a.title.localeCompare(b.title, 'fr')

function asHtml(text: string) {
  const block = document.createElement('p')
  block.textContent = text
  return block.outerHTML.replaceAll('\n', '<br>')
}
function plainAnswer(html: string) {
  const template = document.createElement('template')
  template.innerHTML = html.replace(/<br\s*\/?>/gi, '\n')
  return template.content.textContent || ''
}

export default function Study({view, items, onOpen, onCreate, onSave, cardId}: Props) {
  const [day, setDay] = useState(schoolDay)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [includeDone, setIncludeDone] = useState(false)
  const [focus, setFocus] = useState(cardId)
  const [draft, setDraft] = useState<{item?: Item, question: string, answer: string, distractors: string, sourceId: string} | null>(null)
  const [showAnswer, setShowAnswer] = useState(false)
  useEffect(() => {
    const clock = setInterval(() => setDay(schoolDay()), 30000)
    return () => clearInterval(clock)
  }, [])
  useEffect(() => {
    setFocus(cardId)
    setShowAnswer(false)
    setError('')
    setDraft(null)
  }, [view, cardId])

  useEffect(() => {
    if (!draft && !busy) return
    const guard = async () => {
      setError(busy ? 'Enregistrement en cours.' : 'Enregistrez ou annulez la carte avant de quitter le Studio.')
      return false
    }
    window.flushDocument = guard
    return () => { if (window.flushDocument === guard) delete window.flushDocument }
  }, [!!draft, busy])

  const active = items.filter(item => !item.deleted)
  const lookup = new Map(active.map(item => [item.id, item]))
  const cards = active.filter(item => item.kind === 'card').sort(byDue)
  const due = cards.filter(item => !item.due || item.due <= day)
  const work = active.filter(item => item.kind === 'exam' || item.kind === 'exercise')
  const exercises = work.filter(item => item.kind === 'exercise')
  const completed = exercises.filter(item => item.done).length
  const queue = [...work.filter(item => includeDone || !item.done), ...cards].sort(byDue)
  const groups = new Map<string, Item[]>()
  for (const item of queue) {
    const section = item.done ? 'Terminés' : agendaSection(item.due, day)
    if (!groups.has(section)) groups.set(section, [])
    groups.get(section)!.push(item)
  }
  const current = cards.find(c => c.id === focus) ?? due[0]
  const source = lookup.get(current?.parentId || '')
  const outdated = source && current?.meta.sourceVersion && current.meta.sourceVersion !== source.version
  const [loaded, setLoaded] = useState<Item>()
  const full = loaded && loaded.id === current?.id && loaded.version === current?.version ? loaded : undefined
  useEffect(() => {
    setShowAnswer(false)
    if (view !== 'studio' || !current) return
    let cancelled = false
    window.desk.call('read', {id: current.id}).then((item: Item) => {
      if (!cancelled) setLoaded(item)
    }).catch((err: Error) => { if (!cancelled) setError(err.message) })
    return () => { cancelled = true }
  }, [current?.id, current?.version, view])

  async function save(patch: Partial<Item>, success?: () => void) {
    if (busy) return
    setBusy(true)
    setError('')
    try {
      await onSave(patch)
      success?.()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally { setBusy(false) }
  }
  function saveDraft() {
    if (!draft) return
    const {item, question, answer, sourceId} = draft
    const parent = lookup.get(sourceId)
    const distractors = draft.distractors.split('\n').map(s => s.trim()).filter(Boolean)
    if (distractors.length > 5) return setError('Limitez le QCM à cinq réponses incorrectes.')
    try { quizOptions(answer, distractors) } catch (err) { return setError(String(err)) }
    const meta = {...item?.meta, sourceVersion: parent?.version, distractors}
    save({
      ...(item ? {id: item.id, version: item.version} : {}),
      kind:'card', title:question.trim(), content:asHtml(answer.trim()),
      parentId: parent?.id ?? null, due:item?.due || day, meta,
    }, () => {
      setDraft(null)
      setShowAnswer(false)
    })
  }
  async function exportCard(card: Item) {
    setBusy(true)
    setError('')
    try {
      const title = card.title
      const html = ['<!doctype html><html lang="fr"><meta charset="utf-8"><body>',
        '<h1>Carte de révision</h1>', asHtml(title), '<h2>Réponse</h2>', asHtml(plainAnswer(card.content)),
        source ? '<h2>Source</h2>' + asHtml(source.title) : '', '</body></html>'].join('')
      await window.desk.call('exportHtml', {title, html, officeHtml: html})
    } catch (err) { setError(String(err)) } finally { setBusy(false) }
  }
  function grade(rating: Rating, option?: number) {
    if (!current || !full || (!showAnswer && option === undefined) || current.due > day) return
    try {
      const {due, review} = schedule(current.meta.review, day, rating, option)
      save({id: current.id, version: current.version, due, meta:{...current.meta, review}}, () => {
        setFocus(undefined)
        setShowAnswer(false)
      })
    } catch (err) { setError(String(err)) }
  }
  function cardList(list: Item[], choose: (id: string) => void) {
    return <div className="sd-box">{list.map(card =>
      <button key={card.id} className="sd-list" onClick={() => choose(card.id)} disabled={busy}>
        <span>{card.title}</span><small>{card.due && formatDate(card.due)}</small><ChevronRight size={15}/>
      </button>)}</div>
  }
  const days = Array.from({length:7}, (_, i) => offsetDay(day, i - 6))
  const activity = new Map(days.map(date => [date, 0]))
  for (const card of cards) {
    for (const event of card.meta.review?.recent ?? []) {
      if (activity.has(event.day)) activity.set(event.day, activity.get(event.day)! + 1)
    }
  }
  const attempts = cards.reduce((sum, card) => sum + (card.meta.review?.quizTotal ?? 0), 0)
  const correct = cards.reduce((sum, card) => sum + (card.meta.review?.quizCorrect ?? 0), 0)
  const peak = Math.max(...activity.values(), 1)
  const practice = cards.filter(item => needsPractice(item.meta.review))

  return <section className="sd-study">
    <div className="sd-body">
      <header className="sd-line">
        <h1>{headings[view]}</h1>
        {view === 'planning' && <>
          <button onClick={() => onCreate('exercise')}><Plus size={15}/> Exercice</button>
          <button className="sd-action" onClick={() => onCreate('exam')}><Plus size={15}/> Évaluation</button>
        </>}
        {view === 'studio' && !draft && <button className="sd-action" disabled={busy}
          onClick={() => setDraft({question:'', answer:'', distractors:'', sourceId:''})}><Plus size={16}/> Nouvelle carte</button>}
      </header>
      {error && <p role="alert">{error}</p>}
      {view === 'studio' && <>
        {draft ? <form className="sd-box sd-pad" onSubmit={e => {e.preventDefault(); saveDraft()}}>
          <h2>{draft.item ? 'Modifier la carte' : 'Créer une carte de révision'}</h2>
          <label>Question<input autoFocus required maxLength={512} value={draft.question}
            onChange={e => setDraft({...draft, question:e.target.value})}/></label>
          <label>Réponse<textarea rows={4} required maxLength={12000} value={draft.answer}
            onChange={e => setDraft({...draft, answer:e.target.value})}/></label>
          <label>QCM facultatif · une proposition incorrecte par ligne
            <textarea rows={2} placeholder="Laissez vide pour une carte à retourner" maxLength={3000} value={draft.distractors}
              onChange={e => setDraft({...draft, distractors:e.target.value})}/>
          </label>
          <label>Source<select value={draft.sourceId} onChange={e => setDraft({...draft, sourceId:e.target.value})}>
            <option value="">Sans source</option>
            {active.filter(i => i.kind !== 'card').map(i =>
              <option key={i.id} value={i.id}>{[lookup.get(i.parentId || '')?.title, i.title].filter(Boolean).join(' › ')}</option>)}
          </select></label>
          <div className="sd-line">
            <button type="button" disabled={busy} onClick={() => {setError(''); setDraft(null)}}>Annuler</button>
            <button className="sd-action" disabled={busy || !draft.question.trim() || !draft.answer.trim()}><Check size={16}/> Enregistrer</button>
          </div>
        </form> : <>
          <h2>Révision espacée · {due.length} à revoir</h2>
          <div className="sd-box sd-pad sd-card">
            {current ? <>
              <div className="sd-line">
                {source && <button onClick={() => onOpen(source.id)}>{source.title} <ArrowUpRight size={14}/></button>}
                <button disabled={!full || busy} onClick={() => full && setDraft({item:full, question:full.title,
                  answer:plainAnswer(full.content), distractors:(full.meta.distractors ?? []).join('\n'), sourceId:full.parentId ?? ''})}><Pencil size={14}/> Modifier</button>
                <button disabled={!full || busy} onClick={() => full && exportCard(full)}><Download size={14}/> Exporter</button>
              </div>
              {outdated && <p>La source a changé depuis la dernière édition de cette carte. Vérifiez la réponse.</p>}
              <h3>{current.title}</h3>
              {current.due <= day && full?.meta.distractors?.length ? <QuizChoices key={full.id + ':' + full.version}
                answer={plainAnswer(full.content)} alternatives={full.meta.distractors} busy={busy}
                onResult={option => grade(option === 0 ? 4 : 1, option)}/>
                : showAnswer && full ? <>
                <div className="sd-answer">{plainAnswer(full.content)}</div>
                {current.due <= day ? <>
                  <p>Comment s’est passé le rappel ?</p>
                  <div className="sd-line">{ratings.map(([rating, label]) =>
                    <button key={rating} disabled={busy} onClick={() => grade(rating)}>{label}</button>)}</div>
                </> : <p>Prochain rappel le {formatDate(current.due)}.</p>}
              </> : <button className="sd-action" disabled={!full || busy} onClick={() => setShowAnswer(true)}>Voir la réponse</button>}
              {focus && <button disabled={busy} onClick={() => {setShowAnswer(false); setFocus(undefined)}}><RotateCcw size={14}/> Revenir à la série</button>}
            </> : <>
              <Layers3 size={30}/>
              <h3>{cards.length ? 'Révisions à jour' : 'Votre première carte de révision'}</h3>
              <p>{cards.length ? 'Prochain rappel le ' + formatDate(cards[0].due) + '.' : 'Notez une question et sa réponse, puis testez votre mémoire. Les rappels s’espacent au fil des réussites.'}</p>
            </>}
          </div>
          {cards.length > 0 && <>
            <h2>Toutes les cartes · {cards.length}</h2>
            {cardList(cards, id => {
              setShowAnswer(false)
              setFocus(id)
              document.querySelector('.sd-study')?.scrollTo(0,0)
            })}
          </>}
        </>}
      </>}

      {view === 'planning' && <>
        <label className="sd-filter"><input type="checkbox" checked={includeDone} onChange={e => setIncludeDone(e.target.checked)}/> Afficher les travaux terminés</label>
        {!queue.length && <div className="sd-box sd-pad sd-card"><CalendarDays size={30}/><h3>Aucune échéance</h3>
          <p>Ajoutez un exercice ou une évaluation. Les rappels de cartes apparaissent ici automatiquement.</p></div>}
        {Array.from(groups).map(([section, list]) => <div key={section}>
          <h2>{section} · {list.length}</h2>
          <div className="sd-box">{list.map(item => {
            const update = (patch: Partial<Item>) => save({id:item.id, version:item.version, ...patch})
            return <div key={item.id} className="sd-task">
              {item.kind === 'card' ? <Layers3 size={17}/> : <input type="checkbox" disabled={busy} checked={item.done}
                aria-label={'Terminé — ' + item.title} onChange={e => update({done:e.target.checked})}/>}
              <button onClick={() => onOpen(item.id)}>
                <small>{item.kind === 'exam' ? 'Évaluation' : item.kind === 'exercise' ? 'Exercice' : 'Révision'}</small>{item.title}
              </button>
              {item.kind === 'card' ? <small>{item.due && formatDate(item.due)}</small> :
                <input type="date" disabled={busy} value={item.due} aria-label={'Échéance — ' + item.title}
                  onChange={e => update({due:e.target.value})}/>}
            </div>
          })}</div>
        </div>)}
      </>}

      {view === 'progress' && <>
        <div className="sd-summary">
          <div className="sd-box sd-pad"><CircleCheck size={20}/><strong>{completed} / {exercises.length}</strong>Exercices terminés</div>
          <div className="sd-box sd-pad"><Layers3 size={20}/><strong>{cards.reduce((total, c) => total + (c.meta.review?.total ?? 0), 0)}</strong>Révisions effectuées</div>
          <div className="sd-box sd-pad"><CalendarDays size={20}/><strong>{due.length}</strong>Cartes à revoir</div>
        </div>
        {attempts > 0 && <p>QCM · {correct} réponse{correct > 1 ? 's' : ''} correcte{correct > 1 ? 's' : ''} sur {attempts} ({Math.round(correct * 100 / attempts)} %)</p>}
        <h2>Cartes révisées ces sept derniers jours</h2>
        <div className="sd-box sd-pad sd-chart">{Array.from(activity).map(([date, count]) =>
          <div key={date}><strong>{count}</strong><div style={{height: (count / peak * 90) + 'px'}}/><small>{shortDate.format(new Date(date + 'T12:00'))}</small></div>)}</div>
        <h2>À retravailler</h2>
        <p>Ces cartes cumulent au moins deux oublis ou erreurs de QCM sur leurs cinq derniers rappels.</p>
        {practice.length ? cardList(practice, onOpen) : <p>Aucune difficulté récurrente repérée.</p>}
        {!!due.length && <><h2>Réviser maintenant</h2>{cardList(due, onOpen)}</>}
      </>}
    </div>
  </section>
}
