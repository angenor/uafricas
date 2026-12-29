<script setup lang="ts">
/** Le travail dont on parle : sa couverture, ou une recherche pour le choisir. Le choix est dans l'adresse. */
import type { CarteLibrafrica, FicheLibrafrica } from '~/composables/useLibrafrica'

const props = defineProps<{ vue: string }>()
const emit = defineEmits<{ fiche: [f: FicheLibrafrica | null] }>()
const { t } = useI18n()
const route = useRoute()
const { chargerFiche, chargerTitres, nomLieu, lien } = useLibrafrica()
const reference = computed(() => { const r = route.query.cote ?? route.query.titre; return typeof r === 'string' ? r : '' })
const { data: fiche, status } = useAsyncData(`librafrica-choisi-${props.vue}`, async () => (reference.value ? await chargerFiche(reference.value).catch(() => null) : null), { watch: [reference] })
watch(fiche, f => emit('fiche', f ?? null), { immediate: true })

const q = ref('')
const trouves = shallowRef<CarteLibrafrica[] | null>(null)
let minuterie: ReturnType<typeof setTimeout> | undefined
async function chercher() {
  const demande = q.value
  const r = await chargerTitres(demande.trim() ? { q: demande.trim() } : {}).catch(() => null)
  if (demande === q.value) trouves.value = r?.titres.slice(0, 6) ?? []
}
watch(q, () => { clearTimeout(minuterie); minuterie = setTimeout(chercher, 250) })
onMounted(() => { if (!reference.value) chercher() })
onBeforeUnmount(() => clearTimeout(minuterie))
watch(reference, (r) => { if (!r) chercher() })
const choisir = (c: CarteLibrafrica) => ({ path: route.path, query: { vue: props.vue, [c.cote ? 'cote' : 'titre']: c.ref } })
</script>

<template>
  <div v-if="fiche" class="grid items-start gap-[22px] md:grid-cols-[220px_minmax(0,1fr)] md:gap-[46px]">
    <div>
      <NuxtLink :to="lien(fiche)" class="block max-w-[150px] md:max-w-none" :aria-label="fiche.titre_court ?? fiche.titre"><LibrafricaCouverture :titre="fiche" /></NuxtLink>
      <NuxtLink :to="{ path: route.path, query: { vue } }" class="mt-1 inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4">{{ t('librafrica.activites.autre_titre') }}</NuxtLink>
    </div>
    <div class="min-w-0"><slot :fiche="fiche" /></div>
  </div>
  <div v-else-if="reference && status !== 'success'" class="h-[290px] rounded-lg bg-af-bordure" aria-hidden="true" />
  <section v-else>
    <label class="max-w-[620px]" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.activites.quel_titre') }}<input v-model="q" type="search" autocomplete="off" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.activites.quel_titre_place')"></label>
    <p v-if="trouves && !trouves.length" class="mt-5 text-af-corps">{{ t(q ? 'librafrica.activites.rien_trouve' : 'librafrica.activites.rien_encore') }}</p>
    <ul v-else class="mt-6 grid grid-cols-2 gap-x-3.5 gap-y-6 md:grid-cols-6 md:gap-6" aria-live="polite">
      <li v-for="c in trouves ?? []" :key="c.ref"><NuxtLink :to="choisir(c)" class="group block"><LibrafricaCouverture :titre="c" /><b class="mt-2.5 block font-(family-name:--font-af-titre) text-[18px] leading-tight font-normal wrap-anywhere text-af-chocolat-fonce group-hover:text-af-chocolat">{{ c.titre_court ?? c.titre }}</b><small class="text-[15px] text-af-atone">{{ nomLieu(c) }}</small></NuxtLink></li>
    </ul>
  </section>
</template>
