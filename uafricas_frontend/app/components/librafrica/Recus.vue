<script setup lang="ts">
/** « À quoi ils ont servi » : la preuve qu'un auteur montre à son université ; et mes promesses à raconter. */
import type { RecusLibrafrica } from '~/composables/useVieLibrafrica'

const emit = defineEmits<{ lu: [plein: boolean] }>()
const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const { lireRecus, raconter } = useVieLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const r = shallowRef<RecusLibrafrica | null>(null)
const recits = reactive<Record<string, string>>({})
const erreur = ref('')
const message = ref('')
const enCours = ref(false)
async function charger() {
  try { r.value = await lireRecus() }
  catch (e) { erreur.value = messageErreur(e) }
  emit('lu', !!r.value && Object.values(r.value).some(x => x.length))
}
onMounted(charger)
async function envoyer(id: string) {
  erreur.value = message.value = ''
  enCours.value = true
  try { await raconter(id, recits[id] ?? ''); message.value = t('librafrica.recus.raconte'); await charger() }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const versTitre = (ref: string) => ({ path: '/bibliotheque/numerique', query: { titre: ref } })
const H2 = 'mt-9 mb-3 font-(family-name:--font-af-titre) text-[28px] leading-tight text-af-chocolat-fonce'
const LISTE = 'rounded-lg border border-af-bordure bg-af-surface px-4 py-2 md:px-6 wrap-anywhere'
const LIEN = 'font-semibold text-af-chocolat underline underline-offset-4'
</script>

<template>
  <div>
    <p v-if="message" role="status" class="mt-4 font-semibold text-af-vert">{{ message }}</p>
    <p v-if="erreur" role="alert" class="mt-4 font-semibold text-af-faux">{{ erreur }}</p>
    <template v-if="r">
      <section v-if="r.mercis.length">
        <h2 :class="H2">{{ t('librafrica.mercis.recus') }}</h2>
        <p class="mb-3 text-af-atone">{{ t('librafrica.mercis.a_vous_seul') }}</p>
        <LibrafricaMercisRecus :mercis="r.mercis" />
      </section>
      <section v-if="r.usages.length || r.promesses.length">
        <h2 :class="H2">{{ t('librafrica.recus.titre') }}</h2>
        <p class="mb-3 text-af-atone">{{ t('librafrica.recus.texte') }}</p>
        <ul :class="LISTE">
          <li v-for="x in r.promesses" :key="x.id" class="border-af-bordure py-3 not-first:border-t"><b class="font-semibold">{{ t('librafrica.adopter.engage', { qui: x.nom, promesse: t(`librafrica.adopter.engagement.${x.promesse}`) }) }}</b><p v-if="x.resultat" class="mt-1.5 border-s-4 border-af-or ps-3.5">{{ x.resultat }}</p><small class="block text-[16px] text-af-atone"><NuxtLink :to="versTitre(x.ref)" :class="LIEN">{{ x.titre }}</NuxtLink> · {{ t('librafrica.vie.par', { nom: x.par, date: formaterDate(x.le) }) }}</small></li>
          <li v-for="x in r.usages" :key="x.id" class="border-af-bordure py-3 not-first:border-t"><b class="font-semibold">{{ x.lieu }}</b> : {{ x.texte }}<small class="block text-[16px] text-af-atone"><NuxtLink :to="versTitre(x.ref)" :class="LIEN">{{ x.titre }}</NuxtLink> · {{ t('librafrica.vie.par', { nom: x.qui, date: formaterDate(x.le) }) }}</small></li>
        </ul>
      </section>
      <section v-if="r.mes_promesses.length">
        <h2 :class="H2">{{ t('librafrica.recus.promesses') }}</h2>
        <ul :class="LISTE">
          <li v-for="x in r.mes_promesses" :key="x.id" class="border-af-bordure py-3 not-first:border-t">
            <b class="font-semibold">{{ t('librafrica.adopter.engage', { qui: x.nom, promesse: t(`librafrica.adopter.engagement.${x.promesse}`) }) }}</b>
            <small class="block text-[16px] text-af-atone"><NuxtLink :to="versTitre(x.ref)" :class="LIEN">{{ x.titre }}</NuxtLink> · {{ formaterDate(x.le) }}</small>
            <p v-if="x.resultat" class="mt-1.5 border-s-4 border-af-or ps-3.5">{{ x.resultat }}</p>
            <form v-else class="mt-2.5" @submit.prevent="envoyer(x.id)">
              <label :class="INTITULE_LIBRAFRICA">{{ t(x.mur ? 'librafrica.recus.six_mois' : 'librafrica.recus.deja') }}<textarea v-model="recits[x.id]" rows="2" maxlength="600" required :class="CHAMP_LIBRAFRICA" /></label>
              <button class="mt-3" :class="BOUTON_LIBRAFRICA" :disabled="enCours">{{ t('librafrica.recus.raconter') }}</button>
            </form>
          </li>
        </ul>
      </section>
    </template>
  </div>
</template>
