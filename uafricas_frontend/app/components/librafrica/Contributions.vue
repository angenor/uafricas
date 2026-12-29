<script setup lang="ts">
/** Mes contributions : ce qu'on me demande, ce que j'ai ouvert, et ce que j'attends moi-même. L'auteur seul répond. */
import type { ContributionsLibrafrica } from '~/composables/useAccesLibrafrica'

/** Durées proposées, en jours (mêmes valeurs que le serveur). */
const DUREES_ACCES = [7, 30, 365]
const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const { initAuth, redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const { lireContributions, repondre, fermer, repondreSignalement, abandonner } = useAccesLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const c = shallowRef<ContributionsLibrafrica | null>(null)
const erreur = ref('')
const message = ref('')
const enCours = ref(false)
const jours = reactive<Record<string, number>>({})
const reponses = reactive<Record<string, string>>({})
const PAGE = '/bibliotheque/numerique'

async function charger() {
  try {
    c.value = await lireContributions()
    c.value.demandes.forEach((d) => { jours[d.id] ??= 30 })
  }
  catch (e) { erreur.value = messageErreur(e) }
}
onMounted(async () => {
  await initAuth()
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  await charger()
})
async function faire(action: () => Promise<unknown>, dit: string) {
  erreur.value = message.value = ''
  enCours.value = true
  try { await action(); message.value = t(dit); await charger() }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
/** L'auteur écrit la question à deviner et la phrase à traduire de ce titre. */
const jeuxDe = ref('')
const projetDe = ref('')
const versTitre = (ref: string) => ({ path: PAGE, query: { titre: ref } })
/** Mes questions, sujets et alertes comptent aussi. `null` : pas encore lus. */
const suivis = ref<boolean | null>(null)
const recus = ref<boolean | null>(null)
const participe = ref<boolean | null>(null)
const vide = computed(() => suivis.value === false && recus.value === false && participe.value === false && !!c.value && Object.values(c.value).every(x => !x.length))
const deLecture = (o: string) => o === 'lire' || o === 'copie'
useHead({ title: () => `${t('librafrica.contributions.titre')} | Librafrica` })
const H2 = 'mt-9 mb-3 font-(family-name:--font-af-titre) text-[28px] leading-tight text-af-chocolat-fonce'
const CARTE = 'rounded-lg border border-af-bordure bg-af-surface px-4 py-5 md:px-6'
const LIEN = 'inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4'
</script>

<template>
  <div class="mx-auto w-full max-w-[960px] px-4 pt-10 pb-16 md:px-6 md:pt-[50px]">
    <nav class="mb-3 flex flex-wrap items-center gap-x-2 text-af-atone" :aria-label="t('librafrica.contributions.chemin')">
      <NuxtLink to="/mon-compte/profil" class="py-2 hover:underline">{{ t('librafrica.contributions.profil') }}</NuxtLink><LibrafricaIcone nom="chevron" class="size-4 -rotate-90 rtl:rotate-90" />
      <NuxtLink to="/mon-compte/contributions" class="py-2 hover:underline">{{ t('librafrica.contributions.contributions') }}</NuxtLink><LibrafricaIcone nom="chevron" class="size-4 -rotate-90 rtl:rotate-90" /><b class="text-af-encre" translate="no">Librafrica</b>
    </nav>
    <h1 class="font-(family-name:--font-af-titre) text-[clamp(34px,5vw,52px)] leading-tight text-af-chocolat-fonce">{{ t('librafrica.contributions.titre') }}</h1>
    <p v-if="message" role="status" class="mt-4 font-semibold text-af-vert">{{ message }}</p>
    <p v-if="erreur" role="alert" class="mt-4 font-semibold text-af-faux">{{ erreur }}</p>
    <div v-if="!c && !erreur" class="mt-8 h-[260px] rounded-lg bg-af-bordure" aria-hidden="true" />
    <template v-else-if="c">
      <div v-if="vide" class="mt-7" :class="CARTE"><p class="text-[19px]">{{ t('librafrica.contributions.vide') }}</p><NuxtLink :to="{ path: PAGE, query: { vue: 'partager' } }" class="mt-4" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.barre.partager') }}</NuxtLink></div>

      <section v-if="c.demandes.length">
        <h2 :class="H2">{{ t('librafrica.contributions.demandes', c.demandes.length) }}</h2>
        <ul class="grid grid-cols-[minmax(0,1fr)] gap-3.5 wrap-anywhere">
          <li v-for="d in c.demandes" :key="d.id" :class="CARTE">
            <b class="font-semibold"><NuxtLink :to="`/profil/${d.membre}`" class="underline underline-offset-4">{{ d.qui }}</NuxtLink> {{ t(`librafrica.contributions.objet.${d.objet}`, { titre: d.titre }) }}</b>
            <p v-if="d.raison" class="mt-1.5 whitespace-pre-line text-af-atone">« {{ d.raison }} »</p>
            <template v-if="deLecture(d.objet)">
              <label class="mt-3.5 max-w-[260px]" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.contributions.pendant') }}<select v-model.number="jours[d.id]" :class="CHAMP_LIBRAFRICA"><option v-for="j in DUREES_ACCES" :key="j" :value="j">{{ t(`librafrica.contributions.duree.${j}`) }}</option></select></label>
              <div class="mt-4 flex flex-wrap gap-3">
                <button v-if="d.objet === 'lire'" type="button" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours" @click="faire(() => repondre(d.id, { oui: true, jours: jours[d.id] }), 'librafrica.contributions.ouvert_lire')">{{ t('librafrica.contributions.lire') }}</button>
                <button v-if="d.copie" type="button" :class="d.objet === 'lire' ? BOUTON_LIBRAFRICA : BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours" @click="faire(() => repondre(d.id, { oui: true, copie: true, jours: jours[d.id] }), 'librafrica.contributions.ouvert_copie')">{{ t('librafrica.contributions.copie') }}</button>
                <button type="button" :class="BOUTON_LIBRAFRICA" :disabled="enCours" @click="faire(() => repondre(d.id, { oui: false }), 'librafrica.contributions.refuse')">{{ t('librafrica.contributions.non') }}</button>
              </div>
            </template>
            <div v-else class="mt-4 flex flex-wrap gap-3">
              <button type="button" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours" @click="faire(() => repondre(d.id, { oui: true }), 'librafrica.contributions.accepte')">{{ t('librafrica.contributions.oui') }}</button>
              <button type="button" :class="BOUTON_LIBRAFRICA" :disabled="enCours" @click="faire(() => repondre(d.id, { oui: false }), 'librafrica.contributions.refuse')">{{ t('librafrica.contributions.non') }}</button>
            </div>
          </li>
        </ul>
      </section>

      <LibrafricaParticipations @lu="participe = $event" />

      <section v-if="c.signalements_recus.length">
        <h2 :class="H2">{{ t('librafrica.contributions.droits') }}</h2>
        <ul class="grid grid-cols-[minmax(0,1fr)] gap-3.5 wrap-anywhere">
          <li v-for="s in c.signalements_recus" :key="s.id" :class="CARTE">
            <b class="font-semibold">{{ t('librafrica.contributions.signale_par', { qui: s.qui, qualite: t(`librafrica.droits.qualite.${s.qualite}`), titre: s.titre }) }}</b>
            <p class="mt-1.5 whitespace-pre-line">« {{ s.motif }} »</p>
            <p class="mt-2 text-af-atone">{{ t(`librafrica.contributions.etat_recu.${s.etat}`, { date: formaterDate(s.avant) }) }}</p>
            <p v-if="s.reponse" class="mt-2 whitespace-pre-line border-s-4 border-af-or ps-3.5">{{ s.reponse }}</p>
            <form v-if="s.etat === 'attente'" class="mt-3.5" @submit.prevent="faire(() => repondreSignalement(s.id, reponses[s.id] ?? ''), 'librafrica.contributions.reponse_partie')">
              <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.contributions.votre_reponse') }}<textarea v-model="reponses[s.id]" rows="3" maxlength="2000" required :class="CHAMP_LIBRAFRICA" /></label>
              <button class="mt-3.5" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t('commun.actions.envoyer') }}</button>
            </form>
          </li>
        </ul>
      </section>

      <section v-if="c.acces.length">
        <h2 :class="H2">{{ t('librafrica.contributions.acces') }}</h2>
        <ul :class="CARTE" class="!py-2">
          <li v-for="a in c.acces" :key="a.id" class="flex flex-wrap items-center gap-x-5 border-af-bordure py-2.5 not-first:border-t">
            <p class="min-w-0 flex-1 basis-[260px]"><b class="font-semibold">{{ a.qui }}</b>, « {{ a.titre }} »<small class="block text-[16px] text-af-atone">{{ t(a.copie ? 'librafrica.contributions.jusqu_copie' : 'librafrica.contributions.jusqu', { date: formaterDate(a.jusqu_au) }) }}</small></p>
            <button type="button" :class="LIEN" :disabled="enCours" @click="faire(() => fermer(a.id), 'librafrica.contributions.referme')">{{ t('librafrica.contributions.refermer') }}</button>
          </li>
        </ul>
      </section>

      <section v-if="c.titres.length">
        <h2 :class="H2">{{ t('librafrica.contributions.mes_travaux') }}</h2>
        <ul class="grid grid-cols-[minmax(0,1fr)] gap-3.5 wrap-anywhere">
          <li v-for="x in c.titres" :key="x.numero" :class="CARTE" class="flex flex-wrap items-center gap-x-5 gap-y-3">
            <div class="min-w-0 flex-1 basis-[260px]"><NuxtLink :to="versTitre(x.ref)" class="font-(family-name:--font-af-titre) text-[23px] leading-tight text-af-chocolat-fonce hover:underline">{{ x.titre }}</NuxtLink>
              <p class="mt-1 text-af-atone">{{ x.signale ? t('librafrica.acces.titre.signale') : x.en_regle ? `${t(`librafrica.depot.acces.${x.ouvert_a}`)}${x.ouvert_le ? `, ${formaterDate(x.ouvert_le)}` : ''}` : t('librafrica.acces.titre.attente') }}<template v-if="x.ouvert_a !== 'fiche'"> · {{ t('librafrica.depot.telecharger') }} {{ t(`librafrica.depot.tele.${x.telechargement}`) }}</template></p></div>
            <button type="button" :class="LIEN" @click="projetDe = x.id">{{ t('librafrica.projets.auteur.bouton') }}</button>
            <button type="button" :class="LIEN" @click="jeuxDe = x.id">{{ t('librafrica.mes_jeux.bouton') }}</button>
            <NuxtLink :to="{ path: PAGE, query: { depot: x.numero } }" :class="BOUTON_LIBRAFRICA">{{ t('librafrica.acces.changer') }}</NuxtLink>
          </li>
        </ul>
      </section>

      <section v-if="c.mes_demandes.length || c.signalements_envoyes.length">
        <h2 :class="H2">{{ t('librafrica.contributions.j_ai_demande') }}</h2>
        <ul :class="CARTE" class="!py-2">
          <li v-for="d in c.mes_demandes" :key="d.id" class="flex flex-wrap items-center justify-between gap-x-5 border-af-bordure py-2 not-first:border-t"><span class="min-w-0">{{ t(`librafrica.contributions.mien.${d.objet}`) }} <NuxtLink :to="versTitre(d.ref)" :class="LIEN">{{ d.titre }}</NuxtLink></span><span class="font-semibold" :class="d.reponse === 'oui' ? 'text-af-vert' : 'text-af-atone'">{{ t(`librafrica.acces.suite.${d.reponse ?? 'attente'}`) }}</span></li>
          <li v-for="s in c.signalements_envoyes" :key="s.id" class="border-af-bordure py-3 not-first:border-t">
            {{ t('librafrica.contributions.mien.droits') }} <NuxtLink :to="versTitre(s.ref)" :class="LIEN">{{ s.titre }}</NuxtLink>
            <p class="text-af-atone">{{ t(`librafrica.contributions.etat_envoye.${s.etat}`) }}</p>
            <p v-if="s.reponse" class="mt-2 whitespace-pre-line border-s-4 border-af-or ps-3.5">{{ s.reponse }}</p>
            <button v-if="['a_confirmer', 'attente', 'repondu', 'retire'].includes(s.etat)" type="button" :class="LIEN" :disabled="enCours" @click="faire(() => abandonner(s.id), 'librafrica.contributions.regle')">{{ t('librafrica.contributions.c_est_regle') }}</button>
          </li>
        </ul>
      </section>
      <AfricansModale :model-value="!!jeuxDe" :titre="t('librafrica.mes_jeux.titre')" ton="chocolat" @update:model-value="jeuxDe = ''"><LibrafricaMesJeux v-if="jeuxDe" :key="jeuxDe" :livre="jeuxDe" @fait="jeuxDe = ''; message = t('librafrica.mes_jeux.garde')" /></AfricansModale>
      <AfricansModale :model-value="!!projetDe" :titre="t('librafrica.projets.auteur.bouton')" ton="chocolat" @update:model-value="projetDe = ''"><LibrafricaPourProjets v-if="projetDe" :key="projetDe" :livre="projetDe" @fait="projetDe = ''; message = t('librafrica.projets.auteur.garde')" /></AfricansModale>
      <LibrafricaRecus @lu="recus = $event" />
      <LibrafricaSuivis @lu="suivis = $event" />
      <NuxtLink :to="{ path: PAGE, query: { vue: 'copies' } }" class="mt-7" :class="LIEN">{{ t('librafrica.copie.mes_copies') }}</NuxtLink>
    </template>
  </div>
</template>
