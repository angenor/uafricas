<script setup lang="ts">
/** « Me prévenir » : une alerte sur une recherche ou un pays, retirée du même bouton. */
import type { GenreAlerte } from '~/composables/useQuestionsLibrafrica'

const props = defineProps<{ genre: GenreAlerte, valeur: string }>()
const { t } = useI18n()
const userStore = useUserStore()
const { redirigerVersConnexion, initAuth } = useAuth()
const { chargerAlertes, trouverAlerte, alerter, nePlusAlerter } = useQuestionsLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const erreur = ref('')
const enCours = ref(false)
const alerte = computed(() => trouverAlerte(props.genre, props.valeur))
onMounted(async () => { await initAuth(); await chargerAlertes() })

async function basculer() {
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  erreur.value = ''
  enCours.value = true
  try { await (alerte.value ? nePlusAlerter(alerte.value.id) : alerter(props.genre, props.valeur)) }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
</script>

<template>
  <div>
    <button type="button" class="inline-flex min-h-[46px] items-center gap-2 rounded border px-[18px] text-start font-semibold disabled:opacity-60" :class="alerte ? 'border-af-vert bg-af-surface text-af-vert' : 'border-af-chocolat bg-af-surface text-af-chocolat-fonce hover:bg-af-sable'" :aria-pressed="!!alerte" :disabled="enCours" @click="basculer">
      <LibrafricaIcone :nom="alerte ? 'coche' : 'cloche'" class="size-[22px]" />{{ t(`librafrica.alerte.${genre}.${alerte ? 'oui' : 'non'}`) }}
    </button>
    <p v-if="erreur" role="alert" class="mt-2 font-semibold text-af-faux">{{ erreur }}</p>
  </div>
</template>
