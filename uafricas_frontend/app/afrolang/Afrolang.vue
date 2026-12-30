<template>
<div class="afrolang" :class="'p-' + page">
  <!-- En-tête de la démonstration : sur la plateforme, c'est celui d'AfricanS qui s'affiche. -->
  <header v-if="entete" class="entete"><a class="logo" href="#/village"><img src="/afrolang/images/logo-africans.png" alt="AfricanS, le village" width="120" height="56"></a><button type="button" class="chercher-partout" aria-label="Chercher sur AfricanS" @click="palette = true"><trait nom="chercher"></trait><span>{{ $al('Chercher sur AfricanS') }}</span><kbd>Ctrl K</kbd></button>
    <details class="menu-haut" name="menu-haut" ref="langues"><summary :aria-label="'Langue : ' + REGLAGES.langue">{{ REGLAGES.langue.toUpperCase() }}</summary><div class="volet langues-site"><button v-for="l in LANGUES_SITE" :key="l[0]" type="button" :lang="l[0]" :disabled="!TRADUITES.includes(l[0])" :aria-pressed="REGLAGES.langue === l[0]" @click="REGLAGES.langue = l[0]; $refs.langues.open = false">{{ l[1] }}<small v-if="!TRADUITES.includes(l[0])">à traduire</small></button></div></details>
    <template v-if="connecte"><details class="menu-haut" name="menu-haut"><summary class="cloche" aria-label="Notifications : 2"><trait nom="cloche"></trait><i></i></summary><div class="volet"><p>La causerie en wolof est ouverte.</p><p>Votre langue du jour vous attend.</p></div></details><details class="menu-haut" name="menu-haut"><summary class="compte" aria-label="Mon compte"><portrait qui="moi"></portrait><span class="nom-compte">Mon compte</span></summary><div class="volet"><a href="#/collier">{{ $al('Mon collier') }} ({{ perles }})</a><a href="#/contribuer">{{ $al('Mes apports') }} ({{ points }} points)</a><a v-if="admin" href="#/relecture">Relecture ({{ relire }})</a><button type="button" @click="connecteDemo = false">{{ $al('Se déconnecter') }}</button></div></details></template>
    <button v-else type="button" class="bouton plein" @click="connecteDemo = true">{{ $al('Se connecter') }}</button>
    <button type="button" class="rond" aria-label="C’est quoi AfroLang ?" @click="aide = true"><trait nom="aide"></trait></button></header>
  <div class="haut"><button type="button" class="rond retour-app" aria-label="Page précédente" @click="retour"><trait nom="retour"></trait></button><a class="nom-app" href="#/accueil" :aria-current="page === 'accueil' ? 'page' : null">AfroLang</a><nav aria-label="AfroLang"><a v-for="m in MENU" :key="m.id" :href="'#/' + m.id" :aria-current="rubrique === m.id ? 'page' : null"><icone :nom="m.icone"></icone><span>{{ $al(m.nom) }}</span></a></nav><a class="collier-haut" href="#/collier" :aria-label="'Mon collier : ' + perles + ' perles'"><svg viewBox="0 0 34 22" aria-hidden="true"><path d="M3 3c3 22 25 22 28 0" fill="none" stroke="#D2B08F" stroke-width="1.500"/><circle cx="5" cy="9" r="3.500" fill="#A74916"/><circle cx="11" cy="16" r="4" fill="#FFC24B"/><circle cx="19" cy="18" r="4" fill="#187A18"/><circle cx="26" cy="13" r="3.800" fill="#2B2D6E"/></svg><span>{{ $al('Mon collier') }}<small>{{ perles }} {{ $al('perles') }}</small></span></a></div>
  <nav v-if="['transmettre', 'dictionnaire', 'deposer'].includes(page)" class="largeur dons" aria-label="Transmettre"><a v-for="x in [['transmettre', 'Une voix', 'micro'], ['dictionnaire', 'Un mot', 'livre'], ['deposer', 'Une ressource', 'apprendre']]" :key="x[0]" :href="'#/' + x[0] + (param ? '/' + param : '')" :aria-current="page === x[0] ? 'page' : null"><icone :nom="x[2]"></icone>{{ $al(x[1]) }}</a></nav>
  <div v-if="!pret" class="largeur vide-page"><p role="status">{{ panne || 'Un instant…' }}</p><button v-if="panne" type="button" class="bouton plein" @click="charger">Réessayer</button></div>
  <main v-else>
    <relecture v-if="page === 'relecture' && admin" @annonce="annoncer"></relecture>
    <dictionnaire v-else-if="page === 'dictionnaire'" :key="param" :code="param" @annonce="annoncer"></dictionnaire>
    <deposer v-else-if="page === 'deposer'" :key="param" :code="param" @annonce="annoncer"></deposer>
    <village v-else-if="page === 'village'"></village>
    <parcours v-else-if="page === 'parcours'" @entrer="entrer" @annonce="annoncer" @creer="creer"></parcours>
    <decouvrir v-else-if="page === 'decouvrir'"></decouvrir>
    <jouer v-else-if="page === 'jouer'" :key="param" :code="param" @annonce="annoncer"></jouer>
    <collier v-else-if="page === 'collier'" @annonce="annoncer"></collier>
    <contribuer v-else-if="page === 'contribuer'" @creer="creer"></contribuer>
    <accueil v-else-if="page === 'accueil'" @aide="aide = true" @entrer="entrer" @annonce="annoncer" @creer="creer"></accueil>
    <atlas v-else-if="page === 'langues'" :depart="param"></atlas>
    <fiche v-else-if="page === 'langue'" :key="param" :code="param" @entrer="entrer" @annonce="annoncer" @creer="creer"></fiche>
    <transmettre v-else-if="page === 'transmettre'" :key="param" :code="param" @annonce="annoncer"></transmettre>
    <alliances v-else-if="page === 'alliances'" @annonce="annoncer"></alliances>
    <academie v-else-if="page === 'academie'" @annonce="annoncer"></academie>
    <observatoire v-else></observatoire>
  </main>
  <footer class="pied"><p>Démonstration. Salles, personnes et horaires fictifs. Inventaire : Glottolog (CC BY 4.0) et Unicode CLDR.</p></footer>
  <aide v-if="aide" @fermer="aide = false"></aide>
  <palette v-if="palette" @fermer="palette = false"></palette>
  <creer v-if="creation" :code="creation.code" @fermer="fermer" @fait="creee"></creer>
  <direct v-if="salle" :key="salle.id" :s="salle" :admin="admin" @quitter="salle = null" @annonce="annoncer" @creer="salle = null; creer($event)" @changer="salle = $event"></direct>
  <button v-if="descendre && !salle && !aide && !palette && !creation" type="button" class="indice-defiler" @click="suite">{{ $al('Descends pour voir la suite') }}<trait nom="suite"></trait></button>
  <p v-if="message" class="annonce" role="status">{{ message }}</p>
</div>
</template>

<script>
import { LANGUES_SITE, TRADUITES, REGLAGES } from './langues.js';
import { ETAT, SERVICES } from './services.js';
import Icone from './Icone.vue';
import Trait from './Trait.vue';
import Portrait from './Portrait.vue';
import Alliances from './Alliances.vue';
import Academie from './Academie.vue';
import Dictionnaire from './Dictionnaire.vue';
import Deposer from './Deposer.vue';
import Accueil from '../afrolang-pont/accueil/Accueil.vue';
import Decouvrir from './Decouvrir.vue';
import Atlas from './Atlas.vue';
import Fiche from './Fiche.vue';
import Creer from './Creer.vue';
import Transmettre from './Transmettre.vue';
import Observatoire from './Observatoire.vue';
import Jouer from './Jouer.vue';
import Collier from './Collier.vue';
import { gagner } from './jeux.js';
import Parcours from './Parcours.vue';
import Direct from './Direct.vue';
import Palette from './Palette.vue';
import Village from './Village.vue';
import Contribuer from './Contribuer.vue';
import Aide from './Aide.vue';
import { mesPoints } from './plateforme.js';
import Relecture from './Relecture.vue';
import { enRelecture } from './relecture.js';
import { MENU, SOUS, PAGES } from './menu.js';
import { trouverSalle } from '../afrolang-pont/direct.js';

export default {
  // entete : l'en-tête de démonstration ; sur le site, celui d'AfricanS le remplace.
  // mode : 'demo' ou 'api'. utilisateur : null ou { prenom, nom, photo, admin }. jeton : pour le serveur.
  props: { entete: Boolean, mode: { type: String, default: 'demo' }, api: { type: String, default: '' }, utilisateur: { type: Object, default: null }, jeton: { type: String, default: '' }, rafraichir: { type: Function, default: null } },
  emits: ['connexion', 'naviguer'],
  components: { Relecture, Dictionnaire, Deposer, Parcours, Decouvrir, Village, Jouer, Collier, Palette, Contribuer, Aide, Portrait, Accueil, Atlas, Fiche, Creer, Direct, Transmettre, Alliances, Academie, Observatoire, Icone, Trait },
  data: () => ({ MENU, page: 'accueil', param: '', creation: null, salle: null, message: '', palette: false, aide: false, descendre: false, connecteDemo: true, pret: false, panne: '', LANGUES_SITE, TRADUITES, REGLAGES }),
  computed: { perles: () => ETAT.collier.length, points: mesPoints, rubrique() { return SOUS[this.page] ?? this.page; }, connecte() { return this.mode === 'demo' ? this.connecteDemo : !!this.utilisateur; }, admin() { return this.mode === 'demo' ? this.connecteDemo : !!this.utilisateur?.admin; }, relire: () => enRelecture().length },
  watch: { jeton() { this.charger(); }, pret() { this.$nextTick(this.mesure); } },
  mounted() {
    this.lire(); this.charger();
    // Les pages tiennent dans l'écran : --libre est la hauteur disponible sous les en-têtes.
    this.mesure = () => { const m = this.$el.querySelector('main'); if (m) this.$el.style.setProperty('--libre', Math.max(520, Math.floor(window.innerHeight - m.getBoundingClientRect().top - window.scrollY) - 1) + 'px'); };
    this.$nextTick(this.mesure); document.fonts?.ready.then(this.mesure); setTimeout(this.mesure, 600); window.addEventListener("resize", this.mesure);
    // « Descends pour voir la suite » : seulement si la page dépasse l'écran, et tant qu'on est en haut.
    this.regarde = () => { const h = document.documentElement.scrollHeight - window.innerHeight; this.descendre = h > 220 && window.scrollY < 120; };
    window.addEventListener('scroll', this.regarde, { passive: true }); window.addEventListener('resize', this.regarde);
    this.suivi = new ResizeObserver(() => this.regarde()); this.suivi.observe(document.body); setTimeout(this.regarde, 700);
    this.touche = (e) => { if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); this.palette = !this.palette; } };
    this.change = () => { this.lire(); this.$nextTick(this.mesure); setTimeout(this.regarde, 300); window.scrollTo({ top: 0, behavior: 'instant' }); this.$nextTick(() => document.querySelector('main h1')?.focus({ preventScroll: true })); };
    window.addEventListener('keydown', this.touche); window.addEventListener('hashchange', this.change);
  },
  beforeUnmount() { window.removeEventListener('scroll', this.regarde); window.removeEventListener('resize', this.regarde); this.suivi?.disconnect(); window.removeEventListener('keydown', this.touche); window.removeEventListener('hashchange', this.change); },
  methods: {
    suite() { window.scrollBy({ top: Math.round(window.innerHeight * .75), behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' }); },
    retour() { if (history.length > 1) history.back(); else location.hash = '#/accueil'; },
    async charger() { this.panne = ''; try { await SERVICES.demarrer({ mode: this.mode, api: this.api, jeton: this.jeton, surErreur: (m) => this.annoncer(m), surConnexion: () => this.$emit('connexion'), rafraichir: () => this.rafraichir?.() }); this.pret = true; } catch (e) { this.panne = e.message; } },
    // Sur le site, la salle ouvre la visioconférence actuelle (adresse donnée par le serveur).
    entrer(s) { if (this.mode === 'api' && s.publique) { this.salle = s; gagner(s.code); return; } if (s.adresse) { gagner(s.code); this.$emit('naviguer', s.adresse); return; } if (this.mode === 'api') { this.annoncer('La salle de cette langue ouvre bientôt. Tu peux déjà l’écouter, chercher ses mots et jouer.'); return; } this.salle = s; gagner(s.code); },
    lire() { const [p, x] = decodeURIComponent(location.hash.replace(/^#\/?/, '')).split('/'); if (p === 'salles') { location.replace('#/langues'); return; } if (p === 'salle' && x) { this.ouvrirParAdresse(x); return; } this.page = PAGES.includes(p) ? p : 'accueil'; this.param = x || ''; },
    annoncer(m) { this.message = m; clearTimeout(this.h); this.h = setTimeout(() => { this.message = ''; }, 4500); },
    async ouvrirParAdresse(id) { if (!this.pret) await new Promise((ok) => { const fin = this.$watch('pret', (v) => { if (v) { fin(); ok(); } }); }); let s = null; try { s = await trouverSalle(id); } catch (e) { this.annoncer(e.message); } location.replace(s ? '#/langue/' + s.code : '#/accueil'); if (s) this.salle = s; },
    creer(code) { this.rendre = document.activeElement; this.creation = { code }; this.$nextTick(() => document.querySelector('.fenetre h2')?.focus()); },
    fermer() { this.creation = null; this.rendre?.focus?.(); },
    creee(s) { this.creation = null; if (s.adresse) { this.$emit('naviguer', s.adresse); return; } if (s.dans <= 0) this.entrer(s); else location.hash = '#/langue/' + s.code; this.annoncer(s.prive ? `Salle ouverte. Code à donner : ${s.codeSecret}` : 'Salle ouverte et visible dans la liste.'); },
  },
};
</script>

<style src="./style.css"></style>
