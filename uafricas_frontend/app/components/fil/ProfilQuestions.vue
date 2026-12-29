<template>
  <!-- D'où répondez-vous ? Choisi par le membre, jamais deviné, montré à
       personne. Deux réponses possibles, ou aucune. -->
  <div>
    <p v-if="enregistre" class="text-[16px]/[1.5] text-af-encre" role="status">{{ t('accueil.questions.profil.merci') }}</p>
    <form v-else @submit.prevent="enregistrer(choisis)">
      <p :id="idAide" class="text-[15px]/[1.5] text-af-corps">{{ t('accueil.questions.profil.aide') }}</p>
      <ul class="mt-3 flex flex-col gap-2" :aria-describedby="idAide">
        <li v-for="p in PROFILS_QUESTION" :key="p">
          <label class="flex min-h-12 cursor-pointer items-center gap-3 rounded border-2 bg-af-surface px-3 py-2 text-[15px] font-semibold text-af-encre transition-colors duration-150" :class="choisis.includes(p) ? 'border-af-chocolat' : 'border-af-bordure hover:border-af-chocolat'">
            <input v-model="choisis" type="checkbox" :value="p" class="size-5 accent-af-chocolat">
            {{ t(`accueil.questions.profil.${p}`) }}
          </label>
        </li>
      </ul>
      <p v-if="erreur" class="mt-2 text-[14px] text-af-faux" role="alert">{{ t('accueil.questions.erreur') }}</p>
      <div class="mt-4 flex flex-wrap items-center gap-x-5 gap-y-2">
        <button type="submit" class="min-h-11 rounded bg-af-chocolat px-4 text-[15px] font-semibold text-af-surface transition-colors duration-200 hover:bg-af-chocolat-fonce disabled:opacity-50" :disabled="envoi || !choisis.length">
          {{ t('accueil.questions.profil.enregistrer') }}
        </button>
        <button type="button" class="min-h-11 text-[15px] font-semibold text-af-chocolat hover:underline" :disabled="envoi" @click="enregistrer([])">
          {{ t('accueil.questions.profil.rien_dire') }}
        </button>
      </div>
    </form>
  </div>
</template>

<script setup lang="ts">
import { PROFILS_QUESTION, type ProfilQuestion } from '~/utils/questionsFil'

const props = defineProps<{ /** Reprendre le choix déjà fait (« Mon profil »). */ relire?: boolean }>()
const { t } = useI18n()
const { lireProfils, choisirProfils } = useQuestionsFil()
const idAide = useId()

const choisis = ref<ProfilQuestion[]>([])
const envoi = ref(false)
const erreur = ref(false)
const enregistre = ref(false)

onMounted(async () => {
  if (!props.relire) return
  try { choisis.value = (await lireProfils()).profils ?? [] }
  catch { erreur.value = true }
})

async function enregistrer(profils: ProfilQuestion[]) {
  envoi.value = true
  erreur.value = false
  try {
    await choisirProfils(profils)
    enregistre.value = true
  }
  catch { erreur.value = true }
  finally { envoi.value = false }
}
</script>
