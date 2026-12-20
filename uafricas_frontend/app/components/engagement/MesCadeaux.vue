<script setup lang="ts">
/**
 * Mes cadeaux reçus et offerts : Tailwind v4 pur.
 *
 * Le **montant n'est affiché que sur le sens « offerts »** : l'offreur a le
 * droit de savoir ce qu'il a dépensé, le bénéficiaire ne voit jamais le prix
 * ligne à ligne. L'API applique déjà cette règle : le champ arrive à `null` sur
 * les cadeaux reçus, ce composant ne fait que ne pas la contredire.
 */
import { onMounted, ref } from 'vue'
import { useCadeaux, formaterMontant, type MonCadeau } from '~/composables/useCadeaux'

const { t } = useI18n()
const { formaterDate: formaterDateLocale, formaterNombre, localeIntl } = useFormatLocale()
const { listerMesCadeaux } = useCadeaux()

type Sens = 'recus' | 'offerts'

const sens = ref<Sens>('recus')
const cadeaux = ref<MonCadeau[]>([])
const total = ref(0)
const page = ref(1)
const chargement = ref(true)
const TAILLE = 10

const LIBELLE_FAMILLE: Record<string, string> = {
  codimoi: 'engagement.familles.codimoi',
  factcheck: 'engagement.familles.factcheck',
  biblio_humaine: 'engagement.familles.biblio_humaine',
  video: 'engagement.familles.video',
  fiche_pays: 'engagement.familles.fiche_pays',
  profil: 'engagement.familles.profil',
  chaine_tv: 'engagement.familles.chaine_tv',
  station_radio: 'engagement.familles.station_radio',
  emission_tele: 'engagement.familles.emission_tele',
  emission_radio: 'engagement.familles.emission_radio',
  episode_tele: 'engagement.familles.episode_tele',
  episode_radio: 'engagement.familles.episode_radio',
  personnalite_connue: 'engagement.familles.personnalite_connue',
  recette_culinaire: 'engagement.familles.recette_culinaire',
}

const charger = async (p = 1) => {
  chargement.value = true
  try {
    const res = await listerMesCadeaux(sens.value, p, TAILLE)
    cadeaux.value = res?.elements ?? []
    total.value = res?.total ?? 0
    page.value = res?.page ?? p
  } catch {
    cadeaux.value = []
    total.value = 0
  } finally {
    chargement.value = false
  }
}

const changerSens = (s: Sens) => {
  if (sens.value === s) return
  sens.value = s
  charger(1)
}

onMounted(() => charger(1))

const formaterDate = (iso: string) =>
  formaterDateLocale(iso, { day: '2-digit', month: 'short', year: 'numeric' })
</script>

<template>
  <section class="space-y-3">
    <header class="flex flex-wrap items-center justify-between gap-3">
      <h2 class="font-oswald text-xl font-bold text-af-encre">{{ t('engagement.mes_cadeaux.titre') }}</h2>
      <div class="inline-flex rounded-lg border border-af-bordure p-0.5 text-xs">
        <button
          type="button"
          class="cursor-pointer rounded-md px-3 py-1.5 font-medium transition-colors"
          :class="sens === 'recus' ? 'bg-custom-green text-white' : 'text-af-corps hover:bg-af-fond'"
          @click="changerSens('recus')"
        >
          {{ t('engagement.mes_cadeaux.recus') }}
        </button>
        <button
          type="button"
          class="cursor-pointer rounded-md px-3 py-1.5 font-medium transition-colors"
          :class="sens === 'offerts' ? 'bg-custom-green text-white' : 'text-af-corps hover:bg-af-fond'"
          @click="changerSens('offerts')"
        >
          {{ t('engagement.mes_cadeaux.offerts') }}
        </button>
      </div>
    </header>

    <div class="overflow-hidden rounded-lg border border-af-bordure bg-af-surface">
      <p v-if="chargement" class="px-5 py-8 text-center text-sm text-af-atone">
        <font-awesome-icon icon="fa-solid fa-spinner" class="animate-spin" />
        {{ t('commun.etats.chargement') }}
      </p>

      <p v-else-if="cadeaux.length === 0" class="px-5 py-8 text-center text-sm text-af-atone">
        {{ sens === 'recus'
          ? t('engagement.mes_cadeaux.aucun_recu')
          : t('engagement.mes_cadeaux.aucun_offert') }}
      </p>

      <ul v-else class="divide-y divide-af-bordure">
        <li
          v-for="c in cadeaux"
          :key="c.id"
          class="flex items-start justify-between gap-3 px-5 py-3.5"
        >
          <div class="flex min-w-0 items-start gap-3">
            <font-awesome-icon
              :icon="`fa-solid fa-${c.cadeau.icone || 'gift'}`"
              class="mt-0.5 shrink-0 text-lg text-custom-chocolat"
            />
            <div class="min-w-0">
              <p class="truncate text-sm font-medium text-af-encre">
                {{ c.cadeau.libelle }}
                <i18n-t scope="global"
                  :keypath="sens === 'recus' ? 'engagement.mes_cadeaux.de' : 'engagement.mes_cadeaux.a'"
                  tag="span"
                  class="font-normal text-af-atone"
                >
                  <template #nom>
                    <NuxtLink
                      :to="`/profil/${c.contrepartie.id}`"
                      class="transition hover:text-custom-chocolat"
                    >{{ c.contrepartie.nom_affiche }}</NuxtLink> <AfricansPointIdentification :membre="c.contrepartie.id" />
                  </template>
                </i18n-t>
              </p>
              <div class="mt-0.5 flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
                <span class="text-af-atone">{{ formaterDate(c.created_at) }}</span>
                <span class="rounded-full bg-af-fond px-2 py-0.5 text-af-corps">
                  {{ c.titre_cible || (LIBELLE_FAMILLE[c.type_objet] ? t(LIBELLE_FAMILLE[c.type_objet]!) : c.type_objet) }}
                </span>
                <span
                  v-if="c.mode === 'points'"
                  class="rounded-full bg-af-indigo/10 px-2 py-0.5 text-af-indigo"
                >{{ t('engagement.mes_cadeaux.en_points') }}</span>
                <!-- Le membre doit pouvoir distinguer, ligne à ligne, ce que la
                     purge de fin de phase de test lui retirera. -->
                <span
                  v-if="c.simule"
                  class="rounded-full bg-af-or/15 px-2 py-0.5 text-af-chocolat"
                  :title="t('engagement.mes_cadeaux.simule_titre')"
                >{{ t('engagement.mes_cadeaux.simule') }}</span>
              </div>
              <em v-if="c.message" class="mt-1 block truncate text-xs text-af-atone">
                « {{ c.message }} »
              </em>
            </div>
          </div>

          <div class="shrink-0 ps-2 text-end">
            <span class="font-oswald text-base font-bold text-custom-green">+{{ formaterNombre(c.points) }}</span>
            <span
              v-if="c.montant !== null"
              class="block text-[11px] text-af-atone"
            >{{ formaterMontant(c.montant, undefined, localeIntl) }}</span>
          </div>
        </li>
      </ul>

      <div
        v-if="total > TAILLE"
        class="flex items-center justify-between border-t border-af-bordure px-5 py-3"
      >
        <button
          type="button"
          class="cursor-pointer text-sm text-af-atone transition hover:text-af-encre disabled:opacity-40"
          :disabled="page <= 1"
          @click="charger(page - 1)"
        >
          <font-awesome-icon icon="fa-solid fa-chevron-left" /> {{ t('commun.actions.precedent') }}
        </button>
        <span class="text-xs text-af-atone">
          {{ t('commun.compteurs.page_sur', { page, total: Math.max(1, Math.ceil(total / TAILLE)) }) }}
        </span>
        <button
          type="button"
          class="cursor-pointer text-sm text-af-atone transition hover:text-af-encre disabled:opacity-40"
          :disabled="page >= Math.ceil(total / TAILLE)"
          @click="charger(page + 1)"
        >
          {{ t('commun.actions.suivant') }} <font-awesome-icon icon="fa-solid fa-chevron-right" />
        </button>
      </div>
    </div>
  </section>
</template>
