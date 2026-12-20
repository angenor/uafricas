<template>
  <AfricansModale
    :model-value="modelValue"
    :titre="$t('afrolang.lexique.proposer')"
    :sous-titre="$t('afrolang.lexique.note')"
    icone="fa-solid fa-book-open"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <form :id="idFormulaire" class="flex flex-col gap-6" @submit.prevent="envoyer">
      <AfricansChamp
        v-model="signification"
        :libelle="$t('afrolang.lexique.signification')"
        :aide="$t('afrolang.lexique.signification_aide')"
        :placeholder="$t('afrolang.lexique.signification_exemple')"
        :maxlength="LIMITES_LEXIQUE.signification"
        obligatoire
      />

      <fieldset
        v-for="(ligne, i) in lignes"
        :key="ligne.cle"
        class="flex min-w-0 flex-col gap-4 border-t border-af-bordure pt-5"
      >
        <legend class="sr-only">{{ $t('commun.general.langue') }} {{ i + 1 }}</legend>
        <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <AfricansChamp v-model="ligne.langue" :libelle="$t('commun.general.langue')" type="select" obligatoire>
            <option value="" disabled>{{ $t('afrolang.lexique.choisir_langue') }}</option>
            <option v-for="l in langues" :key="l" :value="l">{{ l }}</option>
          </AfricansChamp>
          <AfricansChamp
            v-model="ligne.mot"
            :libelle="$t('afrolang.lexique.mot')"
            :maxlength="LIMITES_LEXIQUE.mot"
            obligatoire
          />
        </div>

        <div v-if="ligne.details" class="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <AfricansChamp
            v-model="ligne.prononciation"
            :libelle="$t('afrolang.lexique.prononciation')"
            :maxlength="LIMITES_LEXIQUE.prononciation"
          />
          <AfricansChamp
            v-model="ligne.exemple"
            :libelle="$t('afrolang.lexique.exemple')"
            :placeholder="$t('afrolang.lexique.exemple_aide')"
            :maxlength="LIMITES_LEXIQUE.exemple"
          />
        </div>

        <div v-if="!ligne.details || lignes.length > 1" class="flex flex-wrap gap-x-6 gap-y-2 text-[14px]/[1.4]">
          <button
            v-if="!ligne.details"
            type="button"
            class="font-semibold text-af-chocolat hover:underline"
            @click="ligne.details = true"
          >
            {{ $t('afrolang.lexique.details') }}
          </button>
          <button
            v-if="lignes.length > 1"
            type="button"
            class="text-af-atone hover:text-af-encre hover:underline"
            @click="lignes.splice(i, 1)"
          >
            {{ $t('afrolang.lexique.retirer_langue') }}
          </button>
        </div>
      </fieldset>

      <button
        v-if="lignes.length < LIMITES_LEXIQUE.mots"
        type="button"
        class="flex h-11 items-center justify-center gap-2 rounded border border-dashed border-af-atone text-[14px] font-semibold text-af-encre transition hover:border-af-chocolat hover:text-af-chocolat"
        @click="lignes.push(nouvelleLigne())"
      >
        <font-awesome-icon icon="fa-solid fa-plus" />
        {{ $t('afrolang.lexique.ajouter_langue') }}
      </button>

      <p v-if="erreur" role="alert" class="flex items-start gap-2 text-[14px]/[1.4] text-af-faux">
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" class="mt-0.5" />
        {{ erreur }}
      </p>
    </form>

    <template #actions>
      <button
        type="button"
        class="text-base font-bold text-af-corps transition hover:opacity-70"
        @click="$emit('update:modelValue', false)"
      >
        {{ $t('commun.actions.annuler') }}
      </button>
      <AfricansBouton
        type="submit"
        :form="idFormulaire"
        :desactive="enCours"
        :tourne="enCours"
        :icone="enCours ? 'fa-solid fa-spinner' : undefined"
      >
        {{ enCours ? $t('commun.etats.envoi') : $t('commun.actions.envoyer') }}
      </AfricansBouton>
    </template>
  </AfricansModale>
</template>

<script setup lang="ts">
import { LIMITES_LEXIQUE, messageErreurLexique, type MotPropose } from '~/composables/useLexique'

/**
 * Proposer au lexique : une signification, puis le mot dans une ou plusieurs
 * langues. Après un envoi, les langues choisies restent : qui connaît le wolof
 * et le lingala enchaîne les mots sans les rechoisir.
 */
const props = defineProps<{ modelValue: boolean }>()
const emit = defineEmits<{
  'update:modelValue': [boolean]
  /** Nombre de mots envoyés en validation. */
  envoye: [nombre: number]
}>()

const { t } = useI18n()
const { proposer } = useLexique()
const { listerLangues } = useAfrolang()
const idFormulaire = useId()

interface Ligne extends MotPropose {
  cle: number
  details: boolean
}
let derniereCle = 0
const nouvelleLigne = (langue = ''): Ligne =>
  ({ cle: ++derniereCle, langue, mot: '', prononciation: '', exemple: '', details: false })

const langues = ref<string[]>([])
const signification = ref('')
const lignes = ref<Ligne[]>([nouvelleLigne()])
const enCours = ref(false)
const erreur = ref<string | null>(null)

watch(() => props.modelValue, async (ouvert) => {
  if (!ouvert || langues.value.length) return
  langues.value = await listerLangues()
  if (!langues.value.length) erreur.value = t('commun.etats.erreur_chargement')
})

const envoyer = async () => {
  if (enCours.value) return
  enCours.value = true
  erreur.value = null
  try {
    const { ids } = await proposer(
      signification.value,
      lignes.value.map(({ langue, mot, prononciation, exemple }) => ({ langue, mot, prononciation, exemple })),
    )
    signification.value = ''
    lignes.value = lignes.value.map(l => nouvelleLigne(l.langue))
    emit('update:modelValue', false)
    emit('envoye', ids.length)
  }
  catch (e: unknown) {
    erreur.value = messageErreurLexique(e) ?? t('commun.etats.erreur_generique')
  }
  finally {
    enCours.value = false
  }
}
</script>
