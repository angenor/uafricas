/**
 * Librafrica, étape 10 : la seconde soutenance. On invite un auteur ; rien ne
 * paraît avant son accord. Alors seulement la rencontre naît sur Africalive,
 * qui tient les inscriptions, le direct, les questions et la rediffusion.
 */
import type { CarteLibrafrica } from '~/composables/useLibrafrica'

export const MODES_RENCONTRE = ['ligne', 'place', 'deux'] as const
export type ModeRencontre = typeof MODES_RENCONTRE[number]
export type EtatRencontre = 'attente' | 'date' | 'acceptee' | 'refusee' | 'annulee'

export interface RencontreLibrafrica {
  id: string, lieu: string, mode: ModeRencontre, publics: string[], invites: string[], debut: string | null, propose: string | null
  etat: EtatRencontre, evenement: string | null, par: string
  /** Je suis l'auteur ; c'est moi qui invite. */
  auteur: boolean, invite: boolean
  passee: boolean, compte_rendu: string | null, rendu_accepte: boolean, replay: string | null
}
/** Ce que la fiche montre à tous : les rencontres acceptées. */
export interface RencontreFiche { evenement: string, lieu: string, mode: ModeRencontre, debut: string, passee: boolean, replay: string | null, compte_rendu: string | null }
/** Dans mes contributions. `a_moi` : on attend ma réponse. */
export interface MaRencontre { id: string, titre: string, lieu: string, debut: string | null, etat: EtatRencontre, evenement: string | null, passee: boolean, a_moi: boolean }
export interface InvitationLibrafrica { lieu: string, mode: ModeRencontre | '', publics: string[], debut: string | null, titres: string[], noms: string[], lecture: string | null }

export function useRencontreLibrafrica() {
  const { appel } = useDepotLibrafrica()
  const { t } = useI18n({ useScope: 'global' })
  const { formaterDate, formaterHeure } = useFormatLocale()
  const poster = <T>(chemin: string, body: object = {}) => appel<T>(chemin, { method: 'POST', body })
  return {
    inviter: (livre: string, body: InvitationLibrafrica) => poster<{ id: string, acceptee: boolean }>(`/titres/${livre}/rencontres`, body),
    lireRencontre: (id: string) => appel<{ titre: CarteLibrafrica, rencontre: RencontreLibrafrica }>(`/rencontres/${encodeURIComponent(id)}`),
    repondre: (id: string, reponse: 'oui' | 'non' | 'date', debut: string | null = null) => poster<{ evenement: string | null }>(`/rencontres/${id}/reponse`, { reponse, debut }),
    annulerRencontre: (id: string) => appel(`/rencontres/${id}`, { method: 'DELETE', body: {} }),
    rendreCompte: (id: string, texte: string) => appel<{ accepte: boolean }>(`/rencontres/${id}/compte-rendu`, { method: 'PUT', body: { texte } }),
    accorderCompte: (id: string, accepter: boolean) => poster(`/rencontres/${id}/compte-rendu/accord`, { accepter }),
    quand: (d: string | null) => (d ? t('librafrica.seconde.quand', { date: formaterDate(d, { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }), heure: formaterHeure(d) }) : t('librafrica.seconde.a_fixer')),
  }
}
/** Le jour et l'heure écrits par le membre, à l'heure de son appareil. */
export function dateRencontre(jour: string, heure: string): string | null {
  const d = new Date(`${jour}T${heure || '18:00'}`)
  return jour && !Number.isNaN(d.getTime()) ? d.toISOString() : null
}
