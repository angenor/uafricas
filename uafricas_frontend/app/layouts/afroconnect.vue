<template>
  <!--
    Afroconnect : le gabarit large du site, plus la barre de l'application (retour,
    quatre entrées, « Annoncer ») et le pied commun. Le style de base vient
    d'AfroZmarket (`.azm`), ce qui est propre à Afroconnect de `.afc`.
  -->
  <NuxtLayout name="africans-large">
    <div class="azm afc flex-1">
      <div class="barre">
        <div class="w">
          <button v-if="!accueil" type="button" class="ret" :aria-label="x('barre.retour')" @click="retour"><MarcheAzmIcone nom="arrow-left" class="sens" /></button>
          <NuxtLink :to="R" class="nom">Afroconnect</NuxtLink>
          <nav :aria-label="x('barre.nav')">
            <NuxtLink v-for="e in NAV" :key="e.cle" :to="R + e.vers" :aria-current="chemin.startsWith(R + e.vers) || e.aussi?.some(p => chemin.startsWith(R + p)) ? 'page' : undefined"><AfroconnectIcone :nom="e.cle" /><span class="long">{{ x(`barre.${e.cle}`) }}</span><span class="court">{{ x(`barre.court_${e.cle}`) }}</span></NuxtLink>
          </nav>
          <NuxtLink :to="`${R}/liens`" class="moi" :aria-label="x('barre.liens')" :title="x('barre.liens')" :aria-current="chemin.startsWith(`${R}/liens`) ? 'page' : undefined"><MarcheAzmIcone nom="users-group" /></NuxtLink>
          <button type="button" class="b or" @click="annoncer = true"><MarcheAzmIcone nom="plus" />{{ x('barre.annoncer') }}</button>
        </div>
      </div>

      <slot />

      <footer class="fond-pied">
        <img src="/afroconnect/horizon.svg" alt="" loading="lazy">
        <div class="nuit"><div class="w">
          <div class="tete-pied"><div><h2>{{ x('pied.titre') }}</h2><p>{{ x('pied.texte') }}</p></div>
          <button type="button" class="b or" @click="annoncer = true">{{ x('barre.annoncer') }}</button></div>
          <nav :aria-label="x('pied.nav')"><NuxtLink v-for="p in PIED" :key="p.cle" :to="R + p.vers"><AfroconnectIcone :nom="p.icone" :taille="34" /><span><b>{{ x(`pied.${p.cle}`) }}</b><small>{{ x(`pied.${p.cle}_t`) }}</small></span></NuxtLink></nav>
          <p class="bas-pied">{{ x('pied.page') }} <NuxtLink :to="`${R}/protection`">{{ x('pied.protection') }}</NuxtLink> · <NuxtLink :to="`${R}/donnees`">{{ x('pied.donnees_lien') }}</NuxtLink></p>
        </div></div>
      </footer>
    </div>

    <!-- La bulle de la maquette : les activités, à portée de main partout sauf chez elles et dans un formulaire. -->
    <NuxtLink v-if="!sansBulle" :to="`${R}/activites`" class="afc-bulle" :class="{ haute: connecte }"><svg viewBox="0 0 128 96" aria-hidden="true"><path d="M24 6H104Q122 6 122 24V58Q122 76 104 76H96L102 92L78 76H24Q6 76 6 58V24Q6 6 24 6Z" fill="#A74916" stroke="#FFFDF8" stroke-width="5" stroke-linejoin="round" /><circle cx="46" cy="32" r="17" fill="#FFC24B" /><circle cx="82" cy="32" r="17" fill="#F7E3CF" /><g fill="#2A1A10"><circle cx="41" cy="29" r="2.8" /><circle cx="52" cy="29" r="2.8" /><circle cx="76" cy="29" r="2.8" /><circle cx="87" cy="29" r="2.8" /></g><path d="M38 37q8 7 16 0M74 37q8 7 16 0" stroke="#2A1A10" stroke-width="3" fill="none" stroke-linecap="round" /></svg><b>{{ x('barre.activites') }}</b><i /></NuxtLink>

    <AfroconnectFenetre v-model="annoncer" :titre="x('annoncer.que')">
      <div class="trois">
        <NuxtLink v-for="a in RAISONS" :key="a.cle" :to="R + a.vers" @click="annoncer = false"><img v-if="a.image" :src="`/afroconnect/${a.image}.svg`" alt=""><AfroconnectPortrait v-else :dessin="{ s: 1, h: 9, t: 2, f: 4, c: 3, m: 1 }" cadre="0 20 300 250" /><span><b>{{ x(`annoncer.${a.cle}`) }}</b><small>{{ x(`annoncer.${a.cle}_t`) }}</small></span><MarcheAzmIcone nom="arrow-right" class="sens" /></NuxtLink>
      </div>
      <p class="nt s1">{{ x('annoncer.enfant') }}</p>
    </AfroconnectFenetre>
    <div v-if="mot" class="azm-mot" :class="{ er: mot.erreur }" role="status">{{ mot.texte }}</div>
  </NuxtLayout>
</template>

<script setup lang="ts">
import '~/assets/css/marche.css'
import '~/assets/css/afroconnect.css'
import '~/assets/css/afroconnect-maquette.css'

const { x, mot } = useAfroconnect()
const route = useRoute()
const router = useRouter()
const R = '/retrouve-amis'
const NAV: Array<{ cle: string, vers: string, aussi?: string[] }> = [
  { cle: 'avis', vers: '/rechercher', aussi: ['/public', '/rencontres', '/merci', '/nouveau'] },
  { cle: 'route', vers: '/route', aussi: ['/groupes'] },
  { cle: 'activites', vers: '/activites' },
  { cle: 'baobab', vers: '/baobab' },
]
const PIED = [
  { cle: 'avis', vers: '/rechercher', icone: 'avis' }, { cle: 'annonces', vers: '/mes-recherches', icone: 'annoncer' }, { cle: 'retrouvable', vers: '/mon-profil', icone: 'retrouvable' },
  { cle: 'route', vers: '/route', icone: 'route' }, { cle: 'personnalites', vers: '/baobab?genre=personnalite', icone: 'personnalites' }, { cle: 'donnees', vers: '/donnees', icone: 'donnees' },
]
const RAISONS = [{ cle: 'chercher', vers: '/nouveau' }, { cle: 'merci', vers: '/merci', image: 'merci' }, { cle: 'rencontre', vers: '/rencontres', image: 'rencontre' }]
/** Après l’hydratation seulement : Vue ne corrige pas une classe rendue autrement par le serveur, et la bulle resterait sous la messagerie. */
const pret = ref(false)
onMounted(() => { pret.value = true })
const connecte = computed(() => pret.value && useUserStore().isAuthenticated)
const chemin = computed(() => route.path)
const accueil = computed(() => chemin.value.replace(/\/$/, '') === R)
const sansBulle = computed(() => ['/activites', '/nouveau', '/liens', '/rencontres', '/merci', '/groupes'].some(p => chemin.value.startsWith(R + p)))
const annoncer = useState('afc_annoncer', () => false)
const retour = () => (window.history.state?.back ? router.back() : router.push(R))
</script>
