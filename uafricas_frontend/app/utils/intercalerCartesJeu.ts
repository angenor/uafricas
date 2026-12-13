/**
 * Intercale les cartes de jeu dans le fil d'actualité (feature 016, research R2).
 *
 * - La première carte vient après la 2ᵉ publication, puis une toutes les 6.
 * - Jamais deux cartes de jeu consécutives (garanti par l'espacement).
 * - Jamais deux cartes du même type à la suite : à chaque place, on prend la
 *   première carte restante d'un type différent du précédent, s'il y en a une.
 * - Fil de moins de 3 publications : au plus 2 cartes, ajoutées en fin.
 *
 * Fonction pure : le serveur choisit le contenu, la page choisit la place.
 */

export const PREMIERE_PLACE = 2
export const ESPACEMENT = 6
export const MAX_EN_FIN = 2

export type ElementFil<P, C> =
  | { genre: 'publication', valeur: P }
  | { genre: 'jeu', valeur: C }

/** Retire de `restantes` la prochaine carte, de préférence d'un autre type que `precedent`. */
const prochaine = <C extends { type: string }>(restantes: C[], precedent: string | null): C | undefined => {
  const i = restantes.findIndex(c => c.type !== precedent)
  return restantes.splice(i === -1 ? 0 : i, 1)[0]
}

export const intercalerCartesJeu = <P, C extends { type: string }>(
  publications: P[],
  cartes: C[],
): ElementFil<P, C>[] => {
  const restantes = [...cartes]
  const resultat: ElementFil<P, C>[] = []
  let precedent: string | null = null

  if (publications.length <= PREMIERE_PLACE) {
    for (const p of publications) resultat.push({ genre: 'publication', valeur: p })
    for (let n = 0; n < MAX_EN_FIN && restantes.length > 0; n++) {
      const c = prochaine(restantes, precedent)!
      resultat.push({ genre: 'jeu', valeur: c })
      precedent = c.type
    }
    return resultat
  }

  publications.forEach((p, i) => {
    resultat.push({ genre: 'publication', valeur: p })
    const rang = i + 1
    if (rang >= PREMIERE_PLACE && (rang - PREMIERE_PLACE) % ESPACEMENT === 0 && restantes.length > 0) {
      const c = prochaine(restantes, precedent)!
      resultat.push({ genre: 'jeu', valeur: c })
      precedent = c.type
    }
  })
  return resultat
}
