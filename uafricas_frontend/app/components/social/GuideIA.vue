<script setup lang="ts">
/**
 * « Africans IA » (maquette du fil v2, annexe § 7.6) : un guide, pas un robot
 * qui invente. Une envie, puis un pays, donnent jusqu'à trois contenus publics
 * du site, avec leur source. Le serveur (`GET /api/guide`) ne prend aucune
 * identité et ne lit que ce qui est publié : c'est lui qui tient le garde-fou
 * affiché, pas ce texte. Les envies sans contenu propre mènent à une page.
 */
import { isoDepuisNomFr } from '~/utils/carteAfrique'

const emit = defineEmits<{ discussions: [] }>()
const { t } = useI18n()
const nomPays = useNomTerritoire()
const apiBase = useRuntimeConfig().public.apiBaseUrl as string

type Theme = 'tourisme' | 'langue' | 'cuisine' | 'expert' | 'jeu' | 'marche' | 'evenement' | 'regarder' | 'formation' | 'racines' | 'lire' | 'initiative'

/** Les douze envies de la maquette : application d'arrivée (nom propre) et dessin. */
const THEMES: Array<{ id: Theme, appli: string, icone: string }> = [
  { id: 'tourisme', appli: 'Afripulse', icone: 'decouvrir' },
  { id: 'langue', appli: 'AfroLang', icone: 'langues' },
  { id: 'cuisine', appli: 'En cuisine', icone: 'nid' },
  { id: 'expert', appli: 'Diapertise', icone: 'mentor' },
  { id: 'jeu', appli: 'Activités', icone: 'jouer' },
  { id: 'marche', appli: 'AfroZMarket', icone: 'cercle' },
  { id: 'evenement', appli: 'Africalive', icone: 'rencontrer' },
  { id: 'regarder', appli: 'Africans Télé', icone: 'veiller' },
  { id: 'formation', appli: 'Muniversa', icone: 'academie' },
  { id: 'racines', appli: 'Rootstree', icone: 'transmettre' },
  { id: 'lire', appli: 'Découvertes', icone: 'livre' },
  { id: 'initiative', appli: 'Africans International', icone: 'atelier' },
]
/** Envies sans contenu à chercher : une page où commencer. */
const FIXES: Partial<Record<Theme, string>> = {
  jeu: '/activites/tour-afrique',
  racines: '/arbre-genealogique',
  formation: '/universite/formations',
  regarder: '/medias/tele',
}
/** Application de chaque genre de carte servi par le serveur. */
const APPLI_GENRE: Record<string, string> = {
  site: 'Afripulse', plat: 'En cuisine', salle: 'AfroLang', expert: 'Diapertise',
  filiere: 'AfroZMarket', evenement: 'Africalive', initiative: 'Africans International', decouverte: 'Découvertes',
}
const PAYS = ['ml', 'sn', 'gh', 'ng', 'gn']
/** Mots qui désignent une envie, sans accents (repris de la maquette). */
const MOTS: Record<Theme, string[]> = {
  tourisme: ['visit', 'touris', 'voyage', 'lieu', 'site'], langue: ['langue', 'parler'], cuisine: ['cuisin', 'recette', 'manger', 'plat'],
  expert: ['expert', 'conseil', 'medecin', 'avocat'], jeu: ['jou', 'jeu', 'duel', 'quiz'], marche: ['achet', 'vend', 'march', 'commerce', 'export'],
  evenement: ['evenement', 'fete', 'festival', 'concert'], regarder: ['regard', 'ecout', 'tele', 'radio', 'musique'], formation: ['form', 'cours', 'etudi'],
  racines: ['racine', 'famille', 'ancetre', 'arbre'], lire: ['lire', 'livre', 'histoire', 'decouv'], initiative: ['initiative', 'soutenir', 'aider', 'benevol'],
}
const VILLES: Record<string, string> = {
  bamako: 'ml', djenne: 'ml', tombouctou: 'ml', mopti: 'ml', dakar: 'sn', goree: 'sn', thies: 'sn', accra: 'gh', kumasi: 'gh',
  lagos: 'ng', kano: 'ng', abuja: 'ng', conakry: 'gn', abidjan: 'ci', douala: 'cm', yaounde: 'cm', nairobi: 'ke', kinshasa: 'cd',
}
const TEINTES = ['#F3E1D3', '#F8EBCB', '#DDEBDA', '#DFE0EE', '#FBE3D5', '#EAD3BF']
const sansAccents = (s: string) => s.toLowerCase().normalize('NFD').replace(/[\u0300-\u036F]/g, '')

interface Carte { genre: string, titre: string, detail: string | null, image_url: string | null, pays_nom: string | null, lien: string }
type Choix = { type: 'theme', id: Theme } | { type: 'pays', iso: string | null } | { type: 'autre_pays' | 'autre_envie' | 'surprise' }
interface Bulle {
  de: 'ia' | 'moi'
  texte: string
  cartes?: Carte[]
  source?: string
  choix?: Choix[]
  forme?: 'themes' | 'pays' | 'suite'
}

const fil = ref<Bulle[]>([])
const theme = ref<Theme | null>(null)
const texte = ref('')
const pense = ref(false)
const zone = ref<HTMLElement | null>(null)

const choixThemes = (): Choix[] => [...THEMES.map(x => ({ type: 'theme' as const, id: x.id })), { type: 'surprise' }]
const choixPays = (): Choix[] => [...PAYS.map(iso => ({ type: 'pays' as const, iso })), { type: 'pays', iso: null }]
const choixSuite = (): Choix[] => [{ type: 'autre_pays' }, { type: 'autre_envie' }, { type: 'surprise' }]

const libelle = (c: Choix) => {
  if (c.type === 'theme') return t(`social.guide.themes.${c.id}`)
  if (c.type === 'pays') return c.iso ? nomPays(c.iso) : t('social.guide.partout')
  return t(`social.guide.${c.type}`)
}

function bas() {
  nextTick(() => { if (zone.value) zone.value.scrollTop = zone.value.scrollHeight })
}
function recommencer() {
  theme.value = null
  fil.value = [{ de: 'ia', texte: t('social.guide.bonjour'), choix: choixThemes(), forme: 'themes' }]
}
recommencer()

/** Le résultat d'une envie : une page fixe, ou les contenus que sert le serveur. */
async function resultats(th: Theme, iso: string | null): Promise<Bulle> {
  const fixe = FIXES[th]
  if (fixe) {
    const appli = THEMES.find(x => x.id === th)!.appli
    return {
      de: 'ia',
      texte: t('social.guide.commencer'),
      cartes: [{ genre: th, titre: t(`social.guide.fixes.${th}.titre`), detail: t(`social.guide.fixes.${th}.detail`), image_url: null, pays_nom: null, lien: fixe }],
      source: t('social.guide.source', { applis: appli }),
      choix: choixSuite(),
      forme: 'suite',
    }
  }
  try {
    const r = await $fetch<{ data: { cartes: Carte[], elargi: boolean } | null }>(`${apiBase}/api/guide`, { params: { theme: th, pays: iso ?? undefined } })
    const cartes = (r.data?.cartes ?? []).map(c => ({ ...c, image_url: c.image_url?.startsWith('/uploads/') ? `${apiBase}${c.image_url}` : c.image_url }))
    if (!cartes.length) return { de: 'ia', texte: t('social.guide.rien'), choix: choixSuite(), forme: 'suite' }
    return {
      de: 'ia',
      texte: r.data?.elargi ? t('social.guide.ailleurs') : t('social.guide.trouve'),
      cartes,
      source: t('social.guide.source', { applis: [...new Set(cartes.map(c => APPLI_GENRE[c.genre] ?? c.genre))].join(', ') }),
      choix: choixSuite(),
      forme: 'suite',
    }
  }
  catch {
    return { de: 'ia', texte: t('social.guide.echec'), choix: choixSuite(), forme: 'suite' }
  }
}

async function repondre(promesse: Promise<Bulle> | Bulle) {
  pense.value = true
  bas()
  const [b] = await Promise.all([promesse, new Promise(r => setTimeout(r, 450))])
  pense.value = false
  fil.value.push(b as Bulle)
  bas()
}

function choisir(c: Choix) {
  fil.value.push({ de: 'moi', texte: libelle(c) })
  if (c.type === 'theme') {
    theme.value = c.id
    if (FIXES[c.id]) repondre(resultats(c.id, null))
    else repondre({ de: 'ia', texte: t('social.guide.ou'), choix: choixPays(), forme: 'pays' })
  }
  else if (c.type === 'pays') repondre(resultats(theme.value ?? 'tourisme', c.iso))
  else if (c.type === 'autre_pays') repondre({ de: 'ia', texte: t('social.guide.ou'), choix: choixPays(), forme: 'pays' })
  else if (c.type === 'autre_envie') { theme.value = null; repondre({ de: 'ia', texte: t('social.guide.quelle_envie'), choix: choixThemes(), forme: 'themes' }) }
  else {
    const cherchables = THEMES.filter(x => !FIXES[x.id])
    const th = cherchables[Math.floor(Math.random() * cherchables.length)]!.id
    theme.value = th
    repondre(resultats(th, null).then(b => ({ ...b, texte: t('social.guide.hasard') })))
  }
}

/** Un pays nommé dans la phrase : un, deux ou trois mots de suite, ou une ville connue. */
function paysDans(phrase: string): string | null {
  const mots = sansAccents(phrase).replace(/[^a-z' -]/g, ' ').split(/\s+/).filter(Boolean)
  for (const m of mots) if (VILLES[m]) return VILLES[m]!
  for (let n = 3; n >= 1; n--) {
    for (let i = 0; i + n <= mots.length; i++) {
      const iso = isoDepuisNomFr(mots.slice(i, i + n).join(' '))
      if (iso) return iso
    }
  }
  return null
}

function envoyer() {
  const brut = texte.value.trim()
  if (!brut) return
  texte.value = ''
  fil.value.push({ de: 'moi', texte: brut })
  const q = sansAccents(brut)
  // Ce que le guide ne lit jamais : il le dit, au lieu de chercher.
  if (/(coffre|mot de passe|password|message|prive|conversation)/.test(q)) {
    repondre({ de: 'ia', texte: t('social.guide.refus'), choix: choixThemes(), forme: 'themes' })
    return
  }
  const th = (Object.keys(MOTS) as Theme[]).find(k => MOTS[k].some(m => q.includes(m))) ?? theme.value
  const iso = paysDans(brut)
  if (th) { theme.value = th; repondre(resultats(th, iso)) }
  else if (iso) { theme.value = 'tourisme'; repondre(resultats('tourisme', iso)) }
  else repondre({ de: 'ia', texte: t('social.guide.pas_compris'), choix: choixThemes(), forme: 'themes' })
}

const ouvrirCarte = async (c: Carte) => { await navigateTo(c.lien) }
</script>

<template>
  <section class="flex h-full flex-col bg-af-surface" :aria-label="t('social.guide.titre')">
    <header class="flex shrink-0 items-center gap-2.5 bg-[#2B2D6E] px-3 py-2 text-af-surface">
      <span class="grid size-9 shrink-0 place-items-center rounded-full bg-af-surface"><img src="/icons/app/favicon-96x96.png" alt="" class="size-7" width="28" height="28"></span>
      <span class="min-w-0 flex-1">
        <b class="block font-af-titre text-[17px]/[1.15] font-normal">{{ t('social.guide.titre') }}</b>
        <small class="block truncate text-[12px] opacity-85">{{ t('social.guide.sous') }}</small>
      </span>
      <button type="button" class="grid size-8 place-items-center rounded-full hover:bg-af-surface/15" :aria-label="t('social.guide.recommencer')" :title="t('social.guide.recommencer')" @click="recommencer">
        <svg viewBox="0 0 24 24" class="size-[18px] fill-none stroke-current [stroke-linecap:round] [stroke-linejoin:round] [stroke-width:2]" aria-hidden="true"><path d="M20 11a8.1 8.1 0 0 0-15.5-2M4 4v5h5M4 13a8.1 8.1 0 0 0 15.5 2M20 20v-5h-5" /></svg>
      </button>
      <button type="button" class="rounded bg-af-or px-2.5 py-1.5 text-[12.5px] font-bold text-af-encre hover:bg-af-sable" @click="emit('discussions')">
        {{ t('social.guide.discussions') }}
      </button>
    </header>

    <p class="flex shrink-0 items-start justify-center gap-1.5 border-b border-af-bordure px-3 py-2 text-center text-[11.5px]/[1.35] text-af-atone">
      <AfricansIconeMenu nom="shield-check" class="mt-px size-3.5 shrink-0 text-af-vert" />{{ t('social.guide.garde') }}
    </p>

    <div ref="zone" class="min-h-0 flex-1 space-y-3 overflow-y-auto px-3 py-3" aria-live="polite">
      <div v-for="(b, i) in fil" :key="i">
        <p v-if="b.de === 'moi'" class="ms-auto w-fit max-w-[80%] rounded-lg bg-af-chocolat px-3 py-2 text-[13.5px]/[1.4] text-af-surface">{{ b.texte }}</p>
        <template v-else>
          <div class="flex items-start gap-2">
            <img src="/icons/app/favicon-96x96.png" alt="" class="mt-0.5 size-6 shrink-0 rounded-full border border-af-bordure bg-af-surface" width="24" height="24">
            <p class="max-w-[85%] rounded-lg bg-[#DFE0EE] px-3 py-2 text-[13.5px]/[1.4] text-af-encre">{{ b.texte }}</p>
          </div>

          <ul v-if="b.cartes?.length" class="mt-2 grid gap-2 ps-8">
            <li v-for="(c, j) in b.cartes" :key="j">
              <button type="button" class="flex w-full items-center gap-3 overflow-hidden rounded-lg border border-af-bordure bg-af-surface text-start transition-colors duration-150 ease-out hover:border-af-chocolat" @click="ouvrirCarte(c)">
                <img v-if="c.image_url" :src="c.image_url" alt="" class="h-16 w-20 shrink-0 object-cover" loading="lazy" @error="c.image_url = null">
                <span v-else class="grid h-16 w-20 shrink-0 place-items-center" :style="{ background: TEINTES[j % TEINTES.length] }">
                  <FilIcone :nom="THEMES.find(x => x.id === theme)?.icone ?? 'decouvrir'" class="size-8" />
                </span>
                <span class="grid min-w-0 py-2 pe-3">
                  <small class="text-[11px] font-bold uppercase tracking-[.08em] text-af-chocolat">{{ APPLI_GENRE[c.genre] ?? THEMES.find(x => x.id === c.genre)?.appli }}<template v-if="c.pays_nom"> · {{ nomPays(c.pays_nom) }}</template></small>
                  <b class="truncate font-af-titre text-[15px]/[1.25] font-normal text-af-encre">{{ c.titre }}</b>
                  <span v-if="c.detail" class="line-clamp-2 text-[12px]/[1.35] text-af-corps">{{ c.detail }}</span>
                </span>
              </button>
            </li>
          </ul>
          <p v-if="b.source" class="mt-1.5 ps-8 text-[11.5px] text-af-atone">{{ b.source }}</p>

          <!-- Les choix ne valent que pour la dernière bulle. -->
          <div v-if="b.choix && i === fil.length - 1" class="mt-2 ps-8">
            <ul v-if="b.forme === 'themes'" class="grid grid-cols-2 gap-1.5">
              <li v-for="(c, j) in b.choix" :key="j">
                <button type="button" class="flex h-full w-full items-center gap-2 rounded-lg border border-af-bordure bg-af-surface p-2 text-start transition-colors duration-150 ease-out hover:border-af-chocolat" @click="choisir(c)">
                  <span class="grid size-8 shrink-0 place-items-center rounded-full" :style="{ background: TEINTES[j % TEINTES.length] }">
                    <FilIcone :nom="c.type === 'theme' ? THEMES.find(x => x.id === c.id)!.icone : 'cercle'" class="size-5" />
                  </span>
                  <span class="grid min-w-0">
                    <b class="text-[13px]/[1.2] font-semibold text-af-encre">{{ libelle(c) }}</b>
                    <small v-if="c.type === 'theme'" class="truncate text-[11px] text-af-atone">{{ THEMES.find(x => x.id === c.id)!.appli }}</small>
                  </span>
                </button>
              </li>
            </ul>
            <div v-else class="flex flex-wrap gap-1.5">
              <button
                v-for="(c, j) in b.choix"
                :key="j"
                type="button"
                class="rounded-full border border-af-chocolat px-3 py-1 text-[12.5px] font-semibold text-af-chocolat transition-colors duration-150 ease-out hover:bg-af-chocolat hover:text-af-surface"
                @click="choisir(c)"
              >
                {{ libelle(c) }}
              </button>
            </div>
          </div>
        </template>
      </div>
      <p v-if="pense" class="ps-8 text-[12px] italic text-af-atone">{{ t('social.guide.pense') }}</p>
    </div>

    <form class="flex shrink-0 items-center gap-2 border-t border-af-bordure p-2" @submit.prevent="envoyer">
      <label class="min-w-0 flex-1">
        <span class="sr-only">{{ t('social.guide.entree') }}</span>
        <input v-model="texte" type="text" maxlength="200" :placeholder="t('social.guide.entree')" class="h-10 w-full rounded-lg border border-af-bordure bg-af-fond px-3 text-[13.5px] text-af-encre placeholder:text-af-atone focus:border-af-chocolat focus:outline-none">
      </label>
      <button type="submit" class="grid size-10 shrink-0 place-items-center rounded-full bg-af-chocolat text-af-surface hover:bg-af-chocolat-fonce disabled:opacity-40" :disabled="!texte.trim()" :aria-label="t('social.guide.envoyer')">
        <font-awesome-icon icon="fa-solid fa-paper-plane" class="rtl:-scale-x-100" />
      </button>
    </form>
  </section>
</template>
