<template>
  <!-- « Aujourd'hui pour vous » (note v2, partie 12) : la date, trois encarts
       du jour plus ceux qu'on a épinglés, « Régler ». Le seul bouton plein de
       la colonne est « Relever le défi » ; les autres ont un cadre. -->
  <section :aria-labelledby="idTitre" class="grid gap-3">
    <header class="flex items-start justify-between gap-3">
      <div>
        <p class="text-[13px] text-af-atone first-letter:uppercase">{{ dateDuJour }}</p>
        <h2 :id="idTitre" class="text-[20px]/[1.2] text-af-encre">{{ t('accueil.aujourdhui.titre') }}</h2>
      </div>
      <button
        v-if="userStore.isAuthenticated"
        type="button"
        class="inline-flex min-h-9 items-center gap-1.5 rounded border border-af-bordure px-3 text-[13px] font-semibold text-af-encre hover:border-af-chocolat"
        :aria-expanded="reglageOuvert"
        :aria-controls="idReglage"
        @click="ouvrirReglage"
      >
        <font-awesome-icon icon="fa-solid fa-sliders" class="size-3.5" aria-hidden="true" />
        {{ t('accueil.aujourdhui.regler') }}
      </button>
    </header>

    <!-- Régler : le pays où l'on vit, et pour chaque encart son rythme. -->
    <div v-if="reglageOuvert" :id="idReglage" class="rounded-lg border border-af-bordure bg-af-surface p-4">
      <label class="grid gap-1 text-[13px] font-semibold text-af-encre">
        {{ t('accueil.aujourdhui.pays') }}
        <select :value="donnees?.pays_residence?.id ?? ''" class="min-h-10 rounded border border-af-bordure bg-af-surface px-2 font-normal" @change="changerPays(($event.target as HTMLSelectElement).value)">
          <option value="" disabled>{{ t('accueil.aujourdhui.choisir_pays') }}</option>
          <option v-for="p in pays" :key="p.id" :value="p.id">{{ p.nom }}</option>
        </select>
      </label>
      <ul class="mt-3 grid gap-2">
        <li v-for="e in ENCARTS_AUJOURDHUI" :key="e" class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-2">
          <span class="text-[14px] text-af-corps">{{ t(`accueil.aujourdhui.encarts.${e}`) }}</span>
          <select :value="modeDe(e)" class="min-h-9 rounded border border-af-bordure bg-af-surface px-2 text-[13px]" :aria-label="t(`accueil.aujourdhui.encarts.${e}`)" @change="changerMode(e, ($event.target as HTMLSelectElement).value as ModeEncart)">
            <option v-for="m in MODES_ENCART" :key="m" :value="m">{{ t(`accueil.aujourdhui.modes.${m}`) }}</option>
          </select>
        </li>
      </ul>
      <button type="button" class="mt-3 text-[13px] font-semibold text-af-chocolat hover:underline" @click="reglageOuvert = false">{{ t('accueil.aujourdhui.fermer') }}</button>
    </div>

    <div v-if="chargement" class="h-40 animate-pulse rounded-lg bg-af-bordure" />

    <ul v-else class="grid gap-3">
      <li v-for="e in encarts" :key="e.id" class="relative">
        <!-- Le défi a son propre encart (étape 4). -->
        <FilEncartDefi
          v-if="e.id === 'defi'"
          ref="encartDefi"
          @relever="(d: DefiAfricanite) => $emit('relever', d)"
          @photo="(d: DuelAPI) => $emit('photo', d)"
          @duel="(d: DefiAfricanite) => $emit('duel', d)"
          @message="(m: string) => $emit('message', m)"
        />

        <article v-else class="rounded-lg border border-af-bordure bg-af-surface p-4">
          <NuxtLink :to="APPS[e.id].to" class="inline-flex items-center gap-1.5 pe-10 text-[13px] font-semibold text-af-chocolat hover:underline">
            <span class="grid size-6 place-items-center rounded-sm bg-af-fond text-af-chocolat"><AfricansIconeMenu :nom="APPS[e.id].icone" class="size-4" /></span>
            {{ APPS[e.id].nom ? t(APPS[e.id].nom!) : t('accueil.aujourdhui.encarts.amis') }}
          </NuxtLink>

          <!-- Direct en cours -->
          <template v-if="e.id === 'direct'">
            <p class="mt-2 inline-flex items-center gap-1.5 text-[12px] font-semibold text-af-faux uppercase">
              <span class="size-2 rounded-full bg-af-live motion-safe:animate-pulse" aria-hidden="true" />{{ t('accueil.aujourdhui.en_direct') }}
            </p>
            <h3 class="mt-1 text-[17px]/[1.3] text-af-encre">{{ e.donnee.titre }}</h3>
            <NuxtLink :to="`/evenements/${e.donnee.id}/direct`" class="mt-3 inline-flex min-h-10 items-center rounded border border-af-encre px-4 text-[14px] font-semibold text-af-encre hover:border-af-chocolat hover:text-af-chocolat">{{ t('accueil.aujourdhui.rejoindre') }}</NuxtLink>
          </template>

          <!-- Mot du jour (AfroLang) -->
          <template v-else-if="e.id === 'mot'">
            <p class="mt-2 text-[12px] font-semibold tracking-wide text-af-atone uppercase">{{ t('accueil.aujourdhui.mot_du_jour') }}</p>
            <h3 class="mt-1 text-[18px]/[1.25] text-af-encre">{{ e.donnee.signification }}</h3>
            <ul class="mt-2 grid gap-1">
              <li v-for="m in (e.donnee.mots ?? []).slice(0, 4)" :key="m.langue + m.mot" class="flex items-baseline justify-between gap-3 text-[14px]">
                <span class="font-semibold text-af-encre">{{ m.mot }}<span v-if="m.prononciation" class="ms-1 font-normal text-af-atone">[{{ m.prononciation }}]</span></span>
                <span class="text-[13px] text-af-atone">{{ m.langue }}</span>
              </li>
            </ul>
            <NuxtLink :to="{ path: '/afrolang/lexique', query: { q: e.donnee.signification } }" class="mt-3 inline-flex text-[14px] font-semibold text-af-chocolat hover:underline">{{ t('accueil.aujourdhui.lexique') }}</NuxtLink>
          </template>

          <!-- Proverbe du jour (Codimoi) : plaque sombre, « Garder », « Partager le vôtre ». -->
          <template v-else-if="e.id === 'proverbe'">
            <figure class="mt-2 rounded bg-af-encre p-4 text-af-surface">
              <blockquote class="font-af-titre text-[17px]/[1.4]">« {{ e.donnee.texte }} »</blockquote>
              <figcaption class="mt-2 text-[12px] text-af-surface/80">
                {{ t('accueil.aujourdhui.proverbe_africain') }}<template v-if="origineProverbe(e.donnee)"> · {{ origineProverbe(e.donnee) }}</template>
              </figcaption>
            </figure>
            <div class="mt-3 flex flex-wrap items-center gap-3">
              <button
                type="button"
                class="inline-flex min-h-10 items-center gap-1.5 rounded border px-4 text-[14px] font-semibold"
                :class="e.donnee.garde ? 'border-af-vert text-af-vert' : 'border-af-encre text-af-encre hover:border-af-chocolat hover:text-af-chocolat'"
                :aria-pressed="!!e.donnee.garde"
                @click="garderProverbe(e)"
              >
                <font-awesome-icon :icon="e.donnee.garde ? 'fa-solid fa-check' : 'fa-solid fa-bookmark'" class="size-3.5" aria-hidden="true" />
                {{ e.donnee.garde ? t('accueil.aujourdhui.garde') : t('accueil.aujourdhui.garder') }}
              </button>
              <button type="button" class="text-[14px] font-semibold text-af-chocolat hover:underline" @click="$emit('proverbe')">{{ t('accueil.aujourdhui.partager_le_votre') }}</button>
            </div>
          </template>

          <!-- Vrai ou faux (FactCheck) : le billet, avec son tampon. -->
          <template v-else-if="e.id === 'vrai_ou_faux'">
            <p class="mt-2 text-[14px]/[1.45] text-af-corps">{{ e.donnee.texte }}</p>
            <p class="mt-3 flex items-center justify-between gap-3">
              <span
                class="inline-block -rotate-3 rounded-sm border-2 px-2 py-0.5 text-[14px] font-bold tracking-widest uppercase"
                :class="e.donnee.verdict === 'vrai' ? 'border-af-vert text-af-vert' : 'border-af-faux text-af-faux'"
              >{{ e.donnee.verdict === 'vrai' ? t('accueil.aujourdhui.vrai') : t('accueil.aujourdhui.faux') }}</span>
              <NuxtLink to="/universite/gouvernance/factcheck" class="text-[14px] font-semibold text-af-chocolat hover:underline">{{ t('accueil.aujourdhui.pourquoi') }}</NuxtLink>
            </p>
          </template>

          <!-- Idée (IdeaForces) -->
          <template v-else-if="e.id === 'idee'">
            <h3 class="mt-2 text-[17px]/[1.3] text-af-encre">{{ e.donnee.titre }}</h3>
            <p class="mt-1 line-clamp-3 text-[14px]/[1.45] text-af-corps">{{ e.donnee.resume }}</p>
            <p v-if="e.donnee.pays" class="mt-1 text-[13px] text-af-atone">{{ e.donnee.pays }}</p>
            <NuxtLink to="/universite/gouvernance/ideaforces" class="mt-3 inline-flex min-h-10 items-center rounded border border-af-encre px-4 text-[14px] font-semibold text-af-encre hover:border-af-chocolat hover:text-af-chocolat">{{ t('accueil.aujourdhui.soutenir') }}</NuxtLink>
          </template>

          <!-- Recette (Afripulse) -->
          <template v-else-if="e.id === 'recette'">
            <NuxtLink :to="e.donnee.lien" class="mt-2 block">
              <img v-if="!imagesAbsentes.has(e.donnee.id)" :src="resoudreMedia(e.donnee.image) ?? ''" alt="" class="aspect-[4/3] w-full rounded object-cover" loading="lazy" @error="imagesAbsentes.add(e.donnee.id)">
              <h3 class="mt-2 text-[17px]/[1.3] text-af-encre">{{ e.donnee.titre }}</h3>
            </NuxtLink>
            <p class="text-[13px] text-af-atone">{{ e.donnee.pays }}<template v-if="e.donnee.credit && !imagesAbsentes.has(e.donnee.id)"> · {{ e.donnee.credit }}</template></p>
          </template>

          <!-- Amis -->
          <template v-else-if="e.id === 'amis'">
            <p class="mt-2 text-[15px]/[1.4] text-af-encre">
              {{ e.donnee.demandes > 0 ? t('accueil.aujourdhui.demandes', { n: e.donnee.demandes }, e.donnee.demandes) : t('accueil.aujourdhui.retrouver_texte') }}
            </p>
            <NuxtLink :to="e.donnee.demandes > 0 ? '/mon-compte/amis' : '/retrouve-amis'" class="mt-3 inline-flex min-h-10 items-center rounded border border-af-encre px-4 text-[14px] font-semibold text-af-encre hover:border-af-chocolat hover:text-af-chocolat">
              {{ e.donnee.demandes > 0 ? t('accueil.aujourdhui.repondre') : t('accueil.aujourdhui.retrouver') }}
            </NuxtLink>
          </template>
        </article>

        <!-- Épingler ou masquer : le membre seul, gardé sur son compte. -->
        <div v-if="userStore.isAuthenticated" class="absolute end-2 top-2">
          <button
            type="button"
            class="grid size-8 place-items-center rounded-full text-af-atone hover:bg-af-fond hover:text-af-encre"
            :aria-label="t('accueil.aujourdhui.options', { encart: t(`accueil.aujourdhui.encarts.${e.id}`) })"
            :aria-expanded="menuOuvert === e.id"
            @click="menuOuvert = menuOuvert === e.id ? null : e.id"
          >
            <font-awesome-icon :icon="e.epingle ? 'fa-solid fa-thumbtack' : 'fa-solid fa-ellipsis'" class="size-4" :class="e.epingle ? 'text-af-chocolat' : ''" aria-hidden="true" />
          </button>
          <ul v-if="menuOuvert === e.id" class="absolute end-0 top-9 z-20 grid w-56 rounded-lg border border-af-bordure bg-af-surface py-1 shadow-md" @keydown.esc="menuOuvert = null">
            <li>
              <button type="button" class="flex w-full items-center gap-2 px-3 py-2 text-start text-[14px] text-af-encre hover:bg-af-fond" @click="epingler(e)">
                <font-awesome-icon icon="fa-solid fa-thumbtack" class="size-3.5 text-af-atone" aria-hidden="true" />
                {{ e.epingle ? t('accueil.aujourdhui.desepingler') : t('accueil.aujourdhui.epingler') }}
              </button>
            </li>
            <li>
              <button type="button" class="flex w-full items-center gap-2 px-3 py-2 text-start text-[14px] text-af-encre hover:bg-af-fond" @click="masquer(e)">
                <font-awesome-icon icon="fa-solid fa-eye-slash" class="size-3.5 text-af-atone" aria-hidden="true" />
                {{ t('accueil.aujourdhui.masquer') }}
              </button>
            </li>
          </ul>
        </div>
      </li>
    </ul>

    <p v-if="!chargement" class="text-[13px] text-af-atone">{{ t('accueil.aujourdhui.demain') }}</p>
  </section>
</template>

<script setup lang="ts">
import type { AujourdhuiAPI, EncartAPI, EncartId, ModeEncart } from '~/composables/useAujourdhui'
import { ENCARTS_AUJOURDHUI, MODES_ENCART } from '~/composables/useAujourdhui'
import type { DuelAPI } from '~/composables/useAfricanite'
import type { DefiAfricanite } from '~/utils/defisAfricanite'
import type { NomIconeMenu } from '~/utils/iconesMenu'

const props = defineProps<{ envie?: string | null }>()
const emit = defineEmits<{
  relever: [d: DefiAfricanite]
  photo: [d: DuelAPI]
  duel: [d: DefiAfricanite]
  message: [m: string]
  proverbe: []
}>()

// L'application de chaque encart : son icône du menu, son nom, son adresse.
const APPS: Record<Exclude<EncartId, 'defi'>, { icone: NomIconeMenu, nom: string | null, to: string }> = {
  direct: { icone: 'live-photo', nom: 'menu.apps.africalive.label', to: '/evenements/liste' },
  mot: { icone: 'language', nom: 'menu.apps.afrolang.label', to: '/afrolang' },
  proverbe: { icone: 'notebook', nom: 'menu.apps.codimoi.label', to: '/codi-moi' },
  vrai_ou_faux: { icone: 'shield-check', nom: 'menu.apps.factcheck.label', to: '/universite/gouvernance/factcheck' },
  idee: { icone: 'message-bolt', nom: 'menu.apps.ideaforces.label', to: '/universite/gouvernance/ideaforces' },
  recette: { icone: 'map-pin', nom: 'menu.apps.afripulse.label', to: '/afripulse' },
  amis: { icone: 'user-search', nom: null, to: '/mon-compte/amis' },
}

const { t } = useI18n()
const userStore = useUserStore()
const { formaterDate } = useFormatLocale()
const idTitre = useId()
const idReglage = useId()
const { lire, regler, garder, changerPays: ecrirePays, listerPays, resoudreMedia } = useAujourdhui()

const donnees = ref<AujourdhuiAPI | null>(null)
const encarts = ref<EncartAPI[]>([])
const chargement = ref(true)
const reglageOuvert = ref(false)
const menuOuvert = ref<EncartId | null>(null)
const pays = ref<{ id: string, nom: string }[]>([])
const imagesAbsentes = reactive(new Set<string>())
const encartDefi = ref<{ recharger: () => void }[] | null>(null)

const dateDuJour = computed(() => formaterDate(donnees.value?.jour ? `${donnees.value.jour}T12:00:00Z` : new Date(), { weekday: 'long', day: 'numeric', month: 'long' }))
const erreur = (e: unknown) => emit('message', (e as { data?: { error?: string } })?.data?.error ?? t('accueil.aujourdhui.erreur'))

async function charger() {
  try {
    donnees.value = await lire(props.envie)
    encarts.value = donnees.value.encarts
  }
  catch { encarts.value = [] }
  finally { chargement.value = false }
}
onMounted(charger)
watch(() => props.envie, charger)
watch(() => userStore.isAuthenticated, charger)

const modeDe = (id: EncartId): ModeEncart => donnees.value?.reglages.find(r => r.id === id)?.mode ?? 'selon_jour'

async function changerMode(id: EncartId, mode: ModeEncart) {
  try {
    await regler(id, { mode })
    const r = donnees.value?.reglages.find(x => x.id === id)
    if (r) r.mode = mode
    await charger()
  }
  catch (e) { erreur(e) }
}

async function epingler(e: EncartAPI) {
  menuOuvert.value = null
  const mode: ModeEncart = e.epingle ? 'selon_jour' : 'chaque_jour'
  try {
    await regler(e.id, { mode })
    e.epingle = !e.epingle
    const r = donnees.value?.reglages.find(x => x.id === e.id)
    if (r) r.mode = mode
    emit('message', e.epingle ? t('accueil.aujourdhui.epingle_ok') : t('accueil.aujourdhui.desepingle_ok'))
  }
  catch (err) { erreur(err) }
}

async function masquer(e: EncartAPI) {
  menuOuvert.value = null
  try {
    await regler(e.id, { masquer: true })
    encarts.value = encarts.value.filter(x => x.id !== e.id)
    emit('message', t('accueil.aujourdhui.masque_ok'))
  }
  catch (err) { erreur(err) }
}

async function garderProverbe(e: EncartAPI) {
  if (!userStore.isAuthenticated) return navigateTo(`/login?redirect=${encodeURIComponent(useRoute().fullPath)}`)
  try {
    const r = await garder('proverbe', e.donnee.id, !e.donnee.garde)
    e.donnee.garde = r.garde
  }
  catch (err) { erreur(err) }
}

const origineProverbe = (d: Record<string, any>) => [d.peuple, d.pays].filter(Boolean).join(', ')

async function ouvrirReglage() {
  reglageOuvert.value = !reglageOuvert.value
  if (reglageOuvert.value && !pays.value.length) {
    try { pays.value = (await listerPays()).sort((a, b) => a.nom.localeCompare(b.nom)) }
    catch { pays.value = [] }
  }
}

async function changerPays(id: string) {
  if (!id) return
  try {
    await ecrirePays(id)
    const p = pays.value.find(x => x.id === id)
    if (donnees.value && p) donnees.value.pays_residence = p
    emit('message', t('accueil.aujourdhui.pays_ok'))
  }
  catch (e) { erreur(e) }
}

defineExpose({
  recharger: () => {
    encartDefi.value?.[0]?.recharger()
    charger()
  },
})
</script>
