<script setup lang="ts">
// Anciennes adresses d'Afripulse, remplacées par /afripulse (maquette du
// 17/12/2026). Redirection permanente, faite par le serveur, pour que les liens
// partagés, le fil, les jeux et les moteurs de recherche suivent :
//
//   /opportunite-afrique                             → /afripulse
//   /opportunite-afrique/{fiche}                     → /afripulse/pays/{iso}
//   /opportunite-afrique/{fiche}/sites/{id}          → /afripulse/pays/{iso}/sites/{slug}
//   /opportunite-afrique/{fiche}/recettes/{id}       → /afripulse/pays/{iso}/plats/{slug}
//   /opportunite-afrique/{fiche}/personnalites/{id}  → /afripulse/pays/{iso}/gens/{slug}
//   /opportunite-afrique/{fiche}/secteurs/{id}       → /afripulse/pays/{iso}/rester
//
// `{fiche}` : UUID, code ISO ou nom, comme l'acceptait l'ancienne page.
// Dans Afripulse, l'identifiant d'un lieu, d'un plat ou d'une personne est son
// nom en slug ; un nom qui ne correspond plus mène à l'onglet de la fiche.
definePageMeta({ layout: false })

interface Reponse<T> { success: boolean, data?: T }

const route = useRoute()
const apiBase = useRuntimeConfig().public.apiBaseUrl as string
const [fiche, rubrique, elementId] = [route.params.ancien || []].flat() as string[]

const RUBRIQUES: Record<string, { route: string, cible: string, champ: string }> = {
  sites: { route: 'sites-touristiques', cible: 'sites', champ: 'nom' },
  recettes: { route: 'recettes-culinaires', cible: 'plats', champ: 'titre' },
  personnalites: { route: 'personnalites', cible: 'gens', champ: 'nom_complet' },
}

const enSlug = (texte: string) => texte.normalize('NFD').replace(/[\u0300-\u036f]/g, '')
  .toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '')

async function lire<T>(chemin: string): Promise<T | null> {
  try {
    const r = await $fetch<Reponse<T>>(`${apiBase}/api/fiches-pays/${chemin}`)
    return r.success ? r.data ?? null : null
  }
  catch {
    return null
  }
}

async function nouvelleAdresse(): Promise<string> {
  if (!fiche) return '/afripulse'
  const detail = await lire<{ code: string | null }>(encodeURIComponent(fiche))
  if (!detail?.code) return '/afripulse/partir'
  const pays = `/afripulse/pays/${detail.code.toLowerCase()}`
  if (rubrique === 'secteurs') return `${pays}/rester`
  const r = rubrique ? RUBRIQUES[rubrique] : undefined
  if (!r || !elementId) return pays
  const element = await lire<Record<string, unknown>>(
    `${encodeURIComponent(fiche)}/${r.route}/${encodeURIComponent(elementId)}`,
  )
  const nom = element?.[r.champ]
  return typeof nom === 'string' && nom ? `${pays}/${r.cible}/${enSlug(nom)}` : pays
}

await navigateTo(await nouvelleAdresse(), { redirectCode: 301, replace: true })
</script>

<template>
  <div />
</template>
