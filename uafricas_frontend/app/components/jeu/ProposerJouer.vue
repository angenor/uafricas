<template>
  <!-- « Tu veux jouer ? » (demande d'Issa du 2026-12-03) : proposé une fois,
       juste après la connexion, avec les icônes des jeux. Jamais sur une page
       d'activités (on y est déjà), et plus du tout si le membre l'a demandé. -->
  <AfricansModale
    v-model="ouvert"
    titre="Tu veux jouer ?"
    sous-titre="Quelques minutes pour apprendre l’Afrique en jouant"
    icone="fa-solid fa-gamepad"
  >
    <div class="flex flex-col gap-5">
      <ul class="grid grid-cols-2 gap-3 sm:grid-cols-4">
        <li v-for="j in jeux" :key="j.vers">
          <NuxtLink
            :to="j.vers"
            class="flex h-full flex-col items-center gap-2 rounded border border-af-bordure bg-af-surface p-3 text-center transition-colors duration-150 ease-out hover:border-af-chocolat"
            @click="fermer"
          >
            <span class="grid size-11 place-items-center rounded-full bg-af-fond text-af-chocolat">
              <font-awesome-icon :icon="j.icone" class="size-5" />
            </span>
            <span class="text-[13px]/[1.25] font-semibold text-af-encre">{{ j.titre }}</span>
          </NuxtLink>
        </li>
      </ul>
      <div class="flex flex-wrap items-center justify-between gap-3">
        <label class="flex items-center gap-2 text-[13px]/[1.4] text-af-atone">
          <input v-model="plusJamais" type="checkbox" class="accent-af-chocolat">
          Ne plus me le proposer
        </label>
        <div class="flex gap-3">
          <AfricansBouton variante="secondaire" @click="fermer">Pas maintenant</AfricansBouton>
          <AfricansBouton icone="fa-solid fa-play" vers="/activites" @click="fermer">Tous les jeux</AfricansBouton>
        </div>
      </div>
    </div>
  </AfricansModale>
</template>

<script setup lang="ts">
import { CATALOGUE_JEUX } from '~/utils/catalogueJeux'
import { CLE_PROPOSER_JEU, CLE_PROPOSER_JEU_JAMAIS } from '~/utils/proposerJeu'

const route = useRoute()
const ouvert = ref(false)
const plusJamais = ref(false)
const jeux = CATALOGUE_JEUX.filter(j => j.propose)

const verifier = () => {
  if (sessionStorage.getItem(CLE_PROPOSER_JEU) !== '1') return
  // Attendre d'avoir quitté l'écran de connexion (le drapeau survit à la redirection).
  if (route.path === '/login' || route.path.startsWith('/admin')) return
  sessionStorage.removeItem(CLE_PROPOSER_JEU)
  if (localStorage.getItem(CLE_PROPOSER_JEU_JAMAIS) === '1' || route.path.startsWith('/activites')) return
  ouvert.value = true
}

const fermer = () => {
  if (plusJamais.value) localStorage.setItem(CLE_PROPOSER_JEU_JAMAIS, '1')
  ouvert.value = false
}
watch(ouvert, (v) => { if (!v && plusJamais.value) localStorage.setItem(CLE_PROPOSER_JEU_JAMAIS, '1') })

onMounted(verifier)
watch(() => route.path, verifier)
</script>
