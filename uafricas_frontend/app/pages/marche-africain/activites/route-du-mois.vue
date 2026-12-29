<script setup lang="ts">
/** La route du mois : cinq métiers se réunissent pour ouvrir une vraie place à prendre. */
import type { MembreMarche } from '~/composables/useMarche'

definePageMeta({ layout: 'marche' })
interface RouteMois { mois: string, de: string, vers: string, filiere: string, fin: string, roles: Record<string, MembreMarche & { moi: boolean }> }
const { x, appel, dire, rater, atlas, nom, Le, le, du, au, nb, nomFiliere, montant } = useMarche()
const { redirigerVersConnexion } = useAuth()
const { formaterDate } = useFormatLocale()
const R = '/marche-africain'
useHead({ title: () => `${x('jeux.mois')} | AfroZmarket` })
const ROLES = [['vend', 'building-store'], ['ach', 'package'], ['tra', 'truck'], ['tri', 'file-text'], ['lan', 'language']] as const
const { data: d, refresh } = useAsyncData('azm-route-mois', () => appel<RouteMois | null>('GET', '/route-du-mois'), { server: false })
useRelireConnecte(refresh)
const n = computed(() => Object.keys(d.value?.roles ?? {}).length)
const achat = computed(() => (atlas.value && d.value ? atlas.value.achat(d.value.vers, d.value.filiere) : undefined))
const mois = computed(() => (d.value ? formaterDate(d.value.mois, { month: 'long', year: 'numeric', timeZone: 'UTC' }) : ''))
const envoi = ref(false)
const agir = async (methode: 'PUT' | 'DELETE', role: string) => {
  if (!useUserStore().isAuthenticated) return redirigerVersConnexion()
  envoi.value = true
  try { await appel(methode, `/route-du-mois/${role}`); dire(x(methode === 'PUT' ? 'jeux.role_pris' : 'jeux.role_laisse')); await refresh() }
  catch (e) { rater(e) }
  finally { envoi.value = false }
}
const partage = ref(false)
onMounted(useMarche().charger)
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="x('jeux.mois')" :texte="x('jeux.mois_intro')" />
    <div class="w s2"><MarcheAzmRegle cle="mois" />
      <section v-if="d" class="c s2"><div class="tt cote" style="align-items: start"><div><small>{{ mois }}</small><h2>{{ x('jeux.mois_titre', { produit: nomFiliere(d.filiere), a: nom(d.de), b: nom(d.vers), du: du(d.de), vers: le(d.vers) }) }}</h2><p v-if="achat">{{ x('jeux.mois_achat', { pays: Le(d.vers), montant: montant(achat[1]), au: achat[2][0] ? au(achat[2][0][0]) : '', nom: achat[2][0] ? nom(achat[2][0][0]) : '' }, nb(d.vers)) }}</p></div>
          <MarcheAzmTampon v-if="n >= 5" :haut="nom(d.de)" :bas="nom(d.vers)" :centre="x('jeux.ouverte')" :filiere="d.filiere" :dit="x('jeux.equipe_complete')" /><p v-else><b class="grand">{{ n }}</b> <small>{{ x('jeux.sur_5') }}</small></p></div>
        <div class="noms s2"><span><MarcheAzmDrapeau :pays="d.de" grand /><b>{{ nom(d.de) }}</b></span><MarcheAzmIcone nom="arrow-right" /><span><MarcheAzmDrapeau :pays="d.vers" grand /><b>{{ nom(d.vers) }}</b></span></div>
        <ol class="g cinqcol s2"><li v-for="[k, i] in ROLES" :key="k" class="c" :class="{ pale: d.roles[k] }"><MarcheAzmIcone class="gd" :nom="d.roles[k] ? 'check' : i" /><h3>{{ x(`jeux.role_${k}`) }}</h3><small>{{ d.roles[k] ? d.roles[k]!.nom : x(`jeux.role_${k}_t`) }}</small><button v-if="d.roles[k]?.moi" type="button" class="l" :disabled="envoi" @click="agir('DELETE', k)">{{ x('jeux.laisser') }}</button><button v-else-if="!d.roles[k]" type="button" class="b petit" style="margin-top: .6rem" :disabled="envoi" @click="agir('PUT', k)">{{ x('jeux.cest_moi') }}</button></li></ol>
        <div class="rang s2"><span style="flex: 1 1 16rem">{{ n >= 5 ? x('jeux.equipe_complete') : x('jeux.manque', { n: 5 - n }, 5 - n) }}</span><button type="button" class="b" @click="partage = true"><MarcheAzmIcone nom="share" />{{ x('jeux.inviter') }}</button><NuxtLink class="b" :to="`${R}/route/${d.de}-${d.vers}?produit=${d.filiere}`"><MarcheAzmIcone nom="route" />{{ x('commun.voir_route') }}</NuxtLink></div>
        <AfricansModalePartage :is-open="partage" :titre="x('jeux.mois')" :texte-partage="x('jeux.mois_titre', { produit: nomFiliere(d.filiere), a: nom(d.de), b: nom(d.vers), du: du(d.de), vers: le(d.vers) })" sans-mur @close="partage = false" /></section>
      <p class="nt s2">{{ x('jeux.mois_pied') }}</p><MarcheAzmAutres sauf="mois" /></div>
  </div>
</template>
