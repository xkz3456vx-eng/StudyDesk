// School deadlines follow the user's calendar, including changes in UTC offset.
export function schoolDay(now = new Date()) {
  return [now.getFullYear(), String(now.getMonth() + 1).padStart(2, '0'), String(now.getDate()).padStart(2, '0')].join('-')
}

export function offsetDay(day: string, days: number) {
  const date = new Date(day + 'T12:00')
  date.setDate(date.getDate() + days)
  return schoolDay(date)
}

export type Rating = 1 | 3 | 4 | 5
export interface Review {
  repetitions: number
  interval: number
  ease: number
  total: number
  errors: number
  quizTotal: number
  quizCorrect: number
  recent: {day: string, rating: Rating, option?: number}[]
}

// SM-2 adapted for one self-assessment per card per day. Keep a bounded
// history for the last week and the most recent mistakes, plus lifetime totals.
export function schedule(previous: Review | undefined, day: string, rating: Rating, option?: number) {
  const prior = previous ?? {repetitions: 0, interval: 0, ease: 2.5, total: 0, errors: 0, quizTotal: 0, quizCorrect: 0, recent: []}
  if (prior.recent.at(-1)?.day === day) throw new Error('Cette carte a déjà été révisée aujourd’hui.')
  const repetitions = rating < 3 ? 0 : prior.repetitions + 1
  const gap = 5 - rating
  const ease = Math.min(3, Math.max(1.3, prior.ease + 0.1 - gap * (0.08 + gap * 0.02)))
  const interval = repetitions < 2 ? 1 : repetitions === 2 ? 6 : Math.min(365, Math.round(prior.interval * ease))
  const review: Review = {
    repetitions, ease, interval, total: prior.total + 1,
    errors: prior.errors + Number(rating < 3),
    quizTotal: (prior.quizTotal ?? 0) + Number(option !== undefined),
    quizCorrect: (prior.quizCorrect ?? 0) + Number(option === 0),
    recent: [...prior.recent.slice(-31), {day, rating, option}],
  }
  return {due: offsetDay(day, interval), review}
}

export function needsPractice(review?: Review) {
  return !!review && review.recent.slice(-5).filter(event => event.rating === 1).length >= 2
}

export function agendaSection(due: string, today: string) {
  if (!due) return 'Sans date'
  if (due < today) return 'En retard'
  if (due === today) return 'Aujourd’hui'
  if (due <= offsetDay(today, 7)) return 'Les 7 prochains jours'
  return 'Plus tard'
}

// Option zero is the stored answer. Shuffle only the display order.
export function quizOptions(answer: string, distractors: string[]) {
  const values = [answer, ...distractors].map(value => value.trim().normalize('NFC'))
  if (new Set(values.map(value => value.replace(/\s+/g, ' '))).size !== values.length)
    throw new Error('Choisissez des propositions différentes les unes des autres.')
  const choices = values.map((value, index) => ({value, index}))
  for (let i = choices.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1))
    const previous = choices[i]
    choices[i] = choices[j]
    choices[j] = previous
  }
  return choices
}
