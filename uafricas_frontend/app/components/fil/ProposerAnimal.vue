<template>
  <!-- « Proposer un animal » (note, partie 7) : la proposition va à l'équipe,
       cinq par jour au plus (le serveur compte). -->
  <AfricansModale :model-value="modelValue" :titre="t('accueil.animaux.proposer.titre')" ton="chocolat" @update:model-value="fermer">
    <form :id="idFormulaire" class="flex flex-col gap-4" @submit.prevent="envoyer">
      <p class="text-[15px]/[1.5] text-af-corps">{{ t('accueil.animaux.proposer.intro', { nb: ANIMAUX.length }) }}</p>
      <AfricansChamp
        v-model="sentiment"
        :libelle="t('accueil.animaux.proposer.sentiment')"
        :placeholder="t('accueil.animaux.proposer.sentiment_exemple')"
        :maxlength="40"
        obligatoire
      />
      <AfricansChamp
        v-model="animal"
        :libelle="t('accueil.animaux.proposer.animal')"
        :placeholder="t('accueil.animaux.proposer.animal_exemple')"
        :maxlength="40"
      />
      <p v-if="message" class="text-[14px]" :class="reussi ? 'text-af-vert' : 'text-af-faux'" role="status">{{ message }}</p>
    </form>
    <template #actions>
      <button type="button" class="text-[15px] font-semibold text-af-chocolat hover:underline" @click="fermer(false)">
        {{ reussi ? t('commun.actions.fermer') : t('commun.actions.annuler') }}
      </button>
      <AfricansBouton v-if="!reussi" type="submit" :form="idFormulaire" :desactive="!sentiment.trim() || envoi" :tourne="envoi">
        {{ t('accueil.animaux.proposer.envoyer') }}
      </AfricansBouton>
    </template>
  </AfricansModale>
</template>

<script setup lang="ts">
import { ANIMAUX } from '~/utils/reactionsFil'

const props = defineProps<{ modelValue: boolean }>()
const emit = defineEmits<{ 'update:modelValue': [boolean] }>()

const { t } = useI18n()
const { proposer } = useReactions()

const idFormulaire = useId()
const sentiment = ref('')
const animal = ref('')
const envoi = ref(false)
const message = ref('')
const reussi = ref(false)

watch(() => props.modelValue, (ouvert) => {
  if (!ouvert) return
  sentiment.value = ''
  animal.value = ''
  message.value = ''
  reussi.value = false
})

function fermer(v: boolean) {
  emit('update:modelValue', v)
}

async function envoyer() {
  if (!sentiment.value.trim() || envoi.value) return
  envoi.value = true
  message.value = ''
  try {
    await proposer(sentiment.value.trim(), animal.value.trim())
    reussi.value = true
    message.value = t('accueil.animaux.proposer.merci')
  }
  catch (e) {
    const statut = (e as { status?: number })?.status ?? (e as { statusCode?: number })?.statusCode
    message.value = statut === 429 ? t('accueil.animaux.proposer.limite') : t('accueil.animaux.erreur')
  }
  finally {
    envoi.value = false
  }
}
</script>
