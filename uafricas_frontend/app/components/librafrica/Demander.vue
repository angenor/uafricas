<script setup lang="ts">
/** « Demander à l'auteur » : seulement ce que l'auteur n'a pas déjà permis. */
import type { FicheLibrafrica } from '~/composables/useLibrafrica'
import type { PersonnelLibrafrica } from '~/composables/useAccesLibrafrica'

const props = defineProps<{ fiche: FicheLibrafrica, personnel?: PersonnelLibrafrica | null }>()
const emit = defineEmits<{ fait: [] }>()
const { t } = useI18n()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { demander } = useAccesLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const objet = ref<typeof USAGES_DEMANDABLES[number]>('trad')
const ouvert = ref(false)
const raison = ref('')
const erreur = ref('')
const ICONES = { trad: 'langue', cours: 'prof', impr: 'imprimer' } as const
const demandables = computed(() => USAGES_DEMANDABLES.filter(u => !props.fiche.usages.includes(u)))
const suite = (u: typeof USAGES_DEMANDABLES[number]) => props.personnel?.demandes[u]

function choisir(u: typeof USAGES_DEMANDABLES[number]) {
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  objet.value = u
  raison.value = erreur.value = ''
  ouvert.value = true
}
async function envoyer() {
  erreur.value = ''
  try { await demander(props.fiche.id, objet.value, raison.value); ouvert.value = false; emit('fait') }
  catch (e) { erreur.value = messageErreur(e) }
}
</script>

<template>
  <div v-if="demandables.length" class="mt-4 border-t border-af-bordure pt-[18px]">
    <h3 class="mb-3 font-(family-name:--font-af-titre) text-[20px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.acces.demander_auteur') }}</h3>
    <div class="grid grid-cols-[repeat(auto-fit,minmax(90px,1fr))] gap-2">
      <button v-for="u in demandables" :key="u" type="button" class="grid justify-items-center gap-1.5 rounded-lg bg-af-fond px-1 pt-3 pb-2.5 font-semibold hover:bg-af-sable disabled:hover:bg-af-fond" :disabled="!!suite(u)" @click="choisir(u)">
        <i class="grid size-[42px] place-items-center rounded-full bg-af-or text-af-chocolat-fonce" aria-hidden="true"><LibrafricaIcone :nom="ICONES[u]" /></i>{{ t(`librafrica.acces.usage.${u}`) }}
        <small v-if="suite(u)" class="text-[14px] font-normal" :class="suite(u) === 'oui' ? 'text-af-vert' : 'text-af-atone'">{{ t(`librafrica.acces.suite.${suite(u)}`) }}</small>
      </button>
    </div>
    <AfricansModale v-model="ouvert" :titre="t(`librafrica.depot.usage.${objet}`)" ton="chocolat">
      <form @submit.prevent="envoyer">
        <label :class="INTITULE_LIBRAFRICA">{{ fiche.auteurs ? t('librafrica.acces.votre_demande', { nom: fiche.auteurs }) : t('librafrica.acces.demander_auteur') }}<textarea v-model="raison" rows="4" maxlength="500" required :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.acces.pour_quoi')" /></label>
        <p v-if="erreur" role="alert" class="mt-3 font-semibold text-af-faux">{{ erreur }}</p>
        <button class="mt-4" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('commun.actions.envoyer') }}</button>
      </form>
    </AfricansModale>
  </div>
</template>
