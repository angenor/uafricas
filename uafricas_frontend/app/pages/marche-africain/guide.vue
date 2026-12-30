<script setup lang="ts">
/** Le guide ZLECAf : quatre questions, mon dossier, les 54 fiches, la carte des étapes, le desk. */
import { CODES, paysDeUnion, UNIONS, FICHE } from '~/marche/calculs'
import { comite, noteFiche, SOURCES, statut, tarifs, type Feu, type Ratifications } from '~/marche/ratifications'

definePageMeta({ layout: 'marche' })
const { x, fr, appel, nom, le, nb, formaterDateCourte , sigle } = useMarche()
const R = '/marche-africain'
useHead({ title: () => `${x('guide.titre')} | AfroZmarket`, meta: [{ name: 'description', content: () => x('guide.texte') }] })
const QUESTIONS = [['coin', 'droits', SOURCES.etariff], ['certificate', 'origine', SOURCES.origine], ['shield-check', 'normes', `${R}/annuaire?metier=normes_controle`], ['truck', 'transport', `${R}/annuaire?famille=transit`]] as const
const LIENS = [['coin', 'droits', 'e-Tariff Book', SOURCES.etariff], ['certificate', 'origine', 'wcoomd.org', SOURCES.origine], ['alert-triangle', 'obstacle', 'tradebarriers.africa', SOURCES.obstacles], ['coins', 'payer', 'PAPSS', SOURCES.papss], ['id-badge-2', 'visas', 'visaopenness.org', SOURCES.visas], ['scale', 'accord', 'au-afcfta.org', 'https://au-afcfta.org'], ['building-bank', 'financer', 'Afreximbank', 'https://www.afreximbank.com'], ['chart-candle', 'bourses', 'ASEA', 'https://african-exchanges.org/membership']]
const PAPIERS = [['file-text', 'facture'], ['certificate', 'origine'], ['badge', 'douane'], ['ship', 'titre'], ['leaf', 'phyto'], ['shield-check', 'sanitaire']]
const dossier = ref<boolean[]>([])
onMounted(() => { try { const v = JSON.parse(localStorage.getItem('azm_dossier') ?? '[]'); if (Array.isArray(v)) dossier.value = v } catch { /* stockage fermé */ } })
const cocher = (i: number) => { dossier.value[i] = !dossier.value[i]; try { localStorage.setItem('azm_dossier', JSON.stringify(dossier.value)) } catch { /* stockage fermé */ } }
const prets = computed(() => [0, 1, 2, 3].filter(i => dossier.value[i]).length)

const { data: comptes } = useAsyncData('azm-annuaire-comptes', () => appel<{ par_pays: Record<string, string[]> }>('GET', '/annuaire/comptes'), { server: false })
const triees = computed(() => [...CODES].sort((a, b) => nom(a).localeCompare(nom(b))))

const vue = ref<'ratification' | 'tarifs' | 'comite' | 'libre'>('ratification')
const union = ref('')
const feu = (r: Ratifications, c: string): Feu => vue.value === 'tarifs' ? tarifs(r, c).feu : vue.value === 'comite' ? comite(r, c).feu : vue.value === 'libre' ? (r.libre_circulation.includes(c) ? 'g' : 'n') : ({ oui: 'g', att: 'o', non: 'n' } as const)[statut(r, c)]
const teintes = (r: Ratifications) => Object.fromEntries(CODES.map(c => [c, union.value ? (FICHE[c]!.u.includes(union.value) ? 't-4' : 't-0') : `t-${feu(r, c)}`]))
const total = (r: Ratifications, k: Feu) => CODES.filter(c => feu(r, c) === k).length
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="x('guide.titre')" :texte="x('guide.texte')"><NuxtLink class="b" :to="`${R}/zlecaf`"><MarcheAzmIcone nom="help" />{{ x('zlecaf.quoi') }}</NuxtLink></MarcheAzmBandeau>
    <div class="w s2">
      <ol class="chemin">
        <li v-for="([i, k, u], n) in QUESTIONS" :key="k">
          <span class="jalon"><MarcheAzmIcone :nom="i" /><b>{{ n + 1 }}</b></span>
          <small>{{ x(`route.${k}`) }}</small>
          <h2>{{ x(`guide.${k}`) }}</h2>
          <p>{{ x(`guide.${k}_t`) }}</p>
          <NuxtLink class="b" :to="u" :target="u.startsWith('http') ? '_blank' : undefined">{{ x(`guide.${k}_b`) }}<MarcheAzmIcone :nom="u.startsWith('http') ? 'external-link' : 'arrow-right'" /></NuxtLink>
        </li>
      </ol>

      <section class="c pale s2"><div class="tt cote"><div><h2>{{ x('guide.dossier') }}</h2><p>{{ x('guide.dossier_t') }}</p></div><div class="avance"><p role="status"><b class="gros vert">{{ prets }}</b> {{ x('guide.sur_4') }}<b v-if="prets === 4" class="vert"> {{ x('guide.pret') }}</b></p><span aria-hidden="true"><i v-for="n in 4" :key="n" :class="{ fait: n <= prets }" /></span></div></div>
        <div class="g g3"><button v-for="([i, k], n) in PAPIERS" :key="k" type="button" class="outil papier" :aria-pressed="!!dossier[n]" @click="cocher(n)"><span class="rang serre" style="width: 100%; justify-content: space-between"><MarcheAzmIcone class="gd" :nom="i!" /><span class="case"><MarcheAzmIcone v-if="dossier[n]" nom="check" /></span></span><b>{{ x(`guide.p_${k}`) }}</b><small>{{ x(`guide.p_${k}_t`) }}</small><small class="pour">{{ x(n < 4 ? 'guide.pour_tous' : n === 4 ? 'guide.vegetaux' : 'guide.animaux') }}</small></button></div></section>

      <MarcheAzmPret v-slot="{ rat }">
        <section class="s"><div class="tt"><h2>{{ x('guide.fiches') }}</h2><p>{{ x('guide.fiches_t') }}</p></div><p class="av" style="margin-bottom: 1rem"><MarcheAzmIcone nom="info-circle" /><span><b>{{ x('guide.note') }}</b> {{ x('guide.note_t') }}</span></p>
          <div class="g fiches"><NuxtLink v-for="c in triees" :key="c" class="voisin" :to="`${R}/zlecaf/${c}?onglet=regles`"><MarcheAzmDrapeau :pays="c" /><span style="flex: 1; min-width: 0"><b style="font-family: inherit; font-weight: 600">{{ nom(c) }}</b><small>{{ FICHE[c]!.dev.map(d => d[fr ? 0 : 1]).join(` ${x('commun.et')} `) }}</small></span><span v-if="comptes" class="vert" style="white-space: nowrap; font-weight: 600" :aria-label="x('pays.note', { n: noteFiche(rat, c, new Set(comptes.par_pays[c] ?? [])) })">{{ noteFiche(rat, c, new Set(comptes.par_pays[c] ?? [])) }}/8</span></NuxtLink></div></section>
        <section class="c s"><h2>{{ x('guide.liens') }}</h2><div class="g g4"><a v-for="[i, k, s, u] in LIENS" :key="k" class="rang serre" :href="u" target="_blank" rel="noopener"><span class="rond"><MarcheAzmIcone :nom="i!" /></span><span><b>{{ x(`guide.l_${k}`) }}</b><small style="display: block">{{ s }}</small></span></a></div></section>
        <section class="c g g73 s"><MarcheAzmCarte :nom="x('guide.ou_en')" :teintes="teintes(rat)" @choisir="navigateTo(`${R}/zlecaf/${$event}?onglet=regles`)" />
          <div><h2>{{ x('guide.ou_en') }}</h2><p>{{ x('guide.ou_en_t') }}</p>
            <div class="puces s2" role="group"><button v-for="k in (['ratification', 'tarifs', 'comite', 'libre'] as const)" :key="k" type="button" :aria-pressed="!union && vue === k" @click="vue = k; union = ''">{{ x(`guide.v_${k}`) }}</button></div>
            <ul v-if="!union" class="legende" style="display: grid; font-size: 1rem"><li v-for="k in (['g', 'o', 'n'] as const).filter(z => total(rat, z))" :key="k"><i :class="`t-${k}`" /><b class="gros">{{ total(rat, k) }}</b>{{ x(`guide.${vue}_${k}`, {}, total(rat, k)) }}</li></ul>
            <h3 class="s2">{{ x('guide.union') }}</h3><p>{{ x('guide.union_t') }}</p>
            <div class="puces" style="margin-top: .6rem"><button v-for="u in UNIONS" :key="u" type="button" :aria-pressed="union === u" @click="union = union === u ? '' : u">{{ sigle(u) }} <small style="color: inherit">{{ paysDeUnion(u).length }}</small></button></div>
            <p v-if="union" style="margin-top: .75rem"><b>{{ x(`unions.${union}`) }}.</b> {{ paysDeUnion(union).map(nom).join(', ') }}.</p></div></section>
        <p class="nt s2 rang"><MarcheAzmIcone nom="refresh" />{{ x('pays.releve_du', { date: formaterDateCourte(rat.releve_le) }) }} {{ rat.dernier ? x('pays.dernier_pas', { pays: le(rat.dernier.pays), date: formaterDateCourte(rat.dernier.le) }, nb(rat.dernier.pays)) : '' }}</p>
        <p class="nt">{{ x('guide.sources', { n: CODES.filter(c => statut(rat, c) === 'oui').length + 1 }) }} <a class="l" :href="SOURCES.tarifs" target="_blank" rel="noopener">tralac</a></p>
      </MarcheAzmPret>
      <div class="s"><MarcheAzmDesk /></div>
    </div>
  </div>
</template>
