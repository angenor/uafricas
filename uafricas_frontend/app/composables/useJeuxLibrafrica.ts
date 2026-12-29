/**
 * Librafrica, étape 8 : deviner, traduire en mots simples, voter pour la minute
 * la plus claire, dire si un résultat tient encore. Une réponse n'arrive
 * qu'après avoir répondu ; un avis est unique par membre et par an.
 */
import type { CarteLibrafrica } from '~/composables/useLibrafrica'

export interface DevinetteLibrafrica { id: string, titre: CarteLibrafrica, question: string, min: number, max: number, pas: number, unite: string }
export interface PhraseLibrafrica { id: string, titre: CarteLibrafrica, phrase: string, choix: string[] }
export interface MinuteLibrafrica { id: string, titre: CarteLibrafrica, probleme: string, trouve: string }
export interface ConcoursLibrafrica { paires: [MinuteLibrafrica, MinuteLibrafrica][], faits: number, gagnant: MinuteLibrafrica | null }
export type AvisLibrafrica = 'oui' | 'non' | 'nsp'
export interface JeuxTitreLibrafrica {
  deviner: { q: string, u: string, min: number, max: number, r: number } | null
  en_clair: { phrase: string, juste: string, fort: string, cote: string } | null
}

export function useJeuxLibrafrica() {
  const { appel } = useDepotLibrafrica()
  const poster = <T>(chemin: string, body: object) => appel<T>(chemin, { method: 'POST', body })
  return {
    lireDevinettes: () => appel<DevinetteLibrafrica[]>('/jeux/deviner'),
    deviner: (id: string, valeur: number) => poster<{ reponse: number, proche: boolean, trouve: string | null }>(`/jeux/deviner/${id}`, { valeur }),
    lirePhrases: () => appel<PhraseLibrafrica[]>('/jeux/phrases'),
    traduire: (id: string, texte: string) => poster<{ verdict: 'juste' | 'fort' | 'cote', juste: string }>(`/jeux/phrases/${id}`, { texte }),
    lireConcours: () => appel<ConcoursLibrafrica>('/concours'),
    voter: (choix: string, contre: string) => poster('/concours', { choix, contre }),
    donnerAvis: (livre: string, avis: AvisLibrafrica, texte?: string) => poster(`/titres/${livre}/avis`, { avis, texte }),
    lireMesJeux: (livre: string) => appel<JeuxTitreLibrafrica>(`/titres/${livre}/jeux`),
    ecrireMesJeux: (livre: string, body: JeuxTitreLibrafrica) => appel(`/titres/${livre}/jeux`, { method: 'PUT', body }),
  }
}
