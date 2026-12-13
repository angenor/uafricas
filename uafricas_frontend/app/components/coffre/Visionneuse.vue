<script setup lang="ts">
/**
 * Ouvre un document du coffre : image ou PDF, depuis un objet local créé avec
 * le jeton du membre et libéré à la fermeture. Rien n'est mis en cache.
 */
import { useCoffre, messageErreurCoffre, tailleLisible, type DocumentCoffre } from '~/composables/useCoffre'

const props = defineProps<{ document: DocumentCoffre | null }>()
const emit = defineEmits<{ fermer: [] }>()

const { ouvrirFichier } = useCoffre()
const url = ref<string | null>(null)
const chargement = ref(false)
const erreur = ref<string | null>(null)

const liberer = () => {
  if (url.value) URL.revokeObjectURL(url.value)
  url.value = null
}

watch(() => props.document, async (doc) => {
  liberer()
  erreur.value = null
  if (!doc) return
  chargement.value = true
  try {
    url.value = await ouvrirFichier(doc)
  }
  catch (e) {
    erreur.value = messageErreurCoffre(e)
  }
  finally {
    chargement.value = false
  }
}, { immediate: true })
onBeforeUnmount(liberer)

const ouvert = computed({
  get: () => props.document !== null,
  set: (v) => { if (!v) emit('fermer') },
})
const estPdf = computed(() => props.document?.type_mime === 'application/pdf')
const sousTitre = computed(() => {
  const d = props.document
  if (!d) return ''
  return [d.annee, d.personne_nom, tailleLisible(d.taille)].filter(Boolean).join(' · ')
})
</script>

<template>
  <AfricansModale v-model="ouvert" :titre="document?.titre ?? ''" :sous-titre="sousTitre" icone="fa-solid fa-lock" ton="chocolat" taille="large">
    <div class="flex flex-col gap-4">
      <div v-if="chargement" class="h-[50svh] animate-pulse rounded bg-af-bordure" />
      <p v-else-if="erreur" role="alert" class="text-[14px]/[1.4] text-af-faux">{{ erreur }}</p>
      <template v-else-if="url">
        <iframe v-if="estPdf" :src="url" :title="document?.titre" class="h-[65svh] w-full rounded border border-af-bordure bg-af-surface" />
        <img v-else :src="url" :alt="document?.titre" class="max-h-[65svh] w-full rounded border border-af-bordure bg-af-fond object-contain" />
      </template>
      <p v-if="document?.description" class="text-[15px]/[1.5] whitespace-pre-line text-af-corps">{{ document.description }}</p>
      <p class="text-[13px]/[1.4] text-af-atone">
        Déposé par {{ document?.depose_par_nom || 'un membre' }}. Chaque ouverture est notée au journal du coffre.
      </p>
    </div>
    <template #actions>
      <a
        v-if="url"
        :href="url"
        :download="document?.nom_original || document?.titre"
        class="inline-flex items-center gap-2 rounded border border-af-encre px-4 py-2 text-[15px] font-semibold text-af-encre hover:bg-af-fond"
      >
        <font-awesome-icon icon="fa-solid fa-download" class="size-4" />Télécharger
      </a>
      <AfricansBouton @click="emit('fermer')">Fermer</AfricansBouton>
    </template>
  </AfricansModale>
</template>
