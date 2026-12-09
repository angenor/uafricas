<script setup lang="ts">
import { computed, reactive, watch } from 'vue'

interface Props {
  isOpen: boolean
  salleId: string
}

const props = defineProps<Props>()

const emit = defineEmits<{
  (e: 'close'): void
  (e: 'submit', data: { titre: string; description: string; code_acces: string }): void
  (e: 'existante', sallePriveeId?: string): void
}>()

const { t } = useI18n()
const CODE_PATTERN = /^[A-Za-z0-9!@#$%&*?-]{4,16}$/
/** Caractères spéciaux admis dans le code, passés en paramètre (réservés dans vue-i18n). */
const CARACTERES_SPECIAUX = '!@#$%&*?-'

const form = reactive({
  titre: '',
  description: '',
  code_acces: '',
  loading: false,
  submitted: false,
  error: false,
  errorMessage: '',
})

const isFormValid = computed(() => {
  const titreOk = form.titre.trim().length >= 5 && form.titre.trim().length <= 350
  const codeOk = CODE_PATTERN.test(form.code_acces)
  const descOk = form.description.length <= 1000
  return titreOk && codeOk && descOk
})

const resetForm = () => {
  form.titre = ''
  form.description = ''
  form.code_acces = ''
  form.loading = false
  form.submitted = false
  form.error = false
  form.errorMessage = ''
}

const handleSubmit = () => {
  form.error = false
  form.errorMessage = ''

  const titre = form.titre.trim()
  if (titre.length < 5 || titre.length > 350) {
    form.error = true
    form.errorMessage = t('afrolang.salle_privee_creer.erreur_titre')
    return
  }
  if (form.description.length > 1000) {
    form.error = true
    form.errorMessage = t('afrolang.salle_privee_creer.erreur_description')
    return
  }
  if (!CODE_PATTERN.test(form.code_acces)) {
    form.error = true
    form.errorMessage = t('afrolang.salle_privee_creer.erreur_code', { caracteres: CARACTERES_SPECIAUX })
    return
  }

  emit('submit', {
    titre,
    description: form.description.trim(),
    code_acces: form.code_acces,
  })
}

defineExpose({
  setLoading: (val: boolean) => {
    form.loading = val
  },
  setError: (msg: string) => {
    form.error = true
    form.errorMessage = msg
    form.loading = false
  },
  setSuccess: () => {
    form.submitted = true
    form.loading = false
    setTimeout(() => {
      resetForm()
      emit('close')
    }, 1200)
  },
  setExistante: (sallePriveeId?: string) => {
    form.loading = false
    form.error = true
    form.errorMessage = t('afrolang.salle_privee_creer.erreur_existante')
    emit('existante', sallePriveeId)
  },
})

watch(
  () => props.isOpen,
  (isOpen) => {
    if (!isOpen) resetForm()
  },
)
</script>

<template>
  <!-- `couche="session"` : cette modale s'ouvre aussi depuis la salle en plein
       écran (`AfrolangRoom`, z-10000), qu'elle doit recouvrir. -->
  <AfricansModale
    :model-value="isOpen"
    :titre="$t('afrolang.salle_privee_creer.titre')"
    :sous-titre="$t('afrolang.salle_privee_creer.sous_titre')"
    icone="fa-solid fa-lock"
    ton="chocolat"
    couche="session"
    @update:model-value="emit('close')"
  >
    <form id="form-salle-privee" class="flex flex-col gap-5" @submit.prevent="handleSubmit">
      <p
        v-if="form.submitted"
        class="flex items-center gap-3 rounded-lg border border-af-vert/20 bg-af-vert/5 px-4 py-3 text-[14px]/[1.4] font-bold text-af-vert"
      >
        <font-awesome-icon icon="fa-solid fa-circle-check" />
        {{ $t('afrolang.salle_privee_creer.succes') }}
      </p>

      <p
        v-if="form.error"
        class="flex items-start gap-3 rounded-lg border border-af-live/20 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
      >
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" class="mt-0.5 shrink-0" />
        {{ form.errorMessage }}
      </p>

      <AfricansChamp
        v-model="form.titre"
        :libelle="$t('afrolang.salle_privee_creer.titre_libelle')"
        :maxlength="350"
        :placeholder="$t('afrolang.salle_privee_creer.titre_placeholder')"
        :aide="$t('afrolang.salle_privee_creer.titre_aide')"
        obligatoire
      />

      <div>
        <AfricansChamp
          v-model="form.code_acces"
          :libelle="$t('afrolang.salle_privee_creer.code_libelle')"
          icone="fa-solid fa-lock"
          :maxlength="16"
          placeholder="wolof2026"
          autocomplete="off"
          obligatoire
        />
        <i18n-t scope="global" keypath="afrolang.salle_privee_creer.code_aide" tag="p" class="mt-2 text-[12px]/[1.4] text-af-atone">
          <template #caracteres>
            <code>{{ CARACTERES_SPECIAUX }}</code>
          </template>
        </i18n-t>
      </div>

      <div>
        <AfricansChamp
          v-model="form.description"
          :libelle="$t('commun.general.description')"
          type="textarea"
          :lignes="3"
          :maxlength="1000"
          :placeholder="$t('afrolang.salle_privee_creer.description_placeholder')"
          :aide="$t('commun.formulaire.facultatif')"
        />
        <p class="mt-1 text-right text-[12px] text-af-atone-2">{{ form.description.length }} / 1000</p>
      </div>
    </form>

    <template #actions>
      <button
        type="button"
        class="text-base font-bold text-af-corps transition hover:opacity-70"
        @click="emit('close')"
      >
        {{ $t('commun.actions.annuler') }}
      </button>
      <AfricansBouton
        type="submit"
        form="form-salle-privee"
        :desactive="!isFormValid || form.loading"
        :tourne="form.loading"
        :icone="form.loading ? 'fa-solid fa-spinner' : 'fa-solid fa-lock'"
      >
        {{ form.loading ? $t('afrolang.salle_privee_creer.creation') : $t('afrolang.salle_privee_creer.creer') }}
      </AfricansBouton>
    </template>
  </AfricansModale>
</template>
