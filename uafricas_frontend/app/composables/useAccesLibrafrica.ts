/**
 * Librafrica, étape 5 : demander, répondre, refermer ; garder une copie
 * protégée ; signaler un problème de droits. Le serveur décide de tout : ces
 * appels ne font que demander.
 */
import type { FicheLibrafrica } from '~/composables/useLibrafrica'

export type ObjetDemande = 'lire' | 'copie' | 'impr' | 'cours' | 'trad'
export type ReponseDemande = 'attente' | 'oui' | 'non'
export interface PersonnelLibrafrica {
  nom: string
  /** L'auteur m'a ouvert ce texte jusque-là. */
  jusqu_au: string | null
  copie: boolean
  copie_demandable: boolean
  demandes: Partial<Record<ObjetDemande, ReponseDemande>>
}
export type EtatSignalement = 'a_confirmer' | 'attente' | 'repondu' | 'retire' | 'abandonne' | 'faux' | 'fonde'
export interface ContributionsLibrafrica {
  titres: { id: string, numero: string, ref: string, titre: string, ouvert_a: string, ouvert_le: string | null, telechargement: string, en_regle: boolean, signale: boolean }[]
  demandes: { id: string, qui: string, membre: string, objet: ObjetDemande, raison: string | null, titre: string, copie: boolean, le: string }[]
  acces: { id: string, qui: string, titre: string, copie: boolean, jusqu_au: string }[]
  signalements_recus: { id: string, titre: string, qui: string, qualite: string, motif: string, reponse: string | null, avant: string, etat: EtatSignalement }[]
  signalements_envoyes: { id: string, titre: string, ref: string, motif: string, reponse: string | null, etat: EtatSignalement }[]
  mes_demandes: { id: string, titre: string, ref: string, objet: ObjetDemande, reponse: 'oui' | 'non' | null }[]
}

export function useAccesLibrafrica() {
  const { public: { apiBaseUrl } } = useRuntimeConfig()
  const userStore = useUserStore()
  const { appel, refreshAccessToken } = useDepotLibrafrica()
  const poster = <T>(chemin: string, body: object = {}) => appel<T>(chemin, { method: 'POST', body })

  /** La copie est un fichier, pas un message : une erreur y est quand même écrite en clair. */
  async function livrer(source: string, cle: string): Promise<ArrayBuffer> {
    const lancer = () => fetch(`${apiBaseUrl}/api/librafrica/${source}/copie`, {
      method: 'POST', body: JSON.stringify({ cle }),
      headers: { 'Content-Type': 'application/json', 'Authorization': `Bearer ${userStore.accessToken}` },
    })
    let r = await lancer()
    if (r.status === 401 && await refreshAccessToken()) r = await lancer()
    if (!r.ok) throw Object.assign(new Error('copie'), { status: r.status, data: await r.json().catch(() => null) })
    return r.arrayBuffer()
  }
  const verifier = (copie: string) => poster<VerdictCopie>(`/copies/${copie}/verifier`)

  return {
    demander: (livre: string, objet: ObjetDemande, raison = '') => poster(`/titres/${livre}/demandes`, { objet, raison }),
    lireContributions: () => appel<ContributionsLibrafrica>('/contributions'),
    repondre: (id: string, body: { oui: boolean, copie?: boolean, jours?: number }) => poster(`/demandes/${id}/reponse`, body),
    fermer: (id: string) => poster(`/acces/${id}/fermer`),
    signaler: (livre: string, body: { qualite: string, motif: string, nom: string, courriel: string, vrai: boolean }) =>
      poster<{ id: string, confirme: boolean }>(`/titres/${livre}/signalements`, body),
    confirmerSignalement: (id: string, code: string) => poster(`/signalements/${id}/confirmer`, { code }),
    repondreSignalement: (id: string, texte: string) => poster(`/signalements/${id}/reponse`, { texte }),
    abandonner: (id: string) => poster(`/signalements/${id}/abandonner`),
    garder: (livre: string) => garderCopie(livre, userStore.user!.id, cle => livrer(`titres/${livre}`, cle)),
    garderReponse: (id: string) => garderCopie(id, userStore.user!.id, cle => livrer(`reponses/${id}`, cle)),
    ouvrir: (octets: ArrayBuffer) => ouvrirCopie(octets, userStore.user?.id ?? null, verifier),
    /** « Auteur, « Titre », année. Librafrica. » : ce qu'un passage copié emporte. */
    citer: (x: Pick<FicheLibrafrica, 'auteurs' | 'titre' | 'annee'>) => `${x.auteurs ? `${x.auteurs}, ` : ''}« ${x.titre} »${x.annee ? `, ${x.annee}` : ''}. Librafrica.`,
  }
}
