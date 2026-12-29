/**
 * Déposer dans Librafrica : l'accord, le dépôt, ma preuve, mes choix, la
 * signature d'un co-auteur. Tout ce qui compte (auteur, dates, empreinte, texte
 * de l'accord) vient du serveur.
 */
import type { PersonnelLibrafrica } from '~/composables/useAccesLibrafrica'

export interface TexteAccord {
  version: string, langue: string, titre: string, sous_titre: string
  clauses: string[], protections: string[]
}
export interface AccordGarde { texte: TexteAccord, tableau: [string, string][] }
export interface ChoixLibrafrica {
  ouvert_a: string
  ouvert_le: string | null
  telechargement: string
  usages: string[]
  lecteurs: string[]
}
export interface ResumeLibrafrica {
  probleme: string, trouve: string, en_faire: string, limite: string
  metiers: { metier: string, texte: string }[]
}
export interface DepotLibrafrica {
  numero: string, signe_le: string, empreinte: string, nom: string, courriel: string
  courriel_confirme: boolean, accord: AccordGarde, qui: 'seul' | 'ensemble'
  remplace: boolean, retire: boolean, en_ligne: boolean, en_regle: boolean
  livre_id: string, ref: string, titre: string, papier: boolean, forme: string | null, commandee: boolean
  coauteurs: { id: string, courriel: string, reponse: 'oui' | 'non' | null, nom: string | null, renvoi: boolean }[]
  choix: ChoixLibrafrica
  resume: { [k in 'probleme' | 'trouve' | 'en_faire' | 'limite']: string | null } & { metiers: ResumeLibrafrica['metiers'] }
}
/** Ce qu'un dépôt ouvert dit d'un travail : jamais son texte. */
export interface NoticeLibrafrica {
  source: string, lien: string, titre: string, auteurs: string, annee: number | null
  type: string | null, etablissement: string | null, pays?: string[]
}
export interface InvitationCoauteur {
  titre: string, auteurs: string | null, auteur: string, reponse: 'oui' | 'non' | null, nom: string | null, accord: AccordGarde
}
export interface AccesLecteur { ouvert: boolean, texte: string | null, telechargeable: boolean, lien: string | null, depot: string | null, personnel: PersonnelLibrafrica | null }

export const choixVides = (): ChoixLibrafrica => ({ ouvert_a: '', ouvert_le: null, telechargement: 'demande', usages: [], lecteurs: [] })
export const resumeVide = (): ResumeLibrafrica => ({ probleme: '', trouve: '', en_faire: '', limite: '', metiers: [] })
/** Un courriel par ligne. */
export const lignesCourriel = (texte: string) => texte.split(/[\n,;]+/).map(x => x.trim()).filter(Boolean)

export function useDepotLibrafrica() {
  const { public: { apiBaseUrl } } = useRuntimeConfig()
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()
  const { t, locale } = useI18n({ useScope: 'global' })

  /** Le jeton est renouvelé une fois sur 401. */
  async function appel<T>(chemin: string, options: { method?: 'GET' | 'POST' | 'PUT' | 'DELETE', body?: FormData | object, base?: string, blob?: boolean } = {}): Promise<T> {
    const { base = '/api/librafrica', blob, ...reste } = options
    // Un fichier est rendu tel quel, le reste vient dans `data`.
    const lancer = () => $fetch<{ data: T }>(`${apiBaseUrl}${base}${chemin}`, {
      ...reste,
      ...(blob ? { responseType: 'blob' as 'json' } : {}),
      headers: userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {},
    })
    const rendre = (r: { data: T }) => (blob ? r as T : r.data)
    try { return rendre(await lancer()) }
    catch (e) {
      if ((e as { status?: number }).status === 401 && await refreshAccessToken()) return rendre(await lancer())
      throw e
    }
  }
  const messageErreur = (e: unknown) => {
    const recu = (e as { data?: { error?: string } })?.data?.error
    return recu?.replace(/^(Validation|Upload|Conflit|Limite atteinte|Non trouve|Non autorise|Acces interdit|Erreur base de donnees)\s*: ?/i, '') || t('librafrica.erreur')
  }

  return {
    appel,
    refreshAccessToken,
    messageErreur,
    langue: computed(() => (locale.value === 'en' ? 'en' : 'fr')),
    lireAccord: (query: { ensemble: boolean, commandee: boolean, langue: string }) =>
      appel<TexteAccord>(`/accord?${new URLSearchParams({ langue: query.langue, ensemble: String(query.ensemble), commandee: String(query.commandee) })}`),
    deposer: (body: FormData) => appel<{ numero: string, code_parti: boolean }>('/depots', { method: 'POST', body }),
    lireNotice: (lien: string) => appel<NoticeLibrafrica>(`/notices?${new URLSearchParams({ lien })}`),
    mesNotices: () => appel<NoticeLibrafrica[]>('/notices/moi'),
    lireDepot: (numero: string) => appel<DepotLibrafrica>(`/depots/${encodeURIComponent(numero)}`),
    changerChoix: (numero: string, body: object) => appel<{ numero: string, code_parti: boolean }>(`/depots/${encodeURIComponent(numero)}/choix`, { method: 'PUT', body }),
    ecrireResume: (numero: string, body: ResumeLibrafrica) => appel(`/depots/${encodeURIComponent(numero)}/resume`, { method: 'PUT', body }),
    renvoyerCode: (numero: string) => appel(`/depots/${encodeURIComponent(numero)}/code`, { method: 'POST', body: {} }),
    confirmer: (numero: string, code: string) => appel(`/depots/${encodeURIComponent(numero)}/confirmer`, { method: 'POST', body: { code } }),
    renvoyerInvitation: (numero: string, id: string) => appel(`/depots/${encodeURIComponent(numero)}/coauteurs/${id}/renvoyer`, { method: 'POST', body: {} }),
    retirer: (livre: string) => appel(`/${livre}`, { method: 'DELETE', body: {}, base: '/api/livres' }),
    lireInvitation: (jeton: string) => appel<InvitationCoauteur>(`/signatures/${encodeURIComponent(jeton)}`),
    repondre: (jeton: string, body: object) => appel<{ reponse: 'oui' | 'non', nom: string | null }>(`/signatures/${encodeURIComponent(jeton)}`, { method: 'POST', body }),
    inviterAuteur: (body: { titre: string, nom: string, courriel: string }) => appel('/invitations', { method: 'POST', body }),
    lireAcces: (livre: string) => appel<AccesLecteur>(`/titres/${livre}/acces`),
  }
}
