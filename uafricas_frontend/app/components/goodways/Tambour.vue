<script setup lang="ts">
/** « Dire bravo » : choisir à qui, toucher le tambour. Un visiteur le joue ; son bravo compte avec un compte. */
const { t } = useI18n()
const api = useGoodways()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { lien, q, parRef, lienFiche } = useEcranGoodways()
const { fiche: f, charge, pret } = useFicheGoodways()
await pret
const { noter } = useActivitesGoodways()
const { tambour } = useSonsGoodways()
const cible = q('pratique')
const gens = ['banc', 'caisse', 'wecyclers', 'arbres', 'gando', 'konbit'].map(parRef).filter(p => !!p)
const nom = (a: string | null, repli: string) => (a ? a.replace(/^aux /, 'Les ').replace(/^à l’/, 'L’').replace(/^au /, 'Le ') : repli)
const coups = ref(0)
const fini = ref(false)
const erreur = ref('')
const minuteurs: ReturnType<typeof setTimeout>[] = []
onBeforeUnmount(() => minuteurs.forEach(clearTimeout))
watch(cible, () => { coups.value = 0; fini.value = false; erreur.value = '' })
function frapper() {
  if (coups.value || !f.value) return
  const { ref } = f.value
  for (const i of [0, 1, 2]) minuteurs.push(setTimeout(() => { tambour(i); coups.value = i + 1 }, i * 320))
  minuteurs.push(setTimeout(() => { fini.value = true; noter('tambour') }, 1290))
  if (userStore.isAuthenticated) api.bravo(ref).catch((e) => { erreur.value = messageGoodways(e, t('goodways.commun.erreur')) })
}
</script>

<template>
  <div v-if="!cible" class="mx-auto max-w-[1280px] px-4 pb-9 md:px-8">
    <GoodwaysRetour :to="lien('accueil')" />
    <h1 class="mb-[18px] text-center text-[28px] leading-[1.12] md:text-4xl">{{ t('goodways.tambour.qui') }}</h1>
    <div class="grid grid-cols-2 gap-[9px] md:grid-cols-3 md:gap-3.5">
      <NuxtLink v-for="p in gens" :key="p.ref" :to="lien('tambour', { pratique: p.ref })" class="flex flex-col overflow-hidden rounded-lg border-2 border-af-bordure bg-af-surface hover:border-af-chocolat"><span class="block h-[104px] w-full md:h-[172px]"><GoodwaysPhoto :p="p" /></span><span class="px-2.5 pt-[9px] pb-[11px] leading-tight md:px-4 md:pt-3 md:pb-3.5"><b class="block font-(family-name:--font-af-titre) text-base font-normal md:text-[22px]">{{ nom(p.bravo_a, p.titre) }}</b><small class="text-sm text-af-atone md:text-base">{{ p.bravo_pour ?? p.legende }}</small></span></NuxtLink>
    </div>
  </div>
  <GoodwaysVide v-else-if="!f" :charge="charge === 'pending'" />
  <div v-else>
    <div class="mx-auto max-w-[1280px] px-4 md:px-8"><GoodwaysRetour :to="lien('tambour')" /></div>
    <section class="grid min-h-[600px] place-items-center px-4 py-7">
      <div class="flex w-full max-w-[640px] flex-col items-center gap-3 rounded-lg bg-af-surface px-[18px] pt-[26px] pb-[30px] text-center md:px-10">
        <template v-if="!fini">
          <h1 class="text-[28px] leading-[1.12] md:text-4xl">{{ f.bravo_a ? t('goodways.tambour.bravo_a', { a: f.bravo_a }) : t('goodways.tambour.bravo', { nom: f.auteur?.nom ?? f.titre }) }}</h1><p class="text-lg text-af-corps">{{ f.bravo_pour ?? f.titre }}</p>
          <button type="button" class="relative grid h-[262px] w-[250px] place-items-center" :aria-label="t('goodways.tambour.toucher_dit')" @click="frapper"><u v-for="n in coups * 2" :key="n" class="onde" aria-hidden="true" /><img src="/goodways/tambour.svg" alt="" class="relative h-[252px] w-[236px] object-contain"></button>
          <GoodwaysBouton plein :inactif="coups > 0" @click="frapper">{{ t('goodways.tambour.toucher') }}</GoodwaysBouton>
        </template>
        <template v-else>
          <GoodwaysTampon :mot="t('goodways.commun.bravo')" class="size-28 shrink-0" /><h1 class="text-[28px] leading-[1.12] md:text-4xl">{{ t(!userStore.isAuthenticated ? 'goodways.tambour.joue' : erreur ? 'goodways.tambour.non_envoye' : 'goodways.tambour.envoye') }}</h1>
          <p class="text-lg" aria-live="polite">{{ erreur || (userStore.isAuthenticated ? f.bravo_merci ?? t('goodways.tambour.merci') : t('goodways.tambour.compte')) }}</p>
          <div class="flex w-full flex-wrap justify-center gap-3">
            <GoodwaysBouton v-if="!userStore.isAuthenticated" plein class="w-full md:w-auto" @click="redirigerVersConnexion()">{{ t('goodways.commun.connexion') }}</GoodwaysBouton>
            <GoodwaysBouton :plein="userStore.isAuthenticated" :to="lien('tambour')" class="w-full md:w-auto">{{ t('goodways.tambour.autre') }}</GoodwaysBouton>
            <GoodwaysBouton :to="f.etapes.length ? lien('reprendre', { pratique: f.ref }) : lienFiche(f)" class="w-full md:w-auto">{{ t('goodways.tambour.comme_eux') }}</GoodwaysBouton>
          </div>
        </template>
      </div>
    </section>
  </div>
</template>

<style scoped>
.onde { position: absolute; left: 50%; top: 22%; width: 180px; height: 180px; margin: -90px; border: 5px solid var(--color-af-chocolat); border-radius: 50%; opacity: 0; animation: onde .3s ease-out; }
@keyframes onde { 0% { transform: scale(.7); opacity: .85; } 100% { transform: scale(2.7); opacity: 0; } }
@media (prefers-reduced-motion: reduce) { .onde { animation: none; } }
</style>
