// Ne lire que la présentation MathML de KaTeX. L’annotation contient la source.
export function officeMath(equation: HTMLElement) {
  const doc = equation.ownerDocument
  const block = equation.dataset.type === 'block-math'
  const result = doc.createElement(block ? 'p' : 'span')
  const root = equation.querySelector('math > semantics > :first-child')
  if (!root || root.localName === 'annotation') {
    result.textContent = '[Formule illisible]'
    return result
  }

  function write(node: Element, parent: HTMLElement) {
    const children = Array.from(node.children)
    const [base, second, third] = children
    function script(tag: 'sup' | 'sub', value: Element) {
      const part = doc.createElement(tag)
      write(value, part)
      parent.append(part)
    }
    switch (node.localName) {
      case 'annotation':
      case 'annotation-xml':
      case 'mphantom':
        return
      case 'mi':
      case 'mn':
      case 'mo':
      case 'mtext':
        parent.append(node.textContent ?? '')
        return
      case 'mspace':
        parent.append(' ')
        return
      case 'mfrac':
        parent.append('(')
        if (node.getAttribute('linethickness') === '0px') {
          write(second, parent)
          parent.append(' parmi ')
          write(base, parent)
        } else {
          write(base, parent)
          parent.append(') / (')
          write(second, parent)
        }
        parent.append(')')
        return
      case 'mroot':
        script('sup', second)
        parent.append('√(')
        write(base, parent)
        parent.append(')')
        return
      case 'msqrt':
        parent.append('√(')
        children.forEach(child => write(child, parent))
        parent.append(')')
        return
      case 'msub':
      case 'munder':
      case 'msup':
      case 'mover':
      case 'msubsup':
      case 'munderover':
        write(base, parent)
        script(['msup', 'mover'].includes(node.localName) ? 'sup' : 'sub', second)
        if (third) script('sup', third)
        return
      default:
        children.forEach((child, i) => {
          if (i && node.localName === 'mtable') parent.append(' ; ')
          if (i && node.localName === 'mtr') parent.append(' | ')
          write(child, parent)
        })
    }
  }
  write(root, result)
  if (/\\[a-zA-Z]+/.test(result.textContent ?? '') || !result.textContent?.trim()) {
    result.textContent = '[Formule illisible]'
  }
  return result
}
