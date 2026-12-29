<script setup lang="ts">
/** Les voix qui attendent mon accord, mes lectures à plusieurs, et les voix que j'ai données. */
import type { ParticipationsLibrafrica } from '~/composables/useLectureLibrafrica'

const emit = defineEmits<{ lu: [plein: boolean] }>()
const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const { lireParticipations, deciderVoix, retirerVoix, nomLangue } = useLectureLibrafrica()
const { reprendreReponse } = useReponsesLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const p = shallowRef<ParticipationsLibrafrica | null>(null)
const erreur = ref('')
const message = ref('')
const enCours = ref(false)
async function charger() {
  try { p.value = await lireParticipations() }
  catch (e) { erreur.value = messageErreur(e) }
  emit('lu', !!p.value && Object.values(p.value).some(x => x.length))
}
onMounted(charger)
async function faire(action: () => Promise<unknown>, dit: string) {
  erreur.value = message.value = ''
  enCours.value = true
  try { await action(); message.value = t(dit); await charger() }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const versTitre = (ref: string) => ({ path: '/bibliotheque/numerique', query: { titre: ref } })
const H2 = 'mt-9 mb-3 font-(family-name:--font-af-titre) text-[28px] leading-tight text-af-chocolat-fonce'
const LISTE = 'rounded-lg border border-af-bordure bg-af-surface px-4 py-2 md:px-6 wrap-anywhere'
const RANG = 'flex flex-wrap items-center justify-between gap-x-5 border-af-bordure py-2 not-first:border-t'
const LIEN = 'inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4'
</script>

<template>
  <div>
    <p v-if="message" role="status" class="mt-4 font-semibold text-af-vert">{{ message }}</p>
    <p v-if="erreur" role="alert" class="mt-4 font-semibold text-af-faux">{{ erreur }}</p>
    <template v-if="p">
      <section v-if="p.rencontres.length">
        <h2 :class="H2">{{ t('librafrica.participations.rencontres') }}</h2>
        <ul :class="LISTE"><li v-for="x in p.rencontres" :key="x.id" :class="RANG"><span><NuxtLink :to="{ path: '/bibliotheque/numerique', query: { vue: 'seconde', rencontre: x.id } }" :class="LIEN">{{ x.titre }}</NuxtLink><span class="block text-af-atone">{{ x.lieu }}, {{ x.debut ? formaterDate(x.debut) : t('librafrica.seconde.a_fixer') }}</span></span><span class="font-semibold" :class="x.a_moi ? 'text-af-chocolat' : 'text-af-atone'">{{ t(x.a_moi ? 'librafrica.participations.a_vous' : `librafrica.seconde.etat.${x.etat}`) }}</span></li></ul>
      </section>
      <section v-if="p.reponses.length">
        <h2 :class="H2">{{ t('librafrica.reponse.mes') }}</h2>
        <ul :class="LISTE"><li v-for="x in p.reponses" :key="x.id" :class="RANG"><span><NuxtLink :to="{ path: '/bibliotheque/numerique', query: { reponse: x.id } }" :class="LIEN">{{ x.titre }}</NuxtLink><span class="block text-af-atone">{{ t(x.donnee ? 'librafrica.reponse.a' : 'librafrica.reponse.de', { qui: x.qui }) }}. {{ x.jusqu_au ? t('librafrica.reponse.jusqu_au', { date: formaterDate(x.jusqu_au) }) : t('librafrica.reponse.sans_limite') }}</span></span><button type="button" :class="LIEN" :disabled="enCours" @click="faire(() => reprendreReponse(x.id), 'librafrica.reponse.refermee')">{{ t(x.donnee ? 'librafrica.reponse.reprendre' : 'librafrica.reponse.rendre') }}</button></li></ul>
      </section>
      <section v-if="p.a_decider.length">
        <h2 :class="H2">{{ t('librafrica.participations.a_decider') }}</h2>
        <ul class="grid grid-cols-[minmax(0,1fr)] gap-3.5">
          <li v-for="x in p.a_decider" :key="x.id" class="rounded-lg border border-af-bordure bg-af-surface px-4 py-5 md:px-6">
            <p class="mb-2.5">{{ t('librafrica.participations.a_dit', { qui: x.qui }) }} <NuxtLink :to="versTitre(x.ref)" class="font-semibold text-af-chocolat underline underline-offset-4">{{ x.titre }}</NuxtLink></p>
            <LibrafricaVoix v-bind="x" />
            <div class="mt-4 flex flex-wrap gap-3"><button type="button" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours" @click="faire(() => deciderVoix(x.id, true), 'librafrica.participations.en_ligne')">{{ t('librafrica.participations.accepter') }}</button><button type="button" :class="BOUTON_LIBRAFRICA" :disabled="enCours" @click="faire(() => deciderVoix(x.id, false), 'librafrica.participations.ecartee')">{{ t('librafrica.contributions.non') }}</button></div>
          </li>
        </ul>
      </section>
      <section v-if="p.lectures.length">
        <h2 :class="H2">{{ t('librafrica.participations.lectures') }}</h2>
        <ul :class="LISTE"><li v-for="x in p.lectures" :key="x.id" :class="RANG"><NuxtLink :to="{ path: '/bibliotheque/numerique', query: { vue: 'partage', lecture: x.id } }" :class="LIEN">{{ x.titre }}</NuxtLink><span class="text-af-atone">{{ x.finie ? t('librafrica.participations.finie') : x.avant ? t('librafrica.participations.avant', { date: formaterDate(x.avant) }) : t('librafrica.participations.faites', { n: x.faites, total: x.parts }) }}</span></li></ul>
      </section>
      <section v-if="p.voix.length">
        <h2 :class="H2">{{ t('librafrica.participations.voix') }}</h2>
        <ul :class="LISTE"><li v-for="x in p.voix" :key="x.id" :class="RANG"><span>{{ nomLangue(x.langue) }} · <NuxtLink :to="versTitre(x.ref)" :class="LIEN">{{ x.titre }}</NuxtLink></span><span class="flex items-center gap-4"><span class="font-semibold" :class="x.etat === 'acceptee' ? 'text-af-vert' : 'text-af-atone'">{{ t(`librafrica.participations.etat.${x.etat}`) }}</span><button v-if="x.etat !== 'refusee'" type="button" :class="LIEN" :disabled="enCours" @click="faire(() => retirerVoix(x.id), 'librafrica.vie.retire')">{{ t('librafrica.questions.retirer') }}</button></span></li></ul>
      </section>
    </template>
  </div>
</template>
