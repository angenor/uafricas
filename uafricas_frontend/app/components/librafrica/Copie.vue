<script setup lang="ts">
/** « Lire sans connexion » : une personne, un seul appareil, l'auteur peut fermer. On peut l'essayer. */
import moteur from 'pdfjs-dist/legacy/build/pdf.min.mjs?url'
import ouvrier from 'pdfjs-dist/legacy/build/pdf.worker.min.mjs?url'
import type { FicheLibrafrica } from '~/composables/useLibrafrica'

const props = defineProps<{ fiche: FicheLibrafrica }>()
const { t } = useI18n()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { garder, ouvrir } = useAccesLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const copie = shallowRef<CopieGardee | null>(null)
const enCours = ref(false)
const erreur = ref('')
const dit = ref<{ bon: boolean, texte: string } | null>(null)
const deplacer = ref(false)
const nom = computed(() => props.fiche.titre_court ?? props.fiche.titre)

onMounted(async () => {
  if (userStore.user) copie.value = await copieGardee(props.fiche.id, userStore.user.id).catch(() => null)
})
const messageCopie = (e: unknown) => (e instanceof ErreurCopie ? t(`librafrica.copie.refus.${e.motif}`) : messageErreur(e))

async function prendre() {
  if (!userStore.user) { redirigerVersConnexion(); return }
  erreur.value = ''
  enCours.value = true
  try { copie.value = await garder(props.fiche.id); dit.value = null; void preparerHorsConnexion([moteur, ouvrier]) }
  catch (e) { erreur.value = messageCopie(e) }
  finally { enCours.value = false }
}
async function essayer(octets: ArrayBuffer) {
  try {
    const { copie: c } = await ouvrir(octets)
    dit.value = { bon: true, texte: t('librafrica.copie.ouvert', { titre: c.titre, auteur: c.auteurs ?? '' }) }
  }
  catch (e) {
    dit.value = { bon: false, texte: messageCopie(e) }
    if (e instanceof ErreurCopie && e.motif === 'fermee') copie.value = null
  }
}
async function ailleurs() {
  try { await ouvrirAilleurs(copie.value!.octets) }
  catch (e) { dit.value = { bon: false, texte: messageCopie(e) } }
}
function enregistrer() {
  const a = document.createElement('a')
  a.href = URL.createObjectURL(new Blob([copie.value!.octets], { type: 'application/octet-stream' }))
  a.download = `${props.fiche.ref}.librafrica`
  a.click()
  setTimeout(() => URL.revokeObjectURL(a.href), 1e4)
  dit.value = { bon: true, texte: t('librafrica.copie.envoyez') }
}
async function recu(e: Event) {
  const champ = e.target as HTMLInputElement
  const f = champ.files?.[0]
  if (f) await essayer(await f.arrayBuffer())
  champ.value = ''
}
</script>

<template>
  <section class="rounded-lg border border-af-bordure bg-af-surface p-5 md:p-7">
    <h2 class="font-(family-name:--font-af-titre) text-[28px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.copie.titre') }}</h2>
    <p class="mt-2 max-w-[36em] text-[19px] leading-[1.45]">{{ t('librafrica.copie.texte') }}</p>
    <ol class="mt-6 grid rounded-lg border border-af-bordure md:grid-cols-3">
      <li v-for="(k, i) in ['personne', 'appareil', 'fermer']" :key="k" class="flex items-center gap-3 px-5 py-3 leading-tight font-semibold md:py-4 md:not-first:border-s md:not-first:border-af-bordure"><i class="grid size-[34px] shrink-0 place-items-center rounded-full bg-af-chocolat font-(family-name:--font-af-titre) text-[19px] font-normal text-af-surface not-italic" aria-hidden="true">{{ i + 1 }}</i>{{ t(`librafrica.copie.${k}`) }}</li>
    </ol>
    <button type="button" class="mt-5" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours" @click="prendre"><LibrafricaIcone nom="telecharger" class="size-[22px]" />{{ t(enCours ? 'librafrica.copie.en_cours' : 'librafrica.copie.garder') }}</button>
    <p v-if="erreur" role="alert" class="mt-3 font-semibold text-af-faux">{{ erreur }}</p>

    <div v-if="copie" class="mt-6 border-t border-af-bordure pt-6">
      <b class="text-af-chocolat">{{ t('librafrica.copie.gardee') }}</b>
      <h3 class="mt-1 font-(family-name:--font-af-titre) text-[28px] leading-tight text-af-chocolat-fonce">{{ nom }}</h3>
      <NuxtLink :to="{ path: '/bibliotheque/numerique', query: { vue: 'copies' } }" class="inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4">{{ t('librafrica.copie.mes_copies') }}</NuxtLink>
      <p class="mt-2">{{ t('librafrica.copie.essayez') }}</p>
      <div class="mt-4 flex flex-wrap gap-3">
        <button type="button" :class="BOUTON_PLEIN_LIBRAFRICA" @click="essayer(copie.octets)">{{ t('librafrica.copie.ici') }}</button>
        <button type="button" :class="BOUTON_LIBRAFRICA" @click="ailleurs">{{ t('librafrica.copie.ailleurs') }}</button>
        <button type="button" :class="BOUTON_LIBRAFRICA" @click="enregistrer">{{ t('librafrica.copie.enregistrer') }}</button>
      </div>
      <label class="mt-5" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.copie.recu') }}<input type="file" accept=".librafrica" :class="CHAMP_LIBRAFRICA" class="cursor-pointer file:me-3 file:rounded file:bg-af-or file:px-3 file:py-1 file:font-semibold file:text-af-chocolat-fonce" @change="recu"></label>
      <p role="status"><span v-if="dit" class="mt-4 block rounded border-2 px-[18px] py-3.5 text-[18px] font-semibold" :class="dit.bon ? 'border-af-vert text-af-vert' : 'border-af-chocolat bg-af-sable text-af-chocolat-fonce'">{{ dit.texte }}</span></p>
      <p class="mt-4 text-af-atone">{{ t('librafrica.copie.nouveau') }} <button type="button" class="min-h-11 font-semibold text-af-chocolat underline underline-offset-4" :aria-expanded="deplacer" @click="deplacer = !deplacer">{{ t('librafrica.copie.deplacer') }}</button></p>
      <p v-if="deplacer" class="border-s-4 border-af-or ps-3.5">{{ t('librafrica.copie.deplacer_texte') }}</p>
    </div>
  </section>
</template>
