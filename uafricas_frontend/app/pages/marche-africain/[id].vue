<script setup lang="ts">
/** Une annonce : le produit, la route, la personne. On écrit par la messagerie ; l'échange suivi commence là. */
import type { AnnonceMarche } from '~/composables/useMarche'
import { useMarcheAfricain, type AnnonceDetailAPI } from '~/composables/useMarcheAfricain'

definePageMeta({ layout: 'marche' })
type Detail = AnnonceMarche & { mienne: boolean, photos: string[], favori: boolean, echange: string | null, signalee: boolean }
const R = '/marche-africain'
const { x, appel, dire, rater, media, nomFiliere, reponse, chargerCompte, formaterDateCourte } = useMarche()
const { redirigerVersConnexion } = useAuth()
const { obtenirAnnonce } = useMarcheAfricain()
const { listerConversations, demanderOuverture } = useMessagerie()
const userStore = useUserStore()
const route = useRoute()
const id = route.params.id as string
const estId = /^[0-9a-f-]{36}$/i.test(id)
if (!estId) throw createError({ statusCode: 404, statusMessage: 'Page introuvable', fatal: true })
/* Aperçu des réseaux : lu au rendu serveur. Le détail d'avant porte aussi les coordonnées d'une entreprise. */
const { data: a, refresh, status } = await useAsyncData(`azm-annonce-${id}`, () => appel<Detail>('GET', `/annonces/${id}`).catch(() => null))
const { data: ancienne } = useAsyncData(`azm-annonce-plus-${id}`, () => obtenirAnnonce(id), { server: false })
const coord = computed<AnnonceDetailAPI | null>(() => (ancienne.value?.type_annonceur === 'entreprise' ? ancienne.value : null))
useApercuSocial(() => a.value && { titre: a.value.titre, description: a.value.texte ?? '', image: a.value.photo })
useRelireConnecte(refresh)
const ecrire = ref(false)
const texte = ref('')
const envoi = ref(false)
const signaler = ref(false)
const vue = ref(0)
onMounted(() => { useMarche().charger(); if (route.query.ecrire === '1' && a.value && !a.value.mienne) ecrire.value = true })
const IDEES = [1, 2, 3]
const envoyer = async () => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  const c = await chargerCompte(true)
  if ((c?.niveau ?? 0) < 1) { dire(x('publier.confirmez'), true); return navigateTo(`${R}/compte?retour=${id}`) }
  envoi.value = true
  try {
    const r = await appel<{ ami: string, echange: string | null }>('POST', `/annonces/${id}/ecrire`, { texte: texte.value })
    ecrire.value = false
    texte.value = ''
    dire(x('annonce.envoye'))
    await Promise.all([refresh(), listerConversations()])
    const [prenom = '', ...reste] = a.value!.auteur.nom.split(' ')
    demanderOuverture({ id: r.ami, nom: reste.join(' '), prenom, slug: null, photoUrl: null, fonction: null, pays: null })
  }
  catch (e) { rater(e) }
  finally { envoi.value = false }
}
const r = computed(() => (a.value?.de && a.value.vers && a.value.de !== a.value.vers && a.value.filiere ? reponse(a.value.de, a.value.vers, a.value.filiere) : null))
</script>

<template>
  <div class="w s2">
    <div v-if="!a && status !== 'pending'" class="vide"><h1>{{ x('annonce.partie') }}</h1><p>{{ x('annonce.partie_t') }}</p><NuxtLink class="b p" :to="`${R}/annonces`">{{ x('annonce.voir') }}</NuxtLink></div>
    <template v-else-if="a">
      <p class="nt" style="margin-bottom: 1rem"><NuxtLink class="l" :to="`${R}/annonces`">{{ x('annonces.titre') }}</NuxtLink></p>
      <div class="deuxcol" style="--droite: 360px"><article class="c form" style="align-content: start"><div v-if="a.photos.length" class="grandephoto"><img :src="media(a.photos[vue])" :alt="a.titre"></div><div v-if="a.photos.length > 1" class="puces"><button v-for="(p, i) in a.photos" :key="p" type="button" :aria-pressed="i === vue" :aria-label="x('annonce.photo_n', { n: i + 1 })" @click="vue = i">{{ i + 1 }}</button></div>
          <div class="rang serre"><span class="jeton n1">{{ x(`sens.${a.genre}`) }}</span><small>{{ formaterDateCourte(a.date) }}</small><NuxtLink v-if="a.filiere" class="l" :to="`${R}/filieres/${a.filiere}`">{{ nomFiliere(a.filiere) }}</NuxtLink></div>
          <h1>{{ a.titre }}</h1><p v-if="a.etat !== 'publiee'" class="av"><MarcheAzmIcone nom="info-circle" />{{ x('annonce.retiree') }}</p>
          <dl v-if="a.quantite || a.prix || a.ville" class="def"><template v-for="[k, v] in [['quantite', a.quantite], ['prix', a.prix], ['ville', a.ville]].filter(y => y[1])" :key="k!"><div><dt>{{ x(k === 'ville' ? 'jeux.ville' : `publier.${k}`) }}</dt><dd>{{ v }}</dd></div></template></dl>
          <MarcheAzmPetiteRoute :de="a.de ?? a.pays[0]" :vers="a.vers" />
          <p v-if="a.texte && a.texte !== a.titre" style="white-space: pre-line">{{ a.texte }}</p>
          <div v-if="r" class="av"><MarcheAzmIcone nom="bulb" /><span><b>{{ r.titre }}</b> {{ r.texte }} <NuxtLink class="l" :to="`${R}/route/${a.de}-${a.vers}?produit=${a.filiere}`">{{ x('commun.voir_route') }}</NuxtLink></span></div>
          <section v-if="coord && (coord.nom_entreprise || coord.contact_telephone || coord.contact_email || coord.contact_adresse || coord.site_web_url)"><h2>{{ x('annonce.coordonnees') }}</h2><ul class="lg"><li v-if="coord.nom_entreprise"><MarcheAzmIcone nom="building-store" />{{ coord.nom_entreprise }}</li><li v-if="coord.contact_telephone"><MarcheAzmIcone nom="phone" /><a class="l" :href="`tel:${coord.contact_telephone}`">{{ coord.contact_telephone }}</a></li><li v-if="coord.contact_email"><MarcheAzmIcone nom="mail" /><a class="l" :href="`mailto:${coord.contact_email}`">{{ coord.contact_email }}</a></li><li v-if="coord.contact_adresse"><MarcheAzmIcone nom="map-pin" />{{ coord.contact_adresse }}</li><li v-if="/^https?:/i.test(coord.site_web_url ?? '')"><MarcheAzmIcone nom="world" /><a class="l" :href="coord.site_web_url!" target="_blank" rel="noopener nofollow">{{ coord.site_web_url }}</a></li></ul></section></article>
        <aside class="form colle"><section class="c form"><NuxtLink :to="`/profil/${a.auteur.id}`"><MarcheAzmMembre :membre="a.auteur" :sous="a.ville" /></NuxtLink><p v-if="a.auteur.depuis" class="nt">{{ x('annonce.depuis', { date: formaterDateCourte(a.auteur.depuis) }) }}</p>
            <NuxtLink v-if="a.mienne" class="b p plein" :to="`${R}/mes-annonces`">{{ x('publier.gerer') }}</NuxtLink><template v-else><button type="button" class="b p plein" @click="ecrire = true"><MarcheAzmIcone nom="message" />{{ x('commun.ecrire') }}</button><NuxtLink v-if="a.echange" class="b plein" :to="`${R}/echanges/${a.echange}`"><MarcheAzmIcone nom="route" />{{ x('annonce.suivre') }}</NuxtLink><MarcheFavoriBouton :key="String(a.favori)" :annonce-id="a.id" :favori-initial="a.favori" avec-libelle variante="detail" /></template>
            <CommonBoutonPartager :texte="`${a.titre}, sur AfroZmarket`" /><p v-if="a.auteur.niveau === 2" class="nt">{{ x('annonce.vert') }}</p><button v-if="!a.mienne && !a.signalee" type="button" class="l" style="justify-self: start" @click="signaler = true"><MarcheAzmIcone nom="flag" />{{ x('commun.signaler') }}</button><p v-else-if="a.signalee" class="nt">{{ x('annonce.signalee') }}</p></section>
          <MarcheAzmPrudence /></aside></div>
      <MarcheAzmFenetre v-model="ecrire" :titre="x('annonce.ecrire_a', { nom: a.auteur.nom })"><form class="form" @submit.prevent="envoyer"><label class="ch">{{ x('annonce.message') }}<textarea v-model="texte" rows="4" minlength="5" maxlength="2000" required /></label><div class="puces"><button v-for="i in IDEES" :key="i" type="button" @click="texte = x(`annonce.idee_${i}`)">{{ x(`annonce.idee_${i}`) }}</button></div><p class="nt">{{ x('annonce.messagerie') }}</p><div><button class="b p" :disabled="envoi">{{ x('commun.envoyer') }}</button></div></form></MarcheAzmFenetre>
      <MarcheAzmSignaler v-if="signaler" :membre="a.auteur" :annonce="a.id" @fermer="v => { signaler = false; if (v) refresh() }" />
    </template>
  </div>
</template>
