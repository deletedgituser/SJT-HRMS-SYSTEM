export function splitCaptionSentences(value: string): string[] {
  const normalized = value.replace(/\r\n?/g, '\n').trim()
  if (!normalized) return []

  const sentences: string[] = []
  let start = 0
  for (let index = 0; index < normalized.length; index += 1) {
    const character = normalized[index]
    const next = normalized[index + 1]
    const punctuationBoundary = (character === '.' || character === '?' || character === '!') && (!next || /\s/.test(next))
    const lineBoundary = character === '\n'
    if (!punctuationBoundary && !lineBoundary) continue
    const sentence = normalized.slice(start, index + 1).trim()
    if (sentence) sentences.push(sentence)
    start = index + 1
  }

  const remainder = normalized.slice(start).trim()
  if (remainder) sentences.push(remainder)
  return sentences.length ? sentences : [normalized]
}
