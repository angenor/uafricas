<script setup lang="ts">
/** Le défi de 30 jours : une étape par semaine, gardées au compte quand on s'est engagé. */
const { t } = useI18n()
const api = useGoodways()
const { lien, pratiques, router, relireMoi } = useEcranGoodways()
const { fiche: f, charge, pret, relire } = useFicheGoodways()
await pret
const { copie, copier } = useLienGoodways()
const faites = ref<number[]>([])
const erreur = ref('')
const cle = () => `goodways-mission-${f.value?.ref}`
const lire = () => {
  if (f.value?.ma_reprise) { faites.value = [...f.value.ma_reprise.semaines]; return }
  try { faites.value = JSON.parse(localStorage.getItem(cle()) ?? '[]') }
  catch { faites.value = [] }
}
onMounted(() => watch(f, lire, { immediate: true }))
const total = computed(() => f.value?.etapes.length ?? 0)
const fini = computed(() => total.value > 0 && faites.value.length === total.value)
const dit = computed(() => t(fini.value ? 'goodways.mission.toutes' : 'goodways.mission.faites', { n: faites.value.length, total: total.value }, faites.value.length))
async function cocher(n: number) {
  const avant = faites.value
  faites.value = avant.includes(n) ? avant.filter(x => x !== n) : [...avant, n].sort()
  erreur.value = ''
  if (!f.value?.ma_reprise) {
    try { localStorage.setItem(cle(), JSON.stringify(faites.value)) }
    catch { /* stockage fermé */ }
    return
  }
  try { await api.noterSemaines(f.value.ma_reprise.id, faites.value) }
  catch (e) { faites.value = avant; erreur.value = messageGoodways(e, t('goodways.commun.erreur')) }
}
function autre() {
  const l = pratiques.value.filter(p => p.origine === 'africans')
  const i = l.findIndex(p => p.ref === f.value?.ref)
  if (l.length) router.push(lien('mission', { pratique: l[(i + 1) % l.length]!.ref }))
}
const retrait = ref(false)
async function retirer() {
  if (!retrait.value) { retrait.value = true; return }
  try { await api.retirerReprise(f.value!.ma_reprise!.id); retrait.value = false; relireMoi(); await relire() }
  catch (e) { erreur.value = messageGoodways(e, t('goodways.commun.erreur')) }
}
</script>

<template>
  <GoodwaysVide v-if="!f" :charge="charge === 'pending'" />
  <div v-else class="mx-auto max-w-[1280px] px-4 pb-11 md:px-8">
    <GoodwaysRetour :to="lien('fiche', { pratique: f.ref })" />
    <section class="mx-auto flex max-w-[860px] flex-col gap-[22px] rounded-lg border border-af-bordure bg-af-surface px-[18px] pt-[26px] pb-[30px] md:px-10">
      <div><p class="font-bold text-af-chocolat">{{ t('goodways.mission.titre') }}</p><h1 class="text-[28px] leading-[1.12] md:text-4xl">{{ f.titre }}</h1></div>
      <GoodwaysRappel :p="f" chiffre />
      <div><div class="h-3.5 overflow-hidden rounded-lg bg-af-sable-fonce" aria-hidden="true"><i class="block h-full rounded-lg bg-af-vert transition-[width] duration-300" :style="{ width: `${total ? faites.length / total * 100 : 0}%` }" /></div><p class="mt-2 font-bold" aria-live="polite">{{ dit }}</p></div>
      <div class="flex flex-col gap-2.5">
        <button v-for="(e, i) in f.etapes" :key="i" type="button" :aria-pressed="faites.includes(i + 1)" class="group flex min-h-[72px] w-full items-center gap-4 rounded-lg border-2 border-af-bordure bg-af-surface px-4 py-2.5 text-start text-lg leading-[1.3] hover:border-af-chocolat aria-pressed:border-af-chocolat aria-pressed:bg-af-sable" @click="cocher(i + 1)">
          <span class="grid size-11 shrink-0 place-items-center rounded-full bg-af-sable-fonce font-(family-name:--font-af-titre) text-af-chocolat-fonce group-aria-pressed:bg-af-vert group-aria-pressed:text-af-surface"><GoodwaysIcone v-if="faites.includes(i + 1)" :d="ICONES.coche" :trait="3.4" /><template v-else>{{ i + 1 }}</template></span>
          <span><small class="block text-sm font-bold text-af-atone">{{ t('goodways.mission.semaine', { n: i + 1 }) }}</small>{{ e }}</span>
        </button>
      </div>
      <p v-if="erreur" role="alert" class="font-bold text-af-faux">{{ erreur }}</p>
      <div v-if="fini" class="flex flex-wrap items-center gap-4 rounded-lg bg-af-or px-5 py-4"><GoodwaysTampon :mot="t('goodways.commun.bravo')" class="size-[84px] shrink-0" /><p class="flex-[1_1_240px] font-(family-name:--font-af-titre) text-[22px] leading-tight">{{ t('goodways.mission.releve') }}</p><GoodwaysBouton plein :to="lien('raconter')">{{ t('goodways.mission.raconter') }}</GoodwaysBouton></div>
      <div class="flex flex-wrap gap-3">
        <GoodwaysBouton v-if="!f.ma_reprise" :plein="!fini" :to="lien('reprendre', { pratique: f.ref })" class="w-full md:w-auto">{{ t('goodways.reprendre.titre') }}</GoodwaysBouton>
        <GoodwaysBouton class="w-full md:w-auto" aria-live="polite" @click="copier(lien('mission', { pratique: f.ref }))">{{ t(copie ? 'goodways.commun.lien_copie' : 'goodways.mission.inviter') }}</GoodwaysBouton>
        <GoodwaysBouton class="w-full md:w-auto" @click="autre">{{ t('goodways.mission.autre') }}</GoodwaysBouton>
      </div>
      <button v-if="f.ma_reprise" type="button" class="min-h-11 self-start text-start text-af-chocolat underline" @click="retirer">{{ t(retrait ? 'goodways.mission.retirer_sur' : 'goodways.mission.retirer', { ville: f.ma_reprise.ville }) }}</button>
    </section>
  </div>
</template>
