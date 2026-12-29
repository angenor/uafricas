<script setup lang="ts">
/** Une version dans une autre langue : le son se charge au premier clic, avec mon jeton. */
const props = defineProps<{ id: string, langue: string, texte: string | null, son: boolean }>()
const { t } = useI18n()
const { chargerSon, nomLangue } = useLectureLibrafrica()
const adresse = ref('')
const absent = ref(false)
const enCours = ref(false)
async function ecouter() {
  enCours.value = true
  absent.value = false
  try { adresse.value = URL.createObjectURL(await chargerSon(props.id)) }
  catch { absent.value = true }
  finally { enCours.value = false }
}
onBeforeUnmount(() => { if (adresse.value) URL.revokeObjectURL(adresse.value) })
</script>

<template>
  <div>
    <b class="block font-semibold">{{ nomLangue(langue) }}</b>
    <p v-if="texte" class="mt-1 text-[18px] wrap-anywhere">{{ texte }}</p>
    <audio v-if="adresse" :src="adresse" controls autoplay class="mt-2 w-full max-w-[420px]" />
    <button v-else-if="son" type="button" class="mt-2" :class="BOUTON_LIBRAFRICA" :disabled="enCours" @click="ecouter"><LibrafricaIcone nom="langue" class="size-5" />{{ t('librafrica.langue.ecouter') }}</button>
    <p v-if="absent" role="alert" class="mt-1 text-af-faux">{{ t('librafrica.langue.absente') }}</p>
  </div>
</template>
