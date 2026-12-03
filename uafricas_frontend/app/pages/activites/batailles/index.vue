<script setup lang="ts">
/**
 * Les batailles photo « Qui l'emporte ? » (feature 016), dans le gabarit de
 * l'arène : l'en-tête montre le face-à-face de la bataille la plus avancée,
 * puis les batailles en jeu, puis le hall des champions.
 */
import type { BatailleListeeAPI, BataillePubliqueAPI } from '~/composables/useJeuFil'
import { lireErreurJeuFil, tempsRestant } from '~/composables/useJeuFil'
import { urlMedia } from '~/utils/media'
import { libelleProjet } from '~/utils/projetsAfricans'

definePageMeta({ layout: false })
useHead({ title: 'Qui l\'emporte ? | Activités | AfricanS' })

const { listerBatailles, obtenirBataille } = useJeuFil()

const batailles = ref<BatailleListeeAPI[]>([])
const chargement = ref(true)
const erreur = ref('')
/** Bataille mise en scène dans l'en-tête : celle dont la manche est la plus avancée. */
const vedette = ref<BataillePubliqueAPI | null>(null)
/** Champion de chaque bataille terminée (lu bataille par bataille, 6 au plus). */
const champions = ref<{ id: string, titre: string, champion: BataillePubliqueAPI['champion'] }[]>([])

const enCours = computed(() => batailles.value.filter(b => b.etat === 'publiee'))
const terminees = computed(() => batailles.value.filter(b => b.etat === 'terminee'))

const manche = computed(() => vedette.value?.carte?.manche ?? null)
const imagesEnTete = computed(() =>
  manche.value
    ? [urlMedia(manche.value.tenant.vignette_url), urlMedia(manche.value.challenger.vignette_url)].filter((x): x is string => !!x)
    : ['/medias-jeu/culture/thieboudienne.jpg', '/medias-jeu/culture/jollof.jpg'],
)

onMounted(async () => {
  try {
    batailles.value = await listerBatailles()
  }
  catch (e) {
    erreur.value = lireErreurJeuFil(e).message
  }
  finally {
    chargement.value = false
  }
  const premiere = [...enCours.value].sort((a, b) => (b.manche_numero ?? 0) - (a.manche_numero ?? 0))[0]
  if (premiere) obtenirBataille(premiere.id).then((b) => { vedette.value = b ?? null }).catch(() => {})
  Promise.all(terminees.value.slice(0, 6).map(b =>
    obtenirBataille(b.id).then(d => ({ id: b.id, titre: b.titre, champion: d?.champion ?? null })).catch(() => null),
  )).then((l) => { champions.value = l.filter((x): x is NonNullable<typeof x> => !!x) })
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Qui l\'emporte ?' }]" />
    </template>

    <template #rail>
      <JeuRailAffrontements actuel="/activites/batailles" :astuces="['Votez à chaque manche : la photo qui l\'emporte reste en lice.', 'Votre voix compte si votre compte existait à l\'ouverture de la bataille.', 'La dernière photo debout est sacrée championne du thème.']" />
    </template>

    <div class="flex flex-col gap-10 pb-24">
      <JeuEnTeteJeu
        :sur-titre="vedette && manche ? `Bataille en cours · manche ${manche.numero}` : 'Batailles photo'"
        titre="Qui l'emporte ?"
        :accroche="vedette ? vedette.bataille.question : 'Deux photos, un vote : la gagnante garde sa place et affronte la suivante.'"
        :images="imagesEnTete"
        :regles="['Deux photos', 'Un vote', 'La gagnante reste']"
        :stats="[
          { valeur: enCours.length, libelle: enCours.length > 1 ? 'batailles en jeu' : 'bataille en jeu' },
          { valeur: terminees.length, libelle: terminees.length > 1 ? 'champions sacrés' : 'champion sacré' },
          ...(manche ? [{ valeur: tempsRestant(manche.echeance_at), libelle: 'fin de manche' }] : []),
        ]"
      >
        <template v-if="vedette" #action>
          <JeuBoutonJeu icone="fa-solid fa-check" :vers="`/activites/batailles/${vedette.bataille.id}`">
            {{ vedette.carte?.mon_vote ? 'Voir la manche' : 'Voter maintenant' }}
          </JeuBoutonJeu>
        </template>
        <template v-if="manche" #scene>
          <NuxtLink :to="`/activites/batailles/${vedette!.bataille.id}`" class="relative grid w-full grid-cols-2 gap-2" aria-label="Ouvrir la manche en cours">
            <figure
              v-for="(photo, i) in [manche.tenant, manche.challenger]"
              :key="photo.photo_id"
              class="relative m-0 aspect-[4/5] overflow-hidden rounded-[14px] border-[3px] border-white"
            >
              <img :src="urlMedia(photo.vignette_url) ?? ''" :alt="photo.libelle" class="size-full object-cover">
              <span v-if="i === 0" class="absolute top-2 left-2 rounded-full bg-af-or px-2 py-0.5 text-[11px] font-extrabold text-[#3a2200]">
                <font-awesome-icon icon="fa-solid fa-crown" /> tenant · {{ photo.serie }} manche{{ photo.serie > 1 ? 's' : '' }}
              </span>
              <figcaption class="absolute inset-x-0 bottom-0 bg-linear-to-t from-black/80 to-transparent p-2 text-[12.5px] font-bold">{{ photo.libelle }}</figcaption>
            </figure>
            <span class="absolute top-1/2 left-1/2 grid size-13 -translate-1/2 place-items-center rounded-full border-4 border-white bg-af-orange text-[17px] font-extrabold text-af-encre" aria-hidden="true">VS</span>
          </NuxtLink>
        </template>
      </JeuEnTeteJeu>

      <p v-if="erreur" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>

      <section class="flex flex-col gap-4" aria-labelledby="titre-en-jeu">
        <h2 id="titre-en-jeu" class="flex items-center gap-2 text-[20px]/[1.3] font-extrabold text-af-encre">
          <span v-if="enCours.length" class="size-2.5 animate-pulse rounded-full bg-af-live" aria-hidden="true" />
          En jeu maintenant
        </h2>
        <div v-if="chargement" class="grid gap-4 sm:grid-cols-2">
          <div v-for="i in 2" :key="i" class="h-60 animate-pulse rounded-[18px] bg-af-bordure" />
        </div>
        <JeuEtatVide
          v-else-if="!enCours.length"
          titre="Pas de bataille en ce moment… le griot s'ennuie."
          texte="La prochaine arrive bientôt. En attendant, revoyez les champions ou tentez un autre jeu."
        >
          <JeuBoutonJeu v-if="champions.length" icone="fa-solid fa-crown" vers="#champions">Voir les champions</JeuBoutonJeu>
          <JeuBoutonJeu variante="contour" icone="fa-solid fa-gamepad" vers="/activites">Autres jeux</JeuBoutonJeu>
        </JeuEtatVide>
        <ul v-else class="grid gap-4 sm:grid-cols-2" role="list">
          <li v-for="b in enCours" :key="b.id">
            <NuxtLink
              :to="`/activites/batailles/${b.id}`"
              class="group flex h-full flex-col overflow-hidden rounded-[18px] border-2 border-af-encre/10 bg-af-surface shadow-[0_6px_0_rgb(0_0_0/0.08)] transition hover:-translate-y-1 active:translate-y-1 active:shadow-[0_2px_0_rgb(0_0_0/0.08)] motion-reduce:transition-none"
            >
              <div class="relative grid h-40 grid-cols-2 gap-0.5 bg-af-encre">
                <img v-for="(v, i) in b.vignettes.slice(0, 2)" :key="i" :src="urlMedia(v) ?? ''" alt="" loading="lazy" class="size-full object-cover" :class="b.vignettes.length === 1 ? 'col-span-2' : ''">
                <span v-if="b.vignettes.length > 1" class="absolute top-1/2 left-1/2 grid size-10 -translate-1/2 place-items-center rounded-full bg-af-orange text-[12px] font-extrabold text-af-encre ring-4 ring-af-surface" aria-hidden="true">VS</span>
                <span v-if="b.manche_numero" class="absolute top-2.5 left-2.5 rounded-full bg-white/90 px-2.5 py-1 text-[11px] font-extrabold text-af-encre uppercase">Manche {{ b.manche_numero }}</span>
              </div>
              <div class="flex flex-1 flex-col gap-1 p-4">
                <span class="text-[17px]/[1.25] font-extrabold text-af-encre">{{ b.titre }}</span>
                <span class="text-[13.5px]/[1.45] text-af-corps">{{ b.question }}</span>
                <span class="mt-auto flex items-center justify-between gap-2 pt-3">
                  <span class="text-[12.5px] font-semibold text-af-atone">
                    {{ b.photos }} photos<template v-if="b.projet_servi"> · {{ libelleProjet(b.projet_servi) }}</template>
                  </span>
                  <span class="inline-flex items-center gap-1.5 text-[13px] font-extrabold text-af-chocolat transition group-hover:translate-x-0.5">Voter <font-awesome-icon icon="fa-solid fa-arrow-right" /></span>
                </span>
              </div>
            </NuxtLink>
          </li>
        </ul>
      </section>

      <section v-if="terminees.length" id="champions" class="flex scroll-mt-24 flex-col gap-4" aria-labelledby="titre-champions">
        <h2 id="titre-champions" class="flex items-center gap-2 text-[20px]/[1.3] font-extrabold text-af-encre">
          <font-awesome-icon icon="fa-solid fa-trophy" class="text-af-or" />
          Hall des champions
        </h2>
        <ol class="grid gap-3 sm:grid-cols-2" role="list">
          <li v-for="b in terminees" :key="b.id">
            <NuxtLink
              :to="`/activites/batailles/${b.id}`"
              class="flex items-center gap-3 rounded-[16px] border border-af-bordure bg-af-surface p-2.5 pr-4 transition hover:border-af-chocolat/50 hover:shadow-md"
            >
              <span class="relative shrink-0">
                <img
                  :src="urlMedia(champions.find(c => c.id === b.id)?.champion?.vignette_url ?? b.vignettes[0]) ?? ''"
                  alt=""
                  class="size-16 rounded-xl object-cover"
                  loading="lazy"
                >
                <span class="absolute -top-2 -right-2 grid size-7 place-items-center rounded-full bg-af-or text-[12px] text-[#3a2200] ring-2 ring-af-surface" aria-hidden="true">
                  <font-awesome-icon icon="fa-solid fa-crown" />
                </span>
              </span>
              <span class="flex min-w-0 flex-col">
                <span class="truncate text-[15px] font-extrabold text-af-encre">
                  {{ champions.find(c => c.id === b.id)?.champion?.libelle ?? b.titre }}
                </span>
                <span class="truncate text-[12.5px] text-af-atone">
                  {{ b.titre }}
                  <template v-if="champions.find(c => c.id === b.id)?.champion"> · {{ champions.find(c => c.id === b.id)!.champion!.serie }} manches gagnées</template>
                </span>
              </span>
            </NuxtLink>
          </li>
        </ol>
      </section>
    </div>
  </NuxtLayout>
</template>
