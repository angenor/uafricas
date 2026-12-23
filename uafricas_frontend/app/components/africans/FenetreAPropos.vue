<template>
  <!-- « À propos d'AfricanS », tel que la maquette du fil v2 le dessine :
       la mission sur une photo, gouvernance et applications, les deux voies de
       partenariat, les questions fréquentes, puis le contact. -->
  <Teleport to="body">
    <dialog
      ref="fenetre"
      class="m-auto h-full max-h-none w-full max-w-none overflow-y-auto overscroll-contain bg-af-surface p-0 text-af-corps shadow-md backdrop:bg-af-encre/45 focus:outline-none md:h-auto md:max-h-[calc(100dvh-32px)] md:w-[min(720px,calc(100vw-24px))] md:rounded-lg"
      :aria-labelledby="idTitre"
      tabindex="-1"
      @click.self="fermer"
      @close="aProposOuvert = false"
    >
      <header class="sticky top-0 z-[3] flex items-center justify-between gap-3.5 border-b border-af-bordure bg-af-surface py-3 ps-4 pe-3 md:ps-6">
        <h2 :id="idTitre" class="text-[22px]/[1.15] text-af-encre">{{ t('coquille.fenetre_apropos.titre') }}</h2>
        <button type="button" class="grid size-10 place-items-center rounded-full text-af-encre hover:bg-af-fond" :aria-label="t('coquille.fenetre_apropos.fermer')" @click="fermer">
          <svg viewBox="0 0 24 24" :class="TRAIT" class="size-5" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
        </button>
      </header>

      <!-- La mission, posée sur la photo. -->
      <section class="relative">
        <img src="/fil/apropos/marche.jpg" :alt="t('coquille.fenetre_apropos.photo_alt')" class="block h-[230px] w-full object-cover object-[50%_40%]" width="900" height="598">
        <div class="relative mx-4 -mt-14 rounded-lg bg-af-fond px-[26px] pt-10 pb-[22px] md:mx-6">
          <img src="/icons/app/favicon-96x96.png" alt="" class="absolute -top-[34px] start-[22px] size-[68px] rounded-full border-[3px] border-af-fond bg-af-surface" width="68" height="68">
          <p :class="SUR">{{ t('coquille.fenetre_apropos.mission_sur') }}</p>
          <p class="mt-1.5 mb-2 font-af-titre text-[22px]/[1.3] text-af-encre md:text-[25px]">{{ t('coquille.fenetre_apropos.mission') }}</p>
          <NuxtLink to="/a-propos/mission" :class="LIEN" @click="fermer">{{ t('coquille.fenetre_apropos.en_savoir_plus') }}</NuxtLink>
        </div>
      </section>

      <div class="grid gap-[18px] px-4 pt-[18px] pb-[26px] md:px-6">
        <NuxtLink to="/universite/gouvernance" :class="TUILE" @click="fermer">
          <img src="/fil/apropos/djenne.jpg" alt="" class="size-[84px] shrink-0 rounded object-cover" width="84" height="84">
          <span class="grid flex-1 gap-1">
            <small :class="SUR">{{ t('coquille.fenetre_apropos.gouv_sur') }}</small>
            <b class="text-[16px]/[1.4] font-semibold">{{ t('coquille.fenetre_apropos.gouv') }}</b>
          </span>
          <svg viewBox="0 0 24 24" :class="TRAIT" class="size-[22px] shrink-0 text-af-chocolat rtl:-scale-x-100" aria-hidden="true"><path d="M5 12h14M13 6l6 6-6 6" /></svg>
        </NuxtLink>
        <NuxtLink to="/agir" :class="TUILE" @click="fermer">
          <span class="grid w-[84px] shrink-0 grid-cols-[repeat(3,26px)] justify-center gap-[3px]" aria-hidden="true">
            <i v-for="f in FAMILLES" :key="f.icone" class="grid h-[26px] place-items-center rounded" :style="{ background: f.clair }"><FilIcone :nom="f.icone" class="size-[18px]" /></i>
          </span>
          <span class="grid flex-1 gap-1">
            <small :class="SUR">{{ t('coquille.fenetre_apropos.applis_sur') }}</small>
            <b class="text-[16px]/[1.4] font-semibold">{{ t('coquille.fenetre_apropos.applis', { n: nbApplications }) }}</b>
          </span>
          <svg viewBox="0 0 24 24" :class="TRAIT" class="size-[22px] shrink-0 text-af-chocolat rtl:-scale-x-100" aria-hidden="true"><path d="M5 12h14M13 6l6 6-6 6" /></svg>
        </NuxtLink>

        <!-- Les partenaires : deux voies. -->
        <section id="a-propos-partenaires" :aria-labelledby="idPart" class="-mx-4 grid scroll-mt-16 gap-[18px] bg-af-fond px-4 pt-6 pb-4 md:-mx-6 md:px-6">
          <header>
            <p :class="SUR">{{ t('coquille.fenetre_apropos.part_sur') }}</p>
            <h3 :id="idPart" class="text-[26px]/[1.2] text-af-encre">{{ t('coquille.fenetre_apropos.part_titre') }}</h3>
          </header>

          <article v-for="(v, n) in VOIES" :key="v.cle" class="flex flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface">
            <header class="flex items-center gap-4 border-b-[3px] px-4 py-5 md:px-6" :style="{ background: v.clair, borderColor: v.teinte }">
              <span class="grid size-14 shrink-0 place-items-center rounded-full border-2 bg-af-surface" :style="{ borderColor: v.teinte, color: v.teinte }">
                <svg viewBox="0 0 32 32" :class="TRAIT" class="size-7" aria-hidden="true" v-html="MEDAILLONS_VOIES[n]" />
              </span>
              <span class="grid gap-0.5">
                <small class="text-[12px] font-bold tracking-widest uppercase" :style="{ color: v.teinte }">{{ t('coquille.fenetre_apropos.option', { n: n + 1 }) }}</small>
                <h4 class="font-af-titre text-[22px]/[1.2] text-af-encre md:text-[26px]">{{ t(v.titre) }}</h4>
                <em class="text-[14px] font-semibold text-af-corps not-italic">{{ t(v.qui) }}</em>
              </span>
            </header>

            <div class="grid gap-4 px-4 pt-4 pb-5 md:px-[22px]">
              <p class="flex flex-wrap items-center gap-2">
                <span class="font-af-titre text-[19px] text-af-encre">{{ t(v.sous) }}</span>
                <span :class="EX">{{ t('coquille.fenetre_apropos.exemples') }}</span>
                <small class="ms-auto text-[13px] text-af-corps">{{ tous ? t(v.tous) : t('coquille.fenetre_apropos.cette_semaine') }}</small>
              </p>

              <!-- Option 1 : les sponsors, en photos. -->
              <ul v-if="v.cle === 'sponsor'" class="grid grid-cols-2 gap-x-3.5 gap-y-[18px] sm:grid-cols-4">
                <li v-for="(s, i) in SPONSORS_EXEMPLE" v-show="tous || visible(i)" :key="s.nom">
                  <figure class="relative mb-[22px]">
                    <img :src="`/fil/apropos/${s.image}.jpg`" alt="" class="block aspect-[16/10] w-full rounded-lg object-cover shadow-sm" :style="{ objectPosition: s.position }" loading="lazy">
                    <span :class="[EX, 'absolute start-2 top-2 bg-af-surface']">{{ t('coquille.fenetre_apropos.exemple') }}</span>
                    <span class="absolute -bottom-5 start-3 grid size-12 place-items-center rounded-full bg-af-surface p-1 shadow-sm" aria-hidden="true">
                      <svg viewBox="0 0 48 48" class="size-10" v-html="s.badge" />
                    </span>
                  </figure>
                  <b class="block font-af-titre text-[18px]/[1.25] font-normal text-af-encre">{{ s.nom }}</b>
                  <small class="mt-0.5 block text-[14px]/[1.35] text-af-corps">{{ s.soutien }}</small>
                  <span class="mt-2 flex flex-wrap gap-1.5" aria-hidden="true">
                    <i v-for="l in s.liens" :key="l" :class="ROND_LIEN" :title="l"><svg viewBox="0 0 24 24" :class="TRAIT" class="size-4" v-html="ICONES_LIEN[l]" /></i>
                  </span>
                </li>
                <li>
                  <NuxtLink :to="v.vers" class="group block" @click="fermer">
                    <figure class="relative mb-[22px]">
                      <span class="grid aspect-[16/10] place-content-center justify-items-center gap-1.5 rounded-lg border-2 border-dashed border-af-chocolat bg-[#FBF4E4] px-2 text-center text-af-chocolat transition-colors duration-150 group-hover:bg-af-surface">
                        <svg viewBox="0 0 24 24" :class="TRAIT" class="size-[34px]" aria-hidden="true" v-html="ICONE_PHOTO_VIDE" />
                        <em class="text-[14px]/[1.3] font-semibold not-italic">{{ t('coquille.fenetre_apropos.place_photo') }}</em>
                      </span>
                      <span class="absolute -bottom-5 start-3 grid size-12 place-items-center rounded-full border-2 border-dashed border-af-chocolat bg-af-surface text-[12px] font-bold text-af-chocolat">{{ t('coquille.fenetre_apropos.vous') }}</span>
                    </figure>
                    <b class="block font-af-titre text-[18px]/[1.25] font-normal text-af-chocolat">{{ t('coquille.fenetre_apropos.votre_organisation') }}</b>
                    <small class="mt-0.5 block text-[14px] text-af-atone">{{ t('coquille.fenetre_apropos.place_soutien') }}</small>
                  </NuxtLink>
                </li>
              </ul>

              <!-- Option 2 : les partenaires, en logos. -->
              <ul v-else class="grid grid-cols-2 gap-px overflow-hidden rounded-lg border border-af-bordure bg-af-bordure sm:grid-cols-4">
                <li v-for="(p, i) in PARTENAIRES_EXEMPLE" v-show="tous || visible(i)" :key="p.nom" class="relative grid min-h-[150px] content-center justify-items-center gap-[3px] bg-af-surface px-2.5 pt-5 pb-4 text-center">
                  <i class="absolute end-2.5 top-2 text-[11px] text-af-atone">{{ t('coquille.fenetre_apropos.exemple').toLowerCase() }}</i>
                  <span class="mb-2 grid size-[60px] place-items-center" aria-hidden="true"><svg viewBox="0 0 48 48" class="size-[60px]" v-html="p.marque" /></span>
                  <b class="font-af-titre text-[17px]/[1.2] font-normal text-af-encre">{{ p.nom }}</b>
                  <small class="text-[12px] font-semibold tracking-wider text-af-corps uppercase">{{ p.domaine }}</small>
                  <span class="mt-2.5 flex flex-wrap justify-center gap-1.5" aria-hidden="true">
                    <i v-for="l in p.liens" :key="l" :class="ROND_LIEN" :title="l"><svg viewBox="0 0 24 24" :class="TRAIT" class="size-4" v-html="ICONES_LIEN[l]" /></i>
                  </span>
                </li>
                <li class="bg-[#FBF4E4]">
                  <NuxtLink :to="v.vers" class="grid h-full min-h-[150px] content-center justify-items-center gap-[3px] px-2.5 pt-5 pb-4 text-center text-af-chocolat transition-colors duration-150 hover:bg-[#F8EBCB]" @click="fermer">
                    <span class="mb-2 grid size-14 place-items-center rounded-full border-2 border-dashed border-af-chocolat bg-af-surface" aria-hidden="true">
                      <svg viewBox="0 0 24 24" :class="TRAIT" class="size-6" v-html="ICONE_PLUS_LOGO" />
                    </span>
                    <b class="font-af-titre text-[17px]/[1.2] font-normal">{{ t('coquille.fenetre_apropos.logo_ici') }}</b>
                    <small class="text-[12px] font-semibold">{{ t('coquille.fenetre_apropos.logo_aide') }}</small>
                  </NuxtLink>
                </li>
              </ul>

              <NuxtLink :to="v.vers" class="flex min-h-14 items-center gap-3.5 rounded-lg px-2 pe-5 text-af-surface transition-colors duration-150" :style="{ background: v.teinte }" @click="fermer">
                <span class="grid size-10 shrink-0 place-items-center rounded bg-af-surface" :style="{ color: v.teinte }">
                  <svg viewBox="0 0 24 24" :class="TRAIT" class="size-[22px]" aria-hidden="true" v-html="ICONES_VOIES[n]" />
                </span>
                <b class="flex-1 text-[16px] font-bold">{{ t(v.devenir) }}</b>
                <span class="text-[20px] text-af-or rtl:-scale-x-100" aria-hidden="true">→</span>
              </NuxtLink>
            </div>
          </article>

          <p class="text-center">
            <button type="button" :class="LIEN" @click="tous = !tous">{{ tous ? t('coquille.fenetre_apropos.revenir_semaine') : t('coquille.fenetre_apropos.voir_tous') }}</button>
          </p>
        </section>

        <!-- Questions fréquentes. -->
        <section :aria-labelledby="idFaq" class="grid items-start gap-[26px] pt-2 pb-1.5 md:grid-cols-[210px_1fr]">
          <div class="md:sticky md:top-[76px]">
            <span class="mb-3 grid size-16 place-items-center rounded-full bg-[#F8EBCB] pb-1 font-af-titre text-[44px]/[1] text-af-chocolat" aria-hidden="true">?</span>
            <p :class="SUR">{{ t('coquille.fenetre_apropos.faq_sur') }}</p>
            <h3 :id="idFaq" class="mt-1 mb-1.5 text-[25px]/[1.15] text-af-encre">{{ t('coquille.fenetre_apropos.faq_titre') }}</h3>
            <p class="text-[15px] text-af-corps">{{ t('coquille.fenetre_apropos.faq_sous') }}</p>
            <div class="mt-[18px] grid justify-items-start gap-2">
              <NuxtLink to="/a-propos/faq" class="rounded bg-af-chocolat px-4 py-2.5 text-[16px] font-bold text-af-surface hover:bg-af-tampon" @click="fermer">{{ t('coquille.fenetre_apropos.toutes_questions') }}</NuxtLink>
              <button type="button" :class="LIEN" class="text-start text-[14px]" @click="versContact">{{ t('coquille.fenetre_apropos.autre_question') }}</button>
            </div>
          </div>
          <ol class="grid gap-2.5">
            <li v-for="(q, i) in QUESTIONS" :key="q.cle" class="rounded-lg border transition-colors duration-200" :class="ouverte === i ? 'border-af-chocolat bg-[#FBF7EF]' : 'border-af-bordure bg-af-surface hover:border-[#C9B99E]'">
              <button type="button" class="flex w-full items-center gap-3.5 rounded-lg py-3.5 ps-3 pe-3.5 text-start text-af-encre focus-visible:outline-2 focus-visible:outline-af-chocolat" :aria-expanded="ouverte === i" :aria-controls="`${idFaq}-r${i}`" @click="ouverte = ouverte === i ? -1 : i">
                <span class="grid size-[42px] shrink-0 place-items-center rounded-full" :style="{ background: q.fond, color: q.encre }">
                  <svg viewBox="0 0 24 24" :class="TRAIT" class="size-[22px]" aria-hidden="true" v-html="ICONES_FAQ[i]" />
                </span>
                <span class="flex-1 font-af-titre text-[17px]/[1.3]">{{ t(`coquille.fenetre_apropos.faq.${q.cle}.q`) }}</span>
                <span class="relative size-[30px] shrink-0 rounded-full border transition-colors duration-200" :class="ouverte === i ? 'border-af-chocolat bg-af-chocolat' : 'border-af-bordure bg-af-surface'" aria-hidden="true">
                  <i class="absolute start-1/2 top-1/2 -ms-1.5 -mt-px h-0.5 w-3 rounded-sm" :class="ouverte === i ? 'bg-af-surface' : 'bg-af-chocolat'" />
                  <i class="absolute start-1/2 top-1/2 -ms-1.5 -mt-px h-0.5 w-3 rounded-sm transition-transform duration-200" :class="ouverte === i ? 'bg-af-surface' : 'rotate-90 bg-af-chocolat'" />
                </span>
              </button>
              <div v-show="ouverte === i" :id="`${idFaq}-r${i}`" class="ps-[68px] pe-5 pb-4">
                <p class="text-[15px]/[1.55] text-af-corps">{{ t(`coquille.fenetre_apropos.faq.${q.cle}.r`) }}</p>
                <NuxtLink v-if="q.vers" :to="q.vers" class="mt-2.5 inline-block rounded border border-af-chocolat bg-af-surface px-3 py-1.5 text-[14px] font-bold text-af-chocolat transition-colors duration-150 hover:bg-af-chocolat hover:text-af-surface" @click="fermer">
                  {{ t(`coquille.fenetre_apropos.faq.${q.cle}.geste`) }} →
                </NuxtLink>
              </div>
            </li>
          </ol>
        </section>

        <!-- Contact. -->
        <section id="a-propos-contact" ref="contact" class="scroll-mt-16 rounded-lg border border-af-bordure p-[18px]">
          <h3 class="mb-1.5 flex items-center gap-2.5 text-[21px]/[1.25] text-af-encre">
            <span class="grid size-8 place-items-center rounded-full bg-[#F8EBCB] text-af-chocolat" aria-hidden="true"><svg viewBox="0 0 24 24" :class="TRAIT" class="size-[19px]" v-html="ICONE_CONTACT" /></span>
            {{ t('coquille.fenetre_apropos.contact_titre') }}
          </h3>
          <p class="mb-3 text-[15px]">{{ t('coquille.fenetre_apropos.contact_chapeau') }} <a href="mailto:uafricas@gmail.com" class="font-bold text-af-chocolat underline underline-offset-[3px]">uafricas@gmail.com</a></p>
          <AProposFormulaireContact carnet />
        </section>
      </div>
    </dialog>
  </Teleport>
</template>

<script setup lang="ts">
import { MODULES_AFRICANS } from '~/utils/navigation-modules'
import {
  ICONE_CONTACT, ICONE_PHOTO_VIDE, ICONE_PLUS_LOGO, ICONES_FAQ, ICONES_LIEN, ICONES_VOIES,
  MEDAILLONS_VOIES, PARTENAIRES_EXEMPLE, SPONSORS_EXEMPLE,
} from '~/utils/aProposMaquette'

const { t } = useI18n()
const { aProposOuvert, aProposSection } = useAPropos()
const fenetre = ref<HTMLDialogElement | null>(null)
const contact = ref<HTMLElement | null>(null)
const idTitre = useId()
const idPart = useId()
const idFaq = useId()
const tous = ref(false)
const ouverte = ref(0)

const TRAIT = 'fill-none stroke-current [stroke-linecap:round] [stroke-linejoin:round] [stroke-width:1.7]'
const SUR = 'text-[12px] font-bold tracking-[.08em] text-af-chocolat uppercase'
const LIEN = 'py-1 font-bold text-af-chocolat underline underline-offset-[3px]'
const EX = 'rounded bg-af-sable px-[7px] py-px text-[11px] font-bold tracking-wide text-af-atone uppercase'
const TUILE = 'group flex w-full items-center gap-4 rounded-lg border border-af-bordure bg-af-surface py-2.5 ps-2.5 pe-4 text-start text-af-encre transition-colors duration-150 hover:bg-af-sable'
const ROND_LIEN = 'grid size-8 place-items-center rounded-full border border-af-bordure bg-af-surface text-af-corps'

/** Les six familles d'applications (couleurs et dessins de la maquette). */
const FAMILLES = [
  { icone: 'nid', clair: '#F3E1D3' }, { icone: 'decouvrir', clair: '#F8EBCB' }, { icone: 'loupe', clair: '#DDEBDA' },
  { icone: 'academie', clair: '#DFE0EE' }, { icone: 'atelier', clair: '#FBE3D5' }, { icone: 'micro', clair: '#EAD3BF' },
]
const nbApplications = MODULES_AFRICANS.reduce((n, m) => n + m.items.length, 0)

const VOIES = [
  { cle: 'sponsor', teinte: '#A74916', clair: '#F8EBCB', titre: 'coquille.fenetre_apropos.sponsors_titre', qui: 'coquille.fenetre_apropos.sponsors_qui', sous: 'coquille.fenetre_apropos.sponsors_sous', tous: 'coquille.fenetre_apropos.tous_sponsors', devenir: 'coquille.fenetre_apropos.devenir_sponsor', vers: '/devenir-partenaire?voie=sponsor' },
  { cle: 'technique', teinte: '#2B2D6E', clair: '#DFE0EE', titre: 'coquille.fenetre_apropos.tech_titre', qui: 'coquille.fenetre_apropos.tech_qui', sous: 'coquille.fenetre_apropos.tech_sous', tous: 'coquille.fenetre_apropos.tous_partenaires', devenir: 'coquille.fenetre_apropos.devenir_tech', vers: '/devenir-partenaire?voie=technique' },
]

const QUESTIONS = [
  { cle: 'q1', fond: '#DDEBDA', encre: '#1C8C1C', vers: '/a-propos/mission' },
  { cle: 'q2', fond: '#DFE0EE', encre: '#2B2D6E', vers: '/register' },
  { cle: 'q3', fond: '#F8EBCB', encre: '#A74916', vers: '' },
  { cle: 'q4', fond: '#F3E1D3', encre: '#8E2F1A', vers: '/afrodiapertise/conges' },
]

/** Trois organisations par semaine, à tour de rôle (même règle que la maquette). */
const semaine = Math.floor((Date.now() / 864e5 + 3) / 7)
function visible(i: number, n = 6) {
  const k = (semaine * 3) % n
  return (i - k + n) % n < 3
}

function fermer() {
  fenetre.value?.close()
}

function versContact() {
  const reduit = matchMedia('(prefers-reduced-motion: reduce)').matches
  contact.value?.scrollIntoView({ block: 'start', behavior: reduit ? 'auto' : 'smooth' })
  setTimeout(() => contact.value?.querySelector('input')?.focus({ preventScroll: true }), 450)
}

watch(aProposOuvert, async (ouvert) => {
  const d = fenetre.value
  if (!d) return
  if (!ouvert) { if (d.open) d.close(); return }
  if (!d.open) d.showModal()
  d.scrollTop = 0
  d.focus()
  if (aProposSection.value === 'partenaires') {
    await nextTick()
    document.getElementById('a-propos-partenaires')?.scrollIntoView({ block: 'start' })
  }
})
</script>
