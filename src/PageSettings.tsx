type Layout = {
  landscape: boolean
  columns: number
  margin: number
  header: string
  footer: string
  numbers: boolean
}

export function PageSettings({
  value,
  change,
}: {
  value?: Partial<Layout>
  change: (layout: Layout) => void
}) {
  const layout = {
    landscape: value?.landscape === true,
    numbers: value?.numbers === true,
    header: typeof value?.header === 'string' ? value.header : '',
    footer: typeof value?.footer === 'string' ? value.footer : '',
    columns: typeof value?.columns === 'number' ? value.columns : 1,
    margin: typeof value?.margin === 'number' ? value.margin : 20,
  }
  return (
    <fieldset className="sd-layout">
      <legend>Mise en page A4 · Word, ODT et PDF</legend>
      <label>
        Orientation
        <select
          value={layout.landscape ? 'landscape' : 'portrait'}
          onChange={(e) => change({ ...layout, landscape: e.target.value === 'landscape' })}
        >
          <option value="portrait">Portrait</option>
          <option value="landscape">Paysage</option>
        </select>
      </label>
      <label>
        Colonnes
        <select
          value={layout.columns}
          onChange={(e) => change({ ...layout, columns: Number(e.target.value) })}
        >
          {[1, 2, 3].map((n) => (
            <option key={n}>{n}</option>
          ))}
        </select>
      </label>
      <label>
        Marges
        <select value={layout.margin} onChange={(e) => change({ ...layout, margin: Number(e.target.value) })}>
          {[10, 15, 20, 25, 30, 35, 40].map((n) => (
            <option key={n} value={n}>
              {n} mm
            </option>
          ))}
        </select>
      </label>
      <label>
        <input
          type="checkbox"
          checked={layout.numbers}
          onChange={(e) => change({ ...layout, numbers: e.target.checked })}
        />
        Numéro de page et total
      </label>
      <label>
        En-tête
        <input
          maxLength={120}
          value={layout.header}
          onChange={(e) => change({ ...layout, header: e.target.value })}
        />
      </label>
      <label>
        Pied de page
        <input
          maxLength={120}
          value={layout.footer}
          onChange={(e) => change({ ...layout, footer: e.target.value })}
        />
      </label>
    </fieldset>
  )
}
