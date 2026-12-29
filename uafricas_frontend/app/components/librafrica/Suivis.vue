<script setup lang="ts">
/** Dans « Mes contributions » : mes questions, mes sujets réservés, mes alertes. */
import type { SuivisLibrafrica } from '~/composables/useQuestionsLibrafrica'

const emit = defineEmits<{ lu: [boolean] }>()
const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const { nommer, nomPays, lienPays } = useLibrafrica()
const { lireSuivis, retirerQuestion, rendre, nePlusAlerter } = useQuestionsLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const s = shallowRef<SuivisLibrafrica | null>(null)
const erreur = ref('')
const enCours = ref(false)
async function charger() {
  s.value = await lireSuivis()
  emit('lu', Object.values(s.value).some(x => x.length > 0))
}
async function faire(action: () => Promise<unknown>) {
  erreur.value = ''
  enCours.value = true
  try { await action(); await charger() }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
onMounted(() => faire(async () => {}))
const PAGE = '/bibliotheque/numerique'
const H2 = 'mt-9 mb-3 font-(family-name:--font-af-titre) text-[28px] leading-tight text-af-chocolat-fonce'
const LISTE = 'rounded-lg border border-af-bordure bg-af-surface px-4 py-2 md:px-6'
const LIGNE = 'flex flex-wrap items-center gap-x-5 border-af-bordure py-2.5 not-first:border-t [&>p]:min-w-0 [&>p]:flex-1 [&>p]:basis-[260px] [&>p]:wrap-anywhere'
const LIEN = 'inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4'
</script>

<template>
  <div>
    <p v-if="erreur" role="alert" class="mt-4 font-semibold text-af-faux">{{ erreur }}</p>
    <template v-if="s">
      <section v-if="s.questions.length">
        <h2 :class="H2">{{ t('librafrica.suivis.questions') }}</h2>
        <ul :class="LISTE"><li v-for="q in s.questions" :key="q.id" :class="LIGNE">
          <p><b class="font-semibold">{{ q.texte }}</b><small class="block text-[16px] text-af-atone">{{ nomPays(q.pays) }}, {{ nommer('domaines', q.domaine) }}{{ q.aussi ? ` · ${t('librafrica.questions.autres_aussi', { n: q.aussi }, q.aussi)}` : '' }}</small><small v-if="q.masquee" class="block text-[16px] font-semibold text-af-faux">{{ t('librafrica.suivis.masquee') }}</small></p>
          <button type="button" :class="LIEN" :disabled="enCours" @click="faire(() => retirerQuestion(q.id))">{{ t('librafrica.questions.retirer') }}</button>
        </li></ul>
      </section>
      <section v-if="s.sujets.length">
        <h2 :class="H2">{{ t('librafrica.suivis.sujets') }}</h2>
        <ul :class="LISTE"><li v-for="x in s.sujets" :key="x.id" :class="LIGNE">
          <p><b class="font-semibold">{{ x.question ?? `${nommer('domaines', x.domaine)}, ${nomPays(x.pays)}` }}</b><small class="block text-[16px] text-af-atone">{{ x.question ? `${nomPays(x.pays)}, ` : '' }}{{ t('librafrica.suivis.jusqu', { date: formaterDate(x.jusqu_au) }) }}</small></p>
          <button type="button" :class="LIEN" :disabled="enCours" @click="faire(() => rendre(x.id))">{{ t('librafrica.sujet.rendre') }}</button>
        </li></ul>
      </section>
      <section v-if="s.alertes.length">
        <h2 :class="H2">{{ t('librafrica.suivis.alertes') }}</h2>
        <ul :class="LISTE"><li v-for="a in s.alertes" :key="a.id" :class="LIGNE">
          <p><NuxtLink :to="a.genre === 'pays' ? lienPays(a.valeur) : { path: PAGE, query: { vue: 'etageres', q: a.valeur } }" class="font-semibold underline underline-offset-4">{{ a.genre === 'pays' ? nomPays(a.valeur) : t('librafrica.suivis.recherche', { q: a.valeur }) }}</NuxtLink></p>
          <button type="button" :class="LIEN" :disabled="enCours" @click="faire(() => nePlusAlerter(a.id))">{{ t('librafrica.suivis.arreter') }}</button>
        </li></ul>
      </section>
    </template>
  </div>
</template>
