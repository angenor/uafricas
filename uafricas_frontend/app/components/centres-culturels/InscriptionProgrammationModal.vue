<script setup lang="ts">
import type { InscriptionProgPayload } from '~/composables/useCentresCulturels'

const props = defineProps<{
  isOpen: boolean
  loading?: boolean
  titreProgrammation?: string
  defautNom?: string
  defautPrenom?: string
}>()

const emit = defineEmits<{
  (e: 'close'): void
  (e: 'submit', payload: InscriptionProgPayload): void
}>()

const { t } = useI18n()
const { listerPays } = useCentresCulturels()

const form = reactive<InscriptionProgPayload>({
  nom: '',
  prenom: '',
  pays: '',
  lieu_residence: '',
  titre: '',
})

const pays = ref<{ id: string, nom: string }[]>([])
const erreurLocale = ref<string | null>(null)

// Pré-remplir nom/prénom depuis le compte + charger la liste des pays à l'ouverture
watch(() => props.isOpen, async (ouvert) => {
  if (ouvert) {
    erreurLocale.value = null
    form.nom = form.nom || props.defautNom || ''
    form.prenom = form.prenom || props.defautPrenom || ''
    if (pays.value.length === 0) pays.value = await listerPays()
  }
})

const soumettre = () => {
  erreurLocale.value = null
  if (!form.nom.trim() || !form.prenom.trim()) {
    erreurLocale.value = t('centres.inscription.erreur_nom_prenom')
    return
  }
  if (!form.pays.trim() || !form.lieu_residence.trim() || !form.titre.trim()) {
    erreurLocale.value = t('centres.inscription.erreur_champs')
    return
  }
  emit('submit', {
    nom: form.nom.trim(),
    prenom: form.prenom.trim(),
    pays: form.pays.trim(),
    lieu_residence: form.lieu_residence.trim(),
    titre: form.titre.trim(),
  })
}
</script>

<template>
  <AfricansModale
    :model-value="isOpen"
    :titre="t('centres.inscription.titre')"
    :sous-titre="titreProgrammation"
    icone="fa-solid fa-user-plus"
    @update:model-value="emit('close')"
  >
    <form id="form-inscription-prog" class="flex flex-col gap-5" @submit.prevent="soumettre">
      <div class="grid gap-5 sm:grid-cols-2">
        <AfricansChamp v-model="form.nom" :libelle="t('centres.inscription.nom')" obligatoire />
        <AfricansChamp v-model="form.prenom" :libelle="t('centres.inscription.prenom')" obligatoire />
      </div>

      <AfricansChamp v-model="form.pays" :libelle="t('commun.general.territoire')" type="select" obligatoire>
        <option value="" disabled>{{ t('centres.inscription.selectionnez_territoire') }}</option>
        <option v-for="p in pays" :key="p.id" :value="p.nom">{{ p.nom }}</option>
      </AfricansChamp>

      <AfricansChamp
        v-model="form.lieu_residence"
        :libelle="t('centres.inscription.lieu_residence')"
        :placeholder="t('centres.inscription.lieu_residence_placeholder')"
        obligatoire
      />

      <AfricansChamp
        v-model="form.titre"
        :libelle="t('commun.general.titre')"
        :placeholder="t('centres.inscription.titre_placeholder')"
        obligatoire
      />

      <p v-if="erreurLocale" class="rounded-lg border border-af-live/20 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live">
        {{ erreurLocale }}
      </p>
    </form>

    <template #actions>
      <button
        type="button"
        class="text-base font-bold text-af-corps transition hover:opacity-70"
        @click="emit('close')"
      >
        {{ t('commun.actions.annuler') }}
      </button>
      <AfricansBouton
        type="submit"
        form="form-inscription-prog"
        :desactive="loading"
        :tourne="loading"
        :icone="loading ? 'fa-solid fa-spinner' : 'fa-solid fa-user-plus'"
      >
        {{ t('centres.inscription.confirmer') }}
      </AfricansBouton>
    </template>
  </AfricansModale>
</template>
