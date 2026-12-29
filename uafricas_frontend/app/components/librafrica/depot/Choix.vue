<script setup lang="ts">
/** « Vous décidez » : qui lit, qui garde, ce qui est permis d'avance. L'intelligence artificielle n'est jamais cochée. */
import type { ChoixLibrafrica } from '~/composables/useDepotLibrafrica'

const props = defineProps<{ papier?: boolean, forme?: string | null }>()
const choix = defineModel<ChoixLibrafrica>({ required: true })
const { t } = useI18n()
const id = useId()
const autres = ref((AUTRES_ACCES_LIBRAFRICA as readonly string[]).includes(choix.value.ouvert_a))
const usages = ref(choix.value.usages.length > 0)
const lecteurs = ref(choix.value.lecteurs.join('\n'))
watch(lecteurs, (x) => { choix.value.lecteurs = lignesCourriel(x) })
const demain = computed(() => new Date(Date.now() + 864e5).toISOString().slice(0, 10))
const telechargements = computed(() => TELECHARGEMENTS_LIBRAFRICA.filter(k => k !== 'fichier' || choix.value.ouvert_a === 'lire'))
watch(() => choix.value.ouvert_a, (a) => { if (a !== 'lire' && choix.value.telechargement === 'fichier') choix.value.telechargement = 'demande' })
/** Un Word ou un EPUB ne s'affiche pas dans la page. */
const illisible = computed(() => (props.forme === 'word' || props.forme === 'epub') && choix.value.telechargement !== 'fichier' && !!choix.value.ouvert_a && choix.value.ouvert_a !== 'fiche')
const LEGENDE = 'mb-4 font-(family-name:--font-af-titre) text-[25px] leading-tight text-af-chocolat-fonce'
</script>

<template>
  <section v-if="papier" class="mb-5 flex items-center gap-[22px] rounded-lg bg-af-chocolat-fonce p-5 text-af-surface md:p-[30px]">
    <i class="grid size-14 shrink-0 place-items-center rounded-full bg-af-sable text-af-chocolat-fonce md:size-[72px]"><LibrafricaIcone nom="cadenas" class="md:size-9" /></i>
    <div><h2 class="mb-1.5 font-(family-name:--font-af-titre) text-[25px] leading-tight !text-af-surface">{{ t('librafrica.depot.papier_titre') }}</h2><p class="text-[19px] leading-[1.45]">{{ t('librafrica.depot.papier_texte') }}</p></div>
  </section>
  <template v-else>
    <section :class="BLOC_LIBRAFRICA">
      <fieldset class="min-w-0">
        <legend :class="LEGENDE">{{ t('librafrica.depot.qui_lit') }}</legend>
        <div class="grid gap-2.5 lg:grid-cols-3">
          <LibrafricaDepotCarreau v-for="k in ACCES_LIBRAFRICA" :key="k" v-model="choix.ouvert_a" :nom="`${id}-acces`" :valeur="k" :icone="`acces-${k}`" :titre="t(`librafrica.depot.acces.${k}`)" :texte="t(`librafrica.depot.acces_texte.${k}`)" />
        </div>
        <LibrafricaDepotPli v-model="autres" dans :titre="t('librafrica.depot.autres_choix')" :texte="t('librafrica.depot.autres_choix_texte')">
          <div class="grid gap-2.5 lg:grid-cols-3">
            <LibrafricaDepotCarreau v-for="k in AUTRES_ACCES_LIBRAFRICA" :key="k" v-model="choix.ouvert_a" clair :nom="`${id}-acces`" :valeur="k" :icone="`acces-${k}`" :titre="t(`librafrica.depot.acces.${k}`)" :texte="t(`librafrica.depot.acces_texte.${k}`)" />
          </div>
        </LibrafricaDepotPli>
      </fieldset>
      <label v-if="choix.ouvert_a === 'personnes'" class="mt-5 block" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.qui_lit') }}<textarea v-model="lecteurs" rows="3" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.depot.courriels_place')" /></label>
      <label v-if="choix.ouvert_a === 'date'" class="mt-5 block max-w-[300px]" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.ouvrir_le') }}<input v-model="choix.ouvert_le" type="date" :min="demain" :class="CHAMP_LIBRAFRICA"></label>
    </section>

    <section v-if="choix.ouvert_a && choix.ouvert_a !== 'fiche'" :class="BLOC_LIBRAFRICA">
      <fieldset class="min-w-0">
        <legend :class="LEGENDE">{{ t('librafrica.depot.telecharger') }}</legend>
        <div class="grid gap-2.5 md:grid-cols-2">
          <LibrafricaDepotCarreau v-for="k in telechargements" :key="k" v-model="choix.telechargement" :nom="`${id}-tele`" :valeur="k" :icone="`tele-${k}`" :titre="t(`librafrica.depot.tele.${k}`)" :texte="t(`librafrica.depot.tele_texte.${k}`)" :conseil="k === 'demande' ? t('librafrica.depot.conseille') : undefined" />
        </div>
      </fieldset>
      <p v-if="choix.telechargement === 'protegee' || choix.telechargement === 'demande'" class="mt-3.5 text-af-atone">{{ t('librafrica.copie.franchise') }}</p>
      <p v-if="illisible" class="mt-3.5 border-s-4 border-af-or ps-3.5">{{ t('librafrica.depot.illisible') }}</p>
      <LibrafricaDepotPli v-model="usages" dans :titre="t('librafrica.depot.usages_titre')" :texte="t('librafrica.depot.usages_texte')">
        <div class="grid gap-2.5 md:grid-cols-2" role="group" :aria-label="t('librafrica.depot.usages_titre')">
          <LibrafricaDepotCarreau v-for="k in USAGES_LIBRAFRICA" :key="k" v-model="choix.usages" plusieurs clair :valeur="k" :titre="t(`librafrica.depot.usage.${k}`)" :texte="t(`librafrica.depot.usage_texte.${k}`)" />
        </div>
      </LibrafricaDepotPli>
    </section>
  </template>
</template>
