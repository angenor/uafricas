<script setup lang="ts">
/** « En mots simples » : une phrase savante, trois traductions. Le verdict vient du serveur, après le choix. */
const { t } = useI18n()
const { lien } = useLibrafrica()
const { lirePhrases, traduire } = useJeuxLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const { data: phrases, refresh } = useAsyncData('librafrica-clair', lirePhrases)
const rang = ref(0)
const score = ref(0)
const choix = ref('')
const rendu = shallowRef<{ verdict: 'juste' | 'fort' | 'cote', juste: string } | null>(null)
const erreur = ref('')
const total = computed(() => phrases.value?.length ?? 0)
const p = computed(() => phrases.value?.[rang.value])
const fini = computed(() => total.value > 0 && rang.value >= total.value)
async function choisir(texte: string) {
  if (choix.value || !p.value) return
  choix.value = texte
  erreur.value = ''
  try { rendu.value = await traduire(p.value.id, texte); if (rendu.value.verdict === 'juste') score.value++ }
  catch (e) { erreur.value = messageErreur(e); choix.value = '' }
}
const vider = () => { choix.value = ''; rendu.value = null }
const suivant = () => { rang.value++; vider(); window.scrollTo(0, 0) }
async function rejouer() { await refresh(); rang.value = score.value = 0; vider() }
const verdict = (texte: string) => (!rendu.value ? '' : texte === rendu.value.juste ? 'juste' : texte === choix.value ? rendu.value.verdict : '')
useHead({ title: () => `${t('librafrica.activites.nom.clair')} | Librafrica` })
useSeoMeta({ description: () => t('librafrica.activites.texte.clair') })
</script>

<template>
  <LibrafricaEnTete cle="clair" :titre="t('librafrica.activites.nom.clair')" :texte="fini || !total ? '' : t('librafrica.clair.question', { n: rang + 1, total })">
    <LibrafricaRienEncore v-if="phrases && !total" />
    <section v-else-if="fini" class="max-w-[760px]" aria-live="polite">
      <h2 class="font-(family-name:--font-af-titre) text-[46px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.clair.score', { n: score, total }) }}</h2>
      <p class="mt-3 text-[20px]">{{ t(score === total ? 'librafrica.clair.parfait' : 'librafrica.clair.piege') }}</p>
      <div class="mt-6 flex flex-wrap gap-3"><button type="button" :class="BOUTON_PLEIN_LIBRAFRICA" @click="rejouer">{{ t('librafrica.clair.rejouer') }}</button><NuxtLink :to="{ path: '/bibliotheque/numerique', query: { vue: 'etageres' } }" :class="BOUTON_LIBRAFRICA">{{ t('librafrica.activites.lire_un') }}</NuxtLink></div>
    </section>
    <section v-else-if="p" class="max-w-[900px]">
      <p class="mb-[22px] rounded-lg bg-af-sable px-5 py-[18px] font-(family-name:--font-af-titre) text-[21px] leading-[1.35] md:px-7 md:py-6 md:text-[25px]">{{ p.phrase }}</p>
      <div class="grid gap-2.5">
        <button v-for="x in p.choix" :key="x" type="button" :disabled="!!choix" class="rounded-lg border bg-af-surface px-5 py-4 text-start text-[19px] enabled:hover:border-af-chocolat" :class="verdict(x) === 'juste' ? 'border-af-vert bg-af-vert/10' : verdict(x) ? 'border-af-faux bg-af-faux/10' : 'border-af-bordure'" @click="choisir(x)">{{ x }}<small v-if="verdict(x)" class="mt-1 block text-base font-semibold">{{ t(`librafrica.clair.verdict.${verdict(x)}`) }}</small></button>
      </div>
      <p v-if="erreur" role="alert" class="mt-4 font-semibold text-af-faux">{{ erreur }}</p>
      <div v-if="rendu" class="mt-6 flex flex-wrap items-center gap-x-5 gap-y-3" aria-live="polite"><span class="sr-only">{{ t(`librafrica.clair.verdict.${rendu.verdict}`) }}</span><button type="button" :class="BOUTON_PLEIN_LIBRAFRICA" @click="suivant">{{ t('librafrica.clair.suivant') }}</button><NuxtLink :to="lien(p.titre)" class="inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4">{{ t('librafrica.activites.voir_travail') }}</NuxtLink></div>
    </section>
  </LibrafricaEnTete>
</template>
