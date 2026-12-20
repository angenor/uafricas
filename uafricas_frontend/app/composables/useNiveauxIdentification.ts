/**
 * Niveau d'identification des membres : 1 e-mail, 2 téléphone renseigné,
 * 3 pièce d'identité validée par l'équipe.
 *
 * Un nom de membre s'affiche par des dizaines de routes différentes. Plutôt que
 * d'ajouter le niveau à chacune, chaque point demande le sien et les demandes
 * d'un même rendu partent en un seul appel ; les réponses sont partagées.
 */
export type NiveauIdentification = 1 | 2 | 3

const PAR_APPEL = 100
const attente = new Set<string>()
let minuterie: ReturnType<typeof setTimeout> | null = null

export const useNiveauxIdentification = () => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  // `null` : demandé, mais compte inactif ou inconnu. Pas de point.
  const niveaux = useState<Record<string, NiveauIdentification | null>>('niveaux-identification', () => ({}))

  const envoyer = async () => {
    minuterie = null
    const ids = [...attente]
    attente.clear()
    for (let i = 0; i < ids.length; i += PAR_APPEL) {
      const lot = ids.slice(i, i + PAR_APPEL)
      try {
        const rep = await $fetch<{ data: Record<string, NiveauIdentification> | null }>(
          `${apiBase}/api/utilisateurs/niveaux`, { params: { ids: lot.join(',') } },
        )
        niveaux.value = { ...niveaux.value, ...Object.fromEntries(lot.map(id => [id, rep.data?.[id] ?? null])) }
      }
      catch {
        // Sans réponse, pas de point : il complète le nom, il ne le conditionne pas.
      }
    }
  }

  const demander = (id: string | null | undefined) => {
    if (import.meta.server || !id || id in niveaux.value) return
    attente.add(id)
    minuterie ??= setTimeout(envoyer, 30)
  }

  /** Après un changement de son propre compte. */
  const definir = (id: string, niveau: NiveauIdentification) => {
    niveaux.value = { ...niveaux.value, [id]: niveau }
  }

  return { niveaux, demander, definir }
}
