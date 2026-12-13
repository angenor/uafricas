<template>
  <div class="flex flex-col gap-6">
    <section v-for="groupe in groupes" :key="groupe.cle" v-show="groupe.duels.length > 0 || groupe.toujours">
      <h3 class="mb-3 flex items-center gap-2 text-[17px]/[1.4] font-bold text-af-encre">
        <font-awesome-icon :icon="groupe.icone" :class="groupe.couleur" />
        {{ groupe.titre }}
        <span class="rounded-full bg-af-bordure/60 px-2 py-0.5 text-[12px] font-bold text-af-atone">{{ groupe.duels.length }}</span>
      </h3>
      <p v-if="groupe.duels.length === 0" class="text-[14px]/[1.5] text-af-atone">{{ groupe.vide }}</p>
      <ul v-else class="flex flex-col gap-2">
        <li
          v-for="duel in groupe.duels"
          :key="duel.id"
          class="flex flex-wrap items-center gap-3 rounded-lg border-2 bg-af-surface px-4 py-3"
          :class="groupe.cle === 'a_repondre' || groupe.cle === 'a_jouer' ? 'border-af-orange/60' : 'border-af-bordure'"
        >
          <AfricansAvatar
            :nom="nomAdversaire(duel)"
            :src="urlMedia(duel.adversaire?.photoUrl) ?? undefined"
            :taille="44"
          />
          <NuxtLink :to="`/activites/duels/${duel.id}`" class="min-w-0 flex-1">
            <span class="block truncate text-[15px]/[1.4] font-bold text-af-encre hover:text-af-chocolat">
              {{ nomAdversaire(duel) }}
            </span>
            <span class="block truncate text-[13px]/[1.4] text-af-atone">
              {{ duel.module_libelle }}
              <template v-if="!duel.compte"> · {{ t('jeu.liste_duels.amical') }}</template>
                <template v-if="duel.mode === 'direct'"> · {{ t('jeu.liste_duels.en_direct') }}</template>
              <template v-if="groupe.cle !== 'termines'"> · {{ echeance(duel) }}</template>
            </span>
          </NuxtLink>

          <!-- Actions selon l'étape -->
          <template v-if="groupe.cle === 'a_repondre'">
            <JeuBoutonJeu variante="contour" :desactive="occupe" @click="$emit('refuser', duel)">{{ t('jeu.duel.refuser') }}</JeuBoutonJeu>
            <JeuBoutonJeu icone="fa-solid fa-check" :desactive="occupe" @click="$emit('accepter', duel)">{{ t('jeu.duel.accepter') }}</JeuBoutonJeu>
          </template>
          <JeuBoutonJeu
            v-else-if="groupe.cle === 'a_jouer' && duel.mode === 'direct'"
            icone="fa-solid fa-bolt"
            :vers="`/activites/duels/${duel.id}`"
          >
            {{ t('jeu.liste_duels.rejoindre_salle') }}
          </JeuBoutonJeu>
          <JeuBoutonJeu
            v-else-if="groupe.cle === 'a_jouer'"
            icone="fa-solid fa-play"
            :desactive="occupe"
            @click="$emit('jouer', duel)"
          >
            {{ duel.ma_partie ? t('jeu.liste_duels.reprendre') : t('jeu.liste_duels.jouer') }}
          </JeuBoutonJeu>
          <template v-else-if="groupe.cle === 'termines'">
            <span v-if="duel.ma_partie && duel.sa_partie" class="text-[15px] font-bold tabular-nums text-af-encre" :aria-label="`${duel.ma_partie.bonnes} bonnes contre ${duel.sa_partie.bonnes}`">
              {{ duel.ma_partie.bonnes }} – {{ duel.sa_partie.bonnes }}
            </span>
            <span
              class="rounded-full px-3 py-1 text-[12.5px] font-bold"
              :class="duel.vainqueur_id === moiId ? 'bg-af-vert/12 text-af-vert' : duel.vainqueur_id ? 'bg-af-live/10 text-af-live' : 'bg-af-bordure/60 text-af-atone'"
            >
              {{ resultatDuel(duel, moiId) ? t(resultatDuel(duel, moiId)) : '' }}
              <template v-if="duel.mon_gain > 0"> · +{{ formaterNombre(duel.mon_gain) }}</template>
            </span>
          </template>
          <span v-else class="rounded-full bg-af-bordure/50 px-3 py-1 text-[12.5px] font-bold text-af-atone">
            {{ duel.etat === 'propose' ? t('jeu.liste_duels.attente_reponse') : t('jeu.liste_duels.attente_jeu') }}
          </span>
        </li>
      </ul>
    </section>
  </div>
</template>

<script setup lang="ts">
import { useDureeRestante } from '~/composables/useJeu'
import { resultatDuel, type DuelAPI, type MesDuelsAPI } from '~/composables/useDuels'

const props = defineProps<{
  duels: MesDuelsAPI
  moiId: string | null
  occupe?: boolean
}>()

defineEmits<{ accepter: [DuelAPI], refuser: [DuelAPI], jouer: [DuelAPI] }>()

const { t } = useI18n()
const { formaterNombre } = useFormatLocale()
const dureeRestante = useDureeRestante()

const groupes = computed(() => [
  { cle: 'a_repondre', titre: t('jeu.liste_duels.groupes.a_repondre'), icone: 'fa-solid fa-hand-fist', couleur: 'text-af-chocolat', duels: props.duels.a_repondre, vide: '', toujours: false },
  { cle: 'a_jouer', titre: t('jeu.liste_duels.groupes.a_jouer'), icone: 'fa-solid fa-play', couleur: 'text-af-chocolat', duels: props.duels.a_jouer, vide: '', toujours: false },
  { cle: 'en_attente', titre: t('jeu.liste_duels.groupes.en_attente'), icone: 'fa-solid fa-hourglass-half', couleur: 'text-af-atone', duels: props.duels.en_attente, vide: '', toujours: false },
  { cle: 'termines', titre: t('jeu.liste_duels.groupes.termines'), icone: 'fa-solid fa-flag-checkered', couleur: 'text-af-atone', duels: props.duels.termines, vide: t('jeu.liste_duels.aucun_termine'), toujours: true },
])

const nomAdversaire = (duel: DuelAPI) =>
  duel.adversaire ? `${duel.adversaire.prenom} ${duel.adversaire.nom}` : t('jeu.duel.membre')

const echeance = (duel: DuelAPI) => t('jeu.liste_duels.plus_que', { duree: dureeRestante(duel.echeance_at) })
</script>
