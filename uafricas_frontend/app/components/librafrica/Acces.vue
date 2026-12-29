<script setup lang="ts">
/**
 * Ce qu'on peut lire, et où. Le serveur ne donne l'adresse d'un fichier que s'il
 * est ouvert ; un lecteur connecté demande la sienne (membres, personnes choisies, auteur).
 */
import type { FicheLibrafrica } from '~/composables/useLibrafrica'
import type { AccesLecteur } from '~/composables/useDepotLibrafrica'

const props = defineProps<{ fiche: FicheLibrafrica }>()
const emit = defineEmits<{ auteur: [numero: string] }>()
const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const { fichier } = useLibrafrica()
const { lireAcces } = useDepotLibrafrica()
const { initAuth, redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const lecture = ref(false)
const mien = shallowRef<AccesLecteur | null>(null)

onMounted(async () => {
  if (!props.fiche.signe) return
  await initAuth()
  if (!userStore.isAuthenticated) return
  mien.value = await lireAcces(props.fiche.id).catch(() => null)
  if (mien.value?.depot) emit('auteur', mien.value.depot)
})

const texte = computed(() => mien.value?.texte ?? props.fiche.document)
const lien = computed(() => mien.value?.lien ?? props.fiche.lien)
const garder = computed(() => mien.value?.telechargeable ?? props.fiche.telechargeable)
/** Un texte signé se garde par `garder=1` ; un document d'avant, par son adresse. */
const copie = computed(() => texte.value && fichier(props.fiche.signe ? `${texte.value}${texte.value.includes('?') ? '&' : '?'}garder=1` : texte.value))
const dansLaPage = computed(() => !['word', 'epub'].includes(props.fiche.forme))
const ferme = computed(() => (['attente', 'membres', 'date', 'personnes', 'demande', 'fiche'] as string[]).includes(props.fiche.acces))
const gardien = computed(() => props.fiche.depot?.split(',')[0] ?? '')
const PRINCIPAL = 'mb-2.5 flex min-h-[52px] w-full items-center justify-center gap-2.5 rounded bg-af-chocolat px-4 text-[18px] font-semibold text-af-surface hover:bg-af-chocolat-fonce'
</script>

<template>
  <aside class="overflow-hidden rounded-lg border border-af-bordure bg-af-surface">
    <h2 class="bg-af-chocolat-fonce px-6 py-[18px] text-[24px] !text-af-surface">{{ t(`librafrica.acces.titre.${fiche.acces}`, { date: formaterDate(fiche.ouvert_le) }) }}</h2>
    <div class="px-6 py-5">
      <template v-if="texte">
        <template v-if="dansLaPage">
          <audio v-if="fiche.forme === 'son'" :src="fichier(texte)" controls controlslist="nodownload" preload="none" class="mb-2.5 w-full" />
          <a v-else-if="fiche.forme === 'photo'" :href="fichier(texte)" target="_blank" rel="noopener" :class="PRINCIPAL"><LibrafricaIcone nom="lire" />{{ t('librafrica.acces.lire') }}</a>
          <button v-else type="button" :class="PRINCIPAL" @click="lecture = true"><LibrafricaIcone nom="lire" />{{ t('librafrica.acces.lire') }}</button>
        </template>
        <a v-if="garder && copie" :href="copie" download class="mb-2.5 flex min-h-[52px] w-full items-center justify-center gap-2.5 rounded border border-af-atone-2 px-4 text-[18px] font-semibold hover:border-af-chocolat"><LibrafricaIcone nom="telecharger" />{{ t('commun.actions.telecharger') }}</a>
        <p v-else class="text-af-atone">{{ t('librafrica.acces.lecture_seule') }}</p>
      </template>
      <template v-else-if="lien">
        <a :href="lien" target="_blank" rel="noopener noreferrer" :class="PRINCIPAL"><LibrafricaIcone nom="lire" />{{ t(fiche.acces === 'extrait' ? 'librafrica.acces.lire_extrait' : 'librafrica.acces.lire') }}</a>
        <p v-if="fiche.acces === 'extrait'" class="text-af-atone">{{ t('librafrica.acces.extrait_texte', { editeur: fiche.editeur }) }}</p>
        <p v-else-if="gardien" class="text-af-atone">{{ t('librafrica.acces.garde_par', { nom: gardien }) }}</p>
      </template>
      <template v-else-if="ferme">
        <button v-if="fiche.acces === 'membres' && !userStore.isAuthenticated" type="button" :class="PRINCIPAL" @click="redirigerVersConnexion()">{{ t('librafrica.acces.connexion') }}</button>
        <p class="text-af-atone">{{ t(`librafrica.acces.ferme.${fiche.acces}`) }}</p>
      </template>
      <p v-else-if="fiche.signe && fiche.depot" class="text-af-atone">{{ t('librafrica.acces.depot_ou', { lieu: fiche.depot }) }}</p>
      <p v-else-if="fiche.signe && !dansLaPage" class="text-af-atone">{{ t('librafrica.acces.sans_page') }}</p>
      <p v-else class="text-af-atone">{{ t(fiche.editeur ? 'librafrica.acces.papier_editeur' : 'librafrica.acces.papier', { editeur: fiche.editeur ?? '' }) }}</p>
      <template v-if="mien?.depot">
        <p v-if="ferme && mien.ouvert" class="mt-2.5 text-af-atone">{{ t('librafrica.acces.a_vous') }}</p>
        <NuxtLink :to="{ path: '/bibliotheque/numerique', query: { depot: mien.depot } }" class="mt-1 inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4">{{ t('librafrica.acces.changer') }}</NuxtLink>
      </template>
      <p v-if="fiche.auteurs" class="mt-3.5 border-t border-af-bordure pt-3.5 font-semibold">© {{ [fiche.auteurs, fiche.annee].filter(Boolean).join(', ') }}</p>
    </div>
    <CommonPdfViewer v-if="lecture && texte" :url="fichier(texte)" :acces="garder ? 'Téléchargeable' : 'Lecture'" @close="lecture = false" />
  </aside>
</template>
