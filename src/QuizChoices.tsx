import {useState} from 'react'
import {quizOptions} from './revision'

type Props = {
  answer: string
  alternatives: string[]
  busy: boolean
  onResult: (option: number) => void
}

export function QuizChoices({answer, alternatives, busy, onResult}: Props) {
  const [choices] = useState(() => quizOptions(answer, alternatives))
  const [selected, setSelected] = useState<number>()
  if (selected !== undefined) return <>
    <p role="status">{selected === 0 ? 'Bonne réponse' : 'Réponse incorrecte'}</p>
    {selected !== 0 && <p>Votre réponse était « {alternatives[selected - 1]} ».</p>}
    <div className="sd-answer">{answer}</div>
    <button className="sd-action" disabled={busy} onClick={() => onResult(selected)}>Enregistrer le résultat</button>
  </>
  return <div className="sd-options">{choices.map(({value, index}) =>
    <button key={index} disabled={busy} onClick={() => setSelected(index)}>{value}</button>
  )}</div>
}
