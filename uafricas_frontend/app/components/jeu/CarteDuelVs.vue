<template>
  <!--
    Le duel le plus urgent, face à face : vous contre l'ami, et à qui de jouer.
    Sans duel en cours, la place de l'ami est un « ? » qui invite à défier.
    Les bonnes réponses de l'adversaire ne sont servies qu'une fois le duel
    terminé : on n'affiche donc que les siennes.
  -->
  <article class="relative isolate grid grid-cols-[1fr_auto_1fr] items-center gap-3 overflow-hidden rounded-[20px] bg-[#14131C] p-5 text-white sm:gap-5">
    <div class="absolute inset-0 -z-10 bg-linear-to-r from-af-orange/35 via-transparent to-[#2fbf4a]/30" aria-hidden="true" />

    <div class="flex min-w-0 flex-col items-center gap-2 text-center">
      <span class="rounded-full ring-4 ring-white shadow-[0_5px_0_rgb(0_0_0/0.35)]">
        <AfricansAvatar :nom="moi.nom" :src="moi.photo" :taille="68" />
      </span>
      <span class="text-[15px] font-extrabold">Vous</span>
      <span class="text-[12px] opacity-75">{{ sousTitreMoi }}</span>
    </div>

    <div class="flex flex-col items-center gap-1">
      <span class="text-[34px]/[1] font-extrabold text-af-or [text-shadow:0_3px_0_rgb(0_0_0/0.4)]">VS</span>
      <span class="text-center text-[10.5px] font-bold tracking-[0.08em] uppercase opacity-80">{{ statut }}</span>
    </div>

    <div class="flex min-w-0 flex-col items-center gap-2 text-center">
      <span v-if="duel?.adversaire" class="rounded-full ring-4 ring-white shadow-[0_5px_0_rgb(0_0_0/0.35)]">
        <AfricansAvatar :nom="nomAdversaire" :src="urlMedia(duel.adversaire.photoUrl) ?? undefined" :taille="68" />
      </span>
      <span v-else class="grid size-[68px] place-items-center rounded-full border-4 border-dashed border-white/70 bg-white/10 text-[28px] font-extrabold" aria-hidden="true">?</span>
      <span class="max-w-full truncate text-[15px] font-extrabold">{{ duel ? nomAdversaire : 'Un ami' }}</span>
      <span class="text-[12px] opacity-75">{{ duel ? duel.module_libelle : '48 h pour répondre' }}</span>
    </div>

    <div class="col-span-3 flex flex-wrap items-center justify-center gap-2.5 border-t border-white/10 pt-4">
      <button
        v-if="duel && action"
        type="button"
        class="inline-flex items-center gap-2 rounded-full bg-af-orange px-5 py-2.5 text-[14px] font-extrabold text-af-encre shadow-[0_4px_0_#b4561f] transition active:translate-y-0.5 active:shadow-[0_1px_0_#b4561f] disabled:opacity-60"
        :disabled="occupe"
        @click="$emit('ouvrir', duel)"
      >
        <font-awesome-icon :icon="action.icone" /> {{ action.libelle }}
      </button>
      <button
        v-else
        type="button"
        class="inline-flex items-center gap-2 rounded-full bg-[#2fbf4a] px-5 py-2.5 text-[14px] font-extrabold text-[#062b0f] shadow-[0_4px_0_#157a28] transition active:translate-y-0.5 active:shadow-[0_1px_0_#157a28]"
        @click="$emit('defier')"
      >
        <font-awesome-icon icon="fa-solid fa-hand-fist" /> Défier un ami
      </button>
      <NuxtLink
        v-if="total > 0"
        to="/activites/duels"
        class="inline-flex items-center gap-2 rounded-full bg-white px-5 py-2.5 text-[14px] font-extrabold text-af-encre shadow-[0_4px_0_rgb(0_0_0/0.25)] transition active:translate-y-0.5 active:shadow-[0_1px_0_rgb(0_0_0/0.25)]"
      >
        Tous mes duels ({{ total }})
      </NuxtLink>
      <button
        v-if="duel"
        type="button"
        class="px-2 text-[13px] font-semibold text-white/80 underline-offset-4 hover:underline"
        @click="$emit('defier')"
      >
        Défier quelqu'un d'autre
      </button>
    </div>
  </article>
</template>

<script setup lang="ts">
import { dureeRestante } from '~/composables/useJeu'
import type { DuelAPI } from '~/composables/useDuels'

const props = defineProps<{
  /** Le duel à mettre en avant, ou `null` s'il n'y en a aucun en cours. */
  duel: DuelAPI | null
  /** `a_repondre`, `a_jouer` ou `en_attente` : d'où vient le duel. */
  groupe?: 'a_repondre' | 'a_jouer' | 'en_attente' | null
  moi: { nom: string, photo?: string | null }
  /** Duels qui attendent quelque chose, toutes étapes confondues. */
  total: number
  /** Victoires récentes, pour le sous-titre sans duel. */
  victoires?: number
  occupe?: boolean
}>()

defineEmits<{ ouvrir: [DuelAPI], defier: [] }>()

const nomAdversaire = computed(() =>
  props.duel?.adversaire ? props.duel.adversaire.prenom : 'Un membre',
)

const statut = computed(() => {
  if (!props.duel) return 'qui ose ?'
  if (props.groupe === 'a_repondre') return 'on vous défie'
  if (props.groupe === 'a_jouer') return 'à votre tour'
  return 'à son tour'
})

const sousTitreMoi = computed(() => {
  const d = props.duel
  if (d?.ma_partie && d.ma_partie.etat !== 'en_cours') return `${d.ma_partie.bonnes} / ${d.nombre_epreuves} bonnes`
  if (d) return `plus que ${dureeRestante(d.echeance_at)}`
  return props.victoires ? `${props.victoires} victoire${props.victoires > 1 ? 's' : ''}` : 'prêt à jouer'
})

const action = computed(() => {
  if (props.groupe === 'a_repondre') return { icone: 'fa-solid fa-check', libelle: 'Relever le duel' }
  if (props.groupe === 'a_jouer') return { icone: 'fa-solid fa-play', libelle: props.duel?.ma_partie ? 'Reprendre ma manche' : 'Jouer ma manche' }
  return null
})
</script>
