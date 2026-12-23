<template>
<div class="diapertise">

  <!-- En-tête de la démonstration : sur la plateforme, c'est celui d'AfricanS qui s'affiche. -->
  <header v-if="entete" class="entete">
    <div class="largeur">
      <a class="logo" :href="lien('')" @click.prevent="aller('')"><img src="/afrodiapertise/images/logo-africans.png" alt="AfricanS" width="150" height="60"></a>
      <div class="actions">
        <details class="menu-haut" name="menu-haut">
          <summary aria-label="Langue : français"><icone nom="monde"></icone>FR<icone nom="bas" class="chevron"></icone></summary>
          <div class="volet langues"><span v-for="(l, i) in LANGUES_SITE" :key="l" :class="{ actuelle: !i }">{{ l }}</span><p class="discret">La langue se change sur la plateforme.</p></div>
        </details>
        <template v-if="connecte">
          <details class="menu-haut" name="menu-haut">
            <summary class="rond-haut" :aria-label="'Notifications : ' + notifications.length"><icone nom="cloche"></icone><i v-if="notifications.length" class="point"></i></summary>
            <div class="volet"><p v-for="(n, i) in notifications" :key="i">{{ n }}</p><p v-if="!notifications.length" class="discret">Aucune notification.</p></div>
          </details>
          <details class="menu-haut" name="menu-haut">
            <summary><img class="avatar" :src="compte.photo" alt="" width="38" height="38"><span class="nom-compte">{{ nomCompte }}</span><icone nom="bas" class="chevron"></icone></summary>
            <div class="volet"><button type="button" @click="aller('espace')">Mon espace</button><button type="button" @click="connecteDemo = false">Se déconnecter</button></div>
          </details>
        </template>
        <button v-else type="button" class="bouton plein" @click="fenetre = 'connexion'">Se connecter</button>
        <button type="button" class="rond-haut" aria-label="Aide : c’est quoi Afrodiapertise ?" @click="fenetre = 'aide'"><icone nom="aide"></icone></button>
      </div>
    </div>
  </header>

  <nav class="barre" aria-label="Afrodiapertise">
    <div class="largeur">
      <div class="retour">
        <button type="button" aria-label="Retour à la page précédente" title="Retour" @click="retour"><icone nom="retour"></icone></button>
        <a :href="lien('')" @click.prevent="aller('')">Afrodiapertise</a>
      </div>
      <div class="mots"><a v-for="m in (page !== 'accueil' ? MENU : MENU.filter((x) => x.id === 'espace'))" :key="m.id" class="mot" :class="{ actif: menuActif === m.id }" :href="lien(m.id)" :aria-current="menuActif === m.id ? 'page' : null" @click.prevent="aller(m.id)"><img :src="'/afrodiapertise/images/nav-' + m.id + '.svg'" alt="" width="42" height="42">{{ m.nom }}</a></div>
      <details v-if="page !== 'publier'" class="menu-haut publier">
        <summary><i><icone nom="annoncer"></icone></i><span>Publier une offre<small>Travail ou congé</small></span></summary>
        <div class="choix-annonce">
          <button v-for="f in FORMULES" :key="f.id" type="button" @click="$event.target.closest('details').open = false; commencerBesoin(f.id)"><img :src="'/afrodiapertise/images/nav-' + f.id + '.svg'" alt="" width="54" height="54"><span><b>{{ f.id === 'travail' ? 'Une offre d’emploi' : 'Un congé sabbatique' }}</b>{{ f.id === 'travail' ? 'CDI, CDD, consultance…' : 'Accueillir un expert' }}</span><icone nom="suite"></icone></button>
        </div>
      </details>
    </div>
  </nav>

  <div v-if="!pret" class="largeur vide"><p class="serif" role="status">{{ panne || 'Un instant…' }}</p><button v-if="panne" type="button" class="bouton plein" @click="charger">Réessayer</button></div>
  <main v-else :key="page + partie" class="page">

    <!-- ===== Accueil : l'Afrique en relief, le monde en points, les visages ===== -->
    <section v-if="page === 'accueil'" class="heros">
      <div class="promesse">
        <h1 tabindex="-1">Afrodiapertise</h1>
        <button type="button" class="quoi" @click="fenetre = 'aide'">C’est quoi Afrodiapertise ?</button>
        <p class="devise">Votre expérience a sa place en Afrique.</p>
        <div class="rangee">
          <button type="button" class="bouton grand plein" @click="rechercher"><icone nom="chercher"></icone>Rechercher une expertise</button>
          <button type="button" class="bouton grand contour" @click="commencerProfil()">Offrir mon expertise</button>
        </div>
        <div class="portes">
          <button v-for="f in FORMULES" :key="f.id" type="button" class="porte" @click="aller(f.id)"><img :src="'/afrodiapertise/images/nav-' + f.id + '.svg'" alt="" width="50" height="50"><span><b>{{ f.nom }}</b>{{ f.id === 'travail' ? accorder(travaux.length, 'offre d’emploi', 'offres d’emploi') : accorder(echanges.length, 'départ') }}</span></button>
        </div>
        <p class="rangee raccourcis"><button type="button" class="lien" @click="aller('expertises')">{{ TOUTES_EXPERTISES.length }} expertises recherchées</button></p>
      </div>
      <carte-monde :pays="choix.pays || ''" :lieu="choix.lieu || ''" :comptes="comptesPays" :visages="visagesAccueil" :vedette="vedette" :fils="filsAccueil" :visage="choix.expert ? choix.expert.id : ''" :traits="traitsAccueil" :base="[-60, 15, 950, 690]" :decale=".1" @pays="choisirPays" @lieu="choisirLieu" @visage="choisirVisage" @monde="choix = {}"></carte-monde>
      <aside v-if="choix.pays || choix.lieu || choix.expert" class="bulle" aria-live="polite">
        <button type="button" class="fermer" aria-label="Fermer" @click="choix = {}">×</button>
        <fiche-pays v-if="choix.pays" :key="choix.pays" :nom="choix.pays" v-bind="bilanPays(choix.pays)"></fiche-pays>
        <div v-else-if="choix.lieu" class="fiche-pays">
          <div class="tete-pays" :class="'f2-' + lieuChoisi.type"><svg v-bind="{ viewBox: lieuChoisi.cadre }" aria-hidden="true"><path :d="lieuChoisi.forme || lieuChoisi.trace"></path></svg><div><h2>{{ lieuChoisi.nom }}</h2><p>{{ lieuChoisi.qui }}</p></div></div>
          <button type="button" class="bouton plein" @click="aller('pont')"><icone nom="pont"></icone>Tracer mon pont</button>
          <button type="button" class="lien" @click="voirExperts({ vit: choix.lieu })">{{ accorder(expertsDe(choix.lieu).length, 'expert') }}</button>
        </div>
        <div v-else class="fiche-pays">
          <div class="tete-pays"><img :src="choix.expert.photo" alt="" width="84" height="84"><div><h2>{{ choix.expert.nom }}</h2><p>{{ choix.expert.metier }}, {{ choix.expert.ville }}</p></div></div>
          <blockquote>« {{ choix.expert.phrase }} »</blockquote>
          <button type="button" class="bouton plein" @click="aller('expert/' + choix.expert.id)">Voir sa fiche</button>
        </div>
      </aside>
      <p v-else class="cle"><span><i class="f-afro"></i>Communautés afrodescendantes</span><span><i class="f-diaspora"></i>Grandes diasporas</span><span><i class="f-nombre">3</i>Offres et départs</span></p>
    </section>

    <!-- ===== Travail, congés sabbatiques, experts : la même recherche, en carte ou en liste ===== -->
    <div v-else-if="['travail', 'conges', 'experts'].includes(page)" class="largeur contenu">
      <div class="titre-page">
        <img :src="'/afrodiapertise/images/nav-' + page + '.svg'" alt="" width="54" height="54">
        <div><h1 tabindex="-1">{{ { travail: 'Travail', conges: 'Congés sabbatiques', experts: 'Rechercher une expertise' }[page] }}</h1><p class="total" aria-live="polite"><b>{{ accorder(liste.length, motListe, motsListe) }}</b><span v-if="page === 'conges'" class="signature">Sabbafrica</span><button v-if="filtresActifs" type="button" class="lien" @click="effacerFiltres">Tout effacer</button></p></div>
        <p v-if="page === 'conges'" class="sens">Quelques semaines suffisent pour <b>transmettre ce que vous savez</b> à une école, un hôpital ou une entreprise d’Afrique.</p>
        <div class="vues" role="group" aria-label="Affichage"><button v-for="v in vuesDe" :key="v.id" type="button" :aria-pressed="vue === v.id" @click="vues[page] = v.id"><icone :nom="v.icone"></icone>{{ v.nom }}</button></div>
      </div>

      <div class="filtres" role="search">
        <label class="recherche"><span class="masque">Rechercher</span><icone nom="chercher"></icone><input v-model="filtres.mot" type="search" :placeholder="page === 'experts' ? 'Nom, métier…' : 'Métier, ville…'"></label>
        <details class="menu-haut choix-domaine">
          <summary><img v-if="filtres.domaine" :src="'/afrodiapertise/images/' + filtres.domaine + '.svg'" alt="" width="28" height="28"><icone v-else nom="liste"></icone><span>{{ filtres.domaine === 'autre' ? filtres.autre || 'Autres domaines' : nomDe(DOMAINES, filtres.domaine) || 'Tous les domaines' }}</span></summary>
          <div class="panneau-domaines">
            <button v-for="d in DOMAINES" :key="d.id" type="button" :class="{ rien: !comptesDomaines[d.id] }" :aria-pressed="filtres.domaine === d.id" @click="choisirDomaine(filtres.domaine === d.id ? '' : d.id); $event.target.closest('details').open = false"><img :src="'/afrodiapertise/images/' + d.id + '.svg'" alt="" width="30" height="30"><span>{{ d.nom }}</span><small v-if="comptesDomaines[d.id]">{{ comptesDomaines[d.id] }}</small></button>
            <form class="autre-domaine" :class="{ choisi: filtres.domaine === 'autre' }" @submit.prevent="choisirDomaine('autre', $event.target.elements.precision.value); $event.target.closest('details').open = false"><img src="/afrodiapertise/images/autre.svg" alt="" width="30" height="30"><label for="precision">Autre domaine</label><input id="precision" name="precision" type="text" maxlength="120" :value="filtres.autre" placeholder="Précisez : horlogerie, parfumerie…"><button type="submit" class="bouton plein">Chercher</button></form>
          </div>
        </details>
        <details class="menu-haut choix-pays" @toggle="motPays = ''">
          <summary><img v-if="drapeauDe(filtres.pays)" class="drapeau" :src="drapeauDe(filtres.pays)" alt="" width="26" height="18"><icone v-else nom="monde"></icone><span>{{ filtres.pays || 'Tous les pays' }}</span></summary>
          <div class="panneau-pays">
            <div class="tete-pays">
              <label class="cherche-pays"><icone nom="chercher"></icone><input v-model="motPays" type="search" placeholder="Chercher un pays" aria-label="Chercher un pays"></label>
              <button type="button" class="tous-pays" :aria-pressed="!filtres.pays" @click="filtres.pays = ''; $event.currentTarget.closest('details').open = false"><icone nom="monde"></icone>Tous les pays</button>
            </div>
            <div class="regions-pays">
              <section v-for="g in GROUPES_PAYS" v-show="g.pays.some((p) => paysCorrespond(p, motPays))" :key="g.nom">
                <h3>{{ g.nom }}</h3>
                <div class="liste-pays">
                  <button v-for="p in g.pays" v-show="paysCorrespond(p, motPays)" :key="p" type="button" :class="{ rien: !comptesListe[p] }" :aria-pressed="filtres.pays === p" @click="filtres.pays = filtres.pays === p ? '' : p; $event.currentTarget.closest('details').open = false"><img class="drapeau" :src="drapeauDe(p)" alt="" width="26" height="18"><span>{{ p }}</span><small v-if="comptesListe[p]">{{ comptesListe[p] }}</small></button>
                </div>
              </section>
              <p v-if="!PAYS.some((p) => paysCorrespond(p, motPays))" class="aucun-pays">Aucun pays ne s’appelle ainsi.</p>
            </div>
          </div>
        </details>
        <details class="menu-haut plus-filtres">
          <summary class="bouton contour"><icone nom="reglages"></icone>Filtres<b v-if="nbFiltres">{{ nbFiltres }}</b></summary>
          <div class="panneau">
            <template v-if="page === 'travail'">
              <label>Contrat<select v-model="fb.contrat" aria-label="Contrat"><option value="">Tous</option><option v-for="c in CONTRATS" :key="c.id" :value="c.id">{{ c.nom }}</option></select></label>
              <label>Lieu<select v-model="fb.lieu" aria-label="Lieu"><option value="">Partout</option><option value="distance">À distance</option><option value="place">Sur place</option></select></label>
              <label>Expérience<select v-model="fb.niveau" aria-label="Expérience"><option value="">Toutes</option><option v-for="n in NIVEAUX" :key="n.id" :value="n.id">{{ n.nom }}</option></select></label>
            </template>
            <template v-else-if="page === 'conges'">
              <label>Je vis<select v-model="vit" aria-label="Je vis"><option value="interafricain">En Afrique</option><option value="hors_afrique">Hors d’Afrique</option></select></label>
              <label>Je suis libre<select v-model="voyage.mois" aria-label="Je suis libre"><option value="">À tout moment</option><option v-for="m in moisAVenir" :key="m.id" :value="m.id">Dès {{ m.nom }}</option></select></label>
              <label>Durée de mon congé<select v-model="voyage.duree" aria-label="Durée de mon congé"><option v-for="(d, i) in DUREES" :key="d.id" :value="i">{{ d.nom }}</option></select></label>
            </template>
            <template v-else>
              <label>Pays où vit l’expert<select v-model="fe.vit" aria-label="Pays où vit l’expert"><option value="">Partout</option><optgroup v-for="r in REGIONS" :key="r.id" :label="r.nom"><option v-for="c in MONDE.filter((x) => x.region === r.id)" :key="c.nom">{{ c.nom }}</option></optgroup><optgroup label="Afrique"><option v-for="p in PAYS" :key="p">{{ p }}</option></optgroup></select></label>
              <label>Disponibilité<select v-model="fe.temps" aria-label="Disponibilité"><option value="">Toutes</option><option v-for="t in TEMPS" :key="t.id" :value="t.id">{{ t.nom }}</option></select></label>
              <label>Lien avec l’Afrique<select v-model="fe.lien" aria-label="Lien avec l’Afrique"><option value="">Tous</option><option v-for="l in LIENS_AFRIQUE" :key="l.id" :value="l.id">{{ l.nom }}</option></select></label>
              <label>Trier<select v-model="fe.tri" aria-label="Trier"><option value="recent">Les plus récents</option><option value="experience">Les plus expérimentés</option><option value="note">Les mieux notés</option></select></label>
            </template>
            <div class="rangee"><button type="button" class="bouton plein" @click="$event.target.closest('details').open = false">Voir {{ accorder(liste.length, motListe, motsListe) }}</button><button v-if="filtresActifs" type="button" class="lien" @click="effacerFiltres">Tout effacer</button></div>
          </div>
        </details>
      </div>

      <atlas v-if="vue === 'carte'" :genre="page" :liste="liste" :comptes="comptesListe" :visages="page === 'experts' ? visagesListe : []" :pays="filtres.pays" :vit="page === 'experts' ? fe.vit : ''" @pays="filtres.pays = $event" @vit="fe.vit = $event" @communaute="ouvrirCommunaute"><template v-if="page === 'conges'" #vide><ul class="raisons"><li v-for="r in RAISONS" :key="r.titre"><img :src="'/afrodiapertise/images/' + r.image + '.svg'" alt="" width="54" height="54"><b>{{ r.titre }}</b><span>{{ r.texte }}</span></li></ul></template></atlas>
      <div v-else-if="!liste.length" class="vide"><p class="serif">{{ { travail: 'Aucune offre pour ces choix', conges: 'Aucun départ pour ces choix', experts: 'Personne encore pour ces choix' }[page] }}</p><template v-if="page === 'conges'"><p>Élargissez un peu la recherche : votre temps compte, même quelques semaines.</p><ul class="raisons"><li v-for="r in RAISONS" :key="r.titre"><img :src="'/afrodiapertise/images/' + r.image + '.svg'" alt="" width="54" height="54"><b>{{ r.titre }}</b><span>{{ r.texte }}</span></li></ul></template><button type="button" class="bouton plein" @click="effacerFiltres">Tout effacer</button></div>
      <div v-else-if="vue === 'calendrier'" class="calendrier">
        <p class="mois" aria-hidden="true"><span v-for="m in moisAVenir" :key="m.id">{{ m.court }}</span></p>
        <feuillets :liste="liste" :hauteur="58" :largeur="300" :colonnes="1" :repli="6" :ecart="8"><template #default="{ vus }"><a v-for="b in vus" :key="b.id" :href="lien('besoin/' + b.id)" @click.prevent="aller('besoin/' + b.id)">
          <img :src="'/afrodiapertise/images/' + b.domaine + '.svg'" alt="" width="40" height="40">
          <span class="quoi-ou"><b>{{ b.titre }}</b>{{ b.ville }}, {{ b.pays }}</span>
          <span class="piste"><i :style="bande(b)"></i></span>
          <span class="quand"><b>{{ nomDe(DUREES, b.duree) }}</b>{{ accorder(b.places, 'place') }}</span>
        </a></template></feuillets>
      </div>
      <feuillets v-else :liste="liste" :hauteur="148" :largeur="370"><template #default="{ vus }"><template v-for="x in vus" :key="x.id"><carte-expert v-if="page === 'experts'" :expert="x"></carte-expert><carte-besoin v-else :besoin="x"></carte-besoin></template></template></feuillets>

      <p class="rangee raccourcis"><button type="button" class="lien" @click="voirExpertises(filtres.domaine)">Expertises recherchées</button><button v-if="page === 'travail'" type="button" class="lien" @click="voirConges({ domaine: fb.domaine })">Un congé à prendre ?</button><button v-if="page === 'conges'" type="button" class="lien" @click="voirBesoins({ domaine: voyage.domaine })">Voir les offres d’emploi</button><button v-if="page === 'conges'" type="button" class="lien" @click="ouvrirLettre(null)">Demander mon congé</button></p>
    </div>

    <!-- ===== Les expertises recherchées ===== -->
    <div v-else-if="page === 'expertises'" class="largeur contenu">
      <div class="titre-page">
        <div><h1 tabindex="-1">Expertises recherchées</h1><p class="total">{{ TOUTES_EXPERTISES.length }} savoir-faire de pointe, dans {{ DOMAINES.length }} domaines</p></div>
        <label class="recherche"><span class="masque">Rechercher une expertise</span><icone nom="chercher"></icone><input v-model="motExpertise" type="search" placeholder="Hydrogène, vaccins, satellites…"></label>
      </div>
      <div class="savoirs">
        <div class="mosaique" role="group" aria-label="Domaine"><button v-for="d in DOMAINES" :key="d.id" type="button" class="domaine" :aria-pressed="!motExpertise && domaineVu === d.id" @click="motExpertise = ''; domaineVu = d.id"><img :src="'/afrodiapertise/images/' + d.id + '.svg'" alt="" width="44" height="44"><span>{{ d.nom }}</span></button></div>
        <section class="tiroir" aria-live="polite">
          <h2>{{ motExpertise ? accorder(expertisesVues.length, 'résultat') : nomDe(DOMAINES, domaineVu) }}</h2>
          <feuillets v-if="expertisesVues.length" :liste="expertisesVues" :hauteur="52" :largeur="230" :colonnes="2" :repli="20" :ecart="8"><template #default="{ vus }"><button v-for="x in vus" :key="x.nom" type="button" class="savoir" @click="ouvrirExpertise(x)">{{ x.nom }}<icone nom="suite"></icone></button></template></feuillets>
          <p v-else>Cette expertise n’est pas encore dans la liste.</p>
          <div v-if="!motExpertise" class="rangee"><button type="button" class="lien" @click="voirBesoins({ domaine: domaineVu })">{{ accorder(travaux.filter((b) => b.domaine === domaineVu).length, 'offre') }}</button><button type="button" class="lien" @click="voirConges({ domaine: domaineVu })">{{ accorder(echanges.filter((b) => b.domaine === domaineVu).length, 'départ') }}</button><button type="button" class="lien" @click="voirExperts({ domaine: domaineVu })">{{ accorder(experts.filter((e) => e.domaine === domaineVu).length, 'expert') }}</button></div>
        </section>
      </div>
    </div>

    <!-- ===== Nos communautés dans le monde ===== -->
    <div v-else-if="page === 'communautes'" class="largeur contenu">
      <div class="titre-page">
        <div><h1 tabindex="-1">Nos communautés dans le monde</h1><p class="total" aria-live="polite"><b>{{ liste.length }} pays</b><button v-if="filtresActifs" type="button" class="lien" @click="effacerFiltres">Tout effacer</button></p></div>
        <label class="recherche"><span class="masque">Rechercher un pays</span><icone nom="chercher"></icone><input v-model="fm.mot" type="search" placeholder="Pays, ville, peuple…"></label>
        <div class="vues" role="group" aria-label="Affichage"><button v-for="v in vuesDe" :key="v.id" type="button" :aria-pressed="vue === v.id" @click="vues[page] = v.id"><icone :nom="v.icone"></icone>{{ v.nom }}</button></div>
      </div>
      <div class="barre-monde">
        <div class="vues" role="group" aria-label="Région"><button v-for="r in [{ id: '', nom: 'Le monde' }, ...REGIONS]" :key="r.id" type="button" :aria-pressed="fm.region === r.id" @click="fm.region = r.id">{{ r.nom }}</button></div>
        <div class="vues" role="group" aria-label="Communautés"><button v-for="t in TYPES_COMMUNAUTE" :key="t.id" type="button" :aria-pressed="fm.type === t.id" @click="fm.type = fm.type === t.id ? '' : t.id"><i :class="'f-' + t.id"></i>{{ { afro: 'Afrodescendants', diaspora: 'Diasporas' }[t.id] }}</button></div>
      </div>
      <carte-monde v-if="vue === 'carte'" class="pleine" :visibles="liste.map((c) => c.nom)" :cadre="cadreMonde" @lieu="ouvrirCommunaute" @pays="ouvrirPays"></carte-monde>
      <feuillets v-else-if="liste.length" :liste="liste" :hauteur="100" :largeur="300" :colonnes="4" :repli="12"><template #default="{ vus }"><button v-for="c in vus" :key="c.nom" type="button" class="pays-monde" :class="'f2-' + c.type" @click="ouvrirCommunaute(c.nom)"><svg v-bind="{ viewBox: c.cadre }" aria-hidden="true"><path :d="c.forme || c.trace"></path></svg><span><b>{{ c.nom }}</b>{{ c.qui }}<small v-if="expertsDe(c.nom).length">{{ accorder(expertsDe(c.nom).length, 'expert') }}</small></span></button></template></feuillets>
      <div v-else class="vide"><p class="serif">Aucun pays pour ces choix</p><button type="button" class="bouton plein" @click="effacerFiltres">Tout effacer</button></div>
    </div>

    <!-- ===== Une offre d'emploi ou un congé ===== -->
    <div v-else-if="page === 'besoin' && besoin" class="largeur contenu">
      <div class="onglets" role="group" aria-label="Rubriques"><button v-for="o in ongletsBesoin" :key="o" type="button" :aria-pressed="(onglet || ongletsBesoin[0]) === o" @click="onglet = o">{{ o }}</button><p v-if="besoin.statut === 'attente'" class="avis">En cours de vérification : vous seul voyez cette annonce.</p><reactions :fiche="besoin" :mien="reactionDe(besoin)" :nombre="aimesDe(besoin)" @reagir="reagir(besoin, $event)" @partager="partager(besoin.titre)"></reactions></div>
      <article v-if="!onglet || onglet === ongletsBesoin[0]" class="fiche-besoin" :class="'t-' + besoin.temps">
        <header>
          <svg v-bind="{ viewBox: paysAfrique(besoin.pays).cadre }" aria-hidden="true"><path :d="paysAfrique(besoin.pays).trace"></path></svg>
          <p class="ou"><icone nom="lieu"></icone>{{ besoin.ville }}, <button type="button" class="lien" @click="ouvrirPays(besoin.pays)">{{ besoin.pays }}</button><em v-if="besoin.urgent">Urgent</em></p>
          <h1 tabindex="-1">{{ besoin.titre }}</h1>
          <p>{{ besoin.structure }}<span v-if="besoin.statut !== 'attente'" class="verifie"><icone nom="coche"></icone>Vérifié</span></p>
        </header>
        <dl class="reperes">
          <div><img :src="'/afrodiapertise/images/' + besoin.domaine + '.svg'" alt="" width="44" height="44"><dt>Domaine</dt><dd>{{ domaineDe(besoin).nom }}</dd></div>
          <template v-if="besoin.debutLe">
            <div><icone nom="temps"></icone><dt>Durée</dt><dd>{{ nomDe(DUREES, besoin.duree) }}</dd></div>
            <div><icone nom="avion"></icone><dt>Dates</dt><dd>{{ periode(besoin) }}</dd></div>
            <div><icone nom="personnes"></icone><dt>{{ accorder(besoin.places, 'place') }}</dt><dd>{{ nomDe(OUVERTURES, besoin.ouvert) }}</dd></div>
            <div><icone nom="contrat"></icone><dt>Cadre</dt><dd>{{ nomDe(CADRES, besoin.cadre) }}</dd></div>
          </template>
          <template v-else>
            <div><icone nom="contrat"></icone><dt>Contrat</dt><dd>{{ nomDe(CONTRATS, besoin.contrat) }}</dd></div>
            <div><icone :nom="besoin.lieu === 'place' ? 'lieu' : 'ecran'"></icone><dt>Lieu</dt><dd>{{ nomDe(LIEUX, besoin.lieu) }}</dd></div>
            <div><icone nom="etoile"></icone><dt>Expérience</dt><dd>{{ nomDe(NIVEAUX, besoin.niveau) }}</dd></div>
            <div><icone nom="temps"></icone><dt>Candidater avant le</dt><dd>{{ dateCourte(besoin.limite) }}</dd></div>
          </template>
        </dl>
        <div class="detail">
          <div><h2>{{ besoin.debutLe ? 'Le besoin' : 'Le poste' }}</h2><p>{{ besoin.texte }}</p><p v-if="besoin.effet" class="effet">{{ besoin.effet }}</p></div>
          <div v-if="besoin.taches && besoin.taches.length"><h2>Vos missions</h2><ul class="taches"><li v-for="t in besoin.taches" :key="t"><icone nom="coche"></icone>{{ t }}</li></ul></div>
          <div v-if="besoin.debutLe"><h2>Pris en charge</h2><ul class="charges"><li v-for="c in CHARGES" :key="c.id" :class="{ non: !besoin.charge.includes(c.id) }"><icone :nom="c.id"></icone>{{ c.nom }}<span class="masque">{{ besoin.charge.includes(c.id) ? ' : oui' : ' : non' }}</span><icone :nom="besoin.charge.includes(c.id) ? 'coche' : 'croix'"></icone></li></ul></div>
          <div><template v-if="!besoin.debutLe"><h2>Salaire</h2><p>{{ besoin.pris }}</p></template><h2>Langues</h2><p>{{ besoin.langues.join(', ') }}</p></div>
        </div>
        <footer>
          <p v-if="dejaPropose" class="deja"><icone nom="coche"></icone>Votre candidature est envoyée. <button type="button" class="lien" @click="voirEspace('Échanges')">Suivre</button></p>
          <button v-else type="button" class="bouton grand plein" @click="ouvrirContact('besoin', besoin)">Je candidate</button>
          <button type="button" class="bouton contour" :aria-pressed="memoire.gardes.includes(besoin.id)" @click="garder(besoin.id)"><icone nom="garder"></icone>{{ memoire.gardes.includes(besoin.id) ? 'Sauvegardé' : 'Sauvegarder' }}</button>
          <button v-if="besoin.debutLe" type="button" class="bouton contour" @click="ouvrirLettre(besoin)"><icone nom="lettre"></icone>Demander mon congé</button>
          <a class="bouton contour" :href="ficheAfripulse(besoin.pays)" target="_blank" rel="noopener">{{ besoin.pays }} sur Afripulse<icone nom="dehors"></icone></a>
          <button type="button" class="lien signaler" @click="signaler('besoin', besoin)">Signaler</button>
        </footer>
      </article>
      <template v-else><h1 class="masque" tabindex="-1">{{ besoin.titre }}</h1>
        <commentaires v-if="onglet === 'Commentaires'" :liste="commentairesDe(besoin)" :photo="compte.photo" :responsable="estAMoi(besoin)" :envoi="envoi" @ecrire="commenter(besoin, $event)" @retirer="retirerCommentaire(besoin, $event)" @signaler="signaler('commentaire', $event)"></commentaires>
        <feuillets v-else-if="onglet === 'Experts proches'" :liste="talentsDuBesoin.map((r) => r.x)" :hauteur="148" :largeur="370"><template #default="{ vus }"><carte-expert v-for="e in vus" :key="e.id" :expert="e"></carte-expert></template></feuillets>
        <feuillets v-else :liste="autresBesoins" :hauteur="148" :largeur="370"><template #default="{ vus }"><carte-besoin v-for="b in vus" :key="b.id" :besoin="b"></carte-besoin></template></feuillets>
      </template>
    </div>

    <!-- ===== Un expert ===== -->
    <div v-else-if="page === 'expert' && expert" class="largeur contenu">
      <div class="onglets" role="group" aria-label="Rubriques"><button v-for="o in ongletsExpert" :key="o" type="button" :aria-pressed="(onglet || ongletsExpert[0]) === o" @click="onglet = o">{{ o }}</button><p v-if="expert.statut === 'attente'" class="avis">En cours de vérification : vous seul voyez cette fiche.</p><reactions :fiche="expert" :mien="reactionDe(expert)" :nombre="aimesDe(expert)" @reagir="reagir(expert, $event)" @partager="partager(expert.nom)"></reactions></div>
      <div class="fiche-expert" :style="{ '--profil': trouver(LIENS_AFRIQUE, expert.lien).couleur }">
        <aside>
          <img :src="expert.photo" :alt="'Portrait : ' + expert.nom" width="260" height="260">
          <p class="etiquette">{{ nomDe(LIENS_AFRIQUE, expert.lien) }}</p>
          <button type="button" class="bouton plein" @click="ouvrirContact('expert', expert)"><icone nom="message"></icone>Écrire à {{ expert.nom.replace('Dr ', '').split(' ')[0] }}</button>
          <div class="rangee"><button type="button" class="lien signaler" @click="signaler('expert', expert)">Signaler</button></div>
        </aside>
        <div class="vie">
          <header>
            <h1 tabindex="-1">{{ expert.nom }}</h1>
            <p>{{ expert.metier }}<span v-if="expert.statut !== 'attente'" class="verifie"><icone nom="coche"></icone>Vérifié</span></p>
            <p class="trajet"><b>{{ expert.ville }}{{ paysDe(expert) && ', ' + paysDe(expert) }}</b><svg v-bind="{ viewBox: '0 0 60 20' }" aria-hidden="true"><path d="M4 16Q30-6 56 16"></path><circle cx="4" cy="16" r="3"></circle><circle cx="56" cy="16" r="3"></circle></svg><button v-for="p in expert.pays" :key="p" type="button" @click="ouvrirPays(p)">{{ p }}</button></p>
          </header>
          <template v-if="!onglet || onglet === ongletsExpert[0]">
            <blockquote>« {{ expert.phrase }} »</blockquote>
            <p v-if="expert.bio">{{ expert.bio }}</p>
            <dl class="chiffres">
              <div><dd>{{ expert.annees }}</dd><dt>{{ expert.annees > 1 ? 'ans' : 'an' }} d’expérience</dt></div>
              <div><dd>{{ expert.missions.length }}</dd><dt>{{ expert.missions.length > 1 ? 'missions' : 'mission' }}</dt></div>
              <div v-if="noteDe(expert)"><dd>{{ nombre(noteDe(expert)) }}<small> / 5</small></dd><dt>avis des structures</dt></div>
            </dl>
            <ul class="mots-cles"><li v-for="s in [domaineDe(expert).nom, ...expert.specialites]" :key="s">{{ s }}</li></ul>
            <div class="offre"><ul><li v-for="t in TEMPS.filter((x) => expert.temps.includes(x.id))" :key="t.id"><img :src="'/afrodiapertise/images/temps-' + t.id + '.svg'" alt="" width="42" height="42"><span><b>{{ t.nom }}</b>{{ t.texte }}</span></li></ul></div>
          </template>
          <template v-else-if="onglet === 'Parcours'">
            <ul v-if="expert.missions.length" class="missions"><li v-for="m in expert.missions" :key="m.titre"><span><b>{{ m.titre }}</b>{{ m.pays }}, {{ m.annee }}</span><em v-if="typeof m.note === 'number'"><icone nom="etoile"></icone>{{ nombre(m.note) }}</em></li></ul>
            <p v-else>Soyez la première structure à travailler avec cette personne.</p>
            <div v-if="(expert.realisations || []).length"><h2>Réalisations</h2><ul class="taches"><li v-for="t in expert.realisations" :key="t"><icone nom="coche"></icone>{{ t }}</li></ul></div>
            <p v-if="expert.linkedin || expert.portfolio" class="rangee"><a v-if="expert.linkedin" class="lien" :href="expert.linkedin" target="_blank" rel="noopener noreferrer">LinkedIn</a><a v-if="expert.portfolio" class="lien" :href="expert.portfolio" target="_blank" rel="noopener noreferrer">Portfolio</a></p>
            <p class="discret">{{ expert.cadres.map((c) => nomDe(CADRES, c)).join(', ') }}<br>Langues : {{ expert.langues.join(', ') }}<template v-if="expert.origine"><br>Origine : {{ expert.origine }}</template></p>
          </template>
          <commentaires v-else-if="onglet === 'Commentaires'" :liste="commentairesDe(expert)" :photo="compte.photo" :responsable="estAMoi(expert)" :envoi="envoi" @ecrire="commenter(expert, $event)" @retirer="retirerCommentaire(expert, $event)" @signaler="signaler('commentaire', $event)"></commentaires>
          <feuillets v-else :liste="besoinsDeLExpert.map((r) => r.x)" :hauteur="148" :largeur="370" :colonnes="2"><template #default="{ vus }"><carte-besoin v-for="b in vus" :key="b.id" :besoin="b"></carte-besoin></template></feuillets>
        </div>
      </div>
    </div>

    <!-- ===== Mon pont ===== -->
    <div v-else-if="page === 'pont'" class="largeur contenu">
      <section class="bandeau-pont">
        <div>
          <h1 tabindex="-1">{{ deVille(pont.ville) }} {{ auPays(pont.pays) }}</h1>
          <form class="traceur" aria-label="Tracer mon pont" @submit.prevent>
            <label>Je suis<select v-model="pont.lien"><option v-for="l in LIENS_AFRIQUE" :key="l.id" :value="l.id">{{ l.profil }}</option></select></label>
            <label>Je vis à<select v-model="pont.ville"><optgroup v-for="g in groupesVilles" :key="g.nom" :label="g.nom"><option v-for="v in g.villes" :key="v.nom" :value="v.nom">{{ v.nom }}, {{ v.pays }}</option></optgroup></select></label>
            <label>Je veux<select v-model="pont.envie" @change="onglet = ''"><option v-for="e in ENVIES" :key="e.id" :value="e.id">{{ e.nom }}</option></select></label>
            <label>Pays<select v-model="pont.pays"><option v-for="p in PAYS" :key="p">{{ p }}</option></select></label>
          </form>
        </div>
        <carte-monde fixe :but="pont.pays" :depart="villePont" :cadre="cadrePont" :traits="[arc(villePont, paysPont)]"></carte-monde>
      </section>
      <div class="onglets" role="group" aria-label="Mon pont"><button v-for="o in ongletsPont" :key="o.nom" type="button" :aria-pressed="ongletPont === o.nom" @click="onglet = o.nom"><icone :nom="o.icone"></icone>{{ o.nom }}<b v-if="o.liste">{{ o.liste.length }}</b></button><p v-if="pontVoisins">Rien {{ auPays(pont.pays) }}. Les plus proches :</p></div>
      <template v-if="['Travail', 'Congés sabbatiques'].includes(ongletPont)">
        <feuillets :liste="pontVoisins || pontAnnonces" :hauteur="148" :largeur="370" :repli="3"><template #default="{ vus }"><carte-besoin v-for="b in vus" :key="b.id" :besoin="b"></carte-besoin></template></feuillets>
      </template>
      <template v-else-if="ongletPont === 'Experts'">
        <feuillets v-if="pontExperts.length" :liste="pontExperts" :hauteur="148" :largeur="370" :repli="3"><template #default="{ vus }"><carte-expert v-for="e in vus" :key="e.id" :expert="e"></carte-expert></template></feuillets>
        <p v-else>Personne ne contribue encore {{ auPays(pont.pays) }}. Ouvrez la voie !</p>
      </template>
      <div v-else class="pas">
        <button type="button" @click="commencerProfil()"><img src="/afrodiapertise/images/offrir.svg" alt="" width="64" height="64"><span><b>Offrir mon expertise</b>Cinq courtes étapes</span><icone nom="suite"></icone></button>
        <a :href="ficheAfripulse(pont.pays)" target="_blank" rel="noopener"><img src="/afrodiapertise/images/nav-besoins.svg" alt="" width="64" height="64"><span><b>{{ pont.pays }} sur Afripulse</b>Mieux connaître le pays</span><icone nom="dehors"></icone></a>
        <a v-if="pont.envie === 'racines'" :href="LIENS.rootstree" target="_blank" rel="noopener"><img src="/afrodiapertise/images/temps-long.svg" alt="" width="64" height="64"><span><b>Rootstree</b>Votre arbre généalogique</span><icone nom="dehors"></icone></a>
        <button v-else type="button" @click="partager('Mon pont vers l’Afrique')"><img src="/afrodiapertise/images/nav-experts.svg" alt="" width="64" height="64"><span><b>Inviter un proche</b>Il connaît peut-être le bon métier</span><icone nom="partager"></icone></button>
      </div>
    </div>

    <!-- ===== Offrir mon expertise ===== -->
    <div v-else-if="page === 'offrir'" class="largeur contenu">
      <div v-if="fini" class="merci">
        <img :src="apercuExpert.photo" alt="" width="96" height="96">
        <h1 tabindex="-1">Merci {{ compte.prenom }} !</h1>
        <p>L’équipe vérifie votre fiche, puis la publie. Vous serez prévenu.</p>
        <button type="button" class="bouton grand plein" @click="aller('espace')">Voir mon espace</button>
        <feuillets v-if="mesBesoins.length" :liste="mesBesoins.map((r) => r.x)" :hauteur="148" :largeur="370" :repli="3"><template #default="{ vus }"><carte-besoin v-for="b in vus" :key="b.id" :besoin="b"></carte-besoin></template></feuillets>
      </div>
      <div v-else class="assistant">
        <form novalidate @submit.prevent="avancerProfil" @change="erreur = ''">
          <h1 class="masque" tabindex="-1">Offrir mon expertise</h1>
          <ol class="etapes-profil"><li v-for="(nom, i) in ETAPES_PROFIL" :key="nom" :class="{ fait: i + 1 < etape }"><button type="button" :disabled="i + 1 > etape" :aria-current="i + 1 === etape ? 'step' : null" @click="etape = i + 1; erreur = ''"><i><icone v-if="i + 1 < etape" nom="coche"></icone><template v-else>{{ i + 1 }}</template></i>{{ nom }}</button></li></ol>

          <template v-if="etape === 1">
            <div class="bonjour">
              <label class="photo" title="Changer ma photo"><input class="masque" type="file" accept="image/jpeg,image/png,image/webp" aria-label="Changer ma photo" @change.stop="choisirPhoto"><img :src="apercuExpert.photo" alt="" width="84" height="84"><i><icone nom="photo"></icone></i></label>
              <div><p>Bonjour {{ compte.prenom }} !</p><h2 tabindex="-1">Qui êtes-vous ?</h2></div>
            </div>
            <fieldset><legend>Votre lien avec l’Afrique</legend><div class="liens"><label v-for="l in LIENS_AFRIQUE" :key="l.id" :style="{ '--profil': l.couleur }"><input v-model="profil.lien" type="radio" name="lien" :value="l.id"><img :src="'/afrodiapertise/images/lien-' + l.id + '.svg'" alt="" width="64" height="64"><span><b>{{ l.profil }}</b>{{ l.texte }}</span></label></div></fieldset>
            <div class="trois">
              <label>Votre pays de résidence<select v-model="profil.residence" class="residence"><option value="">Choisir</option><option v-for="p in paysResidence" :key="p">{{ p }}</option></select></label>
              <label>Votre ville<input v-model="profil.ville" type="text" list="villes" autocomplete="address-level2"><datalist id="villes"><option v-for="v in VILLES.filter((x) => profil.residence ? x.pays === profil.residence : paysResidence.includes(x.pays))" :key="v.nom" :value="v.nom"></option></datalist></label>
              <label v-if="['diaspora', 'continent'].includes(profil.lien)">Votre pays d’origine<select v-model="profil.origine"><option value="">Facultatif</option><option v-for="p in PAYS" :key="p">{{ p }}</option></select></label>
              <label v-else-if="profil.lien === 'afrodescendant'">Votre pays de naissance<select v-model="profil.naissance" class="naissance"><option value="">Choisir</option><optgroup label="Hors d’Afrique"><option v-for="p in PAYS_HORS_AFRIQUE" :key="p">{{ p }}</option></optgroup><optgroup label="Afrique"><option v-for="p in PAYS" :key="p">{{ p }}</option></optgroup></select></label>
            </div>
            <fieldset><legend>Vos langues</legend><div class="cases petites"><label v-for="l in LANGUES" :key="l"><input v-model="profil.langues" type="checkbox" :value="l"><span>{{ l }}</span></label></div></fieldset>
          </template>

          <template v-else-if="etape === 2">
            <h2 tabindex="-1">Que savez-vous faire ?</h2>
            <div class="deux">
              <label>Le domaine<select v-model="profil.domaine" class="domaine-choisi"><option value="">Choisir</option><option v-for="d in DOMAINES" :key="d.id" :value="d.id">{{ d.nom }}</option><option value="autre">Autre domaine</option></select></label>
              <label v-if="profil.domaine === 'autre'">Précisez le domaine<input v-model="profil.domaineAutre" type="text" maxlength="120"></label>
              <label>Votre métier<input v-model="profil.metier" type="text" maxlength="80" placeholder="Ex. : ingénieur, chirurgienne, juriste"></label>
            </div>
            <div class="champ"><label for="specialites">Vos expertises (quinze au maximum)</label><span class="saisie-mots"><span v-for="s in profil.specialites" :key="s">{{ s }}<button type="button" :aria-label="'Retirer ' + s" @click="basculer(profil.specialites, s)">×</button></span><input id="specialites" v-model="motSpecialite" type="text" maxlength="60" placeholder="Écrivez, puis Entrée" @keydown.enter.prevent="ajouterMot('motSpecialite', 'specialites')" @blur="ajouterMot('motSpecialite', 'specialites')"></span></div>
            <div v-if="EXPERTISES[profil.domaine]" class="suggestions" role="group" aria-label="Expertises recherchées"><button v-for="x in EXPERTISES[profil.domaine].filter((n) => !profil.specialites.includes(n)).slice(0, 9)" :key="x" type="button" @click="basculer(profil.specialites, x, 15)">+ {{ x }}</button></div>
          </template>

          <template v-else-if="etape === 3">
            <h2 tabindex="-1">Votre parcours</h2>
            <div class="annees"><label>Années d’expérience<input v-model.number="profil.annees" type="number" min="0" max="70" inputmode="numeric"></label>
            <fieldset><legend>Votre situation</legend><div class="cases petites"><label v-for="s in SITUATIONS" :key="s.id"><input v-model="profil.situations" type="checkbox" :value="s.id"><span>{{ s.nom }}</span></label></div></fieldset></div>
            <label>Votre biographie<textarea v-model="profil.bio" rows="4" maxlength="5000" placeholder="Votre parcours et ce que vous savez transmettre."></textarea></label>
            <div class="champ"><label for="realisations">Vos réalisations</label><span class="saisie-mots"><span v-for="s in profil.realisations" :key="s">{{ s }}<button type="button" :aria-label="'Retirer ' + s" @click="basculer(profil.realisations, s)">×</button></span><input id="realisations" v-model="motRealisation" type="text" maxlength="120" placeholder="Facultatif. Écrivez, puis Entrée" @keydown.enter.prevent="ajouterMot('motRealisation', 'realisations')" @blur="ajouterMot('motRealisation', 'realisations')"></span></div>
          </template>

          <template v-else-if="etape === 4">
            <h2 tabindex="-1">Que voulez-vous offrir ?</h2>
            <fieldset><legend>Votre temps</legend><div class="durees choix"><label v-for="t in TEMPS" :key="t.id" :class="'t-' + t.id"><input v-model="profil.temps" type="checkbox" :value="t.id"><img :src="'/afrodiapertise/images/temps-' + t.id + '.svg'" alt="" width="48" height="48"><span><b>{{ t.nom }}</b>{{ t.texte }}</span></label></div></fieldset>
            <div class="champ"><label for="vos-pays">Vos pays (cinq au maximum)</label><span class="saisie-mots"><span v-for="p in profil.pays" :key="p">{{ p }}<button type="button" :aria-label="'Retirer ' + p" @click="basculer(profil.pays, p)">×</button></span><select id="vos-pays" :disabled="profil.pays.length > 4" @change="basculer(profil.pays, $event.target.value, 5); $event.target.value = ''"><option value="">Ajouter un pays</option><option v-for="p in PAYS.filter((x) => !profil.pays.includes(x))" :key="p">{{ p }}</option></select></span></div>
            <fieldset><legend>Vos objectifs</legend><div class="cases petites"><label v-for="o in OBJECTIFS" :key="o.id"><input v-model="profil.objectifs" type="checkbox" :value="o.id"><span>{{ o.nom }}</span></label></div></fieldset>
          </template>

          <template v-else>
            <h2 tabindex="-1">Vos références</h2>
            <label>En une phrase, que voulez-vous transmettre ?<textarea v-model="profil.phrase" rows="2" maxlength="160" placeholder="Cette phrase s’affichera sur votre fiche."></textarea></label>
            <div class="deux"><label>Votre page LinkedIn<input v-model="profil.linkedin" type="url" placeholder="Facultatif"></label><label>Votre site ou portfolio<input v-model="profil.portfolio" type="url" placeholder="Facultatif"></label></div>
            <div class="champ"><span class="intitule">Votre CV</span><div class="depot"><icone nom="contrat"></icone><span>{{ profil.cv ? profil.cv.split('/').pop() : 'PDF, 10 Mo au maximum. Facultatif.' }}</span><button v-if="profil.cv" type="button" class="lien" @click="profil.cv = ''; fichierCv = null">Retirer</button><label class="bouton contour"><input class="masque" type="file" accept="application/pdf" @change.stop="choisirCv">{{ profil.cv ? 'Changer' : 'Choisir un fichier' }}</label></div></div>
            <div class="accords">
            <label class="accord"><input v-model="profil.accord" type="checkbox"><span>Mes informations sont exactes. Je ne demanderai jamais d’argent à une structure en dehors du cadre convenu.</span></label>
            <label class="accord"><input v-model="profil.commentable" type="checkbox"><span>J’autorise les commentaires sur ma fiche. (Facultatif)</span></label>
            </div>
          </template>

          <div class="pied-form"><button v-if="etape > 1" type="button" class="bouton contour" @click="etape -= 1">Retour</button><p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p><button type="submit" class="bouton grand plein" :disabled="envoi">{{ etape < ETAPES_PROFIL.length ? 'Continuer' : 'Envoyer ma fiche' }}</button></div>
        </form>
        <aside class="apercu-fiche"><p class="surtitre">Votre fiche <b>{{ avancement }} %</b></p><span class="jauge" role="progressbar" aria-label="Fiche remplie" aria-valuemin="0" aria-valuemax="100" :aria-valuenow="avancement"><i :style="{ width: avancement + '%' }"></i></span><carte-expert :expert="apercuExpert" apercu></carte-expert><blockquote v-if="profil.phrase">« {{ profil.phrase }} »</blockquote></aside>
      </div>
    </div>

    <!-- ===== Publier une offre ou un échange ===== -->
    <div v-else-if="page === 'publier'" class="largeur contenu">
      <div v-if="fini" class="merci">
        <img src="/afrodiapertise/images/nav-besoins.svg" alt="" width="84" height="84">
        <h1 tabindex="-1">Votre annonce est envoyée</h1>
        <p>L’équipe vérifie chaque annonce avant de la publier.</p>
        <button type="button" class="bouton grand plein" @click="voirEspace('Annonces')">Voir mon espace</button>
        <feuillets v-if="talentsPour(fini).length" :liste="talentsPour(fini).map((r) => r.x)" :hauteur="148" :largeur="370" :repli="3"><template #default="{ vus }"><carte-expert v-for="e in vus" :key="e.id" :expert="e"></carte-expert></template></feuillets>
      </div>
      <div v-else-if="!genreAnnonce" class="bloc">
        <h1 tabindex="-1">Que proposez-vous ?</h1>
        <div class="portes"><button v-for="f in FORMULES" :key="f.id" type="button" class="porte" @click="aller('publier/' + f.id)"><img :src="'/afrodiapertise/images/nav-' + f.id + '.svg'" alt="" width="110" height="110"><span><b>{{ f.id === 'travail' ? 'Une offre d’emploi' : 'Un congé sabbatique' }}</b>{{ f.id === 'travail' ? 'CDI, CDD, consultance…' : 'Accueillir quelqu’un pendant son congé' }}</span></button></div>
      </div>
      <div v-else class="assistant">
        <form novalidate @submit.prevent="avancerBesoin" @change="erreur = ''">
          <div class="progres"><h1 class="masque" tabindex="-1">Publier une annonce</h1><span v-for="n in 3" :key="n" :class="{ fait: n <= etapeBesoin }"></span><p>{{ genreAnnonce.nom }}, étape {{ etapeBesoin }} sur 3</p></div>

          <template v-if="etapeBesoin === 1">
            <h2 tabindex="-1">{{ annonce.temps === 'mois' ? 'De quoi avez-vous besoin ?' : 'Quel poste proposez-vous ?' }}</h2>
            <label>Le domaine<select v-model="annonce.domaine" class="domaine-choisi"><option value="">Choisir</option><option v-for="d in DOMAINES" :key="d.id" :value="d.id">{{ d.nom }}</option><option value="autre">Autre domaine</option></select></label>
            <label v-if="annonce.domaine === 'autre'">Précisez le domaine<input v-model="annonce.domaineAutre" type="text" maxlength="120" placeholder="Ex. : horlogerie, parfumerie"></label>
            <label>Le titre<input v-model="annonce.titre" type="text" maxlength="70" list="metiers" placeholder="Ex. : Ingénieur en hydrogène vert"><datalist id="metiers"><option v-for="x in EXPERTISES[annonce.domaine] || []" :key="x" :value="x"></option></datalist></label>
            <label>{{ annonce.temps === 'mois' ? 'Le besoin' : 'Le poste' }}, en une ou deux phrases<textarea v-model="annonce.texte" rows="3" maxlength="400"></textarea></label>
          </template>

          <template v-else-if="etapeBesoin === 2">
            <h2 tabindex="-1">{{ annonce.temps === 'mois' ? 'Quand, et pour qui ?' : 'Les conditions' }}</h2>
            <template v-if="annonce.temps === 'mois'">
              <div class="trois"><label>La durée<select v-model="annonce.duree"><option value="">Choisir</option><option v-for="d in DUREES" :key="d.id" :value="d.id">{{ d.nom }}</option></select></label><label>Le départ<input v-model="annonce.debutLe" type="date"></label><label>Les places<input v-model.number="annonce.places" type="number" min="1" max="50"></label></div>
              <fieldset><legend>Qui peut venir ?</legend><div class="cases"><label v-for="o in OUVERTURES" :key="o.id"><input v-model="annonce.ouvert" type="radio" name="ouvert" :value="o.id"><span>{{ o.nom }}</span></label></div></fieldset>
              <fieldset><legend>Le cadre</legend><div class="cases"><label v-for="c in CADRES.slice(0, 2)" :key="c.id"><input v-model="annonce.cadre" type="radio" name="cadre" :value="c.id"><span>{{ c.nom }}</span></label></div></fieldset>
            </template>
            <template v-else>
              <fieldset><legend>Le contrat</legend><div class="cases"><label v-for="c in CONTRATS" :key="c.id"><input v-model="annonce.contrat" type="radio" name="contrat" :value="c.id"><span>{{ c.nom }}</span></label></div></fieldset>
              <fieldset><legend>Le lieu</legend><div class="cases"><label v-for="l in LIEUX" :key="l.id"><input v-model="annonce.lieu" type="radio" name="lieu" :value="l.id"><span>{{ l.nom }}</span></label></div></fieldset>
              <fieldset><legend>L’expérience</legend><div class="cases"><label v-for="n in NIVEAUX" :key="n.id"><input v-model="annonce.niveau" type="radio" name="niveau" :value="n.id"><span>{{ n.nom }}</span></label></div></fieldset>
              <div class="deux"><label>Le salaire<input v-model="annonce.pris" type="text" maxlength="90" placeholder="Ex. : Salaire et logement"></label><label>Candidater avant le<input v-model="annonce.limite" type="date"></label></div>
            </template>
          </template>

          <template v-else>
            <h2 tabindex="-1">Qui êtes-vous ?</h2>
            <label>Votre structure<input v-model="annonce.structure" type="text" maxlength="80" placeholder="Université, hôpital, entreprise, commune…"></label>
            <div :class="{ deux: annonce.temps === 'mois' }">
            <fieldset><legend>C’est</legend><div class="cases"><label v-for="t in TYPES_STRUCTURE" :key="t.id"><input v-model="annonce.type" type="radio" name="type" :value="t.id"><span>{{ t.nom }}</span></label></div></fieldset>
            <fieldset v-if="annonce.temps === 'mois'"><legend>Vous proposez à l’expert</legend><div class="cases petites"><label v-for="c in CHARGES" :key="c.id"><input v-model="annonce.charge" type="checkbox" :value="c.id"><span>{{ c.nom }}</span></label></div></fieldset>
            </div>
            <div class="deux"><label>Le pays<select v-model="annonce.pays"><option value="">Choisir</option><option v-for="p in PAYS" :key="p">{{ p }}</option></select></label><label>La ville<input v-model="annonce.ville" type="text" maxlength="60"></label></div>
            <div class="accords">
            <label class="accord"><input v-model="annonce.accord" type="checkbox"><span>Je représente cette structure. Je ne demanderai jamais d’argent à un candidat.</span></label>
            <label class="accord"><input v-model="annonce.honnete" type="checkbox"><span>Je certifie que cette annonce n’est pas une arnaque.</span></label>
            <label class="accord"><input v-model="annonce.commentable" type="checkbox"><span>J’autorise les commentaires sur mon annonce. (Facultatif)</span></label>
            </div>
          </template>

          <div class="pied-form"><button v-if="etapeBesoin > 1" type="button" class="bouton contour" @click="etapeBesoin -= 1">Retour</button><p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p><button type="submit" class="bouton grand plein" :disabled="envoi">{{ etapeBesoin < 3 ? 'Continuer' : 'Envoyer mon annonce' }}</button></div>
        </form>
        <aside><p class="surtitre">Votre annonce</p><carte-besoin :besoin="apercuBesoin" apercu></carte-besoin></aside>
      </div>
    </div>

    <!-- ===== Mon espace ===== -->
    <div v-else-if="page === 'espace'" class="largeur contenu">
      <div class="titre-page"><img src="/afrodiapertise/images/nav-espace.svg" alt="" width="54" height="54"><div><h1 tabindex="-1">Mon espace</h1></div>
        <div v-if="connecte" class="vues rubriques" role="group" aria-label="Rubriques"><button v-for="o in ongletsEspace" :key="o.nom" type="button" :aria-pressed="ongletEspace === o.nom" @click="onglet = o.nom"><icone :nom="o.icone"></icone>{{ o.nom }}<b v-if="o.n">{{ o.n }}</b></button></div>
      </div>
      <div v-if="!connecte" class="vide"><p class="serif">Connectez-vous pour suivre vos échanges</p><button type="button" class="bouton grand plein" @click="fenetre = 'connexion'">Se connecter</button></div>

      <template v-else-if="ongletEspace === 'À vérifier'">
        <feuillets v-if="aVerifier.length" :liste="aVerifier" :hauteur="86" :largeur="600" :colonnes="1"><template #default="{ vus }"><div v-for="v in vus" :key="v.fiche.id" class="dossier"><span><small>{{ v.type }}</small><b>{{ v.nom }}</b>{{ v.detail }}</span><button type="button" class="bouton plein" @click="decider(v, 'publie')">Publier</button><button type="button" class="bouton contour" @click="decider(v, 'refuse')">Demander une correction</button></div></template></feuillets>
        <p v-else class="vide serif">Tout est vérifié.</p>
      </template>

      <div v-else-if="ongletEspace === 'Fiche professionnelle'" class="etroit">
        <template v-if="memoire.expert"><carte-expert :expert="memoire.expert"></carte-expert><p class="rangee"><span class="statut" :class="memoire.expert.statut">{{ { attente: 'En vérification', publie: 'Publiée', refuse: 'À corriger' }[memoire.expert.statut] }}</span><button type="button" class="lien" @click="commencerProfil()">Modifier</button></p></template>
        <button v-else type="button" class="invite" @click="commencerProfil()"><img src="/afrodiapertise/images/offrir.svg" alt="" width="84" height="84"><span><b>Offrir mon expertise</b>Cinq courtes étapes</span></button>
      </div>

      <template v-else-if="ongletEspace === 'Échanges'">
        <feuillets v-if="memoire.propositions.length" :liste="memoire.propositions" :hauteur="206" :largeur="400"><template #default="{ vus }"><div v-for="p in vus" :key="p.id" class="echange">
          <div><b>{{ p.titre }}</b><span>{{ p.formule }}, {{ p.avec }}<br>{{ dateCourte(p.date) }}</span></div>
          <ol v-if="p.genre === 'besoin'"><li v-for="(e, i) in ETAPES" :key="e" :class="{ fait: i <= p.etape }" :aria-current="i === p.etape ? 'step' : null">{{ e }}</li></ol>
          <p class="rangee"><button v-if="p.etape === 3 && !p.bilan" type="button" class="bouton ocre" @click="ouvrirBilan(p)">Écrire mon bilan</button><button v-if="p.bilan" type="button" class="bouton ocre" @click="voirAttestation(p)">Mon attestation</button><button v-if="mode === 'demo' && p.genre === 'besoin' && p.etape < 3" type="button" class="lien" @click="avancerDemo(p)">Démonstration : étape suivante</button><button v-if="p.etape === 0" type="button" class="lien" @click="retirerProposition(p)">Retirer</button></p>
        </div></template></feuillets>
        <div v-else class="portes"><button v-for="f in FORMULES" :key="f.id" type="button" class="porte" @click="aller(f.id)"><img :src="'/afrodiapertise/images/nav-' + f.id + '.svg'" alt="" width="90" height="90"><span><b>{{ f.nom }}</b>{{ f.devise }}</span></button></div>
      </template>

      <template v-else-if="ongletEspace === 'Annonces'">
        <feuillets v-if="memoire.besoins.length" :liste="memoire.besoins" :hauteur="190" :largeur="400"><template #default="{ vus }"><div v-for="b in vus" :key="b.id" class="echange">
          <div><a :href="lien('besoin/' + b.id)" @click.prevent="aller('besoin/' + b.id)"><b>{{ b.titre }}</b></a><span>{{ formuleDe(b).nom }}, {{ b.ville }}, {{ b.pays }}</span></div><span class="statut" :class="b.statut">{{ b.retenu ? 'Retenu : ' + b.retenu : { attente: 'En vérification', publie: 'Publiée', refuse: 'À corriger' }[b.statut] }}</span>
          <ul v-if="b.statut === 'publie' && !b.retenu && candidatsDe(b).length" class="candidats"><li v-for="e in candidatsDe(b).slice(0, 2)" :key="e.id"><img :src="e.photo" alt="" width="36" height="36"><a :href="e.profil || lien('expert/' + e.id)" @click.prevent="e.profil ? $emit('naviguer', e.profil) : aller('expert/' + e.id)">{{ e.nom }}</a><button type="button" class="bouton contour" @click="retenir(b, e)">Retenir</button></li><li v-if="mode === 'demo'" class="discret">Démonstration : candidats d’exemple</li></ul>
        </div></template></feuillets>
        <div v-else class="etroit"><button type="button" class="invite" @click="commencerBesoin()"><img src="/afrodiapertise/images/nav-experts.svg" alt="" width="84" height="84"><span><b>Publier une annonce</b>Pour les universités, hôpitaux, entreprises…</span></button></div>
      </template>

      <template v-else>
        <feuillets v-if="gardesVus.length" :liste="gardesVus" :hauteur="148" :largeur="370"><template #default="{ vus }"><carte-besoin v-for="b in vus" :key="b.id" :besoin="b"></carte-besoin></template></feuillets>
        <p v-else class="vide serif">Rien de sauvegardé pour le moment</p>
      </template>
    </div>

    <div v-if="introuvable" class="largeur vide"><h1 tabindex="-1">Cette fiche n’existe plus</h1><button type="button" class="bouton plein" @click="aller(page === 'besoin' ? 'travail' : 'experts')">Voir les autres</button></div>
  </main>

  <footer class="pied">
    <nav aria-label="Aller plus loin">
      <a :href="lien('pont')" @click.prevent="aller('pont')"><i><icone nom="pont"></icone></i><span>Mon pont</span></a>
      <a :href="LIENS.afripulse" target="_blank" rel="noopener"><i><icone nom="pouls"></icone></i><span>Afripulse</span></a>
      <a :href="LIENS.rootstree" target="_blank" rel="noopener"><i><icone nom="arbre"></icone></i><span>Rootstree</span></a>
      <a :href="LIENS.africalive" target="_blank" rel="noopener"><i><icone nom="direct"></icone></i><span>Africalive</span></a>
      <a :href="LIENS.africamood" target="_blank" rel="noopener"><i><icone nom="radio"></icone></i><span>Africamood</span></a>
    </nav>
    <details v-if="mode === 'demo'" class="menu-haut menu-demo"><summary>Démonstration</summary>
      <div class="panneau"><p>Les personnes, les structures et les chiffres sont des exemples fictifs.</p><button type="button" class="lien" @click="admin = !admin; connecteDemo = true; onglet = ''; aller('espace'); $event.target.closest('details').open = false">{{ admin ? 'Voir comme abonné' : 'Voir comme administrateur' }}</button><button type="button" class="lien" @click="recommencer">Remettre à zéro</button></div>
    </details>
  </footer>

  <p class="annonce" :class="{ visible: annonceVocale }" role="status">{{ annonceVocale }}</p>

  <!-- ===== Fenêtres ===== -->
  <dialog ref="boite" :class="'fen-' + fenetre" aria-labelledby="t-fenetre" @close="fermer" @click.self="fermer">
    <div v-if="fenetre" class="fenetre">
      <button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button>

      <template v-if="fenetre === 'aide'">
        <div class="aide-affiche">
          <svg v-bind="{ viewBox: '440 150 472 568' }" aria-hidden="true"><defs><linearGradient id="aide-relief" x1="0" y1="0" x2=".7" y2="1"><stop offset="0" stop-color="#FFC75A"></stop><stop offset=".5" stop-color="#EE8A3E"></stop><stop offset="1" stop-color="#B04E1A"></stop></linearGradient></defs><path :d="TRACE_AFRIQUE" fill="#7A3410" opacity=".14" transform="translate(5 14)"></path><path :d="TRACE_AFRIQUE" fill="#8A3C12" transform="translate(0 5)"></path><path :d="TRACE_AFRIQUE" fill="url(#aide-relief)"></path></svg>
          <img v-for="(e, i) in visagesAccueil.slice(0, 6)" :key="e.id" :src="e.photo" :class="'v' + i" alt="" width="58" height="58">
        </div>
        <div class="aide-texte">
          <h2 id="t-fenetre">C’est quoi Afrodiapertise ?</h2>
          <p>Partout dans le monde, des Africains et des afrodescendants portent des <b>savoir-faire précieux</b>. Afrodiapertise les rend visibles et les met au service de l’Afrique, par un emploi ou pendant un congé.</p>
          <div class="aide-role" role="group" aria-label="Votre situation"><button type="button" :aria-pressed="roleAide === 'talent'" @click="roleAide = 'talent'">J’ai une expertise</button><button type="button" :aria-pressed="roleAide === 'structure'" @click="roleAide = 'structure'">Je cherche une expertise</button></div>
          <ul class="aide-liste"><li v-for="x in AIDE[roleAide]" :key="x.titre"><button type="button" @click="allerAide(x)"><img :src="'/afrodiapertise/images/' + x.image + '.svg'" alt="" width="46" height="46"><span><b>{{ x.titre }}</b>{{ x.texte }}</span></button></li></ul>
          <p class="aide-but"><b>Notre objectif</b>Renforcer les organisations africaines, faire circuler les savoirs et créer des liens durables.</p>
        </div>
      </template>

      <template v-else-if="fenetre === 'contact' && cible">
        <h2 id="t-fenetre">{{ cible.genre !== 'besoin' ? 'Écrire à ' + cible.fiche.nom : 'Je candidate' }}</h2>
        <p>{{ cible.genre === 'besoin' ? cible.fiche.titre + ', ' + cible.fiche.ville : cible.fiche.metier + ', ' + cible.fiche.ville }}</p>
        <form novalidate @submit.prevent="envoyerContact">
          <div v-if="cible.fiche.debutLe" class="deux"><label>Je vis<select v-model="vit"><option value="interafricain">En Afrique</option><option value="hors_afrique">Hors d’Afrique</option></select></label><label>Ma situation<select v-model="situation"><option value="">Choisir</option><option v-for="s in SITUATIONS" :key="s.id" :value="s.id">{{ s.nom }}</option></select></label></div>
          <label>{{ cible.genre === 'besoin' ? 'Présentez-vous en quelques mots' : 'Votre message' }}<textarea v-model="message" rows="5" maxlength="1000" :placeholder="cible.genre === 'besoin' ? 'Qui vous êtes, ce que vous pouvez apporter, quand vous êtes libre.' : 'Votre structure, votre besoin, le temps demandé.'"></textarea></label>
          <p class="discret">{{ memoire.expert && cible.genre === 'besoin' ? 'Votre fiche d’expert est jointe. ' : '' }}Votre adresse e-mail reste cachée. La réponse arrivera dans votre espace.</p>
          <p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p>
          <button type="submit" class="bouton grand plein" :disabled="envoi">Envoyer</button>
        </form>
      </template>

      <template v-else-if="fenetre === 'envoye'">
        <img src="/afrodiapertise/images/offrir.svg" alt="" width="110" height="110">
        <h2 id="t-fenetre">C’est envoyé</h2>
        <p>Vous serez prévenu dès la réponse.</p>
        <div class="rangee"><button type="button" class="bouton grand plein" @click="fermer(); voirEspace('Échanges')">Suivre mes échanges</button><button v-if="!memoire.expert" type="button" class="bouton contour" @click="fermer(); commencerProfil()">Créer ma fiche d’expert</button></div>
      </template>

      <template v-else-if="fenetre === 'signaler' && cible">
        <h2 id="t-fenetre">Signaler</h2>
        <form novalidate @submit.prevent="envoyerSignalement">
          <fieldset><legend>Que se passe-t-il ?</legend><div class="cases"><label v-for="r in RAISONS_SIGNALEMENT" :key="r"><input v-model="raison" type="radio" name="raison" :value="r"><span>{{ r }}</span></label></div></fieldset>
          <label>Précisions (facultatif)<textarea v-model="message" rows="3" maxlength="500"></textarea></label>
          <p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p>
          <button type="submit" class="bouton grand plein" :disabled="envoi">Envoyer</button>
        </form>
      </template>

      <fiche-pays v-else-if="fenetre === 'pays' && cible" :nom="cible.nom" v-bind="bilanPays(cible.nom)" @partir="fermer"></fiche-pays>

      <template v-else-if="fenetre === 'expertise' && cible">
        <div class="tete-pays"><img :src="'/afrodiapertise/images/' + cible.expertise.domaine + '.svg'" alt="" width="84" height="84"><div><h2 id="t-fenetre">{{ cible.expertise.nom }}</h2><p>{{ nomDe(DOMAINES, cible.expertise.domaine) }}</p></div></div>
        <div class="fiche-pays"><ul>
          <li><button type="button" @click="voirBesoins({ domaine: cible.expertise.domaine }); fermer()"><img src="/afrodiapertise/images/nav-travail.svg" alt="" width="34" height="34"><span>{{ accorder(compterDomaine(cible.expertise.domaine).offres, 'offre d’emploi', 'offres d’emploi') }} dans ce domaine</span><icone nom="suite"></icone></button></li>
          <li><button type="button" @click="voirConges({ domaine: cible.expertise.domaine }); fermer()"><img src="/afrodiapertise/images/nav-conges.svg" alt="" width="34" height="34"><span>{{ accorder(compterDomaine(cible.expertise.domaine).departs, 'congé sabbatique', 'congés sabbatiques') }}</span><icone nom="suite"></icone></button></li>
          <li><button type="button" @click="voirExperts({ domaine: cible.expertise.domaine }); fermer()"><img src="/afrodiapertise/images/nav-experts.svg" alt="" width="34" height="34"><span>{{ accorder(compterDomaine(cible.expertise.domaine).experts, 'expert') }}</span><icone nom="suite"></icone></button></li>
        </ul></div>
        <button type="button" class="bouton grand plein" @click="commencerProfil(cible.expertise); fermer()">C’est mon métier</button>
      </template>

      <template v-else-if="fenetre === 'communaute' && cible">
        <div class="tete-pays" :class="'f2-' + cible.pays.type"><svg v-bind="{ viewBox: cible.pays.cadre }" aria-hidden="true"><path :d="cible.pays.forme || cible.pays.trace"></path></svg><div><p class="surtitre">{{ nomDe(TYPES_COMMUNAUTE, cible.pays.type) }}</p><h2 id="t-fenetre">{{ cible.pays.nom }}</h2></div></div>
        <p>{{ cible.pays.qui }}</p>
        <div v-if="expertsDe(cible.pays.nom).length" class="proches"><a v-for="e in expertsDe(cible.pays.nom).slice(0, 3)" :key="e.id" :href="lien('expert/' + e.id)" @click.prevent="fermer(); aller('expert/' + e.id)"><img :src="e.photo" alt="" width="56" height="56"><span><b>{{ e.nom }}</b>{{ e.metier }}, {{ e.ville }}</span></a></div>
        <p v-else class="discret">Aucun expert inscrit {{ cible.pays.au }} {{ cible.pays.nom }} pour le moment. Ouvrez la voie !</p>
        <div class="rangee"><button type="button" class="bouton grand plein" @click="choisirDepart(cible.pays); fermer(); aller('pont')"><icone nom="pont"></icone>Tracer mon pont</button><button type="button" class="bouton contour" @click="choisirDepart(cible.pays); fermer(); commencerProfil()">Offrir mon expertise</button></div>
      </template>

      <template v-else-if="fenetre === 'lettre'">
        <h2 id="t-fenetre">Demander mon congé</h2>
        <label><span class="masque">Votre lettre</span><textarea v-model="lettre" class="lettre" rows="15"></textarea></label>
        <p class="discret">Modèle à adapter aux règles de votre pays et de votre employeur.</p>
        <p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p>
        <div class="rangee"><button type="button" class="bouton grand plein" @click="copierLettre">Copier</button><a class="bouton contour" :href="'mailto:?subject=' + encodeURIComponent('Demande de congé') + '&body=' + encodeURIComponent(lettre)"><icone nom="lettre"></icone>Ouvrir dans mon e-mail</a></div>
      </template>

      <template v-else-if="fenetre === 'bilan' && cible">
        <h2 id="t-fenetre">Mon bilan</h2>
        <form novalidate @submit.prevent="envoyerBilan">
          <label>Ce que nous avons fait ensemble<textarea v-model="message" rows="3" maxlength="400"></textarea></label>
          <label>Ce qui reste à faire (facultatif)<textarea v-model="reste" rows="2" maxlength="400"></textarea></label>
          <p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p>
          <button type="submit" class="bouton grand plein" :disabled="envoi">Recevoir mon attestation</button>
        </form>
      </template>

      <template v-else-if="fenetre === 'attestation' && cible">
        <div class="attestation">
          <img src="/afrodiapertise/images/logo-africans.png" alt="AfricanS" width="130" height="52">
          <p class="surtitre">Attestation de contribution</p>
          <h2 id="t-fenetre">{{ nomCompte }}</h2>
          <p>a mis son expertise au service de</p>
          <p class="serif">{{ cible.fiche.structure }}<template v-if="cible.fiche.ville"><br>{{ cible.fiche.ville }}, {{ cible.fiche.pays }}</template></p>
          <p>{{ cible.fiche.titre }}<template v-if="cible.fiche.duree">, {{ nomDe(DUREES, cible.fiche.duree) }}</template></p>
          <p class="discret">{{ dateCourte(cible.proposition.date) }}<template v-if="mode === 'demo'"><br>Exemple sans valeur officielle</template></p>
        </div>
        <button type="button" class="bouton grand plein" @click="imprimer"><icone nom="imprimer"></icone>Imprimer</button>
      </template>

      <template v-else-if="fenetre === 'connexion'">
        <h2 id="t-fenetre">Connectez-vous</h2>
        <p>Lire et partager restent ouverts à tous. Il faut un compte pour proposer son aide ou publier un besoin.</p>
        <button type="button" class="bouton grand plein" @click="seConnecter">{{ mode === 'demo' ? 'Continuer comme ' + services.compte.prenom + ' ' + services.compte.nom : 'Se connecter' }}</button>
      </template>
    </div>
  </dialog>
</div>
</template>

<script>
import { LIENS, DOMAINES, TEMPS, FORMULES, LIENS_AFRIQUE, ENVIES, CADRES, CONTRATS, NIVEAUX, LIEUX, SITUATIONS, DUREES, OUVERTURES, CHARGES, TYPES_STRUCTURE, ETAPES, auPays, duPays, deVille, RAISONS_SIGNALEMENT, LANGUES, LANGUES_SITE, OBJECTIFS, PAYS_HORS_AFRIQUE } from './reference.js';
import { REGIONS, TYPES_COMMUNAUTE, COMMUNAUTES } from './communautes.js';
import { PAYS_AFRIQUE, PAYS_MONDE, VILLES } from './carte.js';
import { EXPERTISES, TOUTES_EXPERTISES } from './expertises.js';
import { ficheAfripulse, GROUPES_PAYS, drapeauDe, paysCorrespond } from './afripulse.js';
import Icone from './Icone.vue';
import CarteBesoin from './CarteBesoin.vue';
import CarteExpert from './CarteExpert.vue';
import { trouver, domaineDe, accorder, paysAfrique } from './composants.js';
import CarteMonde from './CarteMonde.vue';
import Feuillets from './Feuillets.vue';
import FichePays from './FichePays.vue';
import Atlas from './Atlas.vue';
import { TRACE_AFRIQUE } from './carte-monde.js';
import Reactions from './Reactions.vue';
import Commentaires from './Commentaires.vue';
import { memoireVide, creerServices } from './services.js';

// Afrodiapertise : la logique de la page. Les textes et les listes sont dans donnees/, l'affichage dans index.html.

const PAGES = ['communautes', 'expertises', 'conges', 'travail', 'besoin', 'experts', 'expert', 'pont', 'offrir', 'publier', 'espace'];
const TITRES = { expertises: 'Expertises recherchées', communautes: 'Nos communautés dans le monde', conges: 'Congés sabbatiques', travail: 'Travail', experts: 'Rechercher une expertise', pont: 'Mon pont', offrir: 'Offrir mon expertise', publier: 'Publier une annonce', espace: 'Mon espace' };
const MENU = [
  { id: 'travail', nom: 'Travail', pages: ['travail'] },
  { id: 'conges', nom: 'Congés sabbatiques', pages: ['conges'] },
  { id: 'experts', nom: 'Experts', pages: ['experts', 'expert'] },
  { id: 'espace', nom: 'Mon espace', pages: ['espace'] },
];

const FILTRES_BESOINS = { mot: '', domaine: '', autre: '', pays: '', contrat: '', lieu: '', niveau: '' };
const FILTRES_MONDE = { mot: '', region: '', type: '' };
const FILTRES_EXPERTS = { mot: '', vit: '', domaine: '', autre: '', temps: '', pays: '', lien: '', tri: 'recent' };
const profilVide = () => ({ commentable: false, lien: '', residence: '', ville: '', origine: '', domaine: '', metier: '', annees: null, specialites: [], temps: [], pays: [], cadres: [], situations: [], objectifs: [], langues: ['Français'], phrase: '', bio: '', realisations: [], naissance: '', domaineAutre: '', linkedin: '', portfolio: '', cv: '', accord: false });
const ETAPES_PROFIL = ['Profil', 'Expertise', 'Parcours', 'Offre', 'Références'];
const besoinVide = () => ({ commentable: false, domaine: '', domaineAutre: '', honnete: false, titre: '', texte: '', temps: '', contrat: '', niveau: '', limite: '', lieu: '', cadre: '', duree: '', debutLe: '', places: 1, ouvert: 'tous', charge: [], type: '', structure: '', pays: '', ville: '', pris: '', effet: '', langues: ['Français'], accord: false });

const VOYAGE = { vit: '', mot: '', domaine: '', autre: '', pays: '', mois: '', duree: 7 };
// Le texte (communautes.js) et le dessin (carte.js) de chaque pays, réunis.
const MONDE = COMMUNAUTES.map((c) => ({ ...c, ...PAYS_MONDE.find((p) => p.nom === c.nom) }));
// Les façons de voir une recherche.
const VUES = { carte: { id: 'carte', nom: 'Carte', icone: 'monde' }, liste: { id: 'liste', nom: 'Liste', icone: 'liste' }, calendrier: { id: 'calendrier', nom: 'Calendrier', icone: 'temps' } };
// Pourquoi donner un congé : affiché quand aucun départ ne correspond.
const RAISONS = [
  { image: 'offrir', titre: 'Vous transmettez', texte: 'Votre savoir-faire reste sur place.' },
  { image: 'nav-experts', titre: 'Vous créez des liens', texte: 'Une équipe, une ville, parfois vos racines.' },
  { image: 'nav-espace', titre: 'Vous grandissez aussi', texte: 'Votre engagement est attesté.' },
];
// La présentation, pour les talents et pour les structures. « va » est l'action du clic.
const AIDE = {
  talent: [
    { image: 'offrir', titre: 'Faire connaître mon expertise', texte: 'Une fiche et un CV dans le répertoire mondial', va: 'commencerProfil', avec: null },
    { image: 'nav-travail', titre: 'Trouver un emploi', texte: 'Des offres sur la carte, dans ' + DOMAINES.length + ' domaines', va: 'voirBesoins', avec: {} },
    { image: 'nav-conges', titre: 'Donner de mon temps', texte: 'Un congé ou une pause sabbatique, utile et humaine', va: 'aller', avec: 'conges' },
    { image: 'nav-espace', titre: 'Recevoir une attestation', texte: 'Votre contribution est reconnue', va: 'aller', avec: 'espace' },
  ],
  structure: [
    { image: 'nav-experts', titre: 'Chercher sur mesure', texte: 'Par domaine, par pays ou par disponibilité', va: 'voirExperts', avec: {} },
    { image: 'nav-travail', titre: 'Publier une offre', texte: 'Le contrat, le lieu et l’expérience attendue', va: 'commencerBesoin', avec: 'travail' },
    { image: 'nav-conges', titre: 'Proposer un congé sabbatique', texte: 'Les dates, le billet, l’hébergement…', va: 'commencerBesoin', avec: 'conges' },
    { image: 'nav-espace', titre: 'Retenir le bon profil', texte: 'Comparez les candidatures et écrivez directement', va: 'aller', avec: 'espace' },
  ],
};
// Mes fiches publiées arrivent aussi avec le contenu commun : on garde la première.
const sansDouble = (liste) => liste.filter((x, i) => liste.findIndex((y) => y.id === x.id) === i);
const jourIso = (d = new Date()) => d.toLocaleDateString('sv');
const simplifier = (t) => (t || '').toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g, '').replace(/’/g, "'").trim();
// Tous les mots tapés doivent se trouver quelque part dans la fiche.
const contient = (textes, mot) => { const t = simplifier(textes.join(' ')); return simplifier(mot).split(/\s+/).every((m) => t.includes(m)); };

export default {
  components: { Icone, CarteBesoin, CarteExpert, CarteMonde, Feuillets, FichePays, Atlas, Reactions, Commentaires },
  props: {
    mode: { type: String, default: 'demo' },
    entete: Boolean,
    utilisateur: { type: Object, default: null },
    jeton: { type: String, default: '' },
    // Renouvelle le jeton d'accès ; rend le nouveau, ou une chaîne vide.
    rafraichir: { type: Function, default: null },
    api: { type: String, default: '' },
    base: { type: String, default: '' },
    chemin: { type: String, default: '' },
  },
  emits: ['naviguer', 'connexion'],
  provide() { return { lien: this.lien, aller: this.aller, voirBesoins: this.voirBesoins, voirConges: this.voirConges, voirExperts: this.voirExperts, versPont: this.versPont }; },

  data() {
    return {
      TEMPS, FORMULES, CONTRATS, NIVEAUX, EXPERTISES, TOUTES_EXPERTISES, DUREES, OUVERTURES, CHARGES, TYPES_STRUCTURE, REGIONS, TYPES_COMMUNAUTE, MONDE, DOMAINES, LIENS_AFRIQUE, ENVIES, CADRES, LIEUX, SITUATIONS, OBJECTIFS, ETAPES_PROFIL, AIDE, RAISONS, TRACE_AFRIQUE, ETAPES, LANGUES, LANGUES_SITE, LIENS, MENU, RAISONS_SIGNALEMENT,
      VILLES, PAYS_HORS_AFRIQUE,
      PAYS: PAYS_AFRIQUE.map((p) => p.nom),
      GROUPES_PAYS, drapeauDe, paysCorrespond, motPays: '',
      services: creerServices(this.mode, this.api, () => this.jeton, () => this.rafraichir?.()),
      contenu: { experts: [], besoins: [] }, memoire: memoireVide(), pret: false, panne: '',
      cheminLocal: '', pas: 0, recule: false, defilements: {},
      connecteDemo: true, admin: false,
      fb: { ...FILTRES_BESOINS }, fe: { ...FILTRES_EXPERTS }, fm: { ...FILTRES_MONDE }, voyage: { ...VOYAGE },
      vues: { travail: 'carte', conges: 'carte', experts: 'carte', communautes: 'carte' },
      choix: {}, tour: 0, roleAide: 'talent', onglet: '', motExpertise: '', domaineVu: DOMAINES[0].id,
      profil: profilVide(), etape: 1, motSpecialite: '', motRealisation: '', fichierCv: null, photoChoisie: '',
      annonce: besoinVide(), etapeBesoin: 1, fini: '',
      fenetre: '', cible: null, message: '', raison: '', situation: '', reste: '', lettre: '', suite: null, erreur: '', envoi: false, annonceVocale: '', minuteur: 0,
    };
  },

  computed: {
    // --- Page affichée ---
    adresse() { return this.base ? this.chemin.replace(/\/$/, '') : this.cheminLocal; },
    page() { const p = this.adresse.split('/')[0]; return PAGES.includes(p) ? p : 'accueil'; },
    partie() { return this.adresse.split('/')[1] || ''; },
    connecte() { return this.mode === 'demo' ? this.connecteDemo : !!this.utilisateur; },
    compte() { const c = this.utilisateur || this.services.compte || { prenom: '', nom: '' }; return { ...c, photo: c.photo || '/afrodiapertise/images/compte.svg' }; },
    nomCompte() { return `${this.compte.prenom} ${this.compte.nom}`.trim(); },
    estAdmin() { return this.connecte && (this.mode === 'demo' ? this.admin : !!this.utilisateur.admin); },
    titrePage() { const nom = this.besoin?.titre || this.expert?.nom || TITRES[this.page]; return (nom ? nom + ' | ' : '') + 'Afrodiapertise | AfricanS'; },

    // --- Fiches ---
    // Une offre dont la date est passée, ou pourvue, n'est plus proposée.
    besoins() { const jour = jourIso(); return sansDouble([...this.memoire.besoins.filter((b) => b.statut === 'publie'), ...this.contenu.besoins]).filter((b) => !b.retenu && !(b.debutLe && b.debutLe < jour) && !(b.limite && b.limite < jour)); },
    experts() { const moi = this.memoire.expert; return sansDouble([...(moi?.statut === 'publie' ? [moi] : []), ...this.contenu.experts]); },
    besoin() { return this.page === 'besoin' ? [...this.memoire.besoins, ...this.contenu.besoins].find((b) => b.id === this.partie) || null : null; },
    expert() { return this.page === 'expert' ? [...this.contenu.experts, ...(this.memoire.expert ? [this.memoire.expert] : [])].find((e) => e.id === this.partie) || null : null; },
    introuvable() { return (this.page === 'besoin' && !this.besoin) || (this.page === 'expert' && !this.expert); },

    // La fenêtre à laquelle appartient la page : le menu la souligne.
    menuActif() { return this.besoin ? this.formuleDe(this.besoin).id : MENU.find((m) => m.pages.includes(this.page))?.id; },
    travaux() { return this.besoins.filter((b) => b.temps !== 'mois'); },
    genreAnnonce() { return this.page === 'publier' ? FORMULES.find((f) => f.id === this.partie) : null; },

    // --- Listes filtrées : les filtres de la page affichée ---
    filtres() { return { experts: this.fe, conges: this.voyage }[this.page] || this.fb; },
    liste() { return this.page === 'communautes' ? this.communautesVues : this.filtrer(this.page, true); },
    motListe() { return { travail: 'offre d’emploi', conges: 'départ' }[this.page] || 'expert'; },
    motsListe() { return { travail: 'offres d’emploi', conges: 'départs' }[this.page] || 'experts'; },
    vue() { return this.vues[this.page]; },
    vuesDe() { return [VUES.carte, VUES.liste, ...(this.page === 'conges' ? [VUES.calendrier] : [])]; },
    // Les nombres de la carte : mêmes filtres, sans celui du pays.
    comptesListe() { return this.compter(this.filtrer(this.page, false).flatMap((x) => x.pays)); },
    visagesListe() { return this.placer(this.page === 'experts' ? this.filtrer('experts', false) : []); },
    communautesVues() { const f = this.fm; return this.MONDE.filter((c) => (!f.region || c.region === f.region) && (!f.type || c.type === f.type) && (!f.mot || contient([c.nom, c.qui, ...c.villes.map((v) => v[0])], f.mot))); },
    cadreMonde() {
      const l = this.communautesVues, x = l.map((c) => c.x), y = l.map((c) => c.y);
      if (!l.length) return null;
      const g = Math.min(...x) - 70, h = Math.min(...y) - 60;
      return [g, h, Math.max(...x) + 70 - g, Math.max(...y) + 60 - h];
    },
    filtresActifs() {
      if (this.page === 'conges') { const v = this.voyage; return !!(v.mot || v.domaine || v.pays || v.mois || v.duree !== VOYAGE.duree); }
      return Object.entries(this.page === 'communautes' ? this.fm : this.filtres).some(([c, v]) => v && c !== 'tri');
    },
    expertisesVues() { return this.motExpertise ? TOUTES_EXPERTISES.filter((x) => contient([x.nom, trouver(DOMAINES, x.domaine).nom], this.motExpertise)) : TOUTES_EXPERTISES.filter((x) => x.domaine === this.domaineVu); },

    // --- Congés sabbatiques : le calendrier des départs ---
    vit: { get() { return this.voyage.vit || (this.pont.lien === 'continent' ? 'interafricain' : 'hors_afrique'); }, set(v) { this.voyage.vit = v; } },
    moisAVenir() {
      const d = new Date();
      return Array.from({ length: 12 }, (_, i) => { const m = new Date(d.getFullYear(), d.getMonth() + i, 1); return { id: jourIso(m), nom: m.toLocaleDateString('fr-FR', { month: 'long', year: 'numeric' }), court: m.toLocaleDateString('fr-FR', { month: 'short' }) }; });
    },
    echanges() { return this.besoins.filter((b) => b.temps === 'mois' && b.debutLe).sort((a, b) => a.debutLe.localeCompare(b.debutLe)); },

    // --- Le pont ---
    pont() { return this.memoire.pont; },
    envie() { return trouver(ENVIES, this.pont.envie); },
    villePont() { return VILLES.find((v) => v.nom === this.pont.ville) || VILLES[0]; },
    paysPont() { return paysAfrique(this.pont.pays); },
    // La carte se recadre pour montrer la ville de départ et le pays choisi.
    cadrePont() { const bas = 650, large = Math.max(1130, this.villePont.x + 130); return [-65, 0, large, bas]; },
    // Les villes où la personne peut vivre dépendent de son profil.
    villesPossibles() {
      const surPlace = (v) => PAYS_AFRIQUE.some((p) => p.nom === v.pays);
      return this.pont.lien === 'continent' ? VILLES.filter(surPlace) : VILLES.filter((v) => !surPlace(v));
    },
    // « Je vis à » : les villes rangées par région du monde, ou par pays d'Afrique.
    groupesVilles() {
      if (this.pont.lien === 'continent') return [{ nom: 'Afrique', villes: [...this.villesPossibles].sort((a, b) => a.nom.localeCompare(b.nom, 'fr')) }];
      return REGIONS.map((r) => ({ nom: r.nom, villes: this.villesPossibles.filter((v) => MONDE.some((c) => c.nom === v.pays && c.region === r.id)) }));
    },
    // D'abord le pays choisi, puis les autres pays si rien n'y attend.
    // Le pont montre le travail ET les congés ; « Je veux » choisit la rubrique ouverte.
    pontTravail() { return this.travaux.filter((b) => b.pays === this.pont.pays && this.convient(b)); },
    pontConges() { return this.echanges.filter((b) => b.pays === this.pont.pays); },
    ongletsPont() { return [{ nom: 'Travail', icone: 'contrat', liste: this.pontTravail }, { nom: 'Congés sabbatiques', icone: 'avion', liste: this.pontConges }, { nom: 'Experts', icone: 'personnes', liste: this.pontExperts }, { nom: 'Premier pas', icone: 'suite' }]; },
    ongletPont() { return this.ongletsPont.some((o) => o.nom === this.onglet) ? this.onglet : this.pont.envie === 'sabbatique' ? 'Congés sabbatiques' : 'Travail'; },
    pontAnnonces() { return this.ongletPont === 'Travail' ? this.pontTravail : this.pontConges; },
    // Rien dans ce pays : les annonces des pays les plus proches.
    pontVoisins() { return !['Travail', 'Congés sabbatiques'].includes(this.ongletPont) || this.pontAnnonces.length ? null : (this.ongletPont === 'Travail' ? this.travaux.filter((b) => this.convient(b)) : [...this.echanges]).sort((a, b) => this.distance(a.pays) - this.distance(b.pays)).slice(0, 6); },
    pontExperts() {
      const proche = (e) => (e.ville === this.pont.ville ? 2 : 0) + (e.lien === this.pont.lien ? 1 : 0);
      return this.experts.filter((e) => e.pays.includes(this.pont.pays)).sort((a, b) => proche(b) - proche(a));
    },

    // --- Correspondances ---
    talentsDuBesoin() { return this.besoin ? this.classer(this.experts, (e) => this.comparer(e, this.besoin)) : []; },
    besoinsDeLExpert() { return this.expert ? this.besoinsPour(this.expert) : []; },
    mesBesoins() { return this.memoire.expert ? this.besoinsPour(this.memoire.expert) : []; },
    // Au moins une autre façon d'aider : un congé mène aussi vers le travail, et l'inverse.
    autresBesoins() { const autre = (b) => this.formuleDe(b) !== this.formuleDe(this.besoin), l = this.voisins, liens = l.filter(autre); return [...l.filter((b) => !autre(b)).slice(0, 4), ...liens].slice(0, 6); },
    voisins() { return this.besoin ? this.besoins.filter((b) => b.id !== this.besoin.id && (b.pays === this.besoin.pays || b.domaine === this.besoin.domaine)) : []; },
    dejaPropose() { return this.besoin && this.memoire.propositions.find((p) => p.besoin === this.besoin.id); },

    // --- Accueil : la carte ---
    comptesPays() { return this.compter(this.besoins.map((b) => b.pays)); },
    visages() { const ici = (e) => (e.lien === 'continent' ? 1 : 0); return this.placer([...this.experts].sort((a, b) => ici(a) - ici(b))); },
    lieuChoisi() { return this.MONDE.find((c) => c.nom === this.choix.lieu); },
    // La part de la fiche déjà remplie.
    avancement() { const p = this.profil, faits = [p.lien, p.residence, p.ville, p.langues.length, p.domaine, p.metier, p.specialites.length, p.annees !== null && p.annees !== '', p.situations.length, p.bio, p.temps.length, p.pays.length, p.objectifs.length, p.phrase]; return Math.round(faits.filter(Boolean).length / faits.length * 100); },
    // Un résident du continent vit en Afrique ; les autres vivent ailleurs.
    paysResidence() { return this.profil.lien === 'continent' ? this.PAYS : PAYS_HORS_AFRIQUE; },
    // Combien de fiches par domaine, dans la page affichée.
    comptesDomaines() { return this.compter((this.page === 'experts' ? this.experts : this.page === 'conges' ? this.echanges : this.travaux).map((x) => x.domaine)); },
    // Le nombre de choix faits derrière le bouton « Filtres ».
    nbFiltres() {
      const f = this.filtres;
      return (this.page === 'conges' ? [f.mois, f.duree !== VOYAGE.duree] : this.page === 'experts' ? [f.vit, f.temps, f.lien] : [f.contrat, f.lieu, f.niveau]).filter(Boolean).length;
    },
    // Accueil : seuls les visages hors d'Afrique, présentés tour à tour.
    visagesAccueil() { return this.visages.filter((v) => !PAYS_AFRIQUE.some((p) => p.nom === VILLES.find((x) => x.nom === v.ville)?.pays)); },
    vedette() { const l = this.visagesAccueil; return this.choix.pays || this.choix.lieu || this.choix.expert || !l.length ? null : { ...l[this.tour % l.length], vers: l[this.tour % l.length].pays[0] }; },
    filsAccueil() { return this.choix.expert ? [] : this.visagesAccueil.filter((v) => v.pays[0]).map((v) => this.arc(v, paysAfrique(v.pays[0]))); },
    traitsAccueil() {
      const e = this.choix.expert || this.vedette;
      if (!e) return [];
      const v = VILLES.find((x) => x.nom === e.ville);
      return v ? e.pays.filter((p) => p !== v.pays).map((p) => this.arc(v, paysAfrique(p))) : [];
    },

    // --- Onglets : une rubrique à la fois ---
    ongletsBesoin() { return [this.besoin.debutLe ? 'L’échange' : 'L’offre', ...(this.talentsDuBesoin.length ? ['Experts proches'] : []), ...(this.autresBesoins.length ? ['Dans le même esprit'] : []), ...(this.besoin.commentable ? ['Commentaires'] : [])]; },
    ongletsExpert() { return ['Profil', 'Parcours', ...(this.besoinsDeLExpert.length ? ['Annonces proches'] : []), ...(this.expert.commentable ? ['Commentaires'] : [])]; },
    ongletsEspace() { const m = this.memoire; return [...(this.estAdmin ? [{ nom: 'À vérifier', icone: 'coche', n: this.aVerifier.length }] : []), { nom: 'Fiche professionnelle', icone: 'personnes' }, { nom: 'Annonces', icone: 'annoncer', n: m.besoins.length }, { nom: 'Échanges', icone: 'message', n: m.propositions.length }, { nom: 'Sauvegardes', icone: 'garder', n: this.gardesVus.length }]; },
    ongletEspace() { return this.ongletsEspace.some((o) => o.nom === this.onglet) ? this.onglet : this.ongletsEspace[0].nom; },

    // --- Mon espace ---
    apercuExpert() { return { ...this.profil, id: 'moi', nom: this.nomCompte, photo: this.photoChoisie || this.compte.photo }; },
    apercuBesoin() { return { ...this.annonce, id: 'moi' }; },
    // Le serveur donne à l'administrateur les fiches de tous ; la démonstration n'a que les siennes.
    aVerifier() { const recus = this.memoire.aVerifier; if (this.mode === 'api') return recus.filter((v) => v.fiche.statut === 'attente').map((v) => ({ ...v, nom: v.fiche.nom || v.fiche.titre, detail: v.fiche.metier || v.fiche.structure })); return [...(this.memoire.expert?.statut === 'attente' ? [{ type: 'Expert', nom: this.memoire.expert.nom, detail: this.memoire.expert.metier, fiche: this.memoire.expert }] : []), ...this.memoire.besoins.filter((b) => b.statut === 'attente').map((b) => ({ type: 'Annonce', nom: b.titre, detail: b.structure, fiche: b }))]; },
    gardesVus() { return this.memoire.gardes.map((id) => this.besoins.find((b) => b.id === id)).filter(Boolean); },
    notifications() {
      const { expert, propositions, besoins } = this.memoire, textes = { attente: 'est en cours de vérification', publie: 'est publiée', refuse: 'doit être corrigée' };
      return [
        ...(expert ? [`Votre fiche d’expert ${textes[expert.statut]}.`] : []),
        ...besoins.map((b) => `Votre annonce « ${b.titre} » ${textes[b.statut]}.`),
        ...propositions.filter((p) => p.etape > 0).map((p) => `${p.titre} : ${ETAPES[p.etape].toLowerCase()}.`),
      ];
    },
  },

  watch: {
    'annonce.temps'(t) { if (t !== 'mois') Object.assign(this.annonce, { duree: '', debutLe: '' }); },
    // Le contrat choisi donne le temps et le cadre de l'offre.
    'annonce.contrat'(id) { const c = CONTRATS.find((x) => x.id === id); if (c) Object.assign(this.annonce, { temps: c.temps, cadre: c.cadre }); },
    titrePage: { immediate: true, handler(t) { document.title = t; } },
    memoire: { deep: true, handler(m) { if (this.pret) this.services.garder(m); } },
    adresse(nouvelle, ancienne) { this.entrer(nouvelle, ancienne); },
    jeton() { this.charger(); },
    'memoire.pont.lien'() { if (!this.villesPossibles.some((v) => v.nom === this.pont.ville)) this.pont.ville = this.villesPossibles[0].nom; },
    // Une ville connue donne son pays ; un autre lien avec l'Afrique change la liste des pays.
    'profil.ville'(nom) { const v = VILLES.find((x) => x.nom === nom); if (v && this.paysResidence.includes(v.pays)) this.profil.residence = v.pays; },
    'profil.lien'(l) { if (!this.paysResidence.includes(this.profil.residence)) { const v = VILLES.find((x) => x.nom === this.profil.ville), juste = v && this.paysResidence.includes(v.pays); Object.assign(this.profil, { residence: juste ? v.pays : '', ville: juste || !v ? this.profil.ville : '' }); } if (['afrodescendant', 'ami'].includes(l)) this.profil.origine = ''; },
    fenetre(nom) {
      const boite = this.$refs.boite;
      this.erreur = '';
      if (!nom) return boite.close();
      if (!boite.open) boite.showModal();
      boite.scrollTop = 0;
    },
    etape() { this.remonter(); }, etapeBesoin() { this.remonter(); },
  },

  mounted() {
    if (this.base) this.entrer(this.adresse);
    if (!this.base) { this.lireAdresse(); addEventListener('hashchange', this.lireAdresse); }
    document.addEventListener('click', this.fermerMenus);
    this.charger();
    if (!matchMedia('(prefers-reduced-motion: reduce)').matches) this.ronde = setInterval(() => { if (this.page === 'accueil' && !document.hidden) this.tour += 1; }, 5000);
  },
  beforeUnmount() {
    clearInterval(this.ronde);
    removeEventListener('hashchange', this.lireAdresse);
    document.removeEventListener('click', this.fermerMenus);
  },

  methods: {
    accorder, trouver, paysAfrique, ficheAfripulse, auPays, duPays, deVille,
    domaineDe,
    nomDe(liste, id) { return trouver(liste, id).nom; },
    async charger() {
      this.panne = '';
      try { const { contenu, memoire } = await this.services.charger(); Object.assign(this, { contenu, memoire, pret: true }); } catch (e) { this.panne = e.message; }
    },

    // --- Navigation ---
    lien(chemin) { return this.base ? this.base + (chemin && '/' + chemin.split('/').map(encodeURIComponent).join('/')) : '#/' + chemin; },
    lireAdresse() { this.cheminLocal = decodeURIComponent(location.hash.replace(/^#\/?/, '')); },
    allerAide(x) { this.fermer(); this[x.va](x.avec ?? undefined); },
    // Ouvre « Mon espace » à la bonne rubrique.
    voirEspace(nom) { this.rubrique = this.onglet = nom; this.aller('espace'); },
    aller(chemin) {
      this.defilements[this.adresse] = scrollY;
      this.defilements[chemin] = 0;
      if (chemin === this.adresse) return scrollTo(0, 0);
      this.pas += 1;
      if (this.base) this.$emit('naviguer', this.lien(chemin)); else location.hash = '#/' + chemin;
    },
    retour() {
      if (this.pas > 0) { this.pas -= 1; history.back(); } else if (this.page === 'accueil') location.href = LIENS.opafrica; else this.aller('');
    },
    async entrer(adresse) {
      Object.assign(this, { erreur: '', fini: '', onglet: this.rubrique || '' });
      this.rubrique = '';
      if (this.genreAnnonce) { if (this.genreAnnonce.id === 'conges') this.annonce.temps = 'mois'; else if (this.annonce.temps === 'mois') this.annonce.temps = ''; }
      await this.$nextTick();
      scrollTo(0, this.defilements[adresse] || 0);
      document.querySelector('.diapertise h1')?.focus({ preventScroll: true });
    },
    remonter() { this.erreur = ''; this.$nextTick(() => { scrollTo({ top: 0, behavior: 'smooth' }); document.querySelector('.diapertise .assistant h2')?.focus({ preventScroll: true }); }); },
    choisirDomaine(domaine, autre = '') { Object.assign(this.filtres, { domaine, autre: autre.trim() }); },
    fermerMenus(e) { document.querySelectorAll('.diapertise details.menu-haut[open]').forEach((d) => { if (!d.contains(e.target)) d.open = false; }); },
    // --- Congés sabbatiques ---
    formuleDe(b) { return b.temps === 'mois' ? FORMULES[1] : FORMULES[0]; },
    finDe(b) { const d = new Date(b.debutLe + 'T12:00'); d.setDate(d.getDate() + trouver(DUREES, b.duree).jours - 1); return d; },
    periode(b) { const o = { day: 'numeric', month: 'long' }, premier = (t) => t.replace(/^1 /, '1er '); return 'Du ' + premier(new Date(b.debutLe + 'T12:00').toLocaleDateString('fr-FR', o)) + ' au ' + premier(this.finDe(b).toLocaleDateString('fr-FR', { ...o, year: 'numeric' })); },
    // Place d'un échange sur les douze mois du calendrier, en pourcentage.
    bande(b) {
      const m = this.moisAVenir[0].id.split('-'), debut = new Date(m[0], m[1] - 1, 1), total = new Date(m[0], +m[1] + 11, 1) - debut;
      const g = (new Date(b.debutLe + 'T00:00') - debut) / total * 100, d = Math.min(100, (this.finDe(b) - debut) / total * 100);
      return { left: g.toFixed(2) + '%', width: Math.max(1.5, d - g).toFixed(2) + '%' };
    },
    ouvrirLettre(b) {
      const n = trouver(DUREES, b ? b.duree : DUREES[this.voyage.duree].id).nom, quand = b ? ', ' + this.periode(b).toLowerCase() : '';
      const mission = b ? `${b.structure}, à ${b.ville} (${b.pays}) : « ${b.titre} »` : 'une structure africaine, dans le cadre d’Afrodiapertise, le service d’AfricanS';
      this.lettre = `Objet : demande de congé\n\nBonjour,\n\nJe souhaite prendre un congé de ${n}${quand}.\n\nPendant ce temps, je mettrai mon expérience au service de ${mission}.\n\nJe reviendrai avec des compétences utiles à notre équipe. Je peux préparer mon remplacement avec vous avant mon départ.\n\nMerci pour votre réponse.\n\n${this.nomCompte || 'Votre nom'}`;
      this.fenetre = 'lettre';
    },
    async copierLettre() { try { await navigator.clipboard.writeText(this.lettre); this.dire('Lettre copiée.'); } catch { this.erreur = 'Sélectionnez le texte, puis copiez-le.'; } },
    candidatsDe(b) { return this.mode === 'demo' ? this.talentsPour(b.id).map((r) => r.x) : b.candidats || []; },
    retenir(b, e) { this.soumettre('POST', '/besoins/' + b.id + '/retenir', { expert: e.id }, () => { b.retenu = e.nom; this.dire(e.nom + ' est retenu.'); }); },
    ouvrirBilan(p) { Object.assign(this, { cible: { proposition: p }, message: p.bilan?.fait || '', reste: p.bilan?.reste || '', fenetre: 'bilan' }); },
    envoyerBilan() {
      if (this.message.trim().length < 10) { this.erreur = 'Dites en une phrase ce que vous avez fait.'; return; }
      const p = this.cible.proposition, bilan = { fait: this.message.trim(), reste: this.reste.trim() };
      this.soumettre('POST', '/propositions/' + p.id + '/bilan', bilan, () => { p.bilan = bilan; this.voirAttestation(p); });
    },
    voirBesoins(filtres) { this.fb = { ...FILTRES_BESOINS, ...filtres }; this.aller('travail'); },
    voirConges(filtres) { this.voyage = { ...VOYAGE, vit: this.voyage.vit, ...filtres }; this.aller('conges'); },
    voirExperts(filtres) { this.fe = { ...FILTRES_EXPERTS, ...filtres }; this.aller('experts'); },
    voirExpertises(domaine) { Object.assign(this, { motExpertise: '', domaineVu: EXPERTISES[domaine] ? domaine : this.domaineVu }); this.aller('expertises'); },
    rechercher() { this.vues.experts = 'carte'; this.voirExperts({}); },
    versPont(pays) { this.pont.pays = pays; this.aller('pont'); },
    effacerFiltres() {
      if (this.page === 'experts') this.fe = { ...FILTRES_EXPERTS, tri: this.fe.tri };
      else if (this.page === 'communautes') this.fm = { ...FILTRES_MONDE };
      else if (this.page === 'conges') this.voyage = { ...VOYAGE, vit: this.voyage.vit };
      else this.fb = { ...FILTRES_BESOINS };
    },
    // Offres, départs ou experts, avec ou sans le filtre du pays.
    filtrer(page, avecPays) {
      const f = page === 'experts' ? this.fe : page === 'conges' ? this.voyage : this.fb;
      // « Autre domaine » : le mot précisé est cherché dans le domaine, le métier et le texte.
      const duDomaine = (x, textes) => !f.domaine || (f.domaine === 'autre' && f.autre ? contient([domaineDe(x).nom, ...textes], f.autre) : x.domaine === f.domaine);
      const mots = (textes) => !f.mot || contient([...textes, ...(EXPERTISES[f.domaine] ? [trouver(DOMAINES, f.domaine).nom] : [])], f.mot);
      if (page === 'experts') {
        const l = this.experts.filter((e) => duDomaine(e, [e.metier, e.phrase, ...e.specialites]) && (!f.lien || e.lien === f.lien) && (!f.temps || e.temps.includes(f.temps))
          && (!avecPays || ((!f.vit || this.paysDe(e) === f.vit) && (!f.pays || e.pays.includes(f.pays))))
          && mots([e.nom, e.metier, e.ville, e.origine, ...e.specialites, domaineDe(e).nom]));
        if (f.tri === 'experience') return [...l].sort((a, b) => b.annees - a.annees);
        if (f.tri === 'note') return [...l].sort((a, b) => (this.noteDe(b) || 0) - (this.noteDe(a) || 0));
        return l;
      }
      const commun = (b) => duDomaine(b, [b.titre, b.texte]) && (!avecPays || !f.pays || b.pays === f.pays) && mots([b.titre, b.structure, b.ville, b.pays, b.texte, domaineDe(b).nom]);
      if (page === 'conges') {
        const libre = DUREES[f.duree].jours;
        return this.echanges.filter((b) => commun(b) && (b.ouvert === 'tous' || b.ouvert === this.vit) && b.debutLe >= f.mois && trouver(DUREES, b.duree).jours <= libre);
      }
      return this.travaux.filter((b) => commun(b) && (!f.contrat || b.contrat === f.contrat) && (!f.lieu || b.lieu === f.lieu || b.lieu === 'mixte') && (!f.niveau || b.niveau === f.niveau))
        .sort((a, b) => !!b.urgent - !!a.urgent || a.jours - b.jours);
    },
    compter(noms) { return noms.reduce((n, nom) => ({ ...n, [nom]: (n[nom] || 0) + 1 }), {}); },
    bilanPays(nom) { return { offres: this.travaux.filter((b) => b.pays === nom).length, departs: this.echanges.filter((b) => b.pays === nom).length, experts: this.experts.filter((e) => e.pays.includes(nom)).length }; },
    // Les experts posés sur la carte, dans leur ville.
    placer(experts) { return experts.map((e) => { const v = VILLES.find((x) => x.nom === e.ville); return v && { id: e.id, nom: e.nom + ', ' + e.ville, qui: e.nom, metier: e.metier, ville: e.ville, pays: e.pays, photo: e.photo, x: v.x, y: v.y }; }).filter(Boolean); },
    convient(b) { return !this.envie.lieux || this.envie.lieux.includes(b.lieu); },

    // --- Carte ---
    arc(v, p) {
      const d = Math.hypot(p.x - v.x, p.y - v.y), mx = (v.x + p.x) / 2, my = (v.y + p.y) / 2 - d * .3;
      return `M${v.x} ${v.y}Q${mx.toFixed(1)} ${my.toFixed(1)} ${p.x} ${p.y}`;
    },
    distance(nom) { const a = paysAfrique(nom), b = this.paysPont; return Math.hypot(a.x - b.x, a.y - b.y); },
    choisirPays(nom) { this.pont.pays = nom; this.choix = this.choix.pays === nom ? {} : { pays: nom }; },
    choisirLieu(nom) { this.choisirDepart(this.MONDE.find((c) => c.nom === nom)); this.choix = { lieu: nom }; },
    choisirVisage(id) { this.choix = { expert: this.experts.find((e) => e.id === id) }; },
    // Un pays des diasporas devient le point de départ du pont.
    choisirDepart(c) {
      if (this.pont.lien === 'continent') this.pont.lien = c.type === 'afro' ? 'afrodescendant' : 'diaspora';
      this.pont.ville = c.villes[0][0];
    },
    paysDe(expert) { return expert.residence || VILLES.find((v) => v.nom === expert.ville)?.pays || ''; },
    expertsDe(nom) { return this.experts.filter((e) => this.paysDe(e) === nom); },
    voirCommunautes(filtres) { this.fm = { ...FILTRES_MONDE, ...filtres }; this.aller('communautes'); },
    ouvrirCommunaute(nom) { Object.assign(this, { cible: { pays: this.MONDE.find((c) => c.nom === nom) }, fenetre: 'communaute' }); },
    ouvrirPays(nom) { Object.assign(this, { cible: { nom }, fenetre: 'pays' }); },
    ouvrirExpertise(x) { Object.assign(this, { cible: { expertise: x }, fenetre: 'expertise' }); },
    compterDomaine(d) { return { offres: this.travaux.filter((b) => b.domaine === d).length, departs: this.echanges.filter((b) => b.domaine === d).length, experts: this.experts.filter((e) => e.domaine === d).length }; },

    // --- Correspondances : des critères que l'on peut lire, pas un pourcentage ---
    comparer(expert, besoin) {
      return [
        { nom: 'Domaine', ok: domaineDe(expert).nom.toLowerCase() === domaineDe(besoin).nom.toLowerCase() },
        { nom: 'Temps', ok: expert.temps.includes(besoin.temps) },
        { nom: 'Pays', ok: expert.pays.includes(besoin.pays) },
        { nom: 'Langue', ok: besoin.langues.some((l) => expert.langues.includes(l)) },
      ];
    },
    classer(liste, criteres) {
      return liste.map((x) => ({ x, criteres: criteres(x) })).filter((r) => r.criteres[0].ok)
        .map((r) => ({ ...r, total: r.criteres.filter((c) => c.ok).length })).sort((a, b) => b.total - a.total).slice(0, 3);
    },
    besoinsPour(expert) { return this.classer(this.besoins, (b) => this.comparer(expert, b)); },
    noteDe(e) { const n = (e.missions || []).map((m) => m.note).filter((x) => typeof x === 'number'); return n.length ? Math.round(n.reduce((a, b) => a + b, 0) / n.length * 10) / 10 : null; },
    nombre(n) { return n.toLocaleString('fr-FR'); },

    // --- Compte ---
    siConnecte(action) { if (this.connecte) return action(); this.suite = action; this.fenetre = 'connexion'; },
    seConnecter() {
      if (this.mode === 'api') return this.$emit('connexion');
      this.connecteDemo = true;
      const suite = this.suite;
      this.suite = null;
      this.fenetre = '';
      suite?.();
    },
    fermer() { this.fenetre = ''; this.suite = null; this.cible = null; },
    dire(texte) { this.annonceVocale = texte; clearTimeout(this.minuteur); this.minuteur = setTimeout(() => { this.annonceVocale = ''; }, 4000); },
    // Un seul envoi à la fois. « reussi » ne s'exécute que si le serveur a accepté.
    async soumettre(methode, chemin, corps, reussi, cv = null) {
      if (this.envoi) return;
      Object.assign(this, { envoi: true, erreur: '' });
      try { if (cv) corps.cv = await this.services.envoyerCv(cv); reussi(await this.services.envoyer(methode, chemin, corps)); } catch (e) { this.erreur = e.message; this.dire(e.message); } finally { this.envoi = false; }
    },
    basculer(liste, valeur, max = 99) { const i = liste.indexOf(valeur); if (i >= 0) liste.splice(i, 1); else if (liste.length < max) liste.push(valeur); },
    garder(id) { this.siConnecte(() => this.soumettre('PUT', '/gardes/' + id, { actif: !this.memoire.gardes.includes(id) }, () => { this.basculer(this.memoire.gardes, id); this.dire(this.memoire.gardes.includes(id) ? 'Sauvegardé dans votre espace.' : 'Retiré de votre espace.'); })); },
    // --- Réactions. Le nombre de « Je n'aime pas » n'est jamais affiché : il sert à l'équipe. ---
    cheminDe(x) { return (x.missions ? '/experts/' : '/besoins/') + x.id; },
    estAMoi(x) { return x.id === this.memoire.expert?.id || this.memoire.besoins.some((b) => b.id === x.id); },
    reactionDe(x) { return this.memoire.reactions[x.id] || ''; },
    aimesDe(x) { return (x.aimes || 0) + (this.reactionDe(x) === 'aime' ? 1 : 0); },
    reagir(x, sens) {
      this.siConnecte(() => {
        const choix = this.reactionDe(x) === sens ? '' : sens;
        this.soumettre('PUT', this.cheminDe(x) + '/reaction', { reaction: choix }, () => { if (choix) this.memoire.reactions[x.id] = choix; else delete this.memoire.reactions[x.id]; });
      });
    },
    // Les commentaires n'existent que si la personne les autorise.
    commentairesDe(x) { return sansDouble([...this.memoire.commentaires.filter((c) => c.fiche === x.id), ...(x.commentaires || [])]); },
    commenter(x, texte) {
      this.siConnecte(() => {
        const c = { id: 'c' + Date.now(), fiche: x.id, auteur: this.nomCompte, photo: this.compte.photo, texte, le: jourIso(), mien: true };
        this.soumettre('POST', this.cheminDe(x) + '/commentaires', { texte }, (recu) => { this.memoire.commentaires.unshift({ ...c, ...recu }); this.dire('Commentaire publié.'); });
      });
    },
    retirerCommentaire(x, c) { this.soumettre('DELETE', this.cheminDe(x) + '/commentaires/' + c.id, null, () => { this.memoire.commentaires = this.memoire.commentaires.filter((y) => y.id !== c.id); x.commentaires = (x.commentaires || []).filter((y) => y.id !== c.id); this.dire('Commentaire retiré.'); }); },
    async partager(titre) {
      try {
        if (navigator.share) await navigator.share({ title: titre, url: location.href });
        else { await navigator.clipboard.writeText(location.href); this.dire('Lien copié. Envoyez-le à quelqu’un.'); }
      } catch { /* partage annulé */ }
    },

    // --- Offrir mon expertise ---
    commencerProfil(ajout = null) { this.siConnecte(() => { if (this.memoire.expert) Object.assign(this, { profil: { ...profilVide(), ...JSON.parse(JSON.stringify(this.memoire.expert)) }, photoChoisie: this.memoire.expert.photo }); else if (!this.profil.lien) Object.assign(this.profil, { lien: this.pont.lien, ville: this.pont.ville, pays: [this.pont.pays] }); if (ajout) { this.profil.domaine = ajout.domaine; if (!this.profil.specialites.includes(ajout.nom)) this.profil.specialites.push(ajout.nom); } this.etape = 1; this.aller('offrir'); }); },
    // Ajoute le mot écrit (expertise ou réalisation) à la liste.
    ajouterMot(champ, liste) { const t = this[champ].trim().replace(/,$/, ''), l = this.profil[liste]; if (t && !l.includes(t) && l.length < 15) l.push(t); this[champ] = ''; },
    // Le fichier part au serveur avec la fiche ; la démonstration garde seulement son nom.
    choisirCv(e) {
      const f = e.target.files[0];
      if (!f) return;
      if (f.type !== 'application/pdf' || f.size > 10 * 1024 * 1024) { this.erreur = 'Choisissez un CV en PDF de 10 Mo au maximum.'; return; }
      this.fichierCv = f;
      this.profil.cv = f.name;
      this.erreur = '';
    },
    choisirPhoto(e) {
      const f = e.target.files[0];
      if (!f) return;
      if (!/^image\/(jpeg|png|webp)$/.test(f.type) || f.size > 4e6) { this.erreur = 'Choisissez une image JPEG ou PNG de moins de 4 Mo.'; return; }
      const image = new Image();
      image.onload = () => {
        const c = Object.assign(document.createElement('canvas'), { width: 264, height: 264 }), cote = Math.min(image.width, image.height);
        c.getContext('2d').drawImage(image, (image.width - cote) / 2, (image.height - cote) / 2, cote, cote, 0, 0, 264, 264);
        this.photoChoisie = c.toDataURL('image/jpeg', .85);
        this.erreur = '';
        URL.revokeObjectURL(image.src);
      };
      image.onerror = () => { this.erreur = 'Cette image ne s’ouvre pas. Essayez-en une autre.'; };
      image.src = URL.createObjectURL(f);
    },
    manqueProfil(etape) {
      const p = this.profil, adresse = /^https?:\/\/\S+\.\S+/i;
      if (etape === 1) return (!p.lien && 'Choisissez votre lien avec l’Afrique.') || (!p.residence && 'Indiquez votre pays de résidence.') || (!p.ville.trim() && 'Indiquez votre ville.') || (p.lien === 'afrodescendant' && !p.naissance && 'Indiquez votre pays de naissance.') || (!p.langues.length && 'Choisissez au moins une langue.');
      if (etape === 2) return (!p.domaine && 'Choisissez un domaine.') || (p.domaine === 'autre' && !p.domaineAutre.trim() && 'Précisez le domaine.') || (!p.metier.trim() && 'Indiquez votre métier.');
      if (etape === 3) return (!(p.annees >= 0 && p.annees <= 70 && p.annees !== null && p.annees !== '') && 'Indiquez vos années d’expérience.') || (!p.situations.length && 'Choisissez votre situation.') || (p.bio.trim().length < 10 && 'Écrivez quelques mots dans votre biographie.');
      if (etape === 4) return (!p.temps.length && 'Choisissez au moins un temps.') || (!p.pays.length && 'Choisissez au moins un pays.') || (!p.objectifs.length && 'Choisissez au moins un objectif.');
      return (p.phrase.trim().length < 10 && 'Écrivez une phrase de 10 caractères au moins.')
        || (p.linkedin && !/^https:\/\/([a-z]+\.)?linkedin\.com\//i.test(p.linkedin) && 'Le lien LinkedIn doit commencer par https://www.linkedin.com/') || (p.portfolio && !adresse.test(p.portfolio) && 'Le lien du portfolio doit commencer par https://') || (!p.accord && 'Acceptez la charte pour continuer.');
    },
    avancerProfil() {
      this.ajouterMot('motSpecialite', 'specialites');
      this.ajouterMot('motRealisation', 'realisations');
      this.erreur = this.manqueProfil(this.etape) || '';
      if (this.erreur) return;
      if (this.etape < ETAPES_PROFIL.length) { this.etape += 1; return; }
      const cadres = [...new Set(this.profil.objectifs.map((o) => trouver(OBJECTIFS, o).cadre).filter(Boolean))];
      const fiche = { missions: [], ...JSON.parse(JSON.stringify(this.profil)), domaineAutre: this.profil.domaine === 'autre' ? this.profil.domaineAutre.trim() : '', cadres: cadres.length ? cadres : ['volontariat'], id: 'moi', nom: this.nomCompte, photo: this.photoChoisie || this.compte.photo, statut: 'attente' };
      this.soumettre('POST', '/experts', fiche, (recu) => { this.memoire.expert = { ...fiche, ...recu }; this.fichierCv = null; this.fini = 'expert'; this.remonter(); }, this.fichierCv);
    },

    // --- Publier un besoin ---
    commencerBesoin(formule = '') { this.siConnecte(() => { this.etapeBesoin = 1; this.aller('publier' + (formule && '/' + formule)); }); },
    manqueBesoin(etape) {
      const a = this.annonce;
      if (etape === 1) return (!a.domaine && 'Choisissez un domaine.') || (a.domaine === 'autre' && !a.domaineAutre.trim() && 'Précisez le domaine.') || (a.titre.trim().length < 8 && 'Donnez un titre clair.') || (a.texte.trim().length < 20 && 'Décrivez le besoin en une ou deux phrases.');
      if (etape === 2 && a.temps === 'mois') return (!a.duree && 'Choisissez la durée.') || (!(a.debutLe > jourIso()) && 'Choisissez une date de départ à venir.') || (!(a.places >= 1 && a.places <= 50) && 'Indiquez le nombre de places.') || (!a.cadre && 'Choisissez le cadre.');
      if (etape === 2) return (!a.contrat && 'Choisissez le contrat.') || (!a.lieu && 'À distance ou sur place ?') || (!a.niveau && 'Choisissez l’expérience.') || (!a.pris.trim() && 'Indiquez le salaire.') || (!(a.limite > jourIso()) && 'Choisissez une date limite à venir.');
      return (!a.structure.trim() && 'Indiquez votre structure.') || (!a.type && 'Choisissez le type de structure.') || (!a.pays && 'Choisissez le pays.') || (!a.ville.trim() && 'Indiquez la ville.') || (!a.accord && 'Acceptez la charte pour continuer.') || (!a.honnete && 'Certifiez que votre annonce n’est pas une arnaque.');
    },
    avancerBesoin() {
      this.erreur = this.manqueBesoin(this.etapeBesoin) || '';
      if (this.erreur) return;
      if (this.etapeBesoin < 3) { this.etapeBesoin += 1; return; }
      const fiche = { ...JSON.parse(JSON.stringify(this.annonce)), domaineAutre: this.annonce.domaine === 'autre' ? this.annonce.domaineAutre.trim() : '', id: 'b' + Date.now(), jours: 0, statut: 'attente' };
      if (fiche.temps === 'mois') Object.assign(fiche, { lieu: 'place', contrat: '', limite: '' }); else Object.assign(fiche, { duree: '', debutLe: '' });
      this.soumettre('POST', '/besoins', fiche, (recu) => { Object.assign(fiche, recu); this.memoire.besoins.unshift(fiche); this.annonce = { ...besoinVide(), temps: fiche.temps === 'mois' ? 'mois' : '' }; this.fini = fiche.id; this.remonter(); });
    },
    talentsPour(id) { const b = this.memoire.besoins.find((x) => x.id === id); return b ? this.classer(this.contenu.experts, (e) => this.comparer(e, b)) : []; },

    // --- Entrer en contact ---
    ouvrirContact(genre, fiche) { this.siConnecte(() => Object.assign(this, { cible: { genre, fiche }, message: '', situation: this.memoire.expert?.situations?.[0] || '', fenetre: 'contact' })); },
    envoyerContact() {
      const { genre, fiche } = this.cible, conge = genre === 'besoin' && fiche.debutLe;
      if (conge && fiche.ouvert !== 'tous' && fiche.ouvert !== this.vit) { this.erreur = 'Cet échange est réservé à ceux qui vivent ' + (fiche.ouvert === 'interafricain' ? 'en Afrique.' : 'hors d’Afrique.'); return; }
      if (conge && !this.situation) { this.erreur = 'Indiquez votre situation.'; return; }
      if (this.message.trim().length < 10) { this.erreur = 'Écrivez quelques mots pour vous présenter.'; return; }
      const p = { id: 'p' + Date.now(), genre, formule: genre === 'besoin' ? this.formuleDe(fiche).nom : 'Message', [genre]: fiche.id, titre: genre === 'besoin' ? fiche.titre : 'Message à ' + fiche.nom, avec: genre === 'besoin' ? fiche.structure : fiche.metier, message: this.message.trim(), ...(conge ? { situation: this.situation, vit: this.vit } : {}), date: Date.now(), etape: 0 };
      this.soumettre('POST', '/propositions', p, (recu) => { this.memoire.propositions.unshift({ ...p, ...recu }); this.fenetre = 'envoye'; });
    },
    retirerProposition(p) { this.soumettre('DELETE', '/propositions/' + p.id, null, () => { this.memoire.propositions = this.memoire.propositions.filter((x) => x.id !== p.id); this.dire('Proposition retirée.'); }); },
    avancerDemo(p) { if (p.etape < ETAPES.length - 1) p.etape += 1; },
    voirAttestation(p) { this.cible = { proposition: p, fiche: this.contenu.besoins.find((b) => b.id === p.besoin) || { titre: p.titre, structure: p.avec, pays: '', ville: '' } }; this.fenetre = 'attestation'; },
    imprimer() { print(); },
    signaler(genre, fiche) { Object.assign(this, { cible: { genre, fiche }, raison: '', message: '', fenetre: 'signaler' }); },
    envoyerSignalement() {
      if (!this.raison) { this.erreur = 'Choisissez une raison.'; return; }
      this.soumettre('POST', '/signalements', { genre: this.cible.genre, id: this.cible.fiche.id, raison: this.raison, texte: this.message }, () => { this.memoire.signalements += 1; this.fermer(); this.dire('Merci. L’équipe va vérifier.'); });
    },

    // --- Vérification par un administrateur ---
    decider(v, statut) { const dossier = v.type === 'Expert' ? '/experts/' : '/besoins/'; this.soumettre('PUT', dossier + v.fiche.id + '/statut', { statut }, () => { v.fiche.statut = statut; this.dire(statut === 'publie' ? 'Fiche publiée.' : 'Correction demandée.'); }); },
    dateCourte(t) { return new Date(typeof t === 'string' ? t + 'T12:00' : t).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long', year: 'numeric' }); },
    recommencer() { this.services.effacer(); location.hash = '#/'; location.reload(); },
  },
};
</script>

<style src="./style.css"></style>
