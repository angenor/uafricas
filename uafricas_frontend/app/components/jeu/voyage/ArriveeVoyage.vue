<template>
  <!--
    L'arrivée dans un pays (feature 025, US2) : la photo du pays en plein écran
    (le drapeau d'abord, la photo dès qu'elle est chargée), le salut local et sa
    traduction, les trois habitants à rencontrer, les souvenirs à gagner en
    paquets fermés. L'ambiance sonore ne joue qu'ici, jamais pendant les
    rencontres, et seulement si le son du jeu est actif.

    Ni souvenir ni langue du salut ici : ils viennent avec le bilan (R1).
  -->
  <section
    class="fixed inset-0 z-30 flex flex-col overflow-hidden bg-[#14131C] text-white"
    role="dialog"
    aria-modal="true"
    :aria-label="`Arrivée : ${decor.nom}`"
  >
    <!-- Drapeau tant que la photo charge (FR-028), puis la photo. -->
    <img
      :src="decor.drapeau_url"
      alt=""
      class="absolute inset-0 size-full object-cover opacity-25"
      aria-hidden="true"
      @error="masquer"
    >
    <img
      v-if="decor.photo"
      :src="decor.photo.url"
      :alt="decor.photo.alternative"
      class="absolute inset-0 size-full object-cover transition-opacity duration-700 motion-reduce:transition-none"
      :class="photoChargee ? 'opacity-100' : 'opacity-0'"
      @load="photoChargee = true"
    >
    <div class="absolute inset-0 bg-black/50" aria-hidden="true" />

    <header class="relative z-10 flex items-center gap-2 px-3 py-3 sm:px-5">
      <button
        type="button"
        class="inline-flex items-center gap-2 rounded-full bg-black/40 px-3.5 py-2 text-[13px] font-bold hover:bg-black/55"
        @click="$emit('retour')"
      >
        <font-awesome-icon icon="fa-solid fa-map" /> Carte
      </button>
      <span v-if="decor.son && sonActif" class="ml-auto inline-flex items-center gap-1.5 rounded-full bg-black/40 px-3 py-1.5 text-[12px] font-semibold">
        <font-awesome-icon icon="fa-solid fa-volume-high" /> Ambiance
      </span>
      <JeuVoyageTamponPays
        v-if="pays.etat === 'reussi'"
        :class="decor.son && sonActif ? '' : 'ml-auto'"
        :nom="decor.nom"
        :date="pays.tampon_at"
        :etoiles="pays.etoiles"
        sur-sombre
      />
    </header>

    <div class="relative z-10 mt-auto flex flex-col gap-4 px-4 pb-6 sm:px-8 sm:pb-10">
      <div class="flex flex-col gap-1">
        <p class="text-[20px]/[1.2] font-bold text-af-or sm:text-[26px]/[1.2]">« {{ decor.salut.texte }} »</p>
        <p v-if="decor.salut.traduction" class="text-[14px] text-white/80">{{ decor.salut.traduction }}</p>
        <h2 class="mt-1 text-[38px]/[1] font-bold sm:text-[52px]/[1]">{{ decor.nom }}</h2>
      </div>

      <div class="flex flex-wrap items-end gap-4">
        <ul class="flex gap-2" aria-label="Les habitants à rencontrer">
          <li v-for="h in decor.habitants" :key="h.rang" class="flex flex-col items-center gap-1">
            <img :src="h.illustration_url" :alt="h.alternative" class="size-16 rounded-full bg-white/90 object-contain p-1 ring-2 ring-white/60 sm:size-20">
          </li>
        </ul>
        <p v-if="decor.souvenirs_a_gagner" class="flex items-center gap-1.5 rounded-full bg-black/40 px-3 py-1.5 text-[13px] font-bold">
          <template v-if="restants > 0">
            <font-awesome-icon icon="fa-solid fa-gift" class="text-af-or" aria-hidden="true" />
            {{ restants }} souvenir{{ restants > 1 ? 's' : '' }} à gagner
          </template>
          <template v-else>
            <font-awesome-icon icon="fa-solid fa-check" class="text-af-or" /> Tous les souvenirs sont dans votre sac
          </template>
        </p>
      </div>

      <div class="flex flex-wrap items-center gap-3">
        <JeuBoutonJeu
          :icone="pays.etat === 'reussi' ? 'fa-solid fa-rotate-right' : 'fa-solid fa-person-walking'"
          :desactive="lancement"
          @click="partir"
        >
          {{ lancement ? 'Départ…' : pays.etat === 'reussi' ? 'Revoir les habitants' : 'Partir à la rencontre' }}
        </JeuBoutonJeu>
        <p v-if="erreur" class="text-[13px] font-semibold text-af-or" role="alert">{{ erreur }}</p>
      </div>

      <p class="text-[11px] text-white/60">
        <template v-if="decor.photo">
          Photo : {{ decor.photo.credit }}<template v-if="decor.photo.source_url"> · <a :href="decor.photo.source_url" target="_blank" rel="noopener" class="underline hover:text-white">source</a></template>
        </template>
        <template v-if="decor.son"><template v-if="decor.photo"> — </template>Son : {{ decor.son.credit }}</template>
      </p>
    </div>
  </section>
</template>

<script setup lang="ts">
import type { DecorArriveeAPI, PaysPlateauAPI } from '~/composables/useTourAfrique'

const props = defineProps<{
  decor: DecorArriveeAPI
  pays: PaysPlateauAPI
  lancement?: boolean
  erreur?: string
}>()

const emit = defineEmits<{ partir: [], retour: [] }>()

const { sonActif } = useSonsJeu()
const photoChargee = ref(false)
/** Un souvenir par étoile déjà gagnée : il ne reste que les suivants (R2). */
const restants = computed(() => Math.max(0, props.decor.souvenirs_a_gagner - (props.pays.etoiles ?? 0)))
const masquer = (e: Event) => { (e.target as HTMLImageElement).style.visibility = 'hidden' }

// ── Ambiance : jouée ici seulement, coupée avant les rencontres ──────────────
let ambiance: HTMLAudioElement | null = null
const arreterAmbiance = () => {
  ambiance?.pause()
  ambiance = null
}
const lancerAmbiance = () => {
  if (!props.decor.son || !sonActif.value || ambiance) return
  ambiance = new Audio(props.decor.son.url)
  ambiance.loop = true
  ambiance.volume = 0.35
  // Le joueur vient de toucher la carte : la lecture est autorisée. Un refus
  // du navigateur laisse simplement l'arrivée silencieuse.
  ambiance.play().catch(() => { ambiance = null })
}
watch(sonActif, actif => (actif ? lancerAmbiance() : arreterAmbiance()))
onMounted(lancerAmbiance)
onBeforeUnmount(arreterAmbiance)

const partir = () => {
  arreterAmbiance()
  emit('partir')
}
</script>
