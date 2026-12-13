<script setup lang="ts">
/**
 * Page publique des partenaires et bailleurs : les organisations dont la
 * demande a été acceptée, rangées par type de partenariat, et ce qu'apporte un
 * partenariat (page, publicités dans le fil). Remplace les logos fictifs de
 * `mocks/homepage`.
 */
import { usePartenariat, TYPES_PARTENARIAT, type PartenairePublic } from '~/composables/usePartenariat'

definePageMeta({ layout: false })
useHead({
  title: 'Partenaires et bailleurs | AfricanS',
  meta: [{
    name: 'description',
    content: 'Les organisations qui soutiennent AfricanS, et comment devenir partenaire ou bailleur de la plateforme.',
  }],
})

const { listerPartenaires } = usePartenariat()
const { data, status } = await useAsyncData('partenaires-publics', () => listerPartenaires())
const partenaires = computed<PartenairePublic[]>(() => data.value ?? [])

/** Groupes dans l'ordre des types ; un type inconnu tombe dans « Autres ». */
const groupes = computed(() => {
  const connus = TYPES_PARTENARIAT.map(t => ({
    cle: t.value,
    titre: t.value === 'Bailleur' ? 'Bailleurs de fonds' : `${t.label}s`,
    partenaires: partenaires.value.filter(p => p.type_partenariat === t.value),
  }))
  const autres = partenaires.value.filter(p => !TYPES_PARTENARIAT.some(t => t.value === p.type_partenariat))
  return [...connus, { cle: 'autres', titre: 'Autres partenaires', partenaires: autres }].filter(g => g.partenaires.length)
})

const APPORTS = [
  { icone: 'fa-solid fa-handshake', titre: 'Une place sur cette page', texte: 'Votre organisation, son logo et son lien, dès l’acceptation de la demande.' },
  { icone: 'fa-solid fa-bullhorn', titre: 'Des annonces dans le fil', texte: 'Un message, une image et un lien dans le fil d’actualité, relus par l’équipe, pour toute l’Afrique ou les pays de votre choix.' },
  { icone: 'fa-solid fa-chart-line', titre: 'Des chiffres simples', texte: 'Le nombre d’affichages et de clics de chaque annonce, dans votre espace.' },
]

const siteAffiche = (url: string) => url.replace(/^https?:\/\//, '').replace(/\/$/, '')
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'À propos', vers: '/a-propos' }, { libelle: 'Partenaires et bailleurs' }]">
        <template #action>
          <AfricansBouton icone="fa-solid fa-handshake" vers="/devenir-partenaire">Devenir partenaire</AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-12">
      <header class="max-w-prose">
        <h1 class="text-[32px]/[1.15] text-af-encre">Partenaires et bailleurs</h1>
        <p class="mt-3 text-[16px]/[1.5] text-af-corps">
          Institutions, fondations, entreprises et associations qui financent ou accompagnent AfricanS
          dans sa mission : relier l’Afrique, sa diaspora et ses amis autour de ses langues, de ses
          cultures et de son développement.
        </p>
      </header>

      <div v-if="status === 'pending'" class="grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
        <div v-for="n in 3" :key="n" class="h-44 animate-pulse rounded-lg bg-af-bordure" />
      </div>

      <template v-else-if="groupes.length">
        <section v-for="g in groupes" :key="g.cle" class="flex flex-col gap-4" :aria-labelledby="`groupe-${g.cle}`">
          <h2 :id="`groupe-${g.cle}`" class="text-[22px]/[1.3] text-af-encre">
            {{ g.titre }}
            <span class="text-[14px]/[1] font-normal tabular-nums text-af-atone">{{ g.partenaires.length }}</span>
          </h2>
          <div class="grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
            <article
              v-for="p in g.partenaires"
              :key="p.id"
              class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-5"
            >
              <div class="flex h-16 items-center">
                <img v-if="p.logo_url" :src="p.logo_url" :alt="`Logo de ${p.denomination}`" class="max-h-16 max-w-40 object-contain" />
                <span v-else class="grid size-14 place-items-center rounded-full bg-af-fond text-[20px] text-af-chocolat">
                  {{ p.denomination.charAt(0) }}
                </span>
              </div>
              <div>
                <h3 class="text-[18px]/[1.3] text-af-encre">{{ p.denomination }}</h3>
                <p class="text-[13px]/[1.4] text-af-atone">
                  {{ [p.type_organisation, [p.ville, p.pays].filter(Boolean).join(', ')].filter(Boolean).join(' · ') }}
                </p>
              </div>
              <p v-if="p.description" class="line-clamp-3 text-[14px]/[1.5] text-af-corps">{{ p.description }}</p>
              <a
                v-if="p.site_web"
                :href="p.site_web"
                target="_blank"
                rel="noopener noreferrer"
                class="mt-auto flex items-center gap-1.5 text-[14px]/[1.4] text-af-chocolat hover:underline"
              >
                <font-awesome-icon icon="fa-solid fa-globe" class="size-3.5" />{{ siteAffiche(p.site_web) }}
              </a>
            </article>
          </div>
        </section>
      </template>

      <div v-else class="rounded-lg border border-af-bordure bg-af-surface p-10 text-center">
        <p class="text-[16px]/[1.4] font-semibold text-af-encre">Les premiers partenaires arrivent</p>
        <p class="mx-auto mt-2 max-w-prose text-[14px]/[1.5] text-af-corps">
          Votre organisation soutient l’Afrique et sa diaspora ? Proposez un partenariat : l’équipe vous répond.
        </p>
      </div>

      <section class="flex flex-col gap-5 rounded-lg border border-af-bordure bg-af-surface p-6 sm:p-8" aria-labelledby="titre-apports">
        <h2 id="titre-apports" class="text-[22px]/[1.3] text-af-encre">Ce qu’apporte un partenariat</h2>
        <ul class="grid gap-5 md:grid-cols-3">
          <li v-for="a in APPORTS" :key="a.titre" class="flex gap-3">
            <font-awesome-icon :icon="a.icone" class="mt-1 size-5 shrink-0 text-af-chocolat" />
            <div>
              <p class="text-[16px]/[1.3] font-semibold text-af-encre">{{ a.titre }}</p>
              <p class="mt-1 text-[14px]/[1.5] text-af-corps">{{ a.texte }}</p>
            </div>
          </li>
        </ul>
        <div class="flex flex-wrap gap-3">
          <AfricansBouton icone="fa-solid fa-handshake" vers="/devenir-partenaire">Proposer un partenariat</AfricansBouton>
          <AfricansBouton variante="secondaire" vers="/mon-compte/partenariat">Mon espace partenaire</AfricansBouton>
        </div>
      </section>
    </div>
  </NuxtLayout>
</template>
