/**
 * Variété du fil (demande d'Issa du 2026-12-03 : « pas une suite de proverbes »).
 *
 * `varierSources` : jamais plus de `max` publications de la même source à la
 * suite ; la suivante d'une autre source remonte, l'ordre restant sinon intact.
 *
 * `intercalerContenus` : une carte « à découvrir » après la 4ᵉ publication puis
 * toutes les 6 (rangs 4, 10, 16…), entre les cartes de jeu (2, 8, 14…) et les
 * annonces (5, 15, 25…), jamais collée à l'une d'elles.
 *
 * Fonctions pures : le serveur choisit le contenu, la page choisit la place.
 */

export const MAX_MEME_SOURCE = 2
export const PREMIERE_PLACE_CONTENU = 4
export const ESPACEMENT_CONTENU = 6

export const varierSources = <P extends { source: string }>(publications: P[], max = MAX_MEME_SOURCE): P[] => {
  const restantes = [...publications]
  const resultat: P[] = []
  while (restantes.length) {
    const fin = resultat.slice(-max)
    const bloquee = fin.length === max && fin.every(p => p.source === fin[0]!.source) ? fin[0]!.source : null
    const i = bloquee ? restantes.findIndex(p => p.source !== bloquee) : 0
    resultat.push(restantes.splice(i === -1 ? 0 : i, 1)[0]!)
  }
  return resultat
}

export const intercalerContenus = <E extends { genre: string }, C>(
  elements: E[],
  contenus: C[],
): Array<E | { genre: 'contenu', valeur: C }> => {
  if (!contenus.length) return elements
  const restants = [...contenus]
  const resultat: Array<E | { genre: 'contenu', valeur: C }> = []
  let rang = 0
  for (const e of elements) {
    resultat.push(e)
    if (e.genre !== 'publication') continue
    rang++
    if (rang >= PREMIERE_PLACE_CONTENU && (rang - PREMIERE_PLACE_CONTENU) % ESPACEMENT_CONTENU === 0 && restants.length) {
      resultat.push({ genre: 'contenu', valeur: restants.shift()! })
    }
  }
  return resultat
}
