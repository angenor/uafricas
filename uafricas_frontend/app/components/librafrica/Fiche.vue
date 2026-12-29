<script setup lang="ts">
/** La fiche d'un titre : son vrai nom, sa minute, sa limite, son accès, sa place. */
const props = defineProps<{ reference: string }>()
const { t } = useI18n()
const { nomType, nomDomaine, nomLieu, nomPays, couleurs, lien, lienPays, adresse, chargerFiche, nommer, feminin: estFeminin } = useLibrafrica()

const evenement = import.meta.server ? useRequestEvent() : undefined
const { data: fiche, error, refresh } = useAsyncData(`librafrica-fiche-${props.reference}`, async () => {
  try { return await chargerFiche(props.reference) }
  catch (e) {
    if ((e as { status?: number }).status !== 404) throw e
    if (evenement) setResponseStatus(evenement, 404)
    return null
  }
}, { default: () => undefined })

const nom = computed(() => fiche.value?.titre_court ?? fiche.value?.titre ?? '')
const type = computed(() => (fiche.value ? nomType(fiche.value) : ''))
const oeuvre = computed(() => fiche.value?.rayon === 'oeuvre')
const teinte = computed(() => (fiche.value ? couleurs(fiche.value) : undefined))
const feminin = computed(() => !!fiche.value && estFeminin(fiche.value))
/** Numéro de ma preuve de dépôt : le serveur ne le donne qu'à l'auteur. */
const monDepot = ref<string | null>(null)
const minute = computed(() => !!(fiche.value?.probleme && fiche.value.trouve))
const gardee = computed(() => {
  const g = fiche.value?.garde_a
  const genre = feminin.value ? 'gardee' : 'garde'
  return g ? { mot: t(`librafrica.fiche.${genre}_${/^Le /.test(g) ? 'au' : 'a'}`), lieu: g } : { mot: t(`librafrica.fiche.${genre}_sur`), lieu: 'Librafrica' }
})

const metier = ref('')
const ligne = computed(() => fiche.value?.lignes.find(l => l.metier === metier.value) ?? fiche.value?.lignes[0])

// La minute, dite par la voix de l'appareil : aucun son enregistré.
const parle = ref(false)
const voix = ref(false)
onMounted(() => { voix.value = 'speechSynthesis' in window })
function ecouter() {
  if (parle.value) { speechSynthesis.cancel(); parle.value = false; return }
  const f = fiche.value!
  const u = new SpeechSynthesisUtterance([f.probleme, f.trouve, f.en_faire].filter(Boolean).join(' '))
  u.lang = 'fr-FR'
  u.rate = 0.95
  u.onend = u.onerror = () => { parle.value = false }
  parle.value = true
  speechSynthesis.speak(u)
}
onBeforeUnmount(() => { if (parle.value) speechSynthesis.cancel() })

const citation = ref(false)
const envoi = ref(false)
const mien = ref(false)
const phrase = computed(() => `${nom.value} : ${[type.value, fiche.value && nomLieu(fiche.value)].filter(Boolean).join(', ')}.`)

useHead({ title: () => `${fiche.value ? nom.value : t('librafrica.titre')} | Librafrica` })
useApercuSocial(() => (fiche.value
  ? { titre: nom.value, description: [`${type.value}${fiche.value.auteurs ? `, ${fiche.value.auteurs}` : ''}.`, fiche.value.probleme, fiche.value.trouve ?? fiche.value.description].filter(Boolean).join(' '), image: fiche.value.image, type: 'article' }
  : null))
const BOUTON = 'inline-flex min-h-[46px] items-center gap-2 rounded border border-af-atone-2 bg-af-surface px-[18px] font-semibold hover:border-af-chocolat hover:text-af-chocolat-fonce'
</script>

<template>
  <div v-if="!fiche" class="mx-auto w-full max-w-[1160px] px-4 py-14 md:px-6">
    <div v-if="error" role="alert"><p class="font-semibold text-af-faux">{{ t('librafrica.erreur') }}</p><button type="button" class="mt-2 min-h-11 underline" @click="refresh()">{{ t('commun.actions.reessayer') }}</button></div>
    <template v-else-if="fiche === null">
      <h1 class="font-(family-name:--font-af-titre) text-[32px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.fiche.absente') }}</h1>
      <NuxtLink :to="{ path: '/bibliotheque/numerique', query: { vue: 'etageres' } }" class="mt-5 inline-flex min-h-[46px] items-center rounded bg-af-chocolat px-[18px] font-semibold text-af-surface">{{ t('librafrica.fiche.voir_bibliotheque') }}</NuxtLink>
    </template>
    <div v-else class="h-[360px] rounded-lg bg-af-bordure" aria-hidden="true" />
  </div>

  <article v-else class="lib-fiche">
    <header class="relative isolate overflow-hidden py-9 md:pt-[46px] md:pb-[50px]" :style="{ background: teinte?.fond, color: teinte?.encre }">
      <LibrafricaSilhouette v-if="fiche.territoires[0]" :code="fiche.territoires[0]" class="absolute end-[-60px] top-[-70px] -z-10 h-[calc(100%+150px)] max-w-[62%] opacity-[.13]" />
      <div class="mx-auto grid max-w-[1160px] items-center gap-7 px-4 md:grid-cols-[220px_minmax(0,1fr)] md:gap-[34px] md:px-6 lg:grid-cols-[290px_minmax(0,1fr)] lg:gap-[54px]">
        <LibrafricaCouverture :titre="fiche" class="max-w-[200px] -rotate-2 outline-4 outline-af-surface md:max-w-none" />
        <div class="min-w-0">
          <p class="flex items-center gap-2 text-[18px] font-semibold"><LibrafricaIcone v-if="fiche.domaine" :nom="fiche.domaine" />{{ [type, nomDomaine(fiche)].filter(Boolean).join(' · ') }}</p>
          <h1 class="mt-2 mb-3.5 font-(family-name:--font-af-titre) text-[clamp(34px,5.2vw,66px)] leading-[1.05] break-words" :class="{ '!text-[clamp(28px,3.4vw,44px)]': nom.length > 60 }">{{ nom }}</h1>
          <p v-if="fiche.titre !== nom" class="max-w-[40em] text-[19px] leading-[1.45]">{{ fiche.titre }}</p>
          <div v-if="fiche.auteurs" class="my-5 flex items-center gap-4">
            <i class="grid size-[62px] shrink-0 place-items-center rounded-full bg-af-surface font-(family-name:--font-af-titre) text-[22px] text-af-chocolat-fonce not-italic" aria-hidden="true">{{ initialesAuteur(fiche.auteurs) }}</i>
            <p><b class="block font-(family-name:--font-af-titre) text-[24px] leading-tight font-normal md:text-[28px]">{{ fiche.auteurs }}</b><span>{{ fiche.annee }}</span></p>
          </div>
          <div class="flex max-w-[640px] flex-wrap items-center gap-x-3.5 gap-y-3 text-[18px] font-semibold">
            <p class="flex items-center gap-2.5"><LibrafricaIcone nom="garde" class="size-[30px]" /><span><small class="block text-[15px] font-normal">{{ gardee.mot }}</small>{{ gardee.lieu }}</span></p>
            <template v-if="nomLieu(fiche)">
              <i class="hidden min-w-[30px] flex-1 border-t-3 border-dotted border-current opacity-70 sm:block" />
              <p class="flex items-center gap-2.5"><LibrafricaIcone nom="dev" class="size-[30px]" /><span><small v-if="fiche.echelle" class="block text-[15px] font-normal">{{ t(`librafrica.echelles.${fiche.echelle}`) }}</small>
                <NuxtLink v-if="fiche.territoires[0]" :to="lienPays(fiche.territoires[0])" class="underline decoration-1 underline-offset-4" :title="t('librafrica.fiche.tout_le_pays', { pays: nomPays(fiche.territoires[0]) })">{{ nomLieu(fiche) }}</NuxtLink><template v-else>{{ nomLieu(fiche) }}</template></span></p>
            </template>
          </div>
        </div>
      </div>
    </header>

    <div class="mx-auto grid max-w-[1160px] items-start gap-7 px-4 pt-6 pb-10 md:px-6 md:pt-9 lg:grid-cols-[minmax(0,1fr)_340px] lg:gap-[50px] [&_h2]:font-(family-name:--font-af-titre) [&_h2]:leading-tight [&_h2]:text-af-chocolat-fonce">
      <LibrafricaAcces :fiche="fiche" @auteur="monDepot = $event" @ferme="refresh()" class="lg:sticky lg:top-[calc(var(--spacing-af-barre)+96px)] lg:order-2 lg:-mt-[84px]" />

      <div class="grid min-w-0 grid-cols-[minmax(0,1fr)] gap-[22px]">
        <div class="flex flex-wrap gap-3">
          <button v-if="minute && voix" type="button" :class="BOUTON" :aria-pressed="parle" @click="ecouter">{{ t(parle ? 'librafrica.fiche.arreter' : 'librafrica.fiche.ecouter') }}</button>
          <NuxtLink v-if="minute" :to="lien(fiche, 'feuille')" :class="BOUTON">{{ t('librafrica.fiche.feuille') }}</NuxtLink>
          <button type="button" :class="BOUTON" @click="citation = true">{{ t('librafrica.fiche.citer') }}</button>
          <button type="button" :class="BOUTON" @click="envoi = true">{{ t('librafrica.fiche.envoyer') }}</button>
        </div>

        <div class="grid gap-3.5 [&_h2]:mb-2 [&_h2]:text-[21px] [&>section]:rounded-lg [&>section]:border [&>section]:border-af-bordure [&>section]:px-6 [&>section]:py-5">
          <template v-if="minute">
            <section class="bg-af-surface"><h2>{{ t(oeuvre ? 'librafrica.fiche.de_quoi' : 'librafrica.fiche.probleme') }}</h2><p class="text-[20px] leading-[1.45]">{{ fiche.probleme }}</p></section>
            <section class="bg-af-surface"><h2>{{ t(oeuvre ? 'librafrica.fiche.decouvre' : 'librafrica.fiche.trouve') }}</h2><p class="text-[20px] leading-[1.45]">{{ fiche.trouve }}</p></section>
          </template>
          <section v-else class="bg-af-surface">
            <h2>{{ t(fiche.description ? 'librafrica.fiche.resume' : 'librafrica.fiche.sans_minute') }}</h2>
            <CommonTexteRepliable v-if="fiche.description" :texte="fiche.description" class="text-[18px] leading-[1.5]" />
            <p v-else>{{ t('librafrica.fiche.sans_minute_texte') }}</p>
            <NuxtLink v-if="monDepot" class="mt-4" :to="{ path: '/bibliotheque/numerique', query: { depot: monDepot } }" :class="BOUTON">{{ t('librafrica.depot.ecrire_mien') }}</NuxtLink>
          </section>
          <section class="border-dashed !border-af-atone-2"><h2>{{ t(oeuvre ? 'librafrica.fiche.a_savoir' : 'librafrica.fiche.limite') }}</h2><p class="text-[18px] leading-[1.45] text-af-atone">{{ fiche.limite ?? t('librafrica.fiche.limite_absente') }}</p></section>
        </div>

        <section v-if="ligne" class="rounded-lg bg-af-sable px-4 py-5 md:px-[26px] md:py-6">
          <h2 class="mb-3.5 text-[25px]">{{ t('librafrica.fiche.en_faire') }}</h2>
          <div class="flex flex-wrap gap-2" role="group" :aria-label="t('librafrica.fiche.votre_metier')">
            <button v-for="l in fiche.lignes" :key="l.metier" type="button" class="flex min-h-11 items-center gap-2 rounded-full border border-af-bordure bg-af-surface px-4 py-2 font-semibold hover:border-af-chocolat aria-pressed:border-af-chocolat aria-pressed:bg-af-chocolat aria-pressed:text-af-surface" :aria-pressed="l.metier === ligne.metier" @click="metier = l.metier"><LibrafricaIcone :nom="l.metier" class="size-5" />{{ nommer('metiers', l.metier) }}</button>
          </div>
          <p class="mt-5 font-(family-name:--font-af-titre) text-[22px] leading-[1.35] text-af-chocolat-fonce md:text-[26px]" aria-live="polite">{{ ligne.texte }}</p>
        </section>

        <section v-if="fiche.famille === 'commande' && (fiche.a_reprendre.length || fiche.a_refaire.length)" class="rounded-lg border border-af-bordure bg-af-surface p-5 md:p-[26px]">
          <div class="mb-5 flex items-center gap-4"><LibrafricaIcone nom="nproj" disque /><div><h2 class="text-[26px]">{{ t('librafrica.fiche.meme_projet') }}</h2><p v-if="fiche.commandee_par" class="text-af-atone">{{ t('librafrica.fiche.commandee_par', { nom: fiche.commandee_par }) }}</p></div></div>
          <div class="grid gap-3 md:grid-cols-2">
            <div v-for="b in ([['reprenez', fiche.a_reprendre, 'coche', 'bg-af-vert/10'], ['refaites', fiche.a_refaire, 'refaire', 'bg-af-sable']] as const).filter(x => x[1].length)" :key="b[0]" class="rounded-lg px-5 py-[18px]" :class="b[3]">
              <h3 class="mb-2.5 flex items-center gap-2 font-(family-name:--font-af-titre) text-[22px] text-af-encre"><LibrafricaIcone :nom="b[2]" />{{ t(`librafrica.fiche.${b[0]}`) }}</h3>
              <ul class="grid gap-2 leading-[1.3]"><li v-for="x in b[1]" :key="x">{{ x }}</li></ul>
            </div>
          </div>
          <NuxtLink v-if="fiche.projet" :to="{ path: '/bibliotheque/numerique', query: { vue: 'projets', projet: fiche.projet } }" class="mt-5" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.projets.preparer') }}</NuxtLink>
        </section>

        <LibrafricaVie :fiche="fiche" :auteur="!!monDepot" />

        <section v-if="fiche.auteurs" class="flex items-start gap-[18px] rounded-lg border border-af-bordure bg-af-surface px-5 py-[22px] md:px-[26px]">
          <i class="grid size-[74px] shrink-0 place-items-center rounded-full bg-af-chocolat-fonce font-(family-name:--font-af-titre) text-[28px] text-af-surface not-italic" aria-hidden="true">{{ initialesAuteur(fiche.auteurs) }}</i>
          <div class="min-w-0">
            <h2 class="text-[25px]">{{ fiche.auteurs }}</h2>
            <p v-if="fiche.accord_le" class="mt-1 flex items-start gap-1.5 text-af-atone"><LibrafricaIcone nom="coche" class="mt-0.5 size-5 text-af-vert" />{{ t('librafrica.fiche.mis_en_ligne') }}</p>
            <p v-else class="mt-1 text-af-atone">{{ t('librafrica.fiche.pas_encore') }}</p>
            <CommonTexteRepliable v-if="fiche.a_propos_auteur" :texte="fiche.a_propos_auteur" class="mt-2" />
          </div>
          <button v-if="!fiche.accord_le" type="button" class="ms-auto shrink-0" :class="BOUTON" @click="mien = true">{{ t('librafrica.fiche.c_est_moi') }}</button>
        </section>

        <LibrafricaMercisTitre :fiche="fiche" :auteur="!!monDepot" />
        <MarcheBlocFiliere :titre="fiche.titre" />
        <LibrafricaPlace :fiche="fiche" />
      </div>
    </div>

    <section v-if="fiche.cousins.length" class="mx-auto max-w-[1160px] px-4 pb-14 md:px-6">
      <h2 class="mb-5 font-(family-name:--font-af-titre) text-[28px] leading-tight text-af-chocolat-fonce md:text-[34px]">{{ t(oeuvre ? 'librafrica.fiche.cousins_oeuvre' : 'librafrica.fiche.cousins') }}</h2>
      <div class="grid grid-cols-2 gap-x-3.5 gap-y-6 md:grid-cols-4 md:gap-6">
        <NuxtLink v-for="c in fiche.cousins" :key="c.ref" :to="lien(c)" class="group"><LibrafricaCouverture :titre="c" /><h3 class="mt-3.5 [overflow-wrap:anywhere] font-(family-name:--font-af-titre) text-[19px] leading-tight text-af-chocolat-fonce group-hover:text-af-chocolat md:text-[21px]">{{ c.titre_court ?? c.titre }}</h3><p class="mt-1 text-af-atone">{{ c.auteurs }}</p></NuxtLink>
      </div>
    </section>

    <AfricansModale v-model="mien" :titre="t('librafrica.mien.titre')" ton="chocolat"><LibrafricaMonTravail v-if="mien" :livre="fiche.id" /></AfricansModale>
    <LibrafricaCiter v-model="citation" :fiche="fiche" />
    <AfricansModalePartage :is-open="envoi" :titre="t('librafrica.fiche.envoyer')" :texte-partage="phrase" :url="adresse(fiche)" sans-mur @close="envoi = false">{{ phrase }}</AfricansModalePartage>
  </article>
</template>

<style>
/* Les fiches sont en français : chaque texte suit le sens de sa propre langue. */
[dir='rtl'] .lib-fiche :is(p, h1, h3, li) { unicode-bidi: plaintext; text-align: right; }
</style>
