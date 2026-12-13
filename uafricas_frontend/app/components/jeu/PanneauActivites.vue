<template>
  <!-- Point d'entrée des activités dans le rail d'une page d'application : le
       quiz du module s'il est ouvert au jeu (un module fermé par
       l'administration ne laisse aucune porte morte), puis les autres jeux qui
       ont leur place ici (`utils/catalogueJeux`). -->
  <AfricansPanneau v-if="moduleJeu || jeux.length" :titre="t('jeu.panneau_activites.titre')" icone="fa-solid fa-gamepad">
    <!-- Concours rattachés à ce module (feature 014) -->
    <JeuConcoursEnCours v-if="moduleJeu" :rattachement="module" compact class="mb-4" />
    <template v-if="moduleJeu">
      <p class="text-[14px]/[1.5] text-af-corps">
        <template v-if="moduleJeu.disponible">
          {{ t('jeu.panneau_activites.testez', moduleJeu.epreuves_jouables) }}
        </template>
        <template v-else>
          {{ t('jeu.panneau_activites.bientot') }}
        </template>
      </p>
      <AfricansBouton
        class="mt-4"
        pleine-largeur
        icone="fa-solid fa-play"
        :vers="`/activites/${module}`"
        :desactive="!moduleJeu.disponible"
      >
        {{ t('jeu.panneau_activites.jouer') }}
      </AfricansBouton>
    </template>

    <ul v-if="jeux.length" class="flex flex-col divide-y divide-af-bordure" :class="moduleJeu ? 'mt-4 border-t border-af-bordure' : ''">
      <li v-for="j in jeux" :key="j.vers">
        <NuxtLink :to="j.vers" class="group flex items-center gap-3 py-3">
          <span class="grid size-9 shrink-0 place-items-center rounded-full bg-af-fond text-af-chocolat">
            <font-awesome-icon :icon="j.icone" class="size-4" />
          </span>
          <span class="min-w-0">
            <span class="block text-[14px]/[1.3] font-semibold text-af-encre group-hover:underline">{{ j.titre }}</span>
            <span class="block text-[13px]/[1.35] text-af-atone">{{ j.phrase }}</span>
          </span>
        </NuxtLink>
      </li>
    </ul>
  </AfricansPanneau>
</template>

<script setup lang="ts">
import type { ModuleJeuAPI } from '~/composables/useJeu'
import { jeuxDeLApplication } from '~/utils/catalogueJeux'

const props = defineProps<{
  /**
   * Code du module de jeu (`afrolang`, `codimoi`, `afripulse`, `factcheck`) ou
   * de l'application sans quiz (`afroculture`) : il choisit aussi les jeux listés.
   */
  module: string
}>()

const { t } = useI18n()
const { listerModules } = useJeu()
const moduleJeu = ref<ModuleJeuAPI | null>(null)
const jeux = jeuxDeLApplication(props.module)

// Chargé côté client, hors du rendu serveur : le panneau est un accessoire du
// rail, il ne doit ni retarder ni faire échouer la page qui l'accueille.
onMounted(async () => {
  try {
    moduleJeu.value = (await listerModules()).find(m => m.code === props.module) ?? null
  }
  catch {
    moduleJeu.value = null
  }
})
</script>
