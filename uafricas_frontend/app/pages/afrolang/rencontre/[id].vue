<script setup lang="ts">
import { useUserStore } from '~/stores/user'
import {
  OUVERTURE_AVANT_MIN,
  lireCodeRencontre,
  messageErreurRencontre,
  type Rencontre,
} from '~/composables/useRencontres'

/**
 * Une rencontre AfroLang (étape 2, migration 79) : l'adresse que le guide
 * partage, et celle où mène « Entrer » sur la page d'une langue. On y réserve,
 * on y rend sa place, on y entre : le serveur vérifie la place et rend le jeton
 * de la salle privée qui porte la rencontre.
 */
definePageMeta({ layout: false })

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { lire, reserver, rendre, annuler, entrer } = useRencontres()
const { formaterDate } = useFormatLocale()

useHead({ title: () => `${t('afrolang.rencontre.titre_page')} - AfricanS` })

const id = computed(() => String(route.params.id))
const r = ref<Rencontre | null>(null)
const etat = ref<'chargement' | 'pret' | 'introuvable' | 'erreur'>('chargement')
const message = ref('')
const occupe = ref(false)
const code = ref('')
const lien = ref('')
const copie = ref('')
const maintenant = ref(Date.now())
let minuterie: ReturnType<typeof setInterval> | null = null

const connecte = computed(() => userStore.isAuthenticated)
const libres = computed(() => (r.value ? Math.max(0, r.value.places - r.value.pris) : 0))
const ouverte = computed(() => !!r.value && maintenant.value >= r.value.debut - OUVERTURE_AVANT_MIN * 60_000)
const close = computed(() => !!r.value && (r.value.annulee || r.value.finie))
const quand = computed(() => r.value
  ? formaterDate(r.value.debut, { weekday: 'long', day: 'numeric', month: 'long', hour: '2-digit', minute: '2-digit' })
  : '')

const charger = async () => {
  try {
    r.value = await lire(id.value)
    etat.value = 'pret'
  }
  catch (e) {
    const statut = (e as { statusCode?: number, status?: number })?.statusCode ?? (e as { status?: number })?.status
    etat.value = statut === 404 ? 'introuvable' : 'erreur'
  }
}

onMounted(async () => {
  lien.value = `${window.location.origin}/afrolang/rencontre/${id.value}`
  code.value = lireCodeRencontre(id.value)
  minuterie = setInterval(() => { maintenant.value = Date.now() }, 30_000)
  await charger()
})
onBeforeUnmount(() => { if (minuterie) clearInterval(minuterie) })

const agir = async (geste: () => Promise<unknown>, recharger = true) => {
  if (occupe.value) return
  occupe.value = true
  message.value = ''
  try {
    await geste()
    if (recharger) await charger()
  }
  catch (e) {
    message.value = messageErreurRencontre(e) || t('commun.etats.erreur_generique')
  }
  finally {
    occupe.value = false
  }
}

const seConnecter = () => redirigerVersConnexion(route.fullPath)

const onEntrer = () => {
  if (!connecte.value) return seConnecter()
  return agir(async () => { await router.push(await entrer(id.value)) }, false)
}
const onReserver = () => {
  if (!connecte.value) return seConnecter()
  return agir(() => reserver(id.value))
}
const onRendre = () => agir(() => rendre(id.value))
const onAnnuler = () => {
  if (!window.confirm(t('afrolang.rencontre.annuler_confirmer'))) return
  return agir(() => annuler(id.value))
}

const copier = async (texte: string, quoi: string) => {
  try {
    await navigator.clipboard.writeText(texte)
    copie.value = quoi
    setTimeout(() => { if (copie.value === quoi) copie.value = '' }, 2000)
  }
  catch { /* presse-papiers refusé : le texte reste sélectionnable */ }
}
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Afrolang', vers: '/afrolang' }, { libelle: t('afrolang.rencontre.titre_page') }]" />
    </template>

    <div class="mx-auto flex max-w-2xl flex-col gap-6">
      <p v-if="etat === 'chargement'" class="py-8 text-af-atone">{{ t('commun.etats.chargement') }}</p>

      <div v-else-if="etat === 'introuvable'" class="flex flex-col items-start gap-4 py-8">
        <h1 class="text-[28px]/[1.15] text-af-encre">{{ t('afrolang.rencontre.introuvable') }}</h1>
        <AfricansBouton variante="secondaire" vers="/afrolang">{{ t('afrolang.rencontre.retour_afrolang') }}</AfricansBouton>
      </div>

      <div v-else-if="etat === 'erreur' || !r" role="alert" class="flex flex-wrap items-center gap-4 py-8 text-af-corps">
        {{ t('commun.etats.erreur_chargement') }}
        <AfricansBouton variante="secondaire" icone="fa-solid fa-rotate-right" @click="charger()">
          {{ t('commun.actions.reessayer') }}
        </AfricansBouton>
      </div>

      <template v-else>
        <header class="flex flex-col gap-2">
          <p class="flex flex-wrap items-center gap-x-3 gap-y-1 text-[15px] text-af-atone">
            <NuxtLink :to="`/afrolang#/langue/${r.code}`" class="font-semibold text-af-chocolat hover:underline">{{ r.langue }}</NuxtLink>
            <span>{{ t(`afrolang.rencontre.types.${r.type}`) }}</span>
            <span v-if="r.pour">{{ t(`afrolang.rencontre.pour.${r.pour}`) }}</span>
            <span v-if="r.prive" class="flex items-center gap-1">
              <font-awesome-icon icon="fa-solid fa-lock" class="h-3 w-3" aria-hidden="true" />{{ t('afrolang.rencontre.avec_code') }}
            </span>
          </p>
          <h1 class="text-[28px]/[1.15] text-af-encre sm:text-[36px]/[1.15]">{{ r.titre }}</h1>
          <p class="text-[17px]/[1.5] text-af-corps first-letter:uppercase">
            {{ quand }} · {{ t('afrolang.rencontre.duree', { n: r.duree }) }} · {{ r.niveau }}
          </p>
        </header>

        <dl class="grid grid-cols-1 gap-4 rounded-lg border border-af-bordure bg-af-surface p-4 sm:grid-cols-2">
          <div class="flex items-center gap-3">
            <img v-if="r.guide_photo" :src="r.guide_photo" alt="" class="h-10 w-10 rounded-full object-cover">
            <span v-else class="flex h-10 w-10 items-center justify-center rounded-full bg-af-fond text-af-chocolat" aria-hidden="true">
              <font-awesome-icon icon="fa-solid fa-user" />
            </span>
            <div>
              <dt class="text-[13px] text-af-atone">{{ t('afrolang.rencontre.guide') }}</dt>
              <dd class="font-semibold text-af-encre">{{ r.guide }}</dd>
            </div>
          </div>
          <div>
            <dt class="text-[13px] text-af-atone">{{ t('afrolang.rencontre.places_titre') }}</dt>
            <dd class="font-semibold tabular-nums text-af-encre">
              {{ libres ? t('afrolang.rencontre.places', { n: libres }, libres) : t('afrolang.rencontre.complet') }}
            </dd>
          </div>
        </dl>

        <p v-if="r.pour === 'enfants'" class="text-[15px]/[1.5] text-af-corps">{{ t('afrolang.rencontre.enfants_note') }}</p>

        <!-- Rencontre finie ou annulée -->
        <p v-if="close" class="text-[17px] text-af-encre" role="status">
          {{ r.annulee ? t('afrolang.rencontre.annulee') : t('afrolang.rencontre.finie') }}
        </p>

        <!-- Le guide : le lien et le code à donner, entrer, annuler -->
        <section v-else-if="r.suis_guide" class="flex flex-col gap-4">
          <div v-if="r.prive" class="rounded-lg border border-af-bordure bg-af-surface p-4">
            <p class="text-[13px] text-af-atone">{{ t('afrolang.rencontre.code_a_donner') }}</p>
            <template v-if="code">
              <p class="flex flex-wrap items-center gap-3">
                <span class="font-mono text-[28px] tracking-[0.2em] text-af-encre">{{ code }}</span>
                <button type="button" class="text-af-chocolat hover:underline" @click="copier(code, 'code')">
                  {{ copie === 'code' ? t('afrolang.rencontre.copie') : t('afrolang.rencontre.copier') }}
                </button>
              </p>
              <p class="mt-1 text-[14px] text-af-atone">{{ t('afrolang.rencontre.code_une_fois') }}</p>
            </template>
            <p v-else class="text-[15px]/[1.5] text-af-corps">{{ t('afrolang.rencontre.code_perdu') }}</p>
          </div>
          <div class="rounded-lg border border-af-bordure bg-af-surface p-4">
            <p class="text-[13px] text-af-atone">{{ t('afrolang.rencontre.lien_a_donner') }}</p>
            <p class="flex flex-wrap items-center gap-3">
              <span class="break-all text-af-encre">{{ lien }}</span>
              <button type="button" class="text-af-chocolat hover:underline" @click="copier(lien, 'lien')">
                {{ copie === 'lien' ? t('afrolang.rencontre.copie') : t('afrolang.rencontre.copier') }}
              </button>
            </p>
          </div>
          <div class="flex flex-wrap gap-3">
            <AfricansBouton icone="fa-solid fa-door-open" :desactive="occupe" @click="onEntrer">{{ t('afrolang.rencontre.entrer') }}</AfricansBouton>
            <AfricansBouton variante="secondaire" :desactive="occupe" @click="onAnnuler">{{ t('afrolang.rencontre.annuler') }}</AfricansBouton>
          </div>
        </section>

        <!-- Les autres : réserver, rendre sa place, entrer -->
        <section v-else class="flex flex-col gap-3">
          <p v-if="r.ma_place" class="flex items-center gap-2 text-af-encre" role="status">
            <font-awesome-icon icon="fa-solid fa-circle-check" class="text-af-vert" aria-hidden="true" />
            {{ t('afrolang.rencontre.place_gardee') }}
          </p>
          <div class="flex flex-wrap items-center gap-3">
            <template v-if="!connecte">
              <AfricansBouton @click="seConnecter">{{ t('afrolang.rencontre.connecter') }}</AfricansBouton>
            </template>
            <template v-else-if="r.ma_place">
              <AfricansBouton icone="fa-solid fa-door-open" :desactive="occupe || !ouverte" @click="onEntrer">{{ t('afrolang.rencontre.entrer') }}</AfricansBouton>
              <AfricansBouton variante="secondaire" :desactive="occupe" @click="onRendre">{{ t('afrolang.rencontre.rendre') }}</AfricansBouton>
            </template>
            <template v-else-if="r.prive">
              <AfricansBouton vers="/afrolang/rencontre">{{ t('afrolang.rencontre.code_titre') }}</AfricansBouton>
            </template>
            <template v-else-if="libres">
              <AfricansBouton v-if="ouverte" icone="fa-solid fa-door-open" :desactive="occupe" @click="onEntrer">{{ t('afrolang.rencontre.entrer') }}</AfricansBouton>
              <AfricansBouton v-else :desactive="occupe" @click="onReserver">{{ t('afrolang.rencontre.reserver') }}</AfricansBouton>
            </template>
          </div>
          <p v-if="connecte && r.ma_place && !ouverte" class="text-[15px] text-af-atone">{{ t('afrolang.rencontre.ouvre_avant') }}</p>
        </section>

        <p v-if="message" class="text-af-faux" role="alert">{{ message }}</p>

        <NuxtLink :to="`/afrolang#/langue/${r.code}`" class="self-start text-af-chocolat hover:underline">
          {{ t('afrolang.rencontre.retour_langue', { langue: r.langue }) }}
        </NuxtLink>
      </template>
    </div>
  </NuxtLayout>
</template>
