<script setup lang="ts">
/** Remplir un camion : de petites quantités partent ensemble. Aucun argent ne passe ici. */
import { estPays } from '~/marche/calculs'
import type { MembreMarche } from '~/composables/useMarche'

definePageMeta({ layout: 'marche' })
interface Camion { id: string, filiere: string | null, produit: string | null, de: string, vers: string, ville: string, capacite: number, depart: string | null, chef: MembreMarche, mien: boolean, parts: Array<{ tonnes: number, moi: boolean, membre?: MembreMarche } & Partial<MembreMarche>> }
const { x, appel, dire, rater, nomFiliere, formaterNombre, formaterDateCourte } = useMarche()
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const route = useRoute()
const mien = useMonPays()
useHead({ title: () => `${x('jeux.camions')} | AfroZmarket` })
const { data, refresh } = useAsyncData('azm-camions', () => appel<Camion[]>('GET', '/groupes'), { server: false })
useRelireConnecte(refresh)
const q = (k: string) => (typeof route.query[k] === 'string' ? route.query[k] as string : '')
const ouvrir = ref(false)
const vu = ref<Camion | null>(null)
const part = ref(1)
const envoi = ref(false)
const f = reactive({ filiere: '', produit: '', de: '', vers: '', ville: '', capacite: 20, tonnes: 2, depart: '' })
const proposer = () => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  Object.assign(f, { filiere: f.filiere || q('produit'), de: f.de || (estPays(q('de')) ? q('de') : mien.value), vers: f.vers || (estPays(q('vers')) ? q('vers') : '') })
  ouvrir.value = true
}
const chargees = (c: Camion) => c.parts.reduce((s, p) => s + Number(p.tonnes), 0)
const libre = (c: Camion) => Math.max(0, Number(c.capacite) - chargees(c))
const t = (n: number) => x('jeux.tonnes', { n: formaterNombre(n) }, n > 1 ? 2 : 1)
const agir = async (g: () => Promise<unknown>, mot: string) => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  envoi.value = true
  try { await g(); dire(x(mot)); vu.value = null; ouvrir.value = false; await refresh() }
  catch (e) { rater(e) }
  finally { envoi.value = false }
}
const creer = () => agir(() => appel('POST', '/groupes', { ...f, filiere: f.filiere || null, produit: f.produit || null, depart: f.depart || null }), 'jeux.camion_cree')
const prendre = (c: Camion) => agir(() => appel('PUT', `/groupes/${c.id}/part`, { tonnes: Number(part.value) }), 'jeux.place_prise')
const quitter = (c: Camion) => agir(() => appel('DELETE', c.mien ? `/groupes/${c.id}` : `/groupes/${c.id}/part`), 'jeux.place_laissee')
const nomPart = (p: Camion['parts'][number]) => (p.moi ? x('jeux.vous') : p.membre?.nom ?? p.nom ?? '')
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="x('jeux.camions')" :texte="x('jeux.camions_intro')"><button type="button" class="b p" @click="proposer"><MarcheAzmIcone nom="plus" />{{ x('jeux.proposer_camion') }}</button></MarcheAzmBandeau>
    <div class="w s2">
      <MarcheAzmRegle cle="camions" />
      <section class="s"><div class="tt"><h2>{{ x('jeux.cherchent') }}</h2><p>{{ x('jeux.partie_claire') }}</p></div>
        <div v-if="data?.length" class="g g3"><article v-for="c in data" :key="c.id" class="c form" style="gap: .8rem; align-content: start">
          <h3 class="rang serre"><MarcheAzmIcone :filiere="c.filiere" />{{ nomFiliere(c.filiere, c.produit) }}</h3><small>{{ x('jeux.depart_de', { ville: c.ville }) }}{{ c.depart ? `, ${formaterDateCourte(c.depart)}` : '' }}</small>
          <div class="camion" role="img" :aria-label="x('jeux.charge', { n: formaterNombre(chargees(c)), total: formaterNombre(c.capacite) })"><i v-for="(p, i) in c.parts" :key="i" :class="`g${i % 3}`" :style="{ width: `${p.tonnes / c.capacite * 100}%` }" /></div>
          <ul class="lg"><li v-for="(p, i) in c.parts" :key="i"><span style="flex: 1">{{ nomPart(p) }}</span><b>{{ t(Number(p.tonnes)) }}</b></li><li v-if="libre(c)"><span style="flex: 1">{{ x('jeux.place_libre') }}</span><b class="vert">{{ t(libre(c)) }}</b></li></ul>
          <MarcheAzmPetiteRoute :de="c.de" :vers="c.vers" /><button type="button" class="b" @click="vu = c; part = Number(c.parts.find(p => p.moi)?.tonnes ?? Math.min(1, libre(c) || 1))"><MarcheAzmIcone nom="users-plus" />{{ x(c.parts.some(p => p.moi) ? 'jeux.mon_camion' : libre(c) ? 'jeux.prendre' : 'jeux.complet') }}</button></article></div>
        <div v-else class="vide">{{ x('jeux.aucun_camion') }}<br><button type="button" class="b p" @click="proposer">{{ x('jeux.proposer_camion') }}</button></div>
        <p class="nt s2">{{ x('jeux.sans_paiement') }}</p></section>
      <MarcheAzmAutres sauf="camions" />
    </div>
    <MarcheAzmFenetre v-if="vu" :model-value="true" :titre="nomFiliere(vu.filiere, vu.produit)" @update:model-value="vu = null"><form class="form" @submit.prevent="prendre(vu)"><MarcheAzmPetiteRoute :de="vu.de" :vers="vu.vers" /><div><small>{{ x('jeux.organise') }}</small><MarcheAzmMembre :membre="vu.chef" /></div>
      <label class="ch">{{ x('jeux.votre_part') }}<input v-model="part" type="number" min="0.5" step="0.5" :max="libre(vu) + Number(vu.parts.find(p => p.moi)?.tonnes ?? 0)" required></label><p class="nt">{{ x('jeux.reste', { n: t(libre(vu)) }) }}</p>
      <div class="rang"><button class="b p" :disabled="envoi">{{ x(vu.parts.some(p => p.moi) ? 'jeux.changer_part' : 'jeux.prendre') }}</button><NuxtLink v-if="!vu.mien" class="b" :to="`/profil/${vu.chef.id}`"><MarcheAzmIcone nom="message" />{{ x('annuaire.lui_ecrire') }}</NuxtLink><button v-if="vu.parts.some(p => p.moi) || vu.mien" type="button" class="l" :disabled="envoi" @click="quitter(vu)">{{ x(vu.mien ? 'jeux.annuler_camion' : 'jeux.laisser') }}</button></div></form></MarcheAzmFenetre>
    <MarcheAzmFenetre v-model="ouvrir" :titre="x('jeux.proposer_camion')"><form class="form" @submit.prevent="creer"><MarcheAzmChoixProduit v-model="f.filiere" v-model:autre="f.produit" :libelle="x('guichet.produit')" /><div class="g g2"><MarcheAzmChoixPays v-model="f.de" :libelle="x('donnee.de')" /><MarcheAzmChoixPays v-model="f.vers" :libelle="x('donnee.vers')" /></div>
      <label class="ch">{{ x('jeux.ville_depart') }}<input v-model="f.ville" maxlength="80" required></label><div class="g g2"><label class="ch">{{ x('jeux.capacite') }}<input v-model.number="f.capacite" type="number" min="1" max="100" required></label><label class="ch">{{ x('jeux.votre_part') }}<input v-model.number="f.tonnes" type="number" min="0.5" step="0.5" :max="f.capacite" required></label></div>
      <label class="ch">{{ x('jeux.date_depart') }} <small>{{ x('commun.facultatif') }}</small><input v-model="f.depart" type="date"></label><div><button class="b p" :disabled="envoi">{{ x('barre.publier') }}</button></div></form></MarcheAzmFenetre>
  </div>
</template>
