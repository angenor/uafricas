<script setup lang="ts">
import { REGIONS, REGIONS_AFRIQUE, type DonneesCarte, type LangueCarte, type PaysCarte, type SalleCarte } from './donnees'
import type { EtatCarte } from './moteur'
import { useTextesCarte } from './textes'
import Couverture from './Couverture.vue'
import LigneLangue from './LigneLangue.vue'
import Rayon from './Rayon.vue'

/** Les langues que la carte montre, ou celles que l'on cherche. */
const props = defineProps<{
  donnees: DonneesCarte
  etat: EtatCarte
  salles: Map<string, SalleCarte>
  recherche: string
}>()
const emit = defineEmits<{ ouvrir: [code: string], choisir: [code: string], pays: [iso: string] }>()

const { t } = useI18n()
const { nomPays, nombre, comparer } = useTextesCarte()

/** Une région et ses salles, ou les salles où l'on parle : un rayon de couvertures. */
interface Groupe {
  cle: string
  titre: string
  /** « 7 salles », ou « Voir les 70 » quand le rayon ne montre pas tout. */
  compte: string
  voir: boolean
  vitrine: LangueCarte[]
  salles: LangueCarte[]
  autres: LangueCarte[]
}
interface Section {
  titre: string
  nombre: number
  pays?: PaysCarte[]
  tuiles?: LangueCarte[]
  lignes?: LangueCarte[]
  muette?: boolean
}
const MAX = 120
const VITRINE = 12

const simplifier = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()
const alpha = computed(() => [...props.donnees.langues].sort((a, b) => comparer(a.nom, b.nom)))
const presents = (l: LangueCarte) => props.salles.get(l.code)?.pris ?? 0

const parPresence = (ls: LangueCarte[]) => [...ls].sort((a, b) => presents(b) - presents(a))

/**
 * Les couvertures d'un rayon : là où l'on parle d'abord, puis les photos, puis
 * les langues qui savent dire bonjour. Deux langues voisines partagent parfois
 * une photo : la seconde attend la fin du rayon, comme celles déjà vues en haut.
 */
const photo = (l: LangueCarte) => props.donnees.photoDe(l.code)?.fichier
function vitrine(ls: LangueCarte[], dejaVues: LangueCarte[] = []) {
  const rang = (l: LangueCarte) => (photo(l) ? 2 : 0) + (l.bonjour ? 1 : 0)
  const vues = new Set(dejaVues.map(photo))
  const uniques: LangueCarte[] = []
  const doubles: LangueCarte[] = []
  for (const l of [...ls].sort((a, b) => presents(b) - presents(a) || rang(b) - rang(a))) {
    const f = photo(l)
    ;(f && vues.has(f) ? doubles : uniques).push(l)
    vues.add(f)
  }
  return [...uniques, ...doubles].slice(0, VITRINE)
}
function planche(titre: string, ls: LangueCarte[]): Section[] {
  return ls.length ? [{ titre, nombre: ls.length, tuiles: parPresence(ls) }] : []
}
const lignes = (titre: string, ls: LangueCarte[], muette = false): Section[] =>
  ls.length ? [{ titre, nombre: ls.length, lignes: ls.slice(0, MAX), muette }] : []

const q = computed(() => simplifier(props.recherche.trim()))

/** Vue d'ensemble : les rayons. Ailleurs, la liste suit la carte. */
const groupes = computed<Groupe[]>(() => {
  const { etat, salles } = props
  if (q.value || (etat.lieu && etat.lieu !== 'ameriques')) return []
  const groupe = (cle: string, titre: string, avec: LangueCarte[], autres: LangueCarte[], montrer = avec, dejaVues: LangueCarte[] = []): Groupe => {
    const couvertures = vitrine(montrer, dejaVues)
    const voir = avec.length > couvertures.length || !!autres.length
    const n = avec.length
    return { cle, titre, voir, vitrine: couvertures, salles: avec, autres,
      compte: voir ? t('afrolang.carte.voir_les', { n: nombre(n) }) : t('afrolang.carte.nb_salles_ici', { n: nombre(n) }, n) }
  }

  if (etat.lieu === 'ameriques') {
    const outre = alpha.value.filter(l => l.diaspora)
    const region = (l: LangueCarte) => REGIONS.find(([, pays]) => pays.includes(l.principal))?.[0] ?? 'caraibes'
    return REGIONS.flatMap(([cle]) => {
      const ls = outre.filter(l => region(l) === cle)
      if (!ls.length) return []
      const g = groupe(cle, t(`afrolang.carte.region_${cle}`), ls.filter(l => salles.has(l.code)), ls.filter(l => !salles.has(l.code)), ls)
      const tout = ls.length > g.vitrine.length
      return [{ ...g, voir: tout, compte: tout ? t('afrolang.carte.voir_les', { n: nombre(ls.length) }) : t('afrolang.carte.nb_langues', { n: nombre(ls.length) }, ls.length) }]
    })
  }

  const avec = alpha.value.filter(l => salles.has(l.code))
  const occupees = parPresence(avec.filter(presents))
  const parRegion = ([cle, pays]: [string, string[]]) => {
    const ici = alpha.value.filter(l => !l.diaspora && pays.includes(l.principal))
    return { cle, titre: t(`afrolang.carte.afrique_${cle}`), ici }
  }
  const regions = [
    ...REGIONS_AFRIQUE.map(parRegion),
    { cle: 'afrodescendantes', titre: t('afrolang.carte.afrodescendantes'), ici: alpha.value.filter(l => l.diaspora) },
  ]
  return [
    ...(occupees.length ? [groupe('direct', t('afrolang.carte.on_y_parle'), occupees, [])] : []),
    ...regions.flatMap(({ cle, titre, ici }) => {
      const s = ici.filter(l => salles.has(l.code))
      // Celles où l'on parle sont déjà tout en haut.
      return s.length ? [groupe(cle, titre, s, ici.filter(l => !salles.has(l.code)), s.filter(l => !presents(l)), occupees)] : []
    }),
  ].filter(g => g.vitrine.length)
})

const rayon = ref<string | null>(null)
const ouvert = computed(() => groupes.value.find(g => g.cle === rayon.value))

const sections = computed<Section[]>(() => {
  const { donnees, etat, salles } = props
  if (ouvert.value) {
    return [
      ...lignes(t('afrolang.carte.salles_titre'), parPresence(ouvert.value.salles)),
      ...lignes(t('afrolang.carte.sans_salle'), ouvert.value.autres, true),
    ]
  }
  if (q.value) {
    const debuteUnMot = (nom: string) => nom.startsWith(q.value) || nom.split(/[ -]/).some(m => m.startsWith(q.value))
    const pays = donnees.pays.filter(p => debuteUnMot(simplifier(nomPays(p.iso)))).slice(0, 4)
    const langues = alpha.value
      .filter((l) => {
        const j = l.cle.indexOf(q.value)
        return l.nomCle.startsWith(q.value) || j === 0 || (j > 0 && /[ (,’'-]/.test(l.cle[j - 1]!))
      })
      .sort((a, b) => Number(b.nomCle.startsWith(q.value)) - Number(a.nomCle.startsWith(q.value)) || Number(salles.has(b.code)) - Number(salles.has(a.code)))
    return [
      ...(pays.length ? [{ titre: t('afrolang.carte.pays'), nombre: pays.length, pays }] : []),
      ...lignes(t('afrolang.carte.langues'), langues),
    ]
  }
  if (!etat.lieu || etat.lieu === 'ameriques') return []
  const [x0, y0, x1, y1] = etat.cadre
  const enVue = donnees.parIso.has(etat.lieu)
    ? alpha.value.filter(l => !l.diaspora && l.pays.includes(etat.lieu!))
    : alpha.value.filter(l => l.placee && l.x >= x0 && l.x <= x1 && l.y >= y0 && l.y <= y1)
  return [
    ...planche(t('afrolang.carte.salles_titre'), enVue.filter(l => salles.has(l.code))),
    ...lignes(t('afrolang.carte.sans_salle'), enVue.filter(l => !salles.has(l.code)), true),
  ]
})

const boite = useTemplateRef<HTMLElement>('boite')
const retour = useTemplateRef<HTMLElement>('retour')
let haut = 0
function voirRayon(cle: string) {
  haut = boite.value?.scrollTop ?? 0
  rayon.value = cle
  nextTick(() => {
    boite.value?.scrollTo({ top: 0 })
    retour.value?.focus({ preventScroll: true })
  })
}
/** On retrouve les rayons là où on les avait laissés, le clavier sur le titre que l'on avait touché. */
function quitterRayon() {
  const rang = groupes.value.findIndex(g => g.cle === rayon.value)
  rayon.value = null
  nextTick(() => {
    boite.value?.scrollTo({ top: haut })
    boite.value?.querySelectorAll('.ac-rayon')[rang]?.querySelector<HTMLElement>('h3 button')?.focus({ preventScroll: true })
  })
}
// Un autre lieu ou une autre recherche repart du haut ; un simple déplacement, non.
watch([q, () => props.etat.lieu, () => props.etat.filtre], () => {
  rayon.value = null
  boite.value?.scrollTo({ top: 0 })
}, { flush: 'post' })

const viser = (code: string | null) => { props.etat.visee = code }
/** Une salle se choisit sans quitter la liste ; une langue sans salle ouvre sa fiche. */
const toucher = (l: LangueCarte) => (props.salles.has(l.code) && !q.value ? emit('choisir', l.code) : emit('ouvrir', l.code))
</script>

<template>
  <div ref="boite" class="ac-liste" @mouseleave="viser(null)">
    <header v-if="ouvert" class="ac-tete">
      <button ref="retour" type="button" class="ac-retour" @click="quitterRayon">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 6l-6 6 6 6" /></svg>
        {{ t('afrolang.carte.toutes_regions') }}
      </button>
      <h2>{{ ouvert.titre }}</h2>
    </header>
    <template v-else>
      <Rayon v-for="(g, k) in groupes" :key="g.cle" :titre="g.titre" :compte="g.compte" :voir="g.voir" :grand="g.cle === 'direct'" @voir="voirRayon(g.cle)">
        <li v-for="l in g.vitrine" :key="l.code">
          <Couverture :donnees="donnees" :langue="l" :presents="presents(l)" :choisie="etat.choisie === l.code" :vite="!k" @click="toucher(l)" @mouseenter="viser(l.code)" />
        </li>
      </Rayon>
    </template>

    <section v-for="s in sections" :key="s.titre" :class="{ 'ac-muette': s.muette }">
      <h3><span>{{ s.titre }}</span><span>{{ nombre(s.nombre) }}</span></h3>

      <ul v-if="s.pays" class="ac-lignes">
        <li v-for="p in s.pays" :key="p.iso">
          <button type="button" class="ac-ligne" @click="emit('pays', p.iso)">
            <span class="ac-couv">
              <svg :viewBox="`${p.b[0] - 1} ${p.b[1] - 1} ${p.b[2] - p.b[0] + 2} ${p.b[3] - p.b[1] + 2}`" aria-hidden="true">
                <path :d="p.d" class="ac-chez" />
              </svg>
            </span>
            <span><b>{{ nomPays(p.iso) }}</b><small>{{ t('afrolang.carte.nb_langues', { n: nombre(p.langues) }, p.langues) }}</small></span>
          </button>
        </li>
      </ul>

      <ul v-if="s.tuiles" class="ac-tuiles">
        <li v-for="l in s.tuiles" :key="l.code">
          <Couverture :donnees="donnees" :langue="l" :presents="presents(l)" :choisie="etat.choisie === l.code" @click="toucher(l)" @mouseenter="viser(l.code)" />
        </li>
      </ul>

      <ul v-if="s.lignes" class="ac-lignes">
        <li v-for="l in s.lignes" :key="l.code">
          <LigneLangue :donnees="donnees" :langue="l" :presents="presents(l)" @click="toucher(l)" @mouseenter="viser(l.code)" />
        </li>
      </ul>
      <p v-if="s.lignes && s.nombre > s.lignes.length" class="ac-note">{{ t('afrolang.carte.la_suite') }}</p>
    </section>
    <p v-if="!sections.length && !groupes.length" class="ac-note">
      {{ q ? t('afrolang.carte.rien', { terme: recherche.trim() }) : t('afrolang.carte.vide_ici') }}
    </p>
  </div>
</template>
