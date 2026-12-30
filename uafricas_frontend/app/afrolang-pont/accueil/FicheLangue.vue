<script setup lang="ts">
import { ETAT } from '../../afrolang/services.js'
import { gagner } from '../../afrolang/jeux.js'
import { suggestionEnCours, type SuggestionModerateur } from '~/composables/useModerationAfrolang'
import { lettresRares, type DonneesCarte, type LangueCarte, type SalleCarte } from './donnees'
import { useTextesCarte } from './textes'
import VignetteLangue from './VignetteLangue.vue'
import LigneLangue from './LigneLangue.vue'
import BoutonRetour from './BoutonRetour.vue'
import BoutonModerer from './BoutonModerer.vue'

/** Une langue : son bonjour, sa santé, sa salle, ses voisines. */
const props = defineProps<{
  donnees: DonneesCarte
  langue: LangueCarte
  salle?: SalleCarte
  miennes: SuggestionModerateur[]
}>()
defineEmits<{
  fermer: []
  entrer: []
  ecouter: []
  ouvrir: [code: string]
  moderer: []
  retirer: [suggestion: SuggestionModerateur]
}>()

const { t } = useI18n()
const { nomPays } = useTextesCarte()

const photo = computed(() => props.donnees.photoDe(props.langue.code))
const ou = computed(() => (props.langue.pays.length ? props.langue.pays : ['']).map(nomPays).join(', '))
const voisines = computed(() => {
  const l = props.langue
  if (!l.placee) return []
  const loin = (x: LangueCarte) => (x.x - l.x) ** 2 + (x.y - l.y) ** 2
  return props.donnees.langues
    .filter(x => x !== l && x.placee && x.diaspora === l.diaspora)
    .sort((a, b) => loin(a) - loin(b))
    .slice(0, 5)
})
const proposition = computed(() => props.miennes.find(s => s.salle_id === props.salle?.id && s.par_moi && suggestionEnCours(s)))
const auCollier = computed(() => (ETAT.collier as string[]).includes(props.langue.code))
</script>

<template>
  <div>
    <figure class="ac-entete">
      <BoutonRetour @click="$emit('fermer')">{{ t('afrolang.carte.toutes') }}</BoutonRetour>
      <VignetteLangue :donnees="donnees" :langue="langue" vite voisins />
      <figcaption v-if="photo">{{ photo.lieu }}<template v-if="photo.iso">, {{ nomPays(photo.iso) }}</template></figcaption>
    </figure>

    <h2>{{ langue.nom }}</h2>
    <p class="ac-ou">{{ ou }}. {{ t('afrolang.carte.famille', { nom: langue.famille }) }}</p>

    <div v-if="langue.bonjour" class="ac-salutation">
      <button v-if="langue.voix" type="button" class="ac-jouer" :aria-label="t('afrolang.carte.ecouter', { mot: langue.bonjour })" @click="$emit('ecouter')">
        <svg width="18" height="18" viewBox="0 0 18 18" aria-hidden="true"><path d="M5 2.5v13l10-6.5z" fill="currentColor" /></svg>
      </button>
      <p>
        <strong :class="{ 'ac-rare': lettresRares(langue.bonjour) }">{{ langue.bonjour }}</strong>
        {{ t('afrolang.carte.dire_bonjour') }}<template v-if="!langue.voix">. <a :href="`#/transmettre/${langue.code}`">{{ t('afrolang.carte.prete_voix') }}</a></template>
      </p>
    </div>

    <div v-if="langue.vie !== null" class="ac-sante">
      <div aria-hidden="true"><i v-for="n in 4" :key="n" :class="{ 'ac-on': n <= langue.vie }" /></div>
      <p><strong>{{ t(`afrolang.carte.vie_${langue.vie}`) }}.</strong> {{ t(`afrolang.carte.vie_${langue.vie}_texte`) }}</p>
    </div>

    <div class="ac-actions">
      <button type="button" class="ac-entrer" @click="$emit('entrer')"><span>{{ t(salle ? 'afrolang.carte.entrer' : 'afrolang.carte.ouvrir_salle') }}</span></button>
      <p v-if="salle?.pris" class="ac-presents">{{ t('afrolang.carte.presents', { n: salle.pris }, salle.pris) }}</p>
      <a v-if="auCollier" href="#/collier">{{ t('afrolang.carte.au_collier') }}</a>
      <button v-else type="button" class="ac-lien" @click="gagner(langue.code)">{{ t('afrolang.carte.ajouter_collier') }}</button>
      <a :href="`#/langue/${langue.code}`">{{ t('afrolang.carte.page_langue') }}</a>
    </div>

    <template v-if="salle">
      <div v-if="proposition" class="ac-envoi">
        <strong>{{ proposition.pour_moi ? t('afrolang.moderer.tu_t_es_propose') : t('afrolang.moderer.tu_as_propose', { nom: proposition.candidat_nom }) }}</strong>
        {{ t(proposition.etat === 'accord' ? 'afrolang.moderer.etat_accord' : 'afrolang.moderer.etat_examen', { nom: proposition.candidat_nom }) }}
        <br><button type="button" class="ac-texte" @click="$emit('retirer', proposition)">{{ t('afrolang.moderer.retirer') }}</button>
      </div>
      <BoutonModerer v-else @click="$emit('moderer')" />
    </template>

    <template v-if="voisines.length">
      <h3>{{ t('afrolang.carte.voisines') }}</h3>
      <ul>
        <li v-for="l in voisines" :key="l.code"><LigneLangue :donnees="donnees" :langue="l" @click="$emit('ouvrir', l.code)" /></li>
      </ul>
    </template>

    <p v-if="langue.voix || photo" class="ac-credit">
      <template v-if="langue.voix">{{ t('afrolang.carte.credit_voix', { auteur: langue.voix[1], licence: langue.voix[2] }) + ' ' }}</template>
      <template v-if="photo">{{ t('afrolang.carte.credit_photo') }} <a :href="photo.source" target="_blank" rel="noopener">{{ photo.auteur }}, {{ photo.licence }}</a></template>
    </p>
  </div>
</template>
