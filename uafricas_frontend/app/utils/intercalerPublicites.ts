/**
 * Intercale les publicités des partenaires (migration 57) dans le fil déjà
 * mêlé de cartes de jeu. Une publicité après la 5ᵉ publication, puis toutes les
 * 10 : rangs 5, 15, 25…, jamais collée à une carte de jeu (2, 8, 14, 20…), et
 * jamais en tête du fil. Seules les publications comptent dans les rangs.
 *
 * Fonction pure : le serveur choisit les publicités, la page choisit la place.
 */

export const PREMIERE_PLACE_PUBLICITE = 5
export const ESPACEMENT_PUBLICITE = 10

export const intercalerPublicites = <E extends { genre: string }, A>(
  elements: E[],
  publicites: A[],
): Array<E | { genre: 'publicite', valeur: A }> => {
  if (!publicites.length) return elements
  const restantes = [...publicites]
  const resultat: Array<E | { genre: 'publicite', valeur: A }> = []
  let rang = 0
  for (const e of elements) {
    resultat.push(e)
    if (e.genre !== 'publication') continue
    rang++
    if (rang >= PREMIERE_PLACE_PUBLICITE && (rang - PREMIERE_PLACE_PUBLICITE) % ESPACEMENT_PUBLICITE === 0 && restantes.length) {
      resultat.push({ genre: 'publicite', valeur: restantes.shift()! })
    }
  }
  return resultat
}
