<template>
  <div class="flex flex-col gap-4">
    <!-- La carte tient dans la hauteur de l'écran : sans borne, son bas
         passait sous la barre « Valider » de l'écran de partie. La viewBox
         garde les proportions et la centre. -->
    <div class="rounded-lg border border-af-bordure bg-af-fond/40 p-2 [&_svg.africa-map]:max-h-[max(320px,calc(100svh-21rem))]!">
      <CommonCarteAfriqueValeurs
        :comptes="{}"
        :selected-iso="solution ? null : choisi"
        :couleur="couleur"
        :libelle-bulle="bulle"
        :cliquable-a-zero="!verrouillee"
        @select="designer"
      />
    </div>

    <!-- La liste dit la même chose que la carte, sans pointeur : clavier,
         lecteur d'écran, et micro-États trop petits pour être visés au doigt. -->
    <label class="flex flex-col gap-1.5 text-[14px]/[1.4] font-bold text-af-encre">
      {{ t('jeu.reponse_carte.ou_liste') }}
      <select
        v-model="choisi"
        :disabled="verrouillee"
        class="w-full rounded-lg border border-af-bordure bg-af-surface px-3 py-2.5 text-[15px] font-normal text-af-encre focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat disabled:text-af-atone"
      >
        <option :value="null" disabled>{{ t('jeu.reponse_carte.selectionnez') }}</option>
        <option v-for="p in paysTries" :key="p.iso" :value="p.iso">{{ p.nom }}</option>
      </select>
    </label>

    <p v-if="solution?.bon_pays" class="text-[15px]/[1.5] text-af-encre">
      {{ t('jeu.correction.pays_attendu') }} <strong class="text-af-vert">{{ solution.bon_pays.nom }}</strong>
      <template v-if="jouee?.pays && jouee.pays !== solution.bon_pays.iso">
        · {{ t('jeu.reponse_carte.vous_avez_designe') }} <strong class="text-af-live">{{ nomPays(jouee.pays) }}</strong>
      </template>
    </p>

    <div v-if="!solution" class="flex items-center justify-between gap-3">
      <p class="text-[14px]/[1.4] text-af-corps">
        <template v-if="choisi">{{ t('jeu.reponse_carte.votre_choix') }} <strong class="text-af-encre">{{ nomPays(choisi) }}</strong></template>
        <template v-else>{{ t('jeu.reponse_carte.touchez') }}</template>
      </p>
      <AfricansBouton v-if="!sansBouton" icone="fa-solid fa-check" :desactive="verrouillee || !choisi" @click="valider">
        {{ t('commun.actions.valider') }}
      </AfricansBouton>
    </div>
  </div>
</template>

<script setup lang="ts">
import { PAYS_AFRICAINS_ISO2 } from '~/constants/afripulsePaysAutorises'
import { NOMS_PAYS_FR, nomTerritoireLocalise } from '~/utils/carteAfrique'
import type { ReponseJoueur, SolutionAPI } from '~/composables/useJeu'

/**
 * Épreuve « carte » (feature 014) : désigner un pays d'Afrique, sur la carte ou
 * dans la liste. Le choix n'est envoyé qu'à la validation : un clic hasardeux
 * sur la carte ne coûte pas l'épreuve.
 */
const props = defineProps<{
  verrouillee?: boolean
  /** La page porte le bouton de validation (barre d'action fixe) : le composant n'affiche pas le sien. */
  sansBouton?: boolean
  /** Présente après la correction : colore le bon pays et le pays joué. */
  solution?: SolutionAPI | null
  jouee?: ReponseJoueur | null
}>()

const emit = defineEmits<{ repondre: [reponse: ReponseJoueur] }>()
const { t } = useI18n()
const { localeIntl } = useFormatLocale()

const choisi = ref<string | null>(null)

const nomPays = (iso: string) => nomTerritoireLocalise(iso, localeIntl.value, NOMS_PAYS_FR[iso] ?? iso.toUpperCase())

const paysTries = computed(() =>
  PAYS_AFRICAINS_ISO2
    .map(iso => ({ iso, nom: nomPays(iso) }))
    .sort((a, b) => a.nom.localeCompare(b.nom, localeIntl.value)),
)

const designer = (iso: string) => {
  if (!props.verrouillee) choisi.value = iso
}

const valider = () => {
  if (choisi.value && !props.verrouillee) emit('repondre', { pays: choisi.value })
}

defineExpose({ valider, pret: computed(() => choisi.value != null) })

// Couleurs de la correction : vert pour le pays attendu, rouge pour un pays
// joué à tort. Avant la correction, la sélection est colorée par la carte.
const couleur = (_valeur: number, iso: string) => {
  const bon = props.solution?.bon_pays?.iso
  if (bon) {
    if (iso === bon) return '#228B22'
    if (iso === props.jouee?.pays) return '#dc2626'
  }
  return '#e5e7eb'
}

const bulle = (_valeur: number, iso: string) => {
  if (props.solution?.bon_pays?.iso === iso) return t('jeu.reponse_carte.bulle_attendu')
  return props.verrouillee ? t('jeu.reponse_carte.bulle_close') : t('jeu.reponse_carte.bulle_toucher')
}
</script>
