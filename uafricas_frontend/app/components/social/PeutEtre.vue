<script setup lang="ts">
/**
 * « Vous vous connaissez peut-être », dans la messagerie : ceux qui étaient aux
 * mêmes endroits au même moment, ou qui ont des amis en commun (Afroconnect).
 * On n'écrit qu'à un ami : la porte est donc la demande d'amitié.
 */
const { x, appel, media, messageErreur } = useAfroconnect()
const { route, croisees, lire, accorder, trace } = useCroisees()
const pret = ref(!!route.value)
const erreur = ref('')
const enCours = ref('')
const personnes = computed(() => croisees.value.filter(p => p.relation !== 'ami'))
const max = ref(4)

onMounted(async () => {
  try { await lire() }
  catch (e) { erreur.value = messageErreur(e) }
  finally { pret.value = true }
})
async function agir(cle: string, f: () => Promise<unknown>) {
  if (enCours.value) return
  enCours.value = cle
  erreur.value = ''
  try { await f(); await lire() }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = '' }
}
const raisons = (p: PersonneCroisee) => [trace(p), p.amis_communs ? x('croisees.amis_communs', { n: p.amis_communs }, p.amis_communs) : ''].filter(Boolean)
</script>

<template>
  <section v-if="pret" class="border-b border-af-bordure px-3 py-2.5" :aria-label="x('avis.peut_etre')">
    <h3 class="font-af-titre text-[16px]/[1.25] text-af-encre">{{ x('avis.peut_etre') }}</h3>
    <p v-if="erreur" role="alert" class="mt-1 text-[12.5px]/[1.4] text-af-faux">{{ erreur }}</p>

    <ul v-if="personnes.length" class="mt-1.5 grid gap-1">
      <li v-for="p in personnes.slice(0, max)" :key="p.cle" class="flex items-center gap-2.5 py-1">
        <AfricansAvatar :nom="p.prenom" :src="media(p.photo_url) || undefined" :taille="38" />
        <span class="min-w-0 flex-1">
          <b class="block truncate text-[14px]/[1.3] text-af-encre">{{ p.prenom }}</b>
          <small v-for="r in raisons(p)" :key="r" class="block text-[12px]/[1.35] text-af-atone">{{ r }}</small>
        </span>
        <span v-if="p.relation === 'envoyee'" class="shrink-0 text-[12px] font-semibold text-af-vert">{{ x('croisees.envoyee') }}</span>
        <button
          v-else
          type="button"
          class="min-h-9 shrink-0 rounded border border-af-encre px-2.5 text-[12.5px] font-semibold text-af-encre hover:bg-af-fond disabled:opacity-60"
          :disabled="!!enCours"
          @click="p.relation === 'recue' ? navigateTo('/retrouve-amis/liens') : agir(p.cle, () => appel('POST', `/route/croisees/${p.cle}/bonjour`))"
        >
          {{ x(p.relation === 'recue' ? 'commun.accepter' : 'croisees.ami') }}
        </button>
      </li>
    </ul>
    <p v-else-if="route?.accords.amis" class="mt-1 text-[12.5px]/[1.45] text-af-corps">{{ x('messagerie.personne') }}</p>
    <button v-if="personnes.length > max" type="button" class="mt-1 text-[12.5px] font-semibold text-af-chocolat hover:underline" @click="max += 10">{{ x('croisees.suite', { n: personnes.length - max }) }}</button>

    <template v-if="route && !route.accords.amis">
      <p class="mt-1 text-[12.5px]/[1.45] text-af-corps">{{ x('croisees.accord_t') }}</p>
      <button type="button" class="mt-2 min-h-9 rounded bg-af-chocolat px-3 text-[13px] font-semibold text-af-surface disabled:opacity-60" :disabled="!!enCours" @click="agir('accord', () => accorder('amis'))">{{ x('route.accorder') }}</button>
    </template>
    <NuxtLink v-if="route && !route.etapes.length" to="/retrouve-amis/route" class="mt-1.5 block text-[12.5px] font-semibold text-af-chocolat hover:underline">{{ x('messagerie.raconter') }}</NuxtLink>
  </section>
</template>
