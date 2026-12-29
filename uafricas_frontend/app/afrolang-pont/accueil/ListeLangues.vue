<script setup lang="ts">
import { lettresRares, REGIONS, type DonneesCarte, type LangueCarte, type PaysCarte, type SalleCarte } from './donnees'
import type { EtatCarte } from './moteur'
import { useTextesCarte } from './textes'
import VignetteLangue from './VignetteLangue.vue'
import LigneLangue from './LigneLangue.vue'

/** Les langues que la carte montre, ou celles que l'on cherche. */
const props = defineProps<{
  donnees: DonneesCarte
  etat: EtatCarte
  salles: Map<string, SalleCarte>
  recherche: string
}>()
const emit = defineEmits<{ ouvrir: [code: string], pays: [iso: string] }>()

const { t } = useI18n()
const { nomPays, lieuDe, nombre, comparer } = useTextesCarte()

interface Section {
  titre: string
  nombre: number
  pays?: PaysCarte[]
  /** Planche de photos : la première en grand. */
  une?: LangueCarte
  tuiles?: LangueCarte[]
  lignes?: LangueCarte[]
  muette?: boolean
}
const MAX = 120

const simplifier = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()
const alpha = computed(() => [...props.donnees.langues].sort((a, b) => comparer(a.nom, b.nom)))
const presents = (l: LangueCarte) => props.salles.get(l.code)?.pris ?? 0

/** Une salle où l'on parle ouvre la planche ; sinon une langue qui sait déjà dire bonjour. */
function planche(titre: string, ls: LangueCarte[]): Section[] {
  if (!ls.length) return []
  const tri = [...ls].sort((a, b) => presents(b) - presents(a))
  const une = presents(tri[0]!) ? tri[0]! : ls.find(l => l.voix) ?? ls.find(l => l.bonjour)
  return [{ titre, nombre: ls.length, une, tuiles: tri.filter(l => l !== une) }]
}
const lignes = (titre: string, ls: LangueCarte[], muette = false): Section[] =>
  ls.length ? [{ titre, nombre: ls.length, lignes: ls.slice(0, MAX), muette }] : []

const q = computed(() => simplifier(props.recherche.trim()))

const sections = computed<Section[]>(() => {
  const { donnees, etat, salles } = props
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
  if (etat.lieu === 'ameriques') {
    const outre = alpha.value.filter(l => l.diaspora)
    const region = (l: LangueCarte) => REGIONS.find(([, pays]) => pays.includes(l.pays[0] ?? ''))?.[0] ?? 'caraibes'
    return REGIONS.flatMap(([cle]) => planche(t(`afrolang.carte.region_${cle}`), outre.filter(l => region(l) === cle)))
  }
  const [x0, y0, x1, y1] = etat.cadre
  const enVue = !etat.lieu
    ? alpha.value
    : donnees.parIso.has(etat.lieu)
      ? alpha.value.filter(l => !l.diaspora && l.pays.includes(etat.lieu!))
      : alpha.value.filter(l => l.placee && l.x >= x0 && l.x <= x1 && l.y >= y0 && l.y <= y1)
  return [
    ...planche(t('afrolang.carte.salles_titre'), enVue.filter(l => salles.has(l.code))),
    ...(etat.filtre === 'salles' && !etat.lieu ? [] : lignes(t('afrolang.carte.sans_salle'), enVue.filter(l => !salles.has(l.code)), true)),
  ]
})

// Un autre lieu ou une autre recherche repart du haut ; un simple déplacement, non.
const boite = useTemplateRef<HTMLElement>('boite')
watch([q, () => props.etat.lieu, () => props.etat.filtre], () => boite.value?.scrollTo({ top: 0 }), { flush: 'post' })

const viser = (code: string | null) => { props.etat.visee = code }
</script>

<template>
  <div ref="boite" class="ac-liste" @mouseleave="viser(null)">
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
        <li v-if="s.une" class="ac-une">
          <button type="button" class="ac-tuile" @click="emit('ouvrir', s.une.code)" @mouseenter="viser(s.une.code)">
            <VignetteLangue :donnees="donnees" :langue="s.une" vite>
              <i v-if="s.une.voix"><svg width="18" height="18" viewBox="0 0 18 18" aria-hidden="true"><path d="M5 2.5v13l10-6.5z" fill="currentColor" /></svg></i>
            </VignetteLangue>
            <em v-if="s.une.bonjour" :class="{ 'ac-rare': lettresRares(s.une.bonjour) }">{{ s.une.bonjour }}</em>
            <b>{{ s.une.nom }}</b>
            <small>{{ lieuDe(s.une) }}</small>
            <small v-if="presents(s.une)" class="ac-presents">{{ t('afrolang.carte.presents', { n: presents(s.une) }, presents(s.une)) }}</small>
          </button>
        </li>
        <li v-for="l in s.tuiles" :key="l.code">
          <button type="button" class="ac-tuile" @click="emit('ouvrir', l.code)" @mouseenter="viser(l.code)">
            <VignetteLangue :donnees="donnees" :langue="l" />
            <b>{{ l.nom }}</b>
            <small>{{ lieuDe(l) }}</small>
            <small v-if="presents(l)" class="ac-presents">{{ t('afrolang.carte.presents', { n: presents(l) }, presents(l)) }}</small>
          </button>
        </li>
      </ul>

      <ul v-if="s.lignes" class="ac-lignes">
        <li v-for="l in s.lignes" :key="l.code">
          <LigneLangue :donnees="donnees" :langue="l" @click="emit('ouvrir', l.code)" @mouseenter="viser(l.code)" />
        </li>
      </ul>
      <p v-if="s.lignes && s.nombre > s.lignes.length" class="ac-note">{{ t('afrolang.carte.la_suite') }}</p>
    </section>
    <p v-if="!sections.length" class="ac-note">
      {{ q ? t('afrolang.carte.rien', { terme: recherche.trim() }) : t('afrolang.carte.vide_ici') }}
    </p>
  </div>
</template>
