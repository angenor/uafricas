/**
 * Librafrica, étape 9 : lire à plusieurs, dire un résumé dans sa langue,
 * chercher un titre introuvable. Une voix ne s'entend qu'une fois l'accord de
 * l'auteur donné ; une piste n'est lue que par celui qui cherche.
 */
import type { CarteLibrafrica } from '~/composables/useLibrafrica'
import type { MaRencontre } from '~/composables/useRencontreLibrafrica'
import type { MaReponse, ReponsePrivee, ReponseRecue } from '~/composables/useReponsesLibrafrica'

/** Les langues proposées ; une autre s'écrit en entier. */
export const LANGUES_VOIX_LIBRAFRICA: readonly string[] = ['wo', 'ff', 'bm', 'mos', 'ha', 'ln', 'kg', 'sw', 'ht', 'mg', 'ee']
export const GENRES_RECHERCHE_LIBRAFRICA = ['travail', 'etude', 'oeuvre', 'perdu'] as const
/** Qui cherche, et son icône. */
export const QUI_RECHERCHE_LIBRAFRICA: Record<string, string> = { per: 'etu', mai: 'mairie', min: 'admin', uni: 'prof', aso: 'asso' }

export interface PartLibrafrica { n: number, de: number, a: number, prise: boolean, faite: boolean, mienne: boolean, jusqu_au: string | null, qui: string | null, lignes: string[] | null }
export interface LectureLibrafrica { id: string, titre: CarteLibrafrica | null, pages: number, parts: PartLibrafrica[], finie: boolean, organise: boolean, groupe: boolean, rencontre: { evenement: string, debut: string } | null }
export interface VoixLibrafrica { id: string, qui: string, langue: string, texte: string | null, son: boolean, mien: boolean }
export interface RechercheLibrafrica {
  id: string, genre: typeof GENRES_RECHERCHE_LIBRAFRICA[number], qui: string, pays: string, texte: string, pourquoi: string, le: string
  retrouve: boolean, mien: boolean, aidee: boolean
  /** À celui qui cherche seulement. */
  pistes: { qui: string, texte: string, le: string }[] | null
  /** Les réponses reçues, à celui qui cherche ; la mienne, à l'auteur. */
  reponses: ReponseRecue[] | null
  ma_reponse: MaReponse | null
}
type DuTitre = { titre: string, ref: string }
export interface ParticipationsLibrafrica {
  lectures: { id: string, titre: string, finie: boolean, parts: number, faites: number, avant: string | null }[]
  a_decider: ({ id: string, qui: string, langue: string, texte: string | null, son: boolean, le: string } & DuTitre)[]
  voix: ({ id: string, langue: string, etat: 'attente' | 'acceptee' | 'refusee', son: boolean } & DuTitre)[]
  rencontres: MaRencontre[]
  reponses: ReponsePrivee[]
}

export function useLectureLibrafrica() {
  const { appel } = useDepotLibrafrica()
  const { t } = useI18n({ useScope: 'global' })
  const poster = <T>(chemin: string, body: object = {}) => appel<T>(chemin, { method: 'POST', body })
  const oter = (chemin: string) => appel(chemin, { method: 'DELETE', body: {} })
  return {
    former: (body: { livre: string, pages: number, parts: number }) => poster<{ id: string }>('/lectures', body),
    lireLecture: (id: string) => appel<LectureLibrafrica>(`/lectures/${encodeURIComponent(id)}`),
    arreterLecture: (id: string) => oter(`/lectures/${id}`),
    prendrePart: (id: string, n: number) => poster(`/lectures/${id}/parts/${n}`),
    rendrePart: (id: string, n: number) => oter(`/lectures/${id}/parts/${n}`),
    ecrirePart: (id: string, n: number, lignes: string[]) => appel<{ finie: boolean }>(`/lectures/${id}/parts/${n}`, { method: 'PUT', body: { lignes } }),
    donnerVoix: (livre: string, body: FormData) => poster<{ acceptee: boolean }>(`/titres/${livre}/voix`, body),
    deciderVoix: (id: string, accepter: boolean) => poster(`/voix/${id}/decision`, { accepter }),
    retirerVoix: (id: string) => oter(`/voix/${id}`),
    /** Le son passe par l'API avec mon jeton : il n'a pas d'adresse publique avant l'accord. */
    chargerSon: (id: string) => appel<never>(`/voix/${id}/son`, { blob: true }) as unknown as Promise<Blob>,
    lireRecherches: (page = 1) => appel<{ recherches: RechercheLibrafrica[], total: number, pages: number }>(`/recherches?page=${page}`),
    lancerRecherche: (body: { genre: string, qui: string, pays: string, texte: string, pourquoi: string }) => poster<{ id: string }>('/recherches', body),
    aider: (id: string, texte: string) => poster(`/recherches/${id}/pistes`, { texte }),
    retrouver: (id: string) => poster(`/recherches/${id}/retrouve`),
    lireParticipations: () => appel<ParticipationsLibrafrica>('/participations'),
    nomLangue: (l: string) => (LANGUES_VOIX_LIBRAFRICA.includes(l) ? t(`librafrica.langue.nom.${l}`) : l),
  }
}
