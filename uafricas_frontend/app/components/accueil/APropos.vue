<template>
  <!-- Les paliers suivent la largeur de la COLONNE (`@container`), pas celle de
       l'écran : elle va de 210 px sur téléphone à plus de 700 px sur bureau. -->
  <section
    id="a-propos"
    :aria-labelledby="dansFenetre ? undefined : 'titre-a-propos'"
    class="@container"
    :class="!dansFenetre && 'scroll-mt-[calc(var(--spacing-af-barre)+1rem)] border-t border-af-encre pt-8'"
  >
    <h2 v-if="!dansFenetre" id="titre-a-propos" class="text-[22px]/[1.15] text-af-encre @md:text-[28px]/[1.15]">
      {{ t('accueil.a_propos.titre') }}
    </h2>

    <div class="divide-y divide-af-bordure" :class="!dansFenetre && 'mt-4'">
      <div :class="BLOC">
        <h3 :class="TITRE">{{ t('accueil.decouvrir.mission.titre') }}</h3>
        <div class="min-w-0">
          <p class="text-[18px]/[1.45] break-words text-af-encre">{{ t('accueil.decouvrir.mission.description') }}</p>
          <NuxtLink
            to="/a-propos/mission"
            :class="LIEN"
            :aria-label="`${t('commun.actions.en_savoir_plus')} : ${t('accueil.decouvrir.mission.titre')}`"
          >
            {{ t('commun.actions.en_savoir_plus') }}
          </NuxtLink>
        </div>
      </div>

      <div :class="BLOC">
        <h3 :class="TITRE">{{ t('accueil.decouvrir.gouvernance.titre') }}</h3>
        <div class="min-w-0">
          <p :class="TEXTE">{{ t('accueil.decouvrir.gouvernance.description') }}</p>
          <NuxtLink
            to="/universite/gouvernance"
            :class="LIEN"
            :aria-label="`${t('commun.actions.en_savoir_plus')} : ${t('accueil.decouvrir.gouvernance.titre')}`"
          >
            {{ t('commun.actions.en_savoir_plus') }}
          </NuxtLink>
        </div>
      </div>

      <div :class="BLOC">
        <h3 id="a-propos-partenaires" :class="TITRE" class="scroll-mt-4">{{ t('accueil.decouvrir.partenaires.titre') }}</h3>
        <div class="min-w-0">
          <p :class="TEXTE">
            {{ partenaires.length ? t('accueil.decouvrir.partenaires.description') : t('accueil.a_propos.partenaires_vide') }}
          </p>
          <ul v-if="partenaires.length" class="mt-4 flex flex-wrap gap-3">
            <li
              v-for="p in partenaires.slice(0, PARTENAIRES_VISIBLES)"
              :key="p.id"
              class="flex max-w-full items-center gap-3 rounded border border-af-bordure bg-af-surface px-3 py-2"
            >
              <img v-if="p.logo_url" :src="p.logo_url" alt="" class="h-9 max-w-20 shrink-0 object-contain">
              <span class="min-w-0 text-[14px]/[1.3] font-semibold break-words text-af-encre">{{ p.denomination }}</span>
            </li>
          </ul>
          <div class="flex flex-wrap gap-x-6">
            <NuxtLink to="/devenir-partenaire" :class="LIEN">{{ t('coquille.pied.devenir_partenaire') }}</NuxtLink>
            <NuxtLink
              v-if="partenaires.length"
              to="/a-propos/partenaires"
              :class="LIEN"
              :aria-label="`${t('commun.actions.voir_tout')} : ${t('accueil.decouvrir.partenaires.titre')}`"
            >
              {{ t('commun.actions.voir_tout') }}
            </NuxtLink>
          </div>
        </div>
      </div>

      <div :class="BLOC">
        <h3 :class="TITRE">{{ t('accueil.decouvrir.faq.titre') }}</h3>
        <div class="min-w-0">
          <details v-for="q in QUESTIONS" :key="q" class="group border-b border-af-bordure">
            <summary class="flex cursor-pointer list-none items-start justify-between gap-3 py-3 text-[16px]/[1.4] font-semibold text-af-encre transition-colors hover:text-af-chocolat focus-visible:outline-2 focus-visible:outline-af-chocolat [&::-webkit-details-marker]:hidden">
              <span class="min-w-0 break-words">{{ t(`apropos.faq.${q}.question`) }}</span>
              <font-awesome-icon
                icon="fa-solid fa-chevron-down"
                class="mt-1 size-3.5 shrink-0 text-af-chocolat transition-transform group-open:rotate-180 motion-reduce:transition-none"
              />
            </summary>
            <p class="pb-4 text-[14px]/[1.5] break-words text-af-corps">{{ t(`apropos.faq.${q}.reponse`) }}</p>
          </details>
          <NuxtLink to="/a-propos/faq" :class="LIEN">{{ t('apropos.contact.voir_faq') }}</NuxtLink>
        </div>
      </div>

      <div :class="BLOC">
        <h3 :class="TITRE">{{ t('accueil.decouvrir.contact.titre') }}</h3>
        <div class="min-w-0">
          <p :class="TEXTE">{{ t('accueil.decouvrir.contact.description') }}</p>
          <a href="mailto:uafricas@gmail.com" :class="LIEN" class="break-all">uafricas@gmail.com</a>
          <AProposFormulaireContact class="mt-5" />
        </div>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
/**
 * « À propos d'AfricanS » : le contenu de la fenêtre du même nom (maquette du
 * fil v2, § 10.3), ouverte depuis le pied de la colonne de gauche. La page
 * `/decouvrir` présente la plateforme plus longuement.
 */
defineProps<{ dansFenetre?: boolean }>()
import { usePartenariat } from '~/composables/usePartenariat'

const { t } = useI18n()

const BLOC = 'grid gap-3 py-6 @xl:grid-cols-[10rem_minmax(0,1fr)] @xl:gap-8'
const TITRE = 'min-w-0 text-[18px]/[1.3] break-words text-af-encre'
const TEXTE = 'text-[16px]/[1.5] break-words text-af-corps'
const LIEN = 'mt-3 inline-block text-[14px]/[1.4] font-semibold text-af-chocolat underline-offset-4 hover:underline'

const PARTENAIRES_VISIBLES = 6
// Présentation, inscription, gratuité, échanges : les partenaires, la
// gouvernance et le contact ont déjà leur bloc.
const QUESTIONS = ['q1', 'q2', 'q7', 'q4']

// Chargés côté navigateur, sans retarder le fil ; en échec, le bloc reste
// affiché avec l'invitation à devenir partenaire.
const { listerPartenaires } = usePartenariat()
const { data } = useAsyncData(
  'partenaires-accueil',
  () => listerPartenaires().catch(() => null),
  { server: false, lazy: true },
)
const partenaires = computed(() => data.value ?? [])
</script>
