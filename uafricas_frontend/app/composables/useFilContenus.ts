/**
 * Contenus illustrés du fil (demande d'Issa du 2026-12-03) : un site, un plat,
 * une personnalité, une Découverte, tirés au hasard par le serveur.
 */
export interface ContenuFil {
  genre: 'site' | 'plat' | 'personnalite' | 'decouverte'
  id: string
  titre: string
  resume: string | null
  image_url: string | null
  credit_photo: string | null
  pays_nom: string | null
  pays_iso: string | null
  lien: string
}

export const useFilContenus = () => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  /** Jamais d'erreur : un fil sans ces cartes reste un fil. */
  const chargerContenusFil = async (): Promise<ContenuFil[]> => {
    try {
      const r = await $fetch<{ data: { contenus: ContenuFil[] } | null }>(`${apiBase}/api/fil/contenus`)
      // Les photos des fiches sont servies par l'API ; les schémas des Découvertes, par le site.
      return (r.data?.contenus ?? []).map(c => ({
        ...c,
        image_url: c.image_url?.startsWith('/uploads/') ? `${apiBase}${c.image_url}` : c.image_url,
      }))
    }
    catch {
      return []
    }
  }
  return { chargerContenusFil }
}
