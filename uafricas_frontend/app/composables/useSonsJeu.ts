/**
 * Sons courts du jeu (feature 020, research R11).
 *
 * - Aucun octet avant la première interaction : les fichiers ne sont chargés
 *   qu'au premier `jouer`, qui suit toujours un clic du joueur.
 * - La préférence « son coupé » est gardée dans le navigateur (`jeu:son`) :
 *   ce n'est pas une donnée de compte, aucune route n'est nécessaire.
 * - Un son qui ne se charge pas ne bloque jamais le jeu.
 */
export type SonJeu = 'juste' | 'faux' | 'serie' | 'etoile' | 'fin' | 'trajet'

const CLE_PREFERENCE = 'jeu:son'

// État partagé entre toutes les pages : couper le son sur l'une le coupe partout.
const sonActif = ref(true)
let preferenceLue = false
const tampons = new Map<SonJeu, HTMLAudioElement>()

export const useSonsJeu = () => {
  if (import.meta.client && !preferenceLue) {
    preferenceLue = true
    sonActif.value = localStorage.getItem(CLE_PREFERENCE) !== 'coupe'
  }

  const basculerSon = () => {
    sonActif.value = !sonActif.value
    if (import.meta.client) localStorage.setItem(CLE_PREFERENCE, sonActif.value ? 'actif' : 'coupe')
  }

  const jouer = (son: SonJeu) => {
    if (!import.meta.client || !sonActif.value) return
    let audio = tampons.get(son)
    if (!audio) {
      audio = new Audio(`/sons/jeu/${son}.mp3`)
      audio.volume = 0.6
      tampons.set(son, audio)
    }
    audio.currentTime = 0
    audio.play().catch(() => {})
  }

  return { sonActif: readonly(sonActif), basculerSon, jouer }
}
