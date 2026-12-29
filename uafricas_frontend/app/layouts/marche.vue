<template>
  <!--
    AfroZmarket : le gabarit large du site, plus la barre de l'application
    (retour, quatre entrées, Mon marché, Publier) et ses boutons flottants.
    Les fenêtres se posent dans `AfricansModale`, hors de `.azm` : leur contenu
    reprend la classe pour garder le même style.
  -->
  <NuxtLayout name="africans-large">
    <div class="azm flex-1">
      <div class="barre sans-papier">
        <div class="w">
          <button v-if="!accueil" type="button" class="ret" :aria-label="x('barre.retour')" @click="retour"><MarcheAzmIcone nom="arrow-left" /></button>
          <div>
            <NuxtLink to="/marche-africain" class="nom">AfroZmarket</NuxtLink>
            <button type="button" class="quoi" @click="quoi = true">{{ x('barre.quoi') }}</button>
          </div>
          <nav :aria-label="x('barre.nav')">
            <NuxtLink v-for="e in NAV" :key="e.cle" :to="e.vers" :aria-current="e.pages.some(p => chemin.startsWith(p)) ? 'page' : undefined">
              <MarcheAzmIcone :nom="e.icone" /><span>{{ x(`barre.${e.cle}`) }}<span v-if="e.cle === 'produits'" class="gd1">{{ ' ' + x('barre.phares') }}</span></span>
            </NuxtLink>
          </nav>
          <NuxtLink to="/marche-africain/mon-marche" class="moi" :aria-label="x('barre.moi')" :title="x('barre.moi')"><MarcheAzmIcone nom="heart" /></NuxtLink>
          <NuxtLink v-if="!accueil || defile" to="/marche-africain/publier" class="b or"><MarcheAzmIcone nom="plus" />{{ x('barre.publier') }}</NuxtLink>
        </div>
      </div>

      <slot />

      <div class="coins sans-papier">
        <NuxtLink v-if="annonces" to="/marche-africain/investir" class="coin terre bat" :aria-label="x('barre.diaspora_long')" :title="x('barre.diaspora_long')"><MarcheAzmIcone nom="heart-handshake" />{{ x('barre.diaspora') }}</NuxtLink>
        <NuxtLink v-if="!sansActivites" to="/marche-africain/activites" class="coin bat" :aria-label="x('barre.activites_long')"><MarcheAzmIcone nom="device-gamepad-2" />{{ x('barre.activites') }}<i /></NuxtLink>
      </div>
      <ClientOnly><button v-if="suite" type="button" class="b petit bas sans-papier" @click="descendre"><MarcheAzmIcone nom="arrow-down" />{{ x('barre.suite') }}</button></ClientOnly>
    </div>

    <AfricansModale v-model="quoi" :titre="x('quoi.titre')" ton="chocolat">
      <div class="azm" style="padding: 0">
        <p>{{ x('quoi.texte') }}</p>
        <ul class="lg s2">
          <li v-for="[i, k] in QUOI" :key="k"><MarcheAzmIcone :nom="i" /><span><b>{{ x(`quoi.${k}`) }}</b><small>{{ x(`quoi.${k}_t`) }}</small></span></li>
        </ul>
        <p class="nt s2">{{ x('quoi.gratuit') }}</p>
        <div class="rang s2"><NuxtLink class="b p" to="/marche-africain/guide" @click="quoi = false">{{ x('barre.guide') }}</NuxtLink><NuxtLink class="b" to="/marche-africain/prudence" @click="quoi = false">{{ x('commun.arnaques') }}</NuxtLink></div>
      </div>
    </AfricansModale>
    <div v-if="mot" class="azm-mot" :class="{ er: mot.erreur }" role="status">{{ mot.texte }}</div>
  </NuxtLayout>
</template>

<script setup lang="ts">
import '~/assets/css/marche.css'

const { x, charger, chargerCompte, mot } = useMarche()
const route = useRoute()
const router = useRouter()
const userStore = useUserStore()

const R = '/marche-africain'
const NAV = [
  { cle: 'produits', icone: 'star', vers: `${R}/filieres`, pages: [`${R}/filieres`, `${R}/zlecaf/`] },
  { cle: 'annonces', icone: 'speakerphone', vers: `${R}/annonces`, pages: [`${R}/annonces`] },
  { cle: 'annuaire', icone: 'users-group', vers: `${R}/annuaire`, pages: [`${R}/annuaire`] },
  { cle: 'guide', icone: 'book-2', vers: `${R}/guide`, pages: [`${R}/guide`] },
]
const QUOI: Array<[string, string]> = [['route', 'route'], ['speakerphone', 'annonces'], ['users-group', 'annuaire'], ['shield-check', 'confiance']]
const chemin = computed(() => route.path)
const accueil = computed(() => chemin.value.replace(/\/$/, '') === R)
const annonces = computed(() => chemin.value.startsWith(`${R}/annonces`) || route.name === 'marche-africain-id')
/** Pas de bouton « Activités » sur les activités elles-mêmes ni pendant une saisie. */
const sansActivites = computed(() => /\/(activites|publier|guichet|compte|inscrire|verificateur|donnee|prudence|bourses|chances)(\/|$)/.test(chemin.value) || !!route.query.feuille)

const quoi = ref(false)
const defile = ref(false)
const suite = ref(false)
const retour = () => (window.history.state?.back ? router.back() : router.push(R))
const mesurer = () => {
  defile.value = window.scrollY > 420
  suite.value = window.scrollY < 60 && document.documentElement.scrollHeight - window.innerHeight > 300
}
const descendre = () => window.scrollBy({ top: window.innerHeight * 0.72, behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' })
let taille: ResizeObserver | undefined
onMounted(() => {
  charger()
  chargerCompte()
  mesurer()
  addEventListener('scroll', mesurer, { passive: true })
  taille = new ResizeObserver(mesurer)
  taille.observe(document.body)
})
onBeforeUnmount(() => { removeEventListener('scroll', mesurer); taille?.disconnect() })
watch(() => userStore.isAuthenticated, () => chargerCompte(true))
</script>
