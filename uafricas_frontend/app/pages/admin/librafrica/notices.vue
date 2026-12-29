<script setup lang="ts">
/**
 * Notices relevées dans les dépôts ouverts (migration 114). Rien n'est public :
 * une fiche préparée reste en brouillon, l'équipe y note l'adresse de l'auteur
 * et lui écrit, et lui seul met son travail en ligne.
 */
definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Librafrica : notices, Admin' })

interface Notice {
  id: string, source: string, lien: string, titre: string, auteurs: string, annee: number
  etablissement: string | null, pays: string[], livre_id: string | null
}
const PAR_PAGE = 25
const { adminFetch } = useAdmin()
const { peut } = useAccesAdmin()
const route = useRoute()
const q = ref(typeof route.query.q === 'string' ? route.query.q : '')
const pays = ref(typeof route.query.pays === 'string' ? route.query.pays : '')
const page = ref(1)
const recu = ref<{ total: number, notices: Notice[] } | null>(null)
const territoires = ref<{ code: string, nom: string }[]>([])
const erreur = ref('')
const enCours = ref('')

async function charger() {
  erreur.value = ''
  try { recu.value = (await adminFetch<{ data: { total: number, notices: Notice[] } }>(`/api/admin/librafrica/notices?${new URLSearchParams({ q: q.value, pays: pays.value, page: String(page.value) })}`)).data }
  catch (e) { erreur.value = (e as Error).message }
}
async function preparer(n: Notice) {
  enCours.value = n.id
  try { await navigateTo(`/admin/livres/${(await adminFetch<{ data: { livre: string } }>(`/api/admin/librafrica/notices/${n.id}/fiche`, { method: 'POST', body: {} })).data.livre}`) }
  catch (e) { erreur.value = (e as { data?: { error?: string } }).data?.error ?? (e as Error).message }
  finally { enCours.value = '' }
}
let attente: ReturnType<typeof setTimeout>
watch([q, pays], () => {
  clearTimeout(attente)
  attente = setTimeout(() => {
    page.value = 1
    navigateTo({ query: { ...(q.value && { q: q.value }), ...(pays.value && { pays: pays.value }) } }, { replace: true })
    charger()
  }, 300)
})
onMounted(async () => {
  charger()
  territoires.value = (await adminFetch<{ data: { territoires: { code: string, nom: string }[] } }>('/api/librafrica/classement').catch(() => null))?.data.territoires ?? []
})
onBeforeUnmount(() => clearTimeout(attente))
const aller = (n: number) => { page.value = n; charger() }
</script>

<template>
  <div>
    <h1 class="mb-2 text-2xl font-bold">Librafrica : notices des dépôts ouverts</h1>
    <p class="mb-5 max-w-3xl">Titres, auteurs et liens relevés sur theses.fr, HAL et DUMAS. Les textes restent dans leur dépôt, et rien n’est public ici. Préparez une fiche pour écrire à son auteur : lui seul peut la mettre en ligne.</p>
    <div class="mb-4 flex flex-wrap gap-3">
      <input v-model="q" type="search" class="input input-bordered w-full max-w-sm" placeholder="Titre ou auteur" aria-label="Chercher un titre ou un auteur">
      <select v-model="pays" class="select select-bordered" aria-label="Pays"><option value="">Tous les pays</option><option v-for="x in territoires" :key="x.code" :value="x.code">{{ x.nom }}</option></select>
    </div>
    <p v-if="erreur" role="alert" class="alert alert-error mb-4">{{ erreur }}</p>
    <template v-if="recu">
      <p class="mb-3 opacity-80">{{ recu.total ? `${(page - 1) * PAR_PAGE + 1}–${Math.min(page * PAR_PAGE, recu.total)} sur ${recu.total}` : 'Aucune notice.' }}</p>
      <ul class="grid gap-2">
        <li v-for="n in recu.notices" :key="n.id" class="card flex-row flex-wrap items-center justify-between gap-4 border border-base-300 bg-base-100 p-4">
          <div class="min-w-0 flex-1 basis-80"><a :href="n.lien" target="_blank" rel="noopener" class="font-semibold underline">{{ n.titre }}</a><p class="opacity-80">{{ [n.auteurs, n.annee, n.etablissement, n.source, n.pays.join(' ')].filter(Boolean).join(' · ') }}</p></div>
          <NuxtLink v-if="n.livre_id" :to="`/admin/livres/${n.livre_id}`" class="btn btn-sm">Voir la fiche</NuxtLink>
          <button v-else-if="peut('livre.modifier')" type="button" class="btn btn-primary btn-sm" :disabled="enCours === n.id" @click="preparer(n)">Préparer la fiche</button>
        </li>
      </ul>
      <div v-if="recu.total > PAR_PAGE" class="mt-4 flex gap-2"><button type="button" class="btn btn-sm" :disabled="page === 1" @click="aller(page - 1)">Précédent</button><button type="button" class="btn btn-sm" :disabled="page * PAR_PAGE >= recu.total" @click="aller(page + 1)">Suivant</button></div>
    </template>
  </div>
</template>
