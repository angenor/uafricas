<script setup lang="ts">
/** La fiche ZLECAf d'un pays : la réponse d'abord, puis les preuves, les contacts, les textes. */
import { FICHE, type Atlas } from '~/marche/calculs'
import { comite, depot, noteFiche, PROTOCOLES, reponseDroits, SITES_UNIONS, SOURCES, statut, tarifs, type Ratifications } from '~/marche/ratifications'
import type { ActeurAPI } from '~/composables/useZlecaf'

const props = defineProps<{ pays: string, at: Atlas, rat: Ratifications, acteurs: ActeurAPI[] }>()
const { x, bi, nom, le, au, nb, nomFiliere, montant, monnaies, formaterDateCourte, sigle, uneUnion } = useMarche()
const R = '/marche-africain'
const c = props.pays
const p = FICHE[c]!
const ICONE = { g: 'check', o: 'clock', n: 'help' } as const
const rep = computed(() => reponseDroits(props.rat, c))
const st = computed(() => statut(props.rat, c))
const tar = computed(() => tarifs(props.rat, c))
const marches = computed(() => {
  const k = comite(props.rat, c)
  return [
    { t: 'signature', feu: st.value === 'non' ? 'n' : 'g', v: st.value === 'non' ? 'pas_signee' : 'faite', d: p.sig ? x('pays.le_date', { date: formaterDateCourte(p.sig) }) : '', s: SOURCES.depots },
    { t: 'ratification', feu: st.value === 'oui' ? 'g' : st.value === 'att' ? 'o' : 'n', v: st.value === 'oui' ? 'faite' : 'pas_encore', d: st.value !== 'oui' ? '' : depot(props.rat, c) ? x('pays.depot_le', { date: formaterDateCourte(depot(props.rat, c)!) }) : x('pays.depot_apres'), s: SOURCES.depots },
    { t: 'comite', feu: k.feu, v: `comite_${k.cas}`, d: bi(p.struct?.[0]?.[0]), s: p.struct?.[0]?.[2] ?? (k.feu === 'n' ? '' : SOURCES.comites) },
    { t: 'plan', feu: p.str === 'v' ? 'g' : p.str ? 'o' : 'n', v: `plan_${p.str ?? 'inconnu'}`, d: p.str ? x('pays.releve_2024') : '', s: p.str ? SOURCES.strategies : '' },
    { t: 'tarifs', feu: tar.value.feu, v: `tarifs_${tar.value.cas}`, d: '', s: tar.value.feu === 'n' ? '' : tar.value.source },
  ] as Array<{ t: string, feu: 'g' | 'o' | 'n', v: string, d: string, s: string }>
})
const libre = computed(() => props.rat.libre_circulation.includes(c))
const etatProt = (k: string) => {
  const f = p.prot?.[k]
  const r = props.rat.protocoles[k]?.pays[c]
  return f ? { feu: f[0], note: bi(f[1]), source: f[2] } : r ? { feu: 'g' as const, note: formaterDateCourte(r), source: '' } : null
}
const part = computed(() => props.at.partenaires(c))
const note = computed(() => noteFiche(props.rat, c, new Set(props.acteurs.map(a => a.type_acteur))))
const textes = computed(() => [
  ...(p.sig ? [[formaterDateCourte(p.sig), x('pays.accord_signe'), SOURCES.depots]] : []),
  ...(st.value === 'oui' ? [[depot(props.rat, c) ? x('pays.depot_le', { date: formaterDateCourte(depot(props.rat, c)!) }) : x('pays.depot_apres'), x('pays.accord_ratifie'), SOURCES.depots]] : []),
  ...(p.doc ?? []).map(d => [x('pays.a_lire'), bi(d[0]), d[1]]),
  ...(p.lois ?? []).map(l => [bi(l[1]), bi(l[0]), l[2]]),
  ...p.u.map(u => [x(`unions.${u}`), x('pays.regles_de_union', { union: uneUnion(u, true) }), SITES_UNIONS[u]!]),
])
const facile = computed(() => [
  { i: 'coin', t: 'droits', feu: tar.value.feu, v: x(`pays.tarifs_${tar.value.cas}`), d: x(`pays.tarifs_${tar.value.cas}_t`), s: tar.value.source },
  { i: 'id-badge-2', t: 'voyageurs', feu: p.ouv >= 70 ? 'g' : p.ouv >= 35 ? 'o' : 'n', v: x('pays.sur_100', { n: p.ouv }), d: x(p.sansv ? 'pays.sans_visa' : 'pays.ouverture') + (libre.value ? ` ${x('pays.libre_ratifie')}` : ''), s: SOURCES.visas },
  { i: 'coins', t: 'paiements', feu: p.papss === 'v' ? 'g' : p.papss ? 'o' : 'n', v: x(`pays.papss_${p.papss ?? 'inconnu'}`), d: x(`pays.papss_${p.papss ?? 'inconnu'}_t`), s: SOURCES.papss },
  { i: 'scale', t: 'unions', feu: p.u.length ? 'g' : 'n', v: p.u.map(sigle).join(', ') || x('commun.pas_releve'), d: p.u.length ? x('pays.union_t') : '', s: '' },
])
const donnee = `${R}/donnee?de=${c}&genre=regle`
</script>

<template>
  <section class="c nu"><div class="verdict" :class="`v-${rep}`"><span class="rond"><MarcheAzmIcone :nom="rep === 'g' ? 'check' : rep === 'o' ? 'clock' : 'x'" /></span><div><p>{{ x('pays.question_droits', { au: au(c), pays: nom(c) }) }}</p><h2>{{ x(`pays.droits_${rep}`) }}</h2><p>{{ rep === 'o' ? x(`pays.tarifs_${tar.cas}_t`) : x(`pays.droits_${rep}_t`) }}</p></div></div>
    <div style="padding: 1.5rem"><h2>{{ x('pays.ou_en_est', { pays: le(c) }, nb(c)) }}</h2>
      <ol class="marches"><li v-for="m in marches" :key="m.t" :class="`m-${m.feu}`"><i><MarcheAzmIcone :nom="ICONE[m.feu]" /></i><small>{{ x(`pays.${m.t}`) }}</small><b>{{ x(`pays.${m.v}`) }}</b><p v-if="m.d">{{ m.d }}</p><a v-if="m.s" class="l" :href="m.s" target="_blank" rel="noopener">{{ x('commun.source') }}</a><NuxtLink v-else class="l" :to="donnee">{{ x('pays.vous_savez') }}</NuxtLink></li></ol></div></section>
  <p class="nt s2 rang"><MarcheAzmIcone nom="refresh" /><span>{{ x('pays.releve_du', { date: formaterDateCourte(rat.releve_le) }) }} <template v-if="rat.dernier">{{ x('pays.dernier_pas', { pays: le(rat.dernier.pays), date: formaterDateCourte(rat.dernier.le) }, nb(rat.dernier.pays)) }}</template></span></p>
  <p v-if="['bf', 'ml', 'ne'].includes(c)" class="av"><MarcheAzmIcone nom="info-circle" />{{ x('pays.quitte_cedeao') }}</p>

  <section class="c s2"><div class="tt cote"><h2>{{ x('pays.protocoles', { au: au(c), pays: nom(c) }) }}</h2><NuxtLink class="l" :to="`${R}/zlecaf#protocoles`">{{ x('pays.cest_quoi') }}</NuxtLink></div>
    <div class="g g2"><div><h3>{{ x('pays.de_laccord') }}</h3><ul class="lg"><li v-for="z in PROTOCOLES.slice(0, 3)" :key="z.cle"><MarcheAzmIcone :nom="z.icone" /><b style="flex: 1">{{ x(`protocoles.${z.cle}`) }}</b><span :class="{ vert: st === 'oui' }">{{ x(st === 'oui' ? 'pays.en_vigueur' : 'pays.pas_encore') }}</span></li></ul>
        <h3 style="margin-top: 1rem">{{ x('pays.circuler') }}</h3><ul class="lg"><li><MarcheAzmIcone nom="id-badge-2" /><div style="flex: 1"><b>{{ x('pays.personnes') }}</b><small>{{ x('pays.personnes_t', { n: rat.libre_circulation.length }) }}</small></div><span :class="{ vert: libre }">{{ x(libre ? 'pays.ratifie' : 'pays.pas_ratifie') }}</span></li></ul></div>
      <div><h3>{{ x('pays.cinq_nouveaux') }}</h3><ul class="lg"><li v-for="z in PROTOCOLES.slice(3)" :key="z.cle"><MarcheAzmIcone :nom="z.icone" /><div style="flex: 1"><b>{{ x(`protocoles.${z.cle}`) }}</b><small v-if="etatProt(z.cle)?.note">{{ etatProt(z.cle)!.note }} <a v-if="etatProt(z.cle)!.source" class="l" :href="etatProt(z.cle)!.source" target="_blank" rel="noopener">{{ x('commun.source') }}</a></small></div><span :class="{ vert: etatProt(z.cle)?.feu === 'g' }">{{ x(!etatProt(z.cle) ? 'commun.pas_releve' : etatProt(z.cle)!.feu === 'g' ? 'pays.ratifie' : etatProt(z.cle)!.feu === 'o' ? 'pays.en_cours' : 'pays.pas_encore') }}</span></li></ul></div></div></section>

  <dl class="c def s2"><div v-for="[t, v] in [['capitale', bi(p.cap)], ['langue', x(`langues.${p.l}`)], [p.dev.length > 1 ? 'monnaies' : 'monnaie', monnaies(c)], ['indicatif', p.ind], [p.port ? 'port' : 'ports_voisins', bi(p.port ?? p.voisin)]]" :key="t"><dt>{{ x(`pays.${t}`) }}</dt><dd>{{ v }}</dd></div></dl>
  <p v-if="p.dnote" class="nt">{{ bi(p.dnote) }}</p>
  <section class="c g g4 s2">
    <div><h3>{{ x('pays.ce_quil_vend', {}, nb(c)) }}</h3><ul class="lg"><li v-for="f in (at.ventes[c] ?? []).slice(0, 3)" :key="f"><MarcheAzmIcone :filiere="f" /><NuxtLink :to="`${R}/filieres/${f}`"><b>{{ nomFiliere(f) }}</b></NuxtLink></li></ul></div>
    <div><h3>{{ x('pays.ce_quil_achete', {}, nb(c)) }}</h3><ul class="lg"><li v-for="z in (at.achats[c] ?? []).slice(0, 3)" :key="z[0]"><MarcheAzmIcone :filiere="z[0]" /><NuxtLink :to="`${R}/filieres/${z[0]}`" style="flex: 1"><b>{{ nomFiliere(z[0]) }}</b></NuxtLink><b class="vert">{{ montant(z[1]) }}</b></li></ul><p v-if="!at.achats[c]" class="nt">{{ x('commun.pas_releve') }}</p></div>
    <div v-for="[t, l, vend] in ([['a_qui_achete', part.fournisseurs, false], ['a_qui_vend', part.clients, true]] as const)" :key="t"><h3>{{ x(`pays.${t}`, {}, nb(c)) }}</h3><ul class="lg"><li v-for="[q, v] in l" :key="q"><MarcheAzmDrapeau :pays="q" /><NuxtLink :to="`${R}/route/${vend ? `${c}-${q}` : `${q}-${c}`}`" style="flex: 1"><b>{{ nom(q) }}</b></NuxtLink><b class="vert">{{ montant(v) }}</b></li></ul><p v-if="!l.length" class="nt">{{ x('commun.pas_releve') }}</p></div>
  </section>

  <div class="g g3 s2">
    <section id="contacts" class="c"><h2>{{ x('pays.qui_contacter') }}</h2><ul class="lg"><li v-if="p.foc"><MarcheAzmIcone nom="flag-2" /><a class="tout" :href="SOURCES.contacts" target="_blank" rel="noopener"><span><small>{{ x('pays.point_focal') }}</small><b>{{ p.foc }}</b></span></a></li></ul><MarcheAzmContacts :acteurs="acteurs" />
      <ul class="lg"><li v-for="m in ['autorite_commerce', 'chambre_commerce', 'normes_controle'].filter(t => !acteurs.some(a => a.type_acteur === t))" :key="m"><MarcheAzmIcone nom="plus" /><NuxtLink class="tout" :to="`${R}/inscrire?pays=${c}&metier=${m}`"><span><small>{{ x(`metiers.${m}`) }}</small><b>{{ x('pays.a_completer') }}</b></span></NuxtLink></li></ul></section>
    <section class="c"><h2>{{ x('pays.textes') }}</h2><ul class="lg"><li v-for="[s, t, u] in textes" :key="t"><MarcheAzmIcone nom="file-text" /><a class="tout" :href="u" target="_blank" rel="noopener"><span><small>{{ s }}</small><b>{{ t }}</b></span></a></li><li><MarcheAzmIcone nom="plus" /><NuxtLink class="tout" :to="donnee"><span><small>{{ x('pays.loi') }}</small><b class="vert">{{ x('pays.ajouter_texte') }}</b></span></NuxtLink></li></ul></section>
    <section class="c"><h2>{{ x('pays.frontiere') }}</h2><ul class="lg">
      <li><MarcheAzmIcone nom="coin" /><a class="tout" :href="SOURCES.etariff" target="_blank" rel="noopener"><span><small>e-Tariff Book</small><b>{{ x('pays.droits') }}</b></span></a></li>
      <li><MarcheAzmIcone nom="certificate" /><a class="tout" :href="SOURCES.origine" target="_blank" rel="noopener"><span><small>{{ x('route.guide_origine') }}</small><b>{{ x('route.origine') }}</b></span></a></li>
      <li><MarcheAzmIcone nom="door-enter" /><a class="tout" :href="SOURCES.visas" target="_blank" rel="noopener"><span><small>{{ x('pays.voyageurs') }}</small><b>{{ p.sansv ? x('visa.sans') : x('pays.sur_100', { n: p.ouv }) }}</b></span></a></li>
      <li><MarcheAzmIcone nom="truck" /><NuxtLink class="tout" :to="`${R}/annuaire?famille=transit&pays=${c}`"><span><small>AfroZtransit</small><b>{{ x(p.port ? 'pays.port_de' : 'pays.par_ports', { port: bi(p.port ?? p.voisin) }) }}</b></span></NuxtLink></li>
      <li><MarcheAzmIcone nom="alert-triangle" /><NuxtLink class="tout" :to="`${R}/activites/ca-bloque?de=${c}`"><span><small>{{ x('pays.obstacle') }}</small><b>{{ x('route.signaler') }}</b></span></NuxtLink></li></ul></section>
  </div>
  <p class="rang s2" role="img" :aria-label="x('pays.note', { n: note })"><b class="gros vert" style="font-size: 1.3rem">{{ x('pays.note', { n: note }) }}</b><span class="jauge"><i v-for="i in 8" :key="i" :class="{ f: i <= note }" /></span><span class="nt">{{ x(note === 8 ? 'pays.fiche_complete' : 'pays.fiche_aidez') }}</span></p>
  <section class="s"><div class="tt"><h2>{{ x('pays.facilite') }}</h2></div><div class="g g4"><div v-for="z in facile" :key="z.t" class="c feu" :class="`f-${z.feu}`"><MarcheAzmIcone :nom="z.i" /><br><small>{{ x(`pays.${z.t}`) }}</small><h3 :class="{ vert: z.feu === 'g' }">{{ z.v }}</h3><p>{{ z.d }}</p><a v-if="z.s" class="l" :href="z.s" target="_blank" rel="noopener">{{ x('commun.source') }}</a></div></div></section>
</template>
