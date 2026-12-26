<script setup lang="ts">
import type { Famille, Theme } from '~/utils/goodways'
/** Raconter en trois pages (le récit, l'effet, la preuve), et la page de carnet qui se remplit à côté. */
const { t } = useI18n()
const api = useGoodways()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { lien, q, router, nomTheme, nomPays, relireMoi, connecte } = useEcranGoodways()
const { localeIntl } = useFormatLocale()
const { brouillon: b, vider } = useBrouillonGoodways()
const recit = computed({ get: () => b.value.recit, set: (v) => { b.value.recit = v } })
const { etat: voix, dicter } = useDicteeGoodways(recit, 500)

const etape = q('etape')
const page = computed(() => Math.min(3, Math.max(1, Number(etape.value) || 1)))
const aller = (n: number) => { router.push(lien('raconter', n > 1 ? { etape: String(n) } : {})) }
const photo = ref<File | null>(null)
const doc = ref<File | null>(null)
const apercuPhoto = ref('')
const oublierApercu = () => { if (apercuPhoto.value) URL.revokeObjectURL(apercuPhoto.value) }
watch(photo, (f) => { oublierApercu(); apercuPhoto.value = f ? URL.createObjectURL(f) : '' })
onBeforeUnmount(oublierApercu)

const zone = computed({ get: () => b.value.ou, set: (z) => { if (z !== b.value.ou) { b.value.ou = z; b.value.pays = '' } } })
const preuve = computed(() => !!photo.value || !!doc.value || lienPreuve(b.value.lien))
const manque = computed(() => [
  [recit.value.trim().length < 15 && 'recit', (b.value.ville.trim().length < 2 || !b.value.pays) && 'lieu'],
  [b.value.effet.trim().length < 2 && 'effet', !b.value.portee && 'portee'],
  [],
].map(l => l.filter((x): x is string => !!x)))
const tout = computed(() => manque.value.flat())
const bloque = computed(() => !!manque.value[page.value - 1]!.length)
const reste = computed(() => {
  const ici = page.value < 3 ? manque.value[page.value - 1]! : tout.value
  if (ici.length) return t('goodways.raconter.manque', { quoi: new Intl.ListFormat(localeIntl.value).format(ici.map(x => t(`goodways.raconter.quoi.${x}`))) })
  return page.value < 3 ? t('goodways.raconter.page', { n: page.value }) : t(preuve.value ? 'goodways.raconter.prete' : 'goodways.raconter.preuve_dit')
})
const ETAPES = ['recit', 'effet', 'preuve']
const faite = (i: number) => (i === 2 ? preuve.value : !manque.value[i]!.length)

const FAMILLES_CHOIX = [...FAMILLES.map(f => f.cle), 'autre'] as (Famille | 'autre')[]
const familleDuTheme = () => (b.value.theme === 'autre' ? 'autre' : b.value.theme ? familleDe(b.value.theme as Theme).cle : 'vivre')
const famille = ref<Famille | 'autre'>(familleDuTheme())
onMounted(() => { famille.value = familleDuTheme() })
const themes = computed(() => FAMILLES.find(f => f.cle === famille.value)?.themes ?? [])
function choisirFamille(f: Famille | 'autre') {
  famille.value = f
  if (f === 'autre') b.value.theme = 'autre'
  else if (b.value.theme === 'autre') b.value.theme = ''
}
const icone = computed(() => (b.value.theme === 'autre' ? ICONES.plus : b.value.theme ? ICONES_THEME[b.value.theme as Theme] : ICONES.photo))
const themeDit = computed(() => (b.value.theme === 'autre' ? b.value.libre.trim() || t('goodways.themes.autre') : b.value.theme ? nomTheme(b.value.theme) : t('goodways.raconter.carnet')))
const champ = useTemplateRef<HTMLTextAreaElement>('champ')
function amorcer(a: string) {
  if (recit.value.trim().length < 15) recit.value = `${t(`goodways.raconter.amorce.${a}`)} `
  champ.value?.focus()
}
const PORTEES = ['modeste', 'fort', 'exemplaire'] as const
const criteres = computed(() => [
  { cle: 'marche', oui: !manque.value[1]!.length }, { cle: 'prouve', oui: preuve.value }, { cle: 'copie', oui: !manque.value[0]!.length },
])

const controle = ref<'' | 'manque' | 'recu'>('')
const envoye = ref({ recit: '', effet: '' })
const envoi = ref(false)
const erreur = ref('')
async function envoyer() {
  if (tout.value.length) return
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  envoye.value = { recit: recit.value.trim(), effet: b.value.effet.trim() }
  if (!preuve.value) { controle.value = 'manque'; return }
  const { theme, libre, ville, pays, portee, ou } = b.value
  const texte: Record<string, string> = {
    recit: envoye.value.recit, ville: ville.trim(), pays, effet: envoye.value.effet, portee,
    theme: theme === 'autre' ? '' : theme, theme_libre: theme === 'autre' ? libre.trim() : '', afro: String(ou === 'afro'), lien: b.value.lien.trim(),
  }
  const corps = new FormData()
  for (const [k, v] of Object.entries(texte)) corps.append(k, v)
  if (photo.value) corps.append('photo', photo.value)
  if (doc.value) corps.append('document', doc.value)
  envoi.value = true
  erreur.value = ''
  try {
    await api.raconter(corps)
    controle.value = 'recu'
    vider()
    photo.value = null
    doc.value = null
    relireMoi()
    window.scrollTo(0, 0)
  }
  catch (e) { erreur.value = messageGoodways(e, t('goodways.commun.erreur')) }
  finally { envoi.value = false }
}
const soumettre = () => { if (page.value === 3) envoyer(); else if (!bloque.value) aller(page.value + 1) }

const LABEL = 'mb-2.5 block font-(family-name:--font-af-titre) text-[22px] leading-tight'
const CHAMP = 'min-h-[54px] w-full rounded-lg border border-af-bordure bg-af-surface px-4 py-2.5 text-lg focus:border-af-chocolat'
const CASE = 'rounded-lg border border-af-bordure bg-af-surface hover:border-af-chocolat aria-pressed:border-af-chocolat aria-pressed:bg-af-sable aria-pressed:inset-ring aria-pressed:inset-ring-af-chocolat'
</script>

<template>
  <section v-if="controle" class="grid min-h-[600px] place-items-center px-4 py-7">
    <div class="flex w-full max-w-[640px] flex-col gap-3.5 rounded-lg bg-af-surface px-[18px] pt-[26px] pb-[30px] md:px-10">
      <h1 class="text-center text-[28px] leading-[1.12] md:text-4xl">{{ t(`goodways.controle.${controle}`) }}</h1>
      <p class="border-s-4 border-af-or bg-af-fond px-4 py-3 text-lg wrap-anywhere">{{ envoye.recit }}</p>
      <ul class="flex flex-col gap-3 [&>li]:flex [&>li]:items-start [&>li]:gap-3">
        <li><GoodwaysIcone :d="ICONES.coche" :trait="3" class="text-af-vert" /><span><strong>{{ t('goodways.controle.recit') }}</strong> {{ t('goodways.controle.clair') }}</span></li>
        <li><GoodwaysIcone :d="ICONES.coche" :trait="3" class="text-af-vert" /><span><strong>{{ t('goodways.controle.effet') }}</strong> {{ envoye.effet }}</span></li>
        <li>
          <GoodwaysIcone v-if="controle === 'recu'" :d="ICONES.coche" :trait="3" class="text-af-vert" /><GoodwaysIcone v-else :d="ICONES.stop" :trait="2" class="text-af-faux" />
          <span><strong>{{ t('goodways.controle.preuve') }}</strong> {{ t(`goodways.controle.preuve_${controle}`) }}</span>
        </li>
      </ul>
      <p>{{ t(controle === 'recu' ? 'goodways.controle.suite' : 'goodways.controle.suffit') }}</p>
      <div class="flex flex-wrap gap-3">
        <GoodwaysBouton v-if="controle === 'manque'" plein class="w-full md:w-auto" @click="controle = ''">{{ t('goodways.controle.ajouter') }}</GoodwaysBouton>
        <GoodwaysBouton :plein="controle === 'recu'" :to="lien('accueil')" class="w-full md:w-auto">{{ t('goodways.commun.accueil') }}</GoodwaysBouton>
      </div>
    </div>
  </section>

  <div v-else class="mx-auto max-w-[1280px] px-4 pb-9 md:px-8">
    <GoodwaysRetour :to="lien('accueil')" />
    <h1 class="mb-3.5 text-[28px] leading-[1.12] md:text-4xl">{{ t('goodways.raconter.titre') }}</h1>
    <div class="grid gap-[18px] md:grid-cols-[minmax(0,1.45fr)_minmax(0,1fr)]">
      <form class="flex min-w-0 flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface" :aria-label="t('goodways.raconter.mon_recit')" novalidate @submit.prevent="soumettre">
        <div class="grid grid-cols-3 border-b border-af-bordure" role="group" :aria-label="t('goodways.raconter.etapes')">
          <button
            v-for="(e, i) in ETAPES" :key="e" type="button" :aria-pressed="page === i + 1"
            class="flex min-h-[70px] flex-col items-center justify-center gap-1 border-b-4 border-transparent p-2 font-(family-name:--font-af-titre) text-base leading-[1.15] text-af-atone not-first:border-s not-first:border-s-af-bordure hover:bg-af-sable aria-pressed:border-b-af-chocolat aria-pressed:text-af-chocolat md:min-h-[62px] md:flex-row md:gap-2.5 md:text-lg" @click="aller(i + 1)"
          >
            <i class="grid size-[30px] shrink-0 place-items-center rounded-full text-base leading-none not-italic" :class="faite(i) ? 'bg-af-vert text-af-surface' : page === i + 1 ? 'bg-af-chocolat text-af-surface' : 'bg-af-sable text-af-chocolat-fonce'">
              <GoodwaysIcone v-if="faite(i)" :d="ICONES.coche" :taille="18" :trait="3.4" /><template v-else>{{ i + 1 }}</template>
            </i>{{ t(`goodways.raconter.etape.${e}`) }}
          </button>
        </div>

        <div class="flex flex-1 flex-col gap-5 px-3.5 pt-[18px] pb-1.5 md:gap-[22px] md:px-[26px] md:pt-[22px] md:pb-2">
          <template v-if="page === 1">
            <div>
              <label for="gw-recit" :class="LABEL">{{ t('goodways.raconter.quelle') }}</label>
              <GoodwaysMicro :etat="voix" large class="mb-3" @click="dicter" />
              <div class="mb-2.5 flex flex-wrap gap-2" role="group" :aria-label="t('goodways.raconter.commencer')">
                <button v-for="a in ['quartier', 'ecole', 'village', 'travail']" :key="a" type="button" class="min-h-11 rounded-lg border border-dashed border-af-chocolat px-3.5 py-1.5 font-semibold text-af-chocolat-fonce hover:bg-af-sable" @click="amorcer(a)">{{ t(`goodways.raconter.amorce.${a}`).replace(/[,،፣]$/, '') }}…</button>
              </div>
              <textarea id="gw-recit" ref="champ" v-model="recit" maxlength="500" :placeholder="t('goodways.raconter.recit_ex')" class="min-h-32 resize-y" :class="CHAMP" />
              <p class="mt-1.5 flex items-center justify-between gap-3 text-af-atone"><span>{{ t('goodways.raconter.bornes') }}</span><span class="tabular-nums" aria-live="polite">{{ t('goodways.raconter.compte', { n: recit.trim().length }) }}</span></p>
            </div>
            <div>
              <p :class="LABEL">{{ t('goodways.raconter.ou') }}</p>
              <div class="grid gap-2.5 lg:grid-cols-[minmax(0,1.35fr)_minmax(0,1fr)]">
                <div class="grid grid-cols-[1fr_1.25fr] gap-2.5" role="group" :aria-label="t('goodways.raconter.ou')">
                  <button v-for="z in ['afrique', 'afro'] as const" :key="z" type="button" :aria-pressed="zone === z" class="flex min-h-[84px] flex-col items-center justify-center gap-1 px-2.5 py-1.5 leading-tight font-bold md:min-h-16 md:flex-row md:gap-2.5" :class="CASE" @click="zone = z">
                    <img :src="`/goodways/${z === 'afro' ? 'ameriques' : 'afrique'}.svg`" alt="" class="h-[42px] w-9 object-contain">{{ t(`goodways.zone.${z}`) }}
                  </button>
                </div>
                <div class="grid gap-2.5"><input v-model="b.ville" type="text" maxlength="80" autocomplete="off" :aria-label="t('goodways.raconter.ville')" :placeholder="t('goodways.raconter.ville')" :class="CHAMP"><GoodwaysChampPays v-model="b.pays" :zone="zone" /></div>
              </div>
            </div>
          </template>

          <template v-else-if="page === 2">
            <div><label for="gw-effet" :class="LABEL">{{ t('goodways.raconter.change') }}</label><input id="gw-effet" v-model="b.effet" type="text" maxlength="200" :placeholder="t('goodways.raconter.change_ex')" :class="CHAMP"></div>
            <div>
              <p :class="LABEL">{{ t('goodways.raconter.jusquou') }}</p>
              <div class="grid grid-cols-3 gap-[9px]" role="group" :aria-label="t('goodways.raconter.jusquou')">
                <button v-for="(p, i) in PORTEES" :key="p" type="button" :aria-pressed="b.portee === p" class="flex min-h-[82px] flex-col items-center gap-1 px-1 py-2 text-center leading-[1.15] md:flex-row md:gap-[11px] md:px-3 md:text-start" :class="CASE" @click="b.portee = p">
                  <svg viewBox="0 0 48 48" fill="none" aria-hidden="true" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" class="size-11 shrink-0 md:size-[52px]">
                    <path d="M6 42h36" class="stroke-af-bordure" />
                    <template v-if="i === 0"><path d="M24 42V28" class="stroke-af-chocolat" /><path d="M24 31c0-6-4-9-10-9 0 6 4 9 10 9zM24 28c0-6 4-9 10-9 0 6-4 9-10 9z" class="fill-af-vert" /></template>
                    <template v-else-if="i === 1"><path d="M24 42V22M24 34l-7-6M24 31l7-6" class="stroke-af-chocolat" /><g class="fill-af-vert"><circle cx="24" cy="15" r="9" /><circle cx="14" cy="24" r="6" /><circle cx="34" cy="22" r="6" /></g></template>
                    <template v-else><path d="M19 42c1.500-7 1-12-1-16l-8-7M29 42c-1.500-7-1-12 1-16l8-7M24 26V12M19 42h10l1-15H18z" stroke-width="2.500" class="fill-af-chocolat stroke-af-chocolat" /><path d="M3 18c0-5 4-7 8-6 1-5 7-8 13-8s12 3 13 8c4-1 8 1 8 6 0 4-5 5-9 4-3 2-8 2-12 1-4 1-9 1-12-1-4 1-9 0-9-4z" class="fill-af-vert" /></template>
                  </svg>
                  <span><b class="block font-(family-name:--font-af-titre) text-base font-normal md:text-lg">{{ t(`goodways.portee.${p}`) }}</b><small class="text-sm text-af-atone">{{ t(`goodways.portee.${p}_dit`) }}</small></span>
                </button>
              </div>
            </div>
            <div>
              <p :class="LABEL">{{ t('goodways.raconter.theme') }}</p>
              <div class="mb-3 flex gap-x-[18px] overflow-x-auto border-b border-af-bordure [scrollbar-width:none] md:flex-wrap md:gap-x-[22px]" role="group" :aria-label="t('goodways.themes.famille')">
                <button v-for="f in FAMILLES_CHOIX" :key="f" type="button" :aria-pressed="famille === f" class="min-h-[46px] shrink-0 border-b-4 border-transparent px-0.5 py-1 font-(family-name:--font-af-titre) text-lg leading-tight text-af-corps hover:text-af-chocolat aria-pressed:border-af-chocolat aria-pressed:text-af-chocolat" @click="choisirFamille(f)">{{ t(`goodways.famille.${f}`) }}</button>
              </div>
              <input v-if="famille === 'autre'" v-model="b.libre" type="text" maxlength="40" :aria-label="t('goodways.raconter.libre')" :placeholder="t('goodways.raconter.libre_ex')" :class="CHAMP">
              <div v-else class="flex flex-wrap gap-2" role="group" :aria-label="t('goodways.themes.theme')">
                <GoodwaysChoix v-for="th in themes" :key="th" :actif="b.theme === th" @click="b.theme = b.theme === th ? '' : th"><GoodwaysIcone :d="ICONES_THEME[th]" :taille="22" />{{ nomTheme(th) }}</GoodwaysChoix>
              </div>
            </div>
          </template>

          <template v-else>
            <GoodwaysChampsPreuve v-if="connecte" v-model:photo="photo" v-model:document="doc" v-model:lien="b.lien" />
            <div v-else class="flex flex-col items-start gap-3 rounded-lg bg-af-fond p-4">
              <p class="font-(family-name:--font-af-titre) text-[22px] leading-tight">{{ t('goodways.raconter.compte_requis') }}</p><p>{{ t('goodways.raconter.garde') }}</p>
              <GoodwaysBouton plein @click="redirigerVersConnexion()">{{ t('goodways.commun.connexion') }}</GoodwaysBouton>
            </div>
          </template>
        </div>

        <div v-if="page < 3 || connecte" class="flex flex-col justify-between gap-3.5 px-3.5 pt-3 pb-4 md:flex-row md:items-center md:px-[26px] md:pt-3.5 md:pb-[22px]">
          <p :class="erreur ? 'font-bold text-af-faux' : 'text-af-atone'" aria-live="polite">{{ erreur || reste }}</p>
          <GoodwaysBouton plein type="submit" :inactif="page < 3 ? bloque : !!tout.length || envoi" class="min-h-[54px] min-w-[190px] !text-lg">{{ t(page < 3 ? 'goodways.raconter.continuer' : envoi ? 'goodways.raconter.envoi' : 'goodways.raconter.envoyer') }}</GoodwaysBouton>
        </div>
      </form>

      <aside class="flex min-w-0 flex-col rounded-lg border border-af-bordure bg-af-sable px-4 py-[18px] md:px-7 md:pt-[26px] md:pb-[22px]" :aria-label="t('goodways.raconter.carnet')">
        <div class="relative mb-[26px]">
          <div class="-rotate-1 bg-af-surface p-2 shadow-sm">
            <img v-if="apercuPhoto" :src="apercuPhoto" alt="" class="block h-[190px] w-full object-cover md:h-[228px]">
            <div v-else class="grid h-[190px] w-full place-items-center bg-af-sable-fonce text-af-chocolat md:h-[228px]"><GoodwaysIcone :d="icone" :taille="84" :trait="1.1" /></div>
          </div>
          <span class="absolute -end-1.5 -bottom-[34px] size-[146px] rounded-full bg-af-surface transition-opacity duration-200" :class="!b.ville.trim() && 'opacity-40'">
            <GoodwaysTampon papier :mot="(b.ville.trim() || t('goodways.raconter.ville')).toLocaleUpperCase().slice(0, 16)" :dessous="b.pays ? nomPays(b.pays).toLocaleUpperCase().slice(0, 18) : 'GOODWAYS'" class="size-full" />
          </span>
        </div>
        <p class="mb-2.5 flex min-h-6 items-center gap-2 pe-[150px] font-bold text-af-chocolat"><GoodwaysIcone :d="icone" :taille="22" />{{ themeDit }}</p>
        <p class="line-clamp-5 font-(family-name:--font-af-titre) text-[22px] leading-[1.32] wrap-anywhere" :class="!recit.trim() && 'text-af-atone'">{{ recit.trim() || t('goodways.raconter.apercu') }}</p>
        <p class="mt-3 font-(family-name:--font-af-titre) text-lg leading-[1.3] wrap-anywhere text-af-chocolat-fonce">{{ b.effet.trim() }}</p>
        <ul class="mt-auto grid justify-between gap-2 pt-[18px] leading-tight font-semibold text-af-atone lg:grid-cols-[repeat(3,auto)] lg:pt-4">
          <li v-for="c in criteres" :key="c.cle" class="flex items-center gap-[7px]" :class="c.oui && 'text-af-encre'"><i class="grid size-[26px] shrink-0 place-items-center rounded-full border-2" :class="c.oui ? 'border-af-vert bg-af-vert text-af-surface' : 'border-af-atone'"><GoodwaysIcone v-if="c.oui" :d="ICONES.coche" :taille="16" :trait="3.4" /></i>{{ t(`goodways.definition.${c.cle}`) }}</li>
        </ul>
      </aside>
    </div>
  </div>
</template>
