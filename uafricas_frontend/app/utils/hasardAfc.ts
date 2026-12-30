/** Une copie mélangée : la liste reçue ne bouge pas. Au navigateur seulement (sinon le serveur et la page diffèrent). */
export const melanger = <T>(l: readonly T[]): T[] => {
  const r = [...l]
  for (let i = r.length - 1; i > 0; i--) { const j = Math.floor(Math.random() * (i + 1)); [r[i], r[j]] = [r[j]!, r[i]!] }
  return r
}
