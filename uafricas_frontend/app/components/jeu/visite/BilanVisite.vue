<template>
  <!--
    Fin de visite : le même écran de fin ludique que le Tour d'Afrique
    (griot, étoiles une à une, score qui défile), complété du tampon du site
    et des crédits de TOUS les arrêts, exigés par les licences CC BY / BY-SA.
  -->
  <JeuLudiqueEcranFin
    :titre="bilan.etoiles > 0 ? `Visite terminée : ${bilan.titre}` : `Visite à refaire : ${bilan.titre}`"
    :score="bilan.gain.total"
    :etoiles="bilan.etoiles"
    :phrase="phrase"
    :celebrer="celebrer"
  >
    <p class="text-[14px]/[1.5] text-af-corps">
      {{ bilan.bonnes }} réussite{{ bilan.bonnes > 1 ? 's' : '' }} sur {{ bilan.comptees }}
      (détails à trouver et questions).
      Meilleure note gardée :
      <strong class="text-af-encre">{{ bilan.meilleures_etoiles }} étoile{{ bilan.meilleures_etoiles > 1 ? 's' : '' }}</strong>.
    </p>
    <p v-if="bilan.gain.total > 0" class="text-[14px]/[1.5] font-semibold text-af-vert">
      <template v-if="bilan.gain.prime_completion > 0">Prime de première visite : +{{ bilan.gain.prime_completion }}.</template>
      <template v-if="bilan.gain.prime_etoiles > 0"> Étoiles nouvelles : +{{ bilan.gain.prime_etoiles }}.</template>
    </p>
    <p v-else class="text-[14px]/[1.5] text-af-atone">
      Pas de prime cette fois : seules la première visite et les étoiles nouvelles rapportent.
    </p>

    <!-- Le tampon du carnet de voyage. -->
    <div
      v-if="bilan.premiere_completion"
      class="flex items-center gap-3 rounded-2xl border-2 border-dashed border-af-chocolat/50 bg-af-chocolat/[0.06] px-4 py-3 text-left"
    >
      <span class="grid size-12 shrink-0 -rotate-12 place-items-center rounded-full border-[3px] border-af-chocolat text-[18px] text-af-chocolat">
        <font-awesome-icon icon="fa-solid fa-compass" />
      </span>
      <p class="text-[14px]/[1.4] text-af-encre">
        <strong>Nouveau tampon dans votre carnet</strong><br>
        {{ bilan.site.nom }}
      </p>
    </div>

    <div class="flex flex-wrap justify-center gap-3">
      <AfricansBouton :vers="`/opportunite-afrique/${bilan.site.fiche_pays_id}/sites/${bilan.site.id}`" variante="secondaire" icone="fa-solid fa-suitcase">
        Préparer un vrai voyage
      </AfricansBouton>
      <AfricansBouton vers="/activites/visites" icone="fa-solid fa-compass">
        Autres visites
      </AfricansBouton>
    </div>

    <details class="w-full max-w-lg text-left">
      <summary class="cursor-pointer text-[13px] font-bold text-af-atone">Crédits des images</summary>
      <ul class="mt-2 flex flex-col gap-1 text-[12px]/[1.4] text-af-atone" role="list">
        <li v-for="c in bilan.credits" :key="c.arret">
          {{ c.arret }} : {{ c.auteur ?? 'auteur inconnu' }}<template v-if="c.licence_libelle"> · {{ c.licence_libelle }}</template>
          <template v-if="c.source_url">
            · <a :href="c.source_url" target="_blank" rel="noopener noreferrer" class="underline underline-offset-2 hover:text-af-chocolat">source</a>
          </template>
        </li>
      </ul>
    </details>
  </JeuLudiqueEcranFin>
</template>

<script setup lang="ts">
import type { BilanVisiteAPI } from '~/composables/useVisites'

const props = defineProps<{ bilan: BilanVisiteAPI, celebrer?: boolean }>()

const phrase = computed(() => {
  if (props.bilan.etoiles === 3) return 'Rien ne t\'a échappé : un vrai guide !'
  if (props.bilan.etoiles >= 1) return 'Belle visite ! Reviens chercher les détails qui te manquent.'
  return 'Le lieu garde encore des secrets. On y retourne ?'
})
</script>
