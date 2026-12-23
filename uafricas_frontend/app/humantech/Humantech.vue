<template>
<div class="humantech">

  <!-- En-tête de la démonstration : sur la plateforme, c'est celui d'AfricanS qui s'affiche. -->
  <header v-if="entete" class="entete">
    <div class="largeur">
      <a class="logo" :href="lien('')" @click.prevent="aller('')"><img src="./images/logo-africans.png" alt="AfricanS" width="150" height="60"></a>
      <div class="actions">
        <details class="menu-haut" name="menu-haut">
          <summary aria-label="Langue : français"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c3 3 3.500 6 3.500 9s-.5 6-3.500 9c-3-3-3.500-6-3.500-9s.5-6 3.500-9z"></path></svg>FR<svg class="trait chevron" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 9l6 6 6-6"></path></svg></summary>
          <div class="volet langues"><span v-for="(l, i) in LANGUES_SITE" :key="l" :class="{ actuelle: !i }">{{ l }}</span><p class="discret">La langue se change sur la plateforme.</p></div>
        </details>
        <template v-if="connecte">
          <details class="menu-haut" name="menu-haut">
            <summary class="rond-haut" :aria-label="'Notifications : ' + notifications.length"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 17V11a6 6 0 0 1 12 0v6l1.500 2h-15zM10 21.500h4"></path></svg><i v-if="notifications.length" class="point"></i></summary>
            <div class="volet"><p v-for="n in notifications" :key="n">{{ n }}</p><p v-if="!notifications.length" class="discret">Aucune notification.</p></div>
          </details>
          <details class="menu-haut" name="menu-haut">
            <summary><img class="avatar" :src="compte.photo" alt=""><span class="nom-compte">{{ compte.nom }}</span><svg class="trait chevron" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 9l6 6 6-6"></path></svg></summary>
            <div class="volet">
              <p class="discret">{{ estBibliotheque ? 'Bibliothèque vivante' : 'Abonné' }}</p>
              <button v-if="estBibliotheque" type="button" @click="aller('enregistrer')">Enregistrer un récit</button>
              <button v-else type="button" @click="ouvrirInscription">Devenir bibliothèque vivante</button>
              <button type="button" @click="compteDemo = ''">Se déconnecter</button>
            </div>
          </details>
        </template>
        <button v-else type="button" class="bouton plein" @click="ouvrir('connexion')">Se connecter</button>
        <button type="button" class="rond-haut" aria-label="Aide : c’est quoi Humantech ?" @click="ouvrir('aide')"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM9.500 9.500a2.500 2.500 0 1 1 3.500 2.300c-.7.300-1 .8-1 1.700M12 16.500v.1"></path></svg></button>
      </div>
    </div>
  </header>

  <!-- Barre du haut : retour à gauche, Explorer au milieu, Participer à droite. Chaque icône ouvre une page courte. -->
  <nav class="barre" aria-label="Humantech">
    <div class="largeur">
      <div v-if="page !== 'accueil'" class="retour">
        <button type="button" aria-label="Retour à la page précédente" title="Retour" @click="retour"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M19 12H5M11 6l-6 6 6 6"></path></svg></button>
        <a :href="lien('')" @click.prevent="aller('')">Humantech</a>
      </div>
      <div v-for="g in MENU" :key="g.id" class="famille" :class="g.id" role="group" :aria-label="g.nom">
        <a class="nom-famille" :href="lien(g.id)" :aria-current="page === g.id ? 'page' : null" @click.prevent="aller(g.id, {})"><svg class="embleme" aria-hidden="true" viewBox="0 0 32 32"><path :d="g.trait"></path><path class="or" :d="g.plein"></path></svg>{{ g.nom }}</a>
        <a v-for="m in g.liens" :key="m.chemin" :href="lien(m.chemin)" :aria-current="m.chemin === menuActif ? 'page' : null" @click.prevent="aller(m.chemin, page === 'annuaire' && g.id === 'explorer' ? undefined : {})">
          <svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="m.icone"></path></svg>{{ m.nom }}<small v-if="nombreMenu(m.chemin)">{{ nombreMenu(m.chemin) }}</small>
        </a>
      </div>
    </div>
  </nav>

  <div :key="page + (savoir ? savoir.id : '') + (personne ? personne.id : '')" class="page">

    <!-- ===== Accueil : tout tient sur un écran ===== -->
    <section v-if="page === 'accueil'" class="accueil largeur">
      <div class="presentation">
        <h1 tabindex="-1">Humantech</h1>
        <button type="button" class="quoi" @click="ouvrir('aide')">C’est quoi Humantech ?</button>
        <p class="devise">Rencontrez celles et ceux qui portent <em>la mémoire</em> de l’Afrique.</p>
        <form class="recherche" role="search" @submit.prevent="aller('annuaire', { motCle: motAccueil })">
          <label>
            <svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"></circle><path d="M20 20l-4-4"></path></svg>
            <input v-model="motAccueil" type="search" aria-label="Mot-clé : nom, rôle, pays, langue ou sujet" placeholder="Griot, contes, Mali, wolof…">
          </label>
          <button type="submit" class="bouton plein">Chercher</button>
        </form>
        <div class="rangee">
          <a class="bouton grand ocre" :href="lien('annuaire/carte')" @click.prevent="aller('annuaire/carte', {})">Trouver une bibliothèque vivante</a>
          <button type="button" class="bouton grand contour" @click="ouvrirInscription">Devenir bibliothèque vivante</button>
        </div>
      </div>

      <ol class="etapes" aria-label="Comment ça marche">
        <li><a :href="lien('savoir/tous')" @click.prevent="aller('savoir/tous')"><strong>Choisissez un sujet</strong><span class="discret">{{ nombreSujets }} sujets, et le vôtre</span></a></li>
        <li><a :href="lien('annuaire')" @click.prevent="plusFiltres = true; aller('annuaire', {})"><strong>Réservez un échange</strong><span class="discret">30 min à 2 h, gratuit</span></a></li>
        <li><a :href="LIENS.librafrica"><strong>Écoutez et transmettez</strong><span class="discret">Récits gardés dans Librafrica</span></a></li>
      </ol>

      <div class="mosaique">
        <figure class="veillee">
          <figcaption>« En Afrique, quand un vieillard meurt, c’est une bibliothèque qui brûle. »<cite>Amadou Hampâté Bâ</cite></figcaption>
        </figure>
        <a v-for="c in CATEGORIES" :key="c.id" class="tuile" :class="'motif-' + c.id" :style="{ backgroundColor: c.couleur, '--voile': c.couleur }" :href="lien('savoir/' + c.id)" :aria-label="c.nom" @click.prevent="aller('savoir/' + c.id)">
          <svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="c.icone"></path></svg>
          <strong>{{ c.court }}</strong>
          <span>{{ c.id === 'autre' ? 'Proposer un sujet' : accorder(compterSujets(c.id), 'sujet') }}</span>
        </a>
      </div>
    </section>

    <!-- ===== Haut de page : une bibliothèque vivante ===== -->
    <section v-else-if="page === 'personne'" class="tete-page" :class="motifPage" :style="{ backgroundColor: couleur, '--voile': couleur }">
      <div class="largeur">
        <div class="tete-savoir">
          <img v-if="personne && personne.photo" class="medaillon" :src="personne.photo" alt="">
          <span v-else class="medaillon serif" aria-hidden="true">{{ personne ? personne.initiales : '?' }}</span>
          <div v-if="personne">
            <p class="surtitre clair">{{ personne.pays }}</p>
            <h1 tabindex="-1">{{ personne.nom || personne.role }}</h1>
            <p class="accroche">{{ personne.nom ? personne.role : 'Profil d’exemple' }}</p>
            <p><span class="statut" :class="{ non: !personne.verifiee }"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="personne.verifiee ? 'M5 12.5l4.5 4.5L19 7.5' : 'M12 5v9M12 18.500v.1'"></path></svg>{{ personne.verifiee ? 'Compte vérifié' : 'Compte non vérifié' }}</span></p>
          </div>
          <div v-else><h1 tabindex="-1">{{ chargement ? 'Chargement…' : 'Cette fiche n’existe pas' }}</h1></div>
        </div>
      </div>
    </section>

    <div v-if="page !== 'accueil'" class="contenu largeur" :class="{ 'avec-rail': affichage === 'carte' }">
      <h1 v-if="page === 'annuaire'" class="masque" tabindex="-1">{{ TITRES[affichage] }}</h1>

      <!-- ===== Les neuf savoirs, en icônes : filtre dans l'annuaire, liens dans la page d'un savoir ===== -->
      <div v-if="page === 'annuaire'" class="icones" role="group" aria-label="Choisir un savoir">
        <button v-for="c in CATEGORIES" :key="c.id" type="button" :aria-pressed="filtres.categorie === c.id" :style="{ '--teinte': c.couleur }" @click="choisirCategorie(c.id)"><span class="carreau"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="c.icone"></path></svg></span>{{ c.court }}</button>
      </div>
      <nav v-if="savoir" class="icones" aria-label="Les savoirs">
        <a v-for="c in CATEGORIES" :key="c.id" :aria-current="savoir.id === c.id ? 'page' : null" :style="{ '--teinte': c.couleur }" :href="lien('savoir/' + c.id)" @click.prevent="aller('savoir/' + c.id)"><span class="carreau"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="c.icone"></path></svg></span>{{ c.court }}</a>
      </nav>

      <!-- ===== Page d'un savoir ===== -->
      <section v-if="savoir" class="bloc" :style="{ '--teinte': savoir.couleur }">
        <div class="tete-savoir-court" :class="'motif-' + savoir.id" :style="{ backgroundColor: savoir.couleur, '--voile': savoir.couleur }">
          <svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="savoir.icone"></path></svg>
          <div><h1 tabindex="-1">{{ savoir.nom }}</h1><p>{{ savoir.presentation }}</p></div>
          <button type="button" class="bouton ocre" @click="ouvrirInscription">+ Proposer un sujet</button>
        </div>
        <div class="rangee outils-sujets">
          <div class="volets" role="group" aria-label="Afficher">
            <button v-for="v in voletsSavoir" :key="v.id" type="button" :aria-pressed="vueSavoir === v.id" @click="vueSavoir = v.id"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="v.icone"></path></svg>{{ v.nom }} <span class="nombre">{{ v.nombre }}</span></button>
          </div>
          <div v-if="vueSavoir === 'sujets' && nombreCategorie > 9" class="recherche petite">
            <label>
              <svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"></circle><path d="M20 20l-4-4"></path></svg>
              <input v-model="motSujet" type="search" aria-label="Chercher dans les sujets" placeholder="Chercher un sujet">
            </label>
          </div>
          <div v-if="nombrePages > 1" class="pager" role="group" aria-label="Pages">
            <button type="button" aria-label="Page précédente" :disabled="numero === 1" @click="numero--">‹</button><span role="status">{{ numero }} / {{ nombrePages }}</span><button type="button" aria-label="Page suivante" :disabled="numero === nombrePages" @click="numero++">›</button>
          </div>
        </div>

        <template v-if="vueSavoir === 'sujets'">
          <div v-if="groupesCategorie.length > 1 && savoir.id !== 'tous'" class="etiquettes" role="group" aria-label="Famille de sujets">
            <button type="button" class="puce" :aria-pressed="!famille" @click="famille = ''">Tous</button>
            <button v-for="g in groupesCategorie" :key="g.famille" type="button" class="puce" :aria-pressed="famille === g.famille" @click="famille = g.famille">{{ g.famille }}</button>
          </div>
          <ul class="index">
            <li v-for="s in tranche" :key="s.titre">
              <button type="button" :class="{ offert: s.porteurs.length }" :style="{ '--teinte': categorie(s.titre).couleur }" @click="ouvrirSujet(s)">
                <i aria-hidden="true"></i>
                <span class="intitule"><strong>{{ s.court }}</strong><small v-if="s.detail">{{ s.detail }}</small></span>
                <span v-if="s.porteurs.length" class="porteurs" :aria-label="nombreBibliotheques(s.porteurs.length)"><b v-for="p in s.porteurs.slice(0, 3)" :key="p.id">{{ p.initiales }}</b></span>
                <span v-else class="demander">Demander</span>
              </button>
            </li>
          </ul>
          <p v-if="!tranche.length" class="discret">{{ motSujet ? 'Aucun sujet avec ce mot.' : 'Votre sujet n’est nulle part ? Proposez-le.' }}</p>
        </template>
      </section>

      <!-- ===== Page d'une bibliothèque vivante ===== -->
      <div v-if="personne" class="profil">
        <div class="bloc">
          <div v-if="proches.length" class="volets" role="group" aria-label="Afficher">
            <button type="button" :aria-pressed="!voirProches" @click="voirProches = false">Ce que je transmets</button>
            <button type="button" :aria-pressed="voirProches" @click="voirProches = true">À rencontrer aussi <span class="nombre">{{ proches.length }}</span></button>
          </div>
          <div v-if="voirProches" class="proches">
            <a v-for="p in proches" :key="p.id" class="carte" :href="lien('personne/' + p.id)" @click.prevent="aller('personne/' + p.id)">
              <img v-if="p.photo" class="portrait" :src="p.photo" alt=""><span v-else class="portrait" aria-hidden="true">{{ p.initiales }}</span>
              <span><strong>{{ p.nom || p.role }}</strong><span class="discret">{{ p.pays }} · {{ raccourcir(p.sujets[0] || '') }}</span></span>
            </a>
          </div>
          <template v-else>
          <section v-if="personne.texte"><h2 class="petit">Ce que je transmets</h2><p class="lecture">{{ personne.texte }}</p></section>
          <section>
            <h2 class="petit">Mes sujets</h2>
            <ul class="sujets-profil">
              <li v-for="s in personne.sujets" :key="s"><i :style="{ background: categorie(s).couleur }"></i><span>{{ s }}<a :href="lien('savoir/' + categorie(s).id)" @click.prevent="aller('savoir/' + categorie(s).id)">{{ categorie(s).nom }}</a></span></li>
            </ul>
          </section>
          </template>
        </div>
        <aside class="reserver">
          <h2 class="petit">Réserver un échange</h2>
          <dl>
            <template v-if="personne.langues.length"><dt>Langues</dt><dd>{{ personne.langues.join(', ') }}</dd></template>
            <template v-if="personne.formats.length || personne.attenteVerification"><dt>Formats</dt><dd>{{ personne.formats.join(', ') }}<span v-if="personne.attenteVerification" class="discret"><br v-if="personne.formats.length">En personne : après vérification du compte</span></dd></template>
            <template v-if="personne.durees.length"><dt>Durées</dt><dd>{{ personne.durees.join(' · ') }}</dd></template>
            <dt>Prix</dt><dd>Gratuit</dd>
          </dl>
          <button type="button" class="bouton grand plein" :disabled="personne.attenteVerification && !personne.formats.length" @click="ouvrirRencontre(personne)">Demander une rencontre</button>
          <p class="discret">Les récits enregistrés sont gardés dans <a :href="LIENS.librafrica">Librafrica</a>, avec l’accord écrit de la personne.</p>
        </aside>
      </div>

      <!-- ===== Carte, listes, demandes : recherche et filtres ===== -->
      <section v-if="page === 'annuaire'" class="outils-recherche" aria-label="Recherche et filtres">
        <div class="rangee filtres">
          <div v-if="affichage === 'carte'" class="volets" role="group" aria-label="Afficher">
            <button v-for="v in VOLETS_CARTE" :key="v.id" type="button" :aria-pressed="vueCarte === v.id" @click="vueCarte = v.id"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="v.icone"></path></svg>{{ v.nom }}</button>
          </div>
          <div class="recherche petite" role="search">
            <label>
              <svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"></circle><path d="M20 20l-4-4"></path></svg>
              <input v-model="filtres.motCle" type="search" aria-label="Mot-clé : nom, rôle, pays, langue ou sujet" placeholder="Griot, contes, Mali, wolof…">
            </label>
          </div>
          <select v-if="affichage !== 'carte'" v-model="filtres.pays" aria-label="Pays">
            <option value="">Tous les pays</option>
            <optgroup v-for="g in groupesPays" :key="g.nom" :label="g.nom"><option v-for="p in g.pays" :key="p.nom" :value="p.nom">{{ p.nom }}</option></optgroup>
          </select>
          <button type="button" class="bouton neutre" :aria-expanded="plusFiltres" @click="plusFiltres = !plusFiltres">Filtres</button>
          <span v-if="!chargement && !erreurChargement" class="total" role="status">{{ resultat }}</span>
          <button v-for="p in pastilles" :key="p.cle" type="button" class="pastille-filtre" :aria-label="'Retirer le filtre ' + p.texte" @click="retirer(p.cle)">{{ p.texte }} <span aria-hidden="true">×</span></button>
          <button v-if="pastilles.length > 1" type="button" class="lien" @click="toutEffacer">Tout effacer</button>
          <div v-if="nombrePages > 1" class="pager" role="group" aria-label="Pages">
            <button type="button" aria-label="Page précédente" :disabled="numero === 1" @click="numero--">‹</button><span>{{ numero }} / {{ nombrePages }}</span><button type="button" aria-label="Page suivante" :disabled="numero === nombrePages" @click="numero++">›</button>
          </div>
        </div>
        <div v-if="plusFiltres" class="rangee filtres">
          <div class="durees" role="group" aria-label="Durée de l’échange">
            <span class="discret">Durée :</span>
            <button v-for="d in DUREES" :key="d" type="button" class="puce" :aria-pressed="filtres.duree === d" @click="filtres.duree = filtres.duree === d ? '' : d">{{ d }}</button>
          </div>
          <select v-model="filtres.format" aria-label="Format">
            <option value="">Tous les formats</option>
            <option v-for="f in FORMATS" :key="f" :value="f">{{ f }}</option>
          </select>
          <select v-model="filtres.langue" aria-label="Langue">
            <option value="">Toutes les langues</option>
            <option v-for="l in langues" :key="l" :value="l">{{ l }}</option>
          </select>
        </div>
      </section>

      <p v-if="['annuaire', 'transmettre'].includes(page) && maFiche && maFiche.statut === 'en_attente'" class="avis avis-fiche"><img v-if="maFiche.photo" class="portrait" :src="maFiche.photo" alt="">Votre fiche est en cours de vérification. Elle sera visible ici dès qu’un modérateur ou un administrateur l’aura validée.</p>
      <p v-if="chargement && !personnes.length" class="avis">Chargement de l’annuaire…</p>
      <p v-else-if="erreurChargement" class="avis erreur" role="alert"><span>{{ erreurChargement }}</span><button type="button" class="lien" @click="charger">Réessayer</button></p>

      <!-- ===== La carte ===== -->
      <section v-if="affichage === 'carte' && !erreurChargement" class="bloc" aria-label="Carte et pays">
        <div v-if="vueCarte === 'ailleurs'" class="etiquettes" role="group" aria-label="Partie du monde">
          <button v-for="z in paysAilleurs" :key="z.nom" type="button" class="puce" :aria-pressed="zoneActive.nom === z.nom" @click="zone = z.nom">{{ z.nom }}</button>
        </div>

        <div v-if="vueCarte === 'carte'" class="vue-carte" :class="{ geante: grandeCarte }">
          <div class="carte fond-carte">
            <p class="bilan"><strong>{{ paysRepresentes }}</strong> pays représentés</p>
            <button type="button" class="agrandir" :aria-pressed="grandeCarte" @click="grandeCarte = !grandeCarte"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="grandeCarte ? 'M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5' : 'M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5'"></path></svg>{{ grandeCarte ? 'Réduire' : 'Agrandir' }}</button>
            <div class="cadre-carte">
            <svg viewBox="376 345 284 228" role="group" aria-label="Carte de l’Afrique : choisissez un pays">
              <path v-for="t in TRACES_NEUTRES" :key="t" :d="t" class="neutre"><title>Sahara occidental</title></path>
              <g v-for="p in carte" :key="p.code" role="button" tabindex="0" :aria-label="p.nom + ', ' + nombreBibliotheques(p.nombre)" :aria-pressed="!!paysCarte && paysCarte.code === p.code" @click="paysCarte = p" @dblclick="ouvrirListe(p.nom)" @keydown.enter="paysCarte && paysCarte.code === p.code ? ouvrirListe(p.nom) : paysCarte = p" @keydown.space.prevent="paysCarte = p">
                <title>{{ p.nom }} : {{ p.nombre }}</title>
                <circle v-if="p.ile" class="mer" :cx="p.ile.x" :cy="p.ile.y" :r="p.ile.rayon"></circle>
                <path :d="p.trace" :class="[p.classe, { ile: p.ile }]" :transform="p.agrandi"></path>
                <text v-if="p.ile" :x="p.ile.tx" :y="p.ile.ty" :text-anchor="p.ile.ancre">{{ p.nom }}</text>
              </g>
            </svg>
            </div>
            <p class="legende">
              <strong>Bibliothèques inscrites</strong>
              <span><i class="choisi"></i>Sélectionné</span>
              <span v-for="s in SEUILS_CARTE" :key="s.classe"><i :class="s.classe"></i>{{ s.libelle }}</span>
            </p>
          </div>
          <div class="cote-carte">
            <select :value="paysCarte ? paysCarte.nom : ''" aria-label="Trouver un pays ou un territoire" @change="choisirPays($event.target.value)">
              <option value="">Trouver un pays ou un territoire</option>
              <optgroup v-for="g in groupesPays" :key="g.nom" :label="g.nom"><option v-for="p in g.pays" :key="p.nom" :value="p.nom">{{ p.nom }}{{ p.nombre ? ' · ' + p.nombre : '' }}</option></optgroup>
            </select>
            <div v-if="paysCarte" class="pays-choisi" aria-live="polite">
              <h2>{{ paysCarte.nom }}</h2>
              <p>{{ personnesPaysCarte.length ? nombreBibliotheques(personnesPaysCarte.length) : 'Pas encore de bibliothèque vivante.' }}</p>
              <a v-for="p in personnesPaysCarte.slice(0, 3)" :key="p.id" class="apercu" :href="lien('personne/' + p.id)" @click.prevent="aller('personne/' + p.id)"><strong>{{ p.nom || p.role }}</strong> · {{ raccourcir(p.sujets[0] || '') }}</a>
              <div class="rangee">
                <button v-if="personnesPaysCarte.length" type="button" class="bouton ocre" @click="ouvrirListe(paysCarte.nom)">Voir la liste</button>
                <button v-else type="button" class="bouton ocre" @click="ouvrirInscription">Proposer une bibliothèque vivante</button>
                <button type="button" class="bouton contour-clair" @click="ouvrirQuestion(paysCarte.nom)">Poser ma question ici</button>
              </div>
            </div>
            <p v-else class="carte geste"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M9 11V5a2 2 0 0 1 4 0v5l5 1.500c1.500.5 2 1.500 1.700 3L18.500 21H10l-5-6c-1-1.500 1-3 2.500-1.800z"></path></svg><span><strong>Cliquez</strong> sur un pays pour le choisir.<br><strong>Double-cliquez</strong> pour ouvrir sa liste.</span></p>
            <div class="carte diasporas">
              <h2>Afrodescendants et diaspora</h2>
              <div class="etiquettes"><button v-for="d in diasporas" :key="d.nom" type="button" class="puce" :class="{ offert: d.nombre }" @click="ouvrirListe(d.nom)">{{ d.nom }}{{ d.nombre ? ' · ' + d.nombre : '' }}</button></div>
            </div>
          </div>
        </div>

        <!-- Les pays en ordre alphabétique -->
        <ul v-else class="liste-pays">
          <li v-for="p in tranche" :key="p.nom">
            <button type="button" :class="{ offert: p.nombre }" :style="{ '--teinte': teinteLettre(p.nom) }" @click="ouvrirListe(p.nom)">
              <svg v-if="paysAfricain(p.nom)" class="silhouette" aria-hidden="true" :view-box.camel="paysAfricain(p.nom).cadre"><path :d="paysAfricain(p.nom).trace"></path></svg>
              <i v-else class="silhouette" aria-hidden="true">{{ p.nom.charAt(0) }}</i>
              <span>{{ p.nom }}</span>
              <b v-if="p.nombre" :aria-label="nombreBibliotheques(p.nombre)">{{ p.nombre }}</b>
            </button>
          </li>
        </ul>
      </section>

      <!-- ===== Les fiches ===== -->
      <section v-if="montreFiches && !erreurChargement && !(chargement && !personnes.length)" class="bloc fiches" aria-labelledby="t-fiches">
        <h2 id="t-fiches" class="masque">Bibliothèques vivantes</h2>
        <div v-if="tranche.length" class="grille">
          <article v-for="p in tranche" :key="p.id" class="carte fiche" :class="{ 'non-verifiee': !p.verifiee }">
            <div class="tissu" :class="'motif-' + categorie(p.sujets[0]).id" :style="{ backgroundColor: categorie(p.sujets[0]).couleur }"></div>
            <span class="statut" :class="{ non: !p.verifiee }"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="p.verifiee ? 'M5 12.5l4.5 4.5L19 7.5' : 'M12 5v9M12 18.500v.1'"></path></svg>{{ p.verifiee ? 'Compte vérifié' : 'Compte non vérifié' }}</span>
            <div class="identite">
              <img v-if="p.photo" class="portrait" :src="p.photo" alt="">
              <span v-else class="portrait" aria-hidden="true">{{ p.initiales }}</span>
              <div>
                <h3><a :href="lien('personne/' + p.id)" @click.prevent="aller('personne/' + p.id)">{{ p.nom || p.role }}</a></h3>
                <p class="discret">{{ [p.nom && p.role, p.pays].filter(Boolean).join(' · ') }}</p>
              </div>
            </div>
            <ul v-if="p.sujets.length" class="themes" aria-label="Thèmes">
              <li v-for="s in p.sujets.slice(0, p.sujets.length > 3 ? 2 : 3)" :key="s" :title="s" :style="{ '--teinte': categorie(s).couleur }">{{ raccourcir(s) }}</li>
              <li v-if="p.sujets.length > 3" class="reste">et {{ accorder(p.sujets.length - 2, 'autre') }}</li>
            </ul>
            <div class="bas-fiche">
              <span class="formats"><svg v-for="r in RENCONTRES.filter((x) => p.formats.includes(x.format))" :key="r.format" class="trait" role="img" :aria-label="r.titre" viewBox="0 0 24 24"><path :d="r.icone"></path></svg></span>
              <button type="button" class="bouton contour" :disabled="p.attenteVerification && !p.formats.length" :aria-label="'Rencontrer : ' + (p.nom || p.role)" @click="ouvrirRencontre(p)">Rencontrer</button>
            </div>
          </article>
        </div>
        <div class="relance">
          <h3 class="serif">{{ tranche.length ? 'Vous ne trouvez pas ?' : 'Personne pour l’instant.' }}</h3>
          <div class="rangee">
            <button type="button" class="bouton plein" @click="ouvrirQuestion(filtres.pays)">Poser ma question</button>
            <button type="button" class="bouton contour" @click="ouvrirInscription">Proposer une bibliothèque vivante</button>
          </div>
        </div>
      </section>

      <!-- ===== Les demandes ===== -->
      <section v-if="montreDemandes && !erreurChargement" class="bloc" aria-label="Demandes">
        <div class="grille demandes">
          <button type="button" class="carte appel" @click="ouvrirQuestion('')">
            <span class="plus" aria-hidden="true">+</span>
            <span class="serif">Vous cherchez quelqu’un qui sait ?</span>
            <strong>Poser ma demande →</strong>
          </button>
          <article v-for="d in tranche" :key="d.id" class="carte demande">
            <div class="etiquettes"><span class="etiquette">{{ raccourcir(d.sujet) }}</span><span class="etiquette">{{ d.duree }}</span></div>
            <h3 class="serif">{{ d.question }}</h3>
            <p class="discret">{{ [d.pays, accorder(d.reponses, 'réponse')].filter(Boolean).join(' · ') }}</p>
            <div class="bas-fiche">
              <button type="button" class="bouton contour" @click="ouvrirReponse(d)">Je réponds</button>
              <button type="button" class="lien signaler" :aria-label="'Signaler la demande : ' + d.question" @click="ouvrirSignalement(d)">Signaler</button>
            </div>
          </article>
        </div>
        <p v-if="!tranche.length" class="discret">Aucune demande pour ce choix.</p>
      </section>

      <!-- ===== Explorer, Participer : les trois pages de chaque famille ===== -->
      <section v-if="famillePage" class="bloc">
        <div class="titre-page famille-titre" :class="famillePage.id"><svg class="embleme" aria-hidden="true" viewBox="0 0 32 32"><path :d="famillePage.trait"></path><path class="or" :d="famillePage.plein"></path></svg><h1 tabindex="-1">{{ famillePage.nom }}</h1><p class="devise">{{ famillePage.texte }}</p></div>
        <div class="portes" :class="famillePage.id">
          <a v-for="m in famillePage.liens" :key="m.chemin" :href="lien(m.chemin)" @click.prevent="aller(m.chemin, {})">
            <span class="vignette" :class="'vignette-' + m.image" aria-hidden="true">
              <svg v-if="m.image === 'carte'" viewBox="424 347 202 224"><path v-for="p in carte" :key="p.code" :d="p.trace" :class="{ plein: p.nombre }"></path></svg>
              <svg v-else-if="m.grand" class="trait" viewBox="0 0 24 24"><path :d="m.icone"></path></svg>
            </span>
            <strong><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="m.icone"></path></svg>{{ m.nom }}</strong>
            <span>{{ m.texte }}</span>
            <b aria-hidden="true">→</b>
          </a>
        </div>
      </section>

      <!-- ===== Rencontrer : les quatre façons ===== -->
      <section v-if="page === 'rencontrer'" class="bloc">
        <div class="titre-page"><h1 tabindex="-1">Quatre façons de rencontrer</h1><p class="gratuit">Toujours gratuit</p></div>
        <div class="rencontres">
          <article v-for="r in RENCONTRES" :key="r.format" class="rencontre" :class="'rencontre-' + r.id">
            <div class="illustration" aria-hidden="true"></div>
            <div class="rencontre-texte">
              <h2><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="r.icone"></path></svg>{{ r.titre }}</h2>
              <p>{{ r.texte }}</p>
              <div class="rangee">
                <button v-if="r.id === 'recit'" type="button" class="bouton grand ocre" @click="aller('enregistrer')">Enregistrer mon récit</button>
                <a class="qui" :href="lien('annuaire')" @click.prevent="aller('annuaire', { format: r.format })">{{ nombreBibliotheques(compterFormat(r.format)) }} <span aria-hidden="true">→</span></a>
              </div>
            </div>
          </article>
        </div>
      </section>

      <!-- ===== Transmettre ===== -->
      <section v-if="page === 'transmettre'" class="transmettre">
        <div>
          <h1 tabindex="-1">Votre savoir compte</h1>
          <p>Deux façons de le garder vivant.</p>
        </div>
        <div class="gestes">
          <button type="button" @click="ouvrirInscription"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 21a8 8 0 0 1 16 0"></path></svg><strong>Devenir bibliothèque vivante</strong><span>Inscrivez-vous, ou inscrivez un aîné de votre famille.</span><b>S’inscrire →</b></button>
          <a :href="lien('enregistrer')" @click.prevent="aller('enregistrer')"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="RENCONTRES[0].icone"></path></svg><strong>Enregistrer un récit</strong><span>Votre voix ou une vidéo, directement ici.</span><b>Ouvrir le studio →</b></a>
        </div>
      </section>

      <!-- ===== Enregistrer un récit ===== -->
      <section v-if="page === 'enregistrer'" class="bloc">
        <div class="titre-page"><h1 tabindex="-1">Enregistrer un récit</h1></div>

        <div v-if="!estBibliotheque" class="studio">
          <div class="plateau"><div class="voix" aria-hidden="true"></div></div>
          <div class="carte formulaire">
            <h2>Le studio est réservé aux bibliothèques vivantes</h2>
            <p>Une fois votre fiche validée, vous enregistrez ici votre voix ou une vidéo, sans rien installer.</p>
            <div class="rangee">
              <button type="button" class="bouton plein" @click="ouvrirInscription">Devenir bibliothèque vivante</button>
              <button v-if="demo" type="button" class="bouton contour" @click="connecterDemo('bibliotheque')">Essayer dans la démonstration</button>
            </div>
          </div>
        </div>

        <form v-else class="studio" @submit.prevent="envoyerRecit">
          <div class="plateau">
            <template v-if="!studio.etat">
              <div class="voix" aria-hidden="true"></div>
              <div class="choix" role="radiogroup" aria-label="Type d’enregistrement">
                <label v-for="t in ['audio', 'video']" :key="t"><input v-model="studio.type" type="radio" name="type-recit" :value="t"><span>{{ t === 'audio' ? 'Voix seule' : 'Vidéo' }}</span></label>
              </div>
              <button type="button" class="bouton grand ocre" :disabled="studio.attente" @click="commencer"><i class="rec" aria-hidden="true"></i>{{ studio.attente ? 'Autorisez le micro…' : 'Commencer' }}</button>
              <label class="lien fichier">ou choisir un fichier déjà enregistré<input type="file" class="masque" accept="audio/*,video/*" @change="choisirRecit"></label>
            </template>
            <template v-else-if="studio.etat !== 'pret'">
              <video v-if="studio.type === 'video'" ref="apercu" class="ecran" autoplay playsinline></video>
              <div v-else class="onde" aria-hidden="true"><i v-for="(n, i) in studio.niveaux" :key="i" :style="{ height: n + '%' }"></i></div>
              <p class="minuteur" role="timer"><i v-if="studio.etat === 'direct'" class="rec" aria-hidden="true"></i>{{ studio.etat === 'pause' ? 'En pause · ' : '' }}{{ minutes(studio.secondes) }} <small>/ {{ minutes(DUREE_MAX[studio.type]) }}</small></p>
              <div class="rangee">
                <button type="button" class="bouton grand contour-clair" @click="pauseOuReprise">{{ studio.etat === 'pause' ? 'Reprendre' : 'Pause' }}</button>
                <button type="button" class="bouton grand ocre" @click="terminer">Terminer</button>
              </div>
            </template>
            <template v-else>
              <video v-if="studio.type === 'video'" class="ecran" :src="studio.adresse" controls playsinline @loadedmetadata="corrigerDuree"></video>
              <template v-else><div class="voix" aria-hidden="true"></div><audio :src="studio.adresse" controls @loadedmetadata="corrigerDuree"></audio></template>
              <p class="minuteur">{{ minutes(studio.secondes) }}</p>
              <div class="rangee">
                <button type="button" class="bouton contour-clair" @click="recommencer">Recommencer</button>
                <a class="bouton contour-clair" :href="studio.adresse" :download="studio.nomFichier">Garder une copie</a>
              </div>
            </template>
          </div>

          <div class="carte formulaire">
            <label>Titre du récit <input v-model.trim="recit.titre" required maxlength="120" placeholder="Ex. : La fondation de mon village"></label>
            <div class="deux">
              <label>Sujet <input v-model.trim="recit.sujet" list="liste-tous-sujets" required maxlength="120" placeholder="Ex. : Contes et proverbes"></label>
              <label>Langue parlée <input v-model.trim="recit.langue" required maxlength="60" placeholder="Ex. : bambara"></label>
            </div>
            <datalist id="liste-tous-sujets"><option v-for="s in sujetsTous" :key="s" :value="s"></option></datalist>
            <label class="case"><input v-model="recit.accord" type="checkbox" required>Toutes les personnes que l’on entend ou que l’on voit acceptent que ce récit soit gardé dans Librafrica.</label>
            <p v-if="erreur" class="avis erreur" role="alert">{{ erreur }}</p>
            <div class="rangee">
              <button type="submit" class="bouton plein" :disabled="envoi || studio.etat !== 'pret'">{{ envoi ? 'Envoi en cours…' : 'Envoyer le récit' }}</button>
              <span class="discret">Publié après validation par un modérateur.</span>
            </div>
            <div v-if="recits.length" class="mes-recits">
              <h2>Mes récits</h2>
              <p v-for="r in recits" :key="r.id"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="RENCONTRES[r.type === 'video' ? 1 : 0].icone"></path></svg><strong>{{ r.titre }}</strong><span class="discret">{{ minutes(r.duree) }} · {{ r.statut === 'valide' ? 'dans Librafrica' : r.statut === 'refuse' ? 'non retenu' : 'en attente' }}</span></p>
            </div>
          </div>
        </form>
      </section>

      <!-- ===== Outils ===== -->
      <section v-if="page === 'outils'" class="bande-outils">
        <h1 tabindex="-1">Outils à suivre</h1>
        <div class="outils">
          <a v-for="o in OUTILS" :key="o.nom" class="outil" :href="o.lien">
            <span class="medaillon"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="o.icone"></path></svg></span>
            <span><strong>{{ o.nom }}</strong><span class="discret">{{ o.texte }}</span></span>
            <span class="fleche" aria-hidden="true">→</span>
          </a>
        </div>
      </section>
    </div>
    <p v-if="demo" class="discret pied">Profils et demandes donnés à titre d’exemple. <button type="button" class="lien" @click="effacerDemo">Remettre la démonstration à zéro</button></p>
  </div>

  <p class="message" role="status"><span v-if="message" class="avis succes"><span>{{ message }}</span><button type="button" class="lien" @click="message = ''">Fermer</button></span></p>

  <!-- Fenêtres -->
  <dialog ref="boite" :class="{ large: fenetre === 'aide' }" aria-labelledby="t-fenetre" @close="fermer">

    <div v-if="fenetre === 'aide'" class="decouverte">
      <!-- Texte de la page actuelle (bibliotheque.decouverte.humantech), raccourci -->
      <div class="affiche">
        <button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button>
        <h2 id="t-fenetre">C’est quoi Humantech ?</h2>
        <p>Ici, on ne prête pas des livres.<br><strong>On écoute des personnes.</strong></p>
      </div>
      <p class="relie"><span>Aînés, griots, experts, témoins de l’histoire</span><b aria-hidden="true">⇄</b><span class="masque">rencontrent</span><span>Vous, qui voulez apprendre</span></p>
      <div class="actions-aide">
        <button type="button" class="vers-profils" @click="aller('annuaire', {}); fermer()"><i aria-hidden="true"></i><strong>Consulter les profils</strong><span>Biographies, spécialités, domaines.</span></button>
        <button type="button" class="vers-recherche" @click="aller('annuaire/carte', {}); fermer()"><i aria-hidden="true"></i><strong>Rechercher une personne</strong><span>Par pays, par sujet, par langue.</span></button>
        <button type="button" class="vers-inscription" @click="ouvrirInscription"><i aria-hidden="true"></i><strong>Devenir bibliothèque vivante</strong><span>Créez votre profil et transmettez.</span></button>
      </div>
      <div class="objectif">
        <h3>Notre objectif</h3>
        <ul><li>Préserver le patrimoine vivant de l’Afrique</li><li>Transmettre les savoirs de vive voix</li><li>Donner toute leur place à ceux qui portent ces mémoires</li></ul>
      </div>
    </div>

    <form v-else-if="fenetre === 'question'" class="formulaire" @submit.prevent="publierQuestion">
      <div class="tete"><h2 id="t-fenetre">Poser ma question</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <label>Thématique
        <select v-model="question.categorie" required>
          <option value="" disabled>Choisir une thématique</option>
          <option v-for="c in CATEGORIES" :key="c.id" :value="c.id">{{ c.nom }}</option>
        </select>
      </label>
      <label>Le sujet précis
        <input v-model.trim="question.sujet" list="liste-sujets" required maxlength="120" placeholder="Ex. : la dot chez les Bamiléké">
      </label>
      <datalist id="liste-sujets"><option v-for="s in sujetsQuestion" :key="s.titre" :value="s.titre"></option></datalist>
      <label>Ma question
        <textarea v-model.trim="question.question" required maxlength="500" rows="3" placeholder="Ce que je veux comprendre ou apprendre"></textarea>
      </label>
      <fieldset>
        <legend>Durée de l’échange</legend>
        <div class="choix"><label v-for="d in DUREES" :key="d"><input v-model="question.duree" type="radio" name="duree-question" :value="d"><span>{{ d }}</span></label></div>
      </fieldset>
      <div class="deux">
        <label>Format <select v-model="question.format"><option>En visio</option><option>En personne</option><option>Les deux</option></select></label>
        <label>Langue <input v-model.trim="question.langue" required placeholder="Ex. : français"></label>
      </div>
      <label>Pays ou région <input v-model.trim="question.pays" list="liste-pays"></label>
      <p class="discret">Votre demande est visible dans « Demandes ». Vous êtes prévenu dès qu’une bibliothèque vivante accepte.</p>
      <p v-if="erreur" class="avis erreur" role="alert">{{ erreur }}</p>
      <button type="submit" class="bouton plein" :disabled="envoi">Publier ma demande</button>
    </form>

    <form v-else-if="fenetre === 'inscription'" class="formulaire" @submit.prevent="envoyerInscription">
      <div class="tete"><h2 id="t-fenetre">Devenir bibliothèque vivante</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <label>J’inscris
        <select v-model="fiche.pour"><option value="moi">Moi-même</option><option value="proche">Un aîné ou un proche, avec son accord</option></select>
      </label>
      <div class="photo-fiche">
        <img v-if="photoFiche" class="portrait" :src="photoFiche" alt="Aperçu de la photo">
        <span v-else class="portrait"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 21a8 8 0 0 1 16 0"></path></svg></span>
        <div>
          <strong v-if="fiche.pour === 'moi'">{{ compte.nom }}</strong>
          <p class="discret">{{ fiche.photo ? 'Photo ajoutée' : photoFiche ? 'Photo de votre compte' : 'Aucune photo pour l’instant' }}</p>
          <div class="rangee">
            <label class="bouton contour">{{ photoFiche ? 'Changer la photo' : 'Ajouter une photo' }}<input type="file" class="masque" accept="image/jpeg,image/png,image/webp" @change="lirePhoto"></label>
            <button v-if="fiche.photo" type="button" class="lien" @click="fiche.photo = ''">{{ fiche.pour === 'moi' && compte.photo ? 'Reprendre celle du compte' : 'Retirer' }}</button>
          </div>
        </div>
      </div>
      <label v-if="fiche.pour === 'proche'">Nom de la personne <input v-model.trim="fiche.nomPersonne" required></label>
      <label>Profil
        <select v-model="fiche.profil" required>
          <option value="" disabled>Choisir un profil</option>
          <optgroup v-for="g in GROUPES_PROFILS" :key="g.groupe" :label="g.groupe"><option v-for="p in g.profils" :key="p.nom" :value="p.nom">{{ p.nom }}</option></optgroup>
          <option value="Autre">Autre</option>
        </select>
      </label>
      <fieldset>
        <legend>{{ fiche.pour === 'moi' ? 'Je suis' : 'Cette personne est' }}</legend>
        <div class="choix zones">
          <label v-for="s in SITUATIONS" :key="s.id"><input v-model="fiche.zone" type="radio" name="zone" :value="s.id" required @change="fiche.pays = ''"><span>{{ s.nom }}<small>{{ s.aide }}</small></span></label>
        </div>
      </fieldset>
      <label v-if="situation">{{ situation.question }}
        <select v-model="fiche.pays" required>
          <option value="" disabled>Choisir dans la liste</option>
          <optgroup v-for="g in paysResidence" :key="g.nom" :label="g.nom"><option v-for="p in g.pays" :key="p.nom" :value="p.nom">{{ p.nom }}</option></optgroup>
        </select>
      </label>
      <label>Rôle affiché sur la fiche <input v-model.trim="fiche.role" required maxlength="60" placeholder="Ex. : griot, tisserande, historien"></label>
      <div class="champ">
        <label for="saisie-sujet">Sujets que je peux transmettre</label>
        <div v-if="fiche.sujets.length" class="etiquettes">
          <button v-for="(s, i) in fiche.sujets" :key="s" type="button" class="etiquette" :aria-label="'Retirer ' + s" @click="fiche.sujets.splice(i, 1)">{{ s }}{{ estNouveau(s) ? ' (nouveau)' : '' }} ×</button>
        </div>
        <div class="rangee serree">
          <input id="saisie-sujet" v-model="saisieSujet" autocomplete="off" maxlength="120" placeholder="Ex. : Contes et proverbes" @keydown.enter.prevent="ajouterSujet()">
          <button type="button" class="bouton contour" :disabled="!saisieSujet.trim()" @click="ajouterSujet()">Ajouter</button>
        </div>
        <div v-if="suggestions.length" class="etiquettes"><button v-for="s in suggestions" :key="s" type="button" class="puce" @click="ajouterSujet(s)">+ {{ s }}</button></div>
        <span class="discret">Choisissez dans la liste ou proposez un nouveau sujet : il sera rangé dans « Autre ».</span>
      </div>
      <label>Langues parlées <input v-model.trim="fiche.langues" required placeholder="Ex. : wolof, français"></label>
      <fieldset>
        <legend>Durées que j’accepte</legend>
        <div class="cases"><label v-for="d in DUREES" :key="d"><input v-model="fiche.durees" type="checkbox" :value="d">{{ d }}</label></div>
      </fieldset>
      <fieldset>
        <legend>Formats possibles</legend>
        <div class="cases"><label v-for="f in FORMATS" :key="f"><input v-model="fiche.formats" type="checkbox" :value="f">{{ f }}</label></div>
        <p class="discret">Les rencontres en personne s’ouvrent une fois le compte vérifié, lors d’un appel vidéo avec un modérateur ou un administrateur.</p>
      </fieldset>
      <label>Ce que je veux transmettre, en quelques lignes
        <textarea v-model.trim="fiche.texte" required minlength="20" rows="3"></textarea>
      </label>
      <label class="case"><input v-model="fiche.consentement" type="checkbox" required>La personne inscrite est d’accord pour être contactée{{ photoFiche ? ' et pour que sa photo soit affichée' : '' }}.</label>
      <p class="discret">Les rencontres sont gratuites : vous transmettez bénévolement. La fiche est publiée après validation par un modérateur ou un administrateur.</p>
      <p v-if="erreur" class="avis erreur" role="alert">{{ erreur }}</p>
      <button type="submit" class="bouton plein" :disabled="envoi">Envoyer</button>
    </form>

    <form v-else-if="fenetre === 'rencontre'" class="formulaire" @submit.prevent="envoyerRencontre">
      <div class="tete"><h2 id="t-fenetre">Demander une rencontre</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <p class="discret">{{ [cible.nom, cible.role, cible.pays].filter(Boolean).join(' · ') }}</p>
      <label>Sujet <select v-model="rencontre.sujet"><option v-for="s in cible.sujets" :key="s" :value="s">{{ s }}</option></select></label>
      <fieldset>
        <legend>Durée de l’échange</legend>
        <div class="choix"><label v-for="d in rencontre.durees" :key="d"><input v-model="rencontre.duree" type="radio" name="duree-rencontre" :value="d"><span>{{ d }}</span></label></div>
      </fieldset>
      <label>Format <select v-model="rencontre.format" @change="rencontre.accord = false"><option v-for="f in rencontre.formats" :key="f" :value="f">{{ f }}</option></select></label>
      <div class="deux">
        <label>Jour <input v-model="rencontre.date" type="date" :min="aujourdhui" required></label>
        <label>Heure, chez vous <input v-model="rencontre.heure" type="time" required></label>
      </div>
      <label>Un mot pour vous présenter <textarea v-model.trim="rencontre.mot" rows="2" maxlength="500"></textarea></label>
      <label v-if="rencontre.format === 'En personne'" class="case"><input v-model="rencontre.accord" type="checkbox" required>J’accepte que la rencontre ait lieu dans un endroit public ou en présence d’un accompagnant.</label>
      <label v-if="rencontre.format === 'Récit enregistré'" class="case"><input v-model="rencontre.accord" type="checkbox" required>J’ai compris que rien n’est publié dans Librafrica sans l’accord écrit de la bibliothèque vivante.</label>
      <p v-if="erreur" class="avis erreur" role="alert">{{ erreur }}</p>
      <p class="discret">Cette rencontre est gratuite.</p>
      <button type="submit" class="bouton plein" :disabled="envoi">Envoyer la demande</button>
    </form>

    <form v-else-if="fenetre === 'reponse'" class="formulaire" @submit.prevent="envoyerReponse">
      <div class="tete"><h2 id="t-fenetre">Répondre à cette demande</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <p class="serif">{{ cible.question }}</p>
      <p class="discret">{{ [cible.auteur, cible.pays, cible.langues.join(', '), ilYA(cible.date)].filter(Boolean).join(' · ') }}</p>
      <label>Ce que je peux partager <textarea v-model.trim="texteReponse" required rows="4" maxlength="1000"></textarea></label>
      <p v-if="erreur" class="avis erreur" role="alert">{{ erreur }}</p>
      <button type="submit" class="bouton plein" :disabled="envoi">Envoyer ma réponse</button>
    </form>

    <div v-else-if="fenetre === 'reserve'" class="formulaire">
      <div class="tete"><h2 id="t-fenetre">Réservé aux bibliothèques vivantes</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <p>Pour répondre, il faut être inscrit comme bibliothèque vivante et que la fiche soit validée par un modérateur ou un administrateur.</p>
      <button type="button" class="bouton plein" @click="ouvrirInscription">Devenir bibliothèque vivante</button>
    </div>

    <form v-else-if="fenetre === 'signalement'" class="formulaire" @submit.prevent="envoyerSignalement">
      <div class="tete"><h2 id="t-fenetre">Signaler cette demande</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <p class="serif">{{ cible.question }}</p>
      <label>Motif
        <select v-model="motif" required><option value="" disabled>Choisir un motif</option><option v-for="m in motifs" :key="m" :value="m">{{ m }}</option></select>
      </label>
      <p v-if="erreur" class="avis erreur" role="alert">{{ erreur }}</p>
      <button type="submit" class="bouton plein" :disabled="envoi">Envoyer le signalement</button>
    </form>

    <div v-else-if="fenetre === 'connexion'" class="formulaire">
      <div class="tete"><h2 id="t-fenetre">{{ demo && !suite ? 'Se connecter' : 'Connexion requise' }}</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <template v-if="demo">
        <p>Dans cette démonstration, choisissez un rôle pour continuer. Aucun compte réel n’est utilisé.</p>
        <div class="rangee">
          <button type="button" class="bouton plein" @click="connecterDemo('abonne')">Continuer comme abonné</button>
          <button type="button" class="bouton contour" @click="connecterDemo('bibliotheque')">Continuer comme bibliothèque vivante</button>
        </div>
      </template>
      <template v-else>
        <p>Connectez-vous à AfricanS pour continuer.</p>
        <a class="bouton plein" :href="LIENS.connexion" @click.prevent="fermer(); $emit('connexion')">Se connecter</a>
      </template>
    </div>

    <datalist id="liste-pays"><option v-for="p in paysConnus" :key="p" :value="p"></option></datalist>
  </dialog>
</div>
</template>

<script>
import { SITE, LIENS, CATEGORIES, OUTILS, RENCONTRES, DUREE_MAX, TAILLE_MAX_MO, LANGUES_SITE, DUREES, FORMATS, ILES, PAYS_DIASPORA, TERRITOIRES_AFRIQUE, ZONES_HORS_AFRIQUE, PAYS_HORS_AFRIQUE, SITUATIONS, SEUILS_CARTE } from './reference.js';
import { GROUPES_SUJETS, GROUPES_PROFILS } from './sujets.js';
import { PAYS_AFRIQUE, TRACES_NEUTRES } from './carte.js';
import { creerServices } from './services.js';

// Comportement de la page Humantech (Vue 3, sans étape de compilation).
// Le texte et la structure sont dans index.html, les couleurs dans style.css.

// Pour comparer sans tenir compte des accents, des majuscules ni des apostrophes.
const simplifier = (texte) =>
  (texte || '').normalize('NFD').replace(/[̀-ͯ]/g, '').replace(/[’'\s]+/g, ' ').toLowerCase().trim();

// « Les épopées (Soundjata, Chaka…) » devient « Épopées » sur les étiquettes.
const raccourcir = (sujet) => {
  const court = sujet.replace(/\s*\([^)]*\)/g, '').replace(/^(Les |Le |La |L’)/, '');
  return court.charAt(0).toUpperCase() + court.slice(1);
};

const SUJETS = GROUPES_SUJETS.flatMap((g) => g.sujets.map((titre) => ({ titre, categorie: g.categorie })));
// Retrouve la catégorie, que la base donne le titre complet ou la forme courte.
const CATEGORIE_DU_SUJET = new Map(SUJETS.map((s) => [simplifier(raccourcir(s.titre)), s.categorie]));
// Un sujet absent de la liste va dans « Autre ».
const categorieDe = (sujet) => CATEGORIE_DU_SUJET.get(simplifier(raccourcir(sujet || ''))) || 'autre';
const categorie = (sujet) => CATEGORIES.find((c) => c.id === categorieDe(sujet));
const nomCategorie = (id) => CATEGORIES.find((c) => c.id === id)?.nom || 'Autre';

const memeTexte = (a, b) => simplifier(a) === simplifier(b);
const contient = (liste, valeur) => liste.some((x) => memeTexte(x, valeur));
const separer = (texte) => texte.split(',').map((x) => x.trim()).filter(Boolean);
const trier = (liste) => [...liste].sort((a, b) => a.localeCompare(b, 'fr'));
// « Mayotte (Comores) » dépend de « Comores » : il est rangé et compté avec ce pays.
const paysParent = (nom) => (nom || '').match(/\((.+)\)$/)?.[1] || nom;
const dansPays = (nom, pays) => memeTexte(nom, pays) || memeTexte(paysParent(nom), pays);
const trierPays = (liste) => [...liste].sort((a, b) => paysParent(a).localeCompare(paysParent(b), 'fr') || (a !== paysParent(a)) - (b !== paysParent(b)) || a.localeCompare(b, 'fr'));
const accorder = (n, mot) => `${n} ${mot}${n > 1 ? 's' : ''}`;
// Une rencontre en personne n'est possible qu'avec un profil vérifié.
const appliquerVerification = (personne) => {
  if (personne.verifiee) return { ...personne, attenteVerification: false };
  return {
    ...personne,
    formats: personne.formats.filter((f) => f !== 'En personne'),
    attenteVerification: personne.formats.includes('En personne'),
  };
};
const copier = (objet) => JSON.parse(JSON.stringify(objet));

const FILTRES_VIDES = { categorie: '', sujet: '', motCle: '', duree: '', format: '', pays: '', langue: '' };
const QUESTION_VIDE = { categorie: '', sujet: '', question: '', duree: '1 h', format: 'En visio', langue: '', pays: '' };
const FICHE_VIDE = {
  pour: 'moi', nomPersonne: '', photo: '', profil: '', role: '', zone: '', pays: '', sujets: [], langues: '',
  durees: ['30 min', '1 h'], formats: ['En personne', 'En visio'], texte: '', consentement: false,
};

// Les pages et leur adresse :
//   (vide)               accueil : les neuf savoirs
//   savoir/histoire      un des 8 savoirs, savoir/autre ou savoir/tous
//   annuaire/carte       la carte et les pays
//   annuaire             les fiches
//   annuaire/demandes    les questions des abonnés
//   personne/ID          une bibliothèque vivante
//   rencontrer, transmettre, enregistrer, outils
//   explorer, participer les trois pages de chaque famille
const PAGES = ['annuaire', 'personne', 'rencontrer', 'transmettre', 'enregistrer', 'outils', 'explorer', 'participer'];
const ICONE_CARTE = 'M12 21s7-6.2 7-11.5a7 7 0 0 0-14 0C5 14.800 12 21 12 21zM12 12a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5z';
const ICONE_LISTE = 'M9 6h11M9 12h11M9 18h11M4.500 6h.1M4.500 12h.1M4.500 18h.1';
const ICONE_DEMANDE = 'M4 5h16v11H9l-5 4V5zM8 9h8M8 12h5';
const ICONE_PERSONNES = 'M8 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM16 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM2 20a6 6 0 0 1 12 0M14 15a6 6 0 0 1 8 5';
// Deux familles dans la barre du haut : chercher quelqu'un, ou prendre part.
const MENU = [
  {
    id: 'explorer', nom: 'Explorer', texte: 'Trouvez la personne qui sait.',
    // Une boussole.
    trait: 'M16 29a13 13 0 1 0 0-26 13 13 0 0 0 0 26zM16 3v3M16 26v3M3 16h3M26 16h3', plein: 'M22.500 9.500L18.500 18.500 9.500 22.500 13.500 13.500z',
    liens: [
      { chemin: 'annuaire/carte', nom: 'Carte', icone: ICONE_CARTE, image: 'carte', texte: 'Pays par pays, îles comprises.' },
      { chemin: 'annuaire', nom: 'Listes', icone: ICONE_LISTE, image: 'listes', texte: 'Tous les profils, à filtrer.' },
      { chemin: 'annuaire/demandes', nom: 'Demandes', icone: ICONE_DEMANDE, image: 'demandes', grand: true, texte: 'Les questions qui attendent une réponse.' },
    ],
  },
  {
    id: 'participer', nom: 'Participer', texte: 'Prenez place autour du feu.',
    // Deux personnes autour du feu.
    trait: 'M5.500 14a2.800 2.800 0 1 0 0-5.600 2.800 2.800 0 0 0 0 5.600zM26.500 14a2.800 2.800 0 1 0 0-5.600 2.800 2.800 0 0 0 0 5.600zM2 27c0-6 1.500-9 4-9s3.500 2 4 5M30 27c0-6-1.500-9-4-9s-3.500 2-4 5M11 27.500h10', plein: 'M16.500 5c.5 4.500 5 6.500 5 12a5.500 5.500 0 0 1-11 0c0-2.500 1.200-4 2.500-5 .2 1.500.8 2.300 1.600 2.600C15.600 11.500 14.800 8 16.500 5z',
    liens: [
      { chemin: 'rencontrer', nom: 'Rencontrer', icone: ICONE_PERSONNES, image: 'rencontrer', texte: 'Quatre façons, toujours gratuites.' },
      { chemin: 'transmettre', nom: 'Transmettre', icone: 'M12 3a3 3 0 0 0-3 3v5a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3zM5 11a7 7 0 0 0 14 0M12 18v3M8 21h8', image: 'transmettre', texte: 'S’inscrire ou enregistrer un récit.' },
      { chemin: 'outils', nom: 'Outils', icone: 'M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z', image: 'outils', grand: true, texte: 'Les autres services d’AfricanS.' },
    ],
  },
];
// Page qui réunit les sujets de tous les savoirs.
const TOUS_SAVOIRS = { id: 'tous', nom: 'Tous les sujets', couleur: '#8F3E14', presentation: 'Choisissez le vôtre, ou proposez-en un nouveau.', icone: 'M4 19V5a2 2 0 0 1 2-2h12v16H6a2 2 0 0 0-2 2zM8 7h6M8 11h6' };
const VOLETS_CARTE = [
  { id: 'carte', nom: 'Carte', icone: ICONE_CARTE },
  { id: 'afrique', nom: 'Les 54 pays de A à Z', icone: ICONE_LISTE },
  { id: 'ailleurs', nom: 'Hors d’Afrique', icone: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c3 3 3.500 6 3.500 9s-.5 6-3.500 9c-3-3-3.500-6-3.500-9s.5-6 3.500-9z' },
];
const TITRES = { fiches: 'Les bibliothèques vivantes', carte: 'Trouver une bibliothèque vivante', demandes: 'Demandes' };
const TITRES_PAGES = { rencontrer: 'Quatre façons de rencontrer', transmettre: 'Transmettre', enregistrer: 'Enregistrer un récit', outils: 'Outils à suivre', explorer: 'Explorer', participer: 'Participer' };

// « etat » du studio : '' (rien), 'direct', 'pause' ou 'pret'.
const STUDIO_VIDE = { etat: '', type: 'audio', attente: false, secondes: 0, niveaux: [], adresse: '', nomFichier: '' };
const RECIT_VIDE = { titre: '', sujet: '', langue: '', accord: false };
// On garde le premier format que le navigateur sait écrire (Safari : mp4, les autres : webm).
const FORMATS_FICHIER = { audio: ['audio/webm;codecs=opus', 'audio/mp4'], video: ['video/webm;codecs=vp8,opus', 'video/mp4'] };

export default {
  name: 'Humantech',
  emits: ['naviguer', 'connexion'],

  props: {
    mode: { type: String, default: 'demo' },       // 'demo' ou 'api'
    entete: { type: Boolean, default: false },     // en-tête de la maquette (inutile dans la plateforme)
    utilisateur: { type: Object, default: null },  // personne connectée, fournie par la plateforme
    jeton: { type: String, default: '' },
    // Adresse de l'API de la plateforme, et renouvellement du jeton d'accès
    // (rend le nouveau, ou une chaîne vide).
    api: { type: String, default: '/api' },
    rafraichir: { type: Function, default: null },
    // Dans la plateforme : base = '/bibliotheque/humaine' et chemin = la suite de l'adresse.
    // Sans base, la page utilise la partie de l'adresse placée après le #.
    base: { type: String, default: '' },
    chemin: { type: String, default: '' },
  },

  data() {
    return {
      personnes: [],
      demandes: [],
      maFiche: null,
      chargement: true,
      erreurChargement: '',

      filtres: copier(FILTRES_VIDES),
      cheminLocal: '',    // adresse après le #, quand « base » est vide
      motAccueil: '',
      plusFiltres: false, // durée, format et langue, masqués au départ
      paysCarte: null,
      grandeCarte: false, // la carte occupe tout l'écran
      vueCarte: 'carte',   // 'carte', 'afrique' ou 'ailleurs'
      zone: '',            // partie du monde affichée, hors d'Afrique
      vueSavoir: 'sujets', // 'sujets', 'personnes' ou 'demandes'
      famille: '',
      motSujet: '',
      voirProches: false,
      numero: 1,           // page affichée dans une longue liste
      petitEcran: false,

      studio: copier(STUDIO_VIDE),
      recit: copier(RECIT_VIDE),
      recits: [],

      fenetre: '',        // fenêtre ouverte, '' si aucune
      compteDemo: 'abonne', // '', 'abonne' ou 'bibliotheque'
      suite: null,        // ce qu'on faisait avant de devoir se connecter
      cible: null,        // fiche ou demande concernée par la fenêtre
      envoi: false,
      erreur: '',
      message: '',

      question: copier(QUESTION_VIDE),
      fiche: copier(FICHE_VIDE),
      saisieSujet: '',
      rencontre: {},
      texteReponse: '',
      motif: '',
    };
  },

  created() {
    // Listes fixes, utilisées par le HTML.
    Object.assign(this, {
      CATEGORIES, OUTILS, RENCONTRES, LIENS, DUREES, FORMATS, TRACES_NEUTRES, SEUILS_CARTE, GROUPES_PROFILS, SITUATIONS, LANGUES_SITE, DUREE_MAX,
      MENU, VOLETS_CARTE, TITRES,
      pas: 0,             // pages ouvertes depuis l'arrivée, pour le bouton Retour de la barre
      defilements: {},    // position de lecture de chaque page, pour le bouton Retour
      nombreSujets: SUJETS.length,
      sujetsTous: SUJETS.map((s) => s.titre),
      paysConnus: trier([...PAYS_AFRIQUE.map((p) => p.nom), ...TERRITOIRES_AFRIQUE, ...PAYS_HORS_AFRIQUE]),
      motifs: ['Propos blessants ou haineux', 'Publicité ou arnaque', 'Données personnelles', 'Hors sujet', 'Autre'],
    });
    this.services = creerServices(this.mode, () => this.jeton, this.api, () => this.rafraichir?.());
  },

  mounted() {
    if (!this.base) {
      this.lireAdresse = () => { this.cheminLocal = location.hash.replace(/^#\/?/, ''); };
      this.lireAdresse();
      addEventListener('hashchange', this.lireAdresse);
    }
    // Les menus de l'en-tête se referment dès qu'on clique ailleurs ou sur une de leurs lignes.
    this.fermerMenus = (e) => document.querySelectorAll('.humantech .menu-haut[open]').forEach((m) => {
      if (!m.contains(e.target) || e.target.closest('.volet button')) m.open = false;
    });
    addEventListener('click', this.fermerMenus);
    this.reduireCarte = (e) => { if (e.key === 'Escape' && !this.fenetre) this.grandeCarte = false; };
    addEventListener('keydown', this.reduireCarte);
    // Évite de perdre un récit pas encore envoyé.
    this.avantDeQuitter = (e) => { if (this.studio.etat) e.preventDefault(); };
    addEventListener('beforeunload', this.avantDeQuitter);
    this.ecran = matchMedia('(max-width: 700px)');
    this.suivreEcran = () => { this.petitEcran = this.ecran.matches; };
    this.suivreEcran();
    this.ecran.addEventListener('change', this.suivreEcran);
    this.charger();
  },
  beforeUnmount() {
    if (this.lireAdresse) removeEventListener('hashchange', this.lireAdresse);
    removeEventListener('click', this.fermerMenus);
    removeEventListener('keydown', this.reduireCarte);
    document.documentElement.style.overflow = '';
    removeEventListener('beforeunload', this.avantDeQuitter);
    this.ecran.removeEventListener('change', this.suivreEcran);
    this.terminer();
  },

  watch: {
    fenetre(nom) {
      const boite = this.$refs.boite;
      this.erreur = '';
      if (!nom) return boite.close();
      if (!boite.open) boite.showModal();
      boite.scrollTop = 0;
    },
    jeton() { this.charger(); },
    adresse: { immediate: true, handler: 'entrer' },
    cleListe() { this.numero = 1; },
    affichage() { this.grandeCarte = false; },
    // Carte en grand : la page derrière ne défile plus. Sur téléphone, la carte s'ouvre centrée.
    async grandeCarte(oui) {
      document.documentElement.style.overflow = oui ? 'hidden' : '';
      await this.$nextTick();
      const cadre = document.querySelector('.humantech .cadre-carte');
      if (cadre) cadre.scrollLeft = (cadre.scrollWidth - cadre.clientWidth) / 2;
    },
    titrePage(titre) { document.title = titre; },
  },

  computed: {
    // --- Page affichée ---
    adresse() { return (this.base ? this.chemin : this.cheminLocal).replace(/\/$/, ''); },
    savoir() {
      const [page, id] = this.adresse.split('/');
      return page === 'savoir' ? [...CATEGORIES, TOUS_SAVOIRS].find((c) => c.id === id) : undefined;
    },
    page() {
      const page = this.adresse.split('/')[0];
      return this.savoir || PAGES.includes(page) ? page : 'accueil';
    },
    affichage() {
      if (this.page !== 'annuaire') return '';
      const vue = this.adresse.split('/')[1];
      return TITRES[vue] ? vue : 'fiches';
    },
    personne() {
      const [page, id] = this.adresse.split('/');
      return page === 'personne' ? this.personnes.find((p) => String(p.id) === decodeURIComponent(id || '')) : undefined;
    },
    titrePage() {
      const debut = this.savoir?.nom || (this.personne && (this.personne.nom || this.personne.role)) || TITRES[this.affichage] || TITRES_PAGES[this.page];
      return (debut ? debut + ' | ' : '') + 'Humantech | AfricanS';
    },
    // Couleur et motif du haut de page.
    categoriePage() { return this.savoir || (this.personne ? categorie(this.personne.sujets[0]) : CATEGORIES[0]); },
    couleur() { return this.categoriePage.couleur; },
    motifPage() { return 'motif-' + this.categoriePage.id; },

    famillePage() { return MENU.find((g) => g.id === this.page); },
    menuActif() {
      if (this.page === 'annuaire') return this.adresse;
      return { personne: 'annuaire', enregistrer: 'transmettre', savoir: '', accueil: '' }[this.page] ?? this.page;
    },

    montreFiches() { return this.affichage === 'fiches' || (!!this.savoir && this.vueSavoir === 'personnes'); },
    montreDemandes() { return this.affichage === 'demandes' || (!!this.savoir && this.vueSavoir === 'demandes'); },
    // Six autres personnes qui partagent un savoir avec celle de la page.
    proches() {
      const savoirs = this.personne.sujets.map(categorieDe).filter((id) => id !== 'autre');
      return this.personnes.filter((p) => p.id !== this.personne.id && p.sujets.some((s) => savoirs.includes(categorieDe(s)))).slice(0, 6);
    },

    // --- Longues listes : on avance page par page au lieu de descendre ---
    listeEnCours() {
      if (this.affichage === 'carte') return { afrique: this.paysAfrique, ailleurs: this.zoneActive.pays }[this.vueCarte] || [];
      const vue = this.savoir ? this.vueSavoir : { fiches: 'personnes', demandes: 'demandes' }[this.affichage];
      return { sujets: this.sujetsSavoir, personnes: this.personnesFiltrees, demandes: this.demandesFiltrees }[vue] || [];
    },
    parPage() {
      if (this.savoir && this.vueSavoir === 'sujets') return this.petitEcran ? 10 : 24;
      if (this.affichage === 'carte') return this.petitEcran ? 18 : 60;
      if (this.petitEcran) return 4;
      return this.montreDemandes ? 7 : 8;   // 7 demandes et la case « Poser ma demande »
    },
    nombrePages() { return Math.max(1, Math.ceil(this.listeEnCours.length / this.parPage)); },
    tranche() { return this.listeEnCours.slice((this.numero - 1) * this.parPage, this.numero * this.parPage); },
    cleListe() { return JSON.stringify([this.filtres, this.adresse, this.vueSavoir, this.famille, this.motSujet, this.vueCarte, this.zone, this.parPage]); },

    voletsSavoir() {
      return [
        { id: 'sujets', nom: 'Sujets', nombre: this.nombreCategorie, icone: 'M4 19V5a2 2 0 0 1 2-2h12v16H6a2 2 0 0 0-2 2zM8 7h6' },
        { id: 'personnes', nom: 'Bibliothèques vivantes', nombre: this.personnesFiltrees.length, icone: ICONE_PERSONNES },
        { id: 'demandes', nom: 'Demandes', nombre: this.demandesFiltrees.length, icone: ICONE_DEMANDE },
      ];
    },
    // Les sujets que quelqu'un peut déjà transmettre passent devant.
    sujetsSavoir() {
      return this.groupesCategorie.filter((g) => !this.famille || g.famille === this.famille).flatMap((g) => g.sujets)
        .filter((titre) => simplifier(titre).includes(simplifier(this.motSujet)))
        .map((titre) => ({
          titre,
          court: raccourcir(titre),
          detail: titre.match(/\(([^)]*)\)/)?.[1] || '',
          porteurs: this.personnes.filter((p) => contient(p.sujets.map(raccourcir), raccourcir(titre))),
        }))
        .sort((a, b) => !!b.porteurs.length - !!a.porteurs.length);
    },

    notifications() {
      return [
        this.maFiche?.statut === 'en_attente' && 'Votre fiche est en cours de vérification.',
        ...this.recits.filter((r) => r.statut === 'en_attente').map((r) => `« ${r.titre} » attend la validation d’un modérateur.`),
      ].filter(Boolean);
    },

    demo() { return this.mode === 'demo'; },
    connecte() { return this.demo ? !!this.compteDemo : !!this.utilisateur; },
    // Compte de la personne connectée : son nom et sa photo servent à la fiche d'inscription.
    compte() {
      const c = (this.demo ? this.services.compte : this.utilisateur) || {};
      return { nom: [c.prenom, c.nom].filter(Boolean).join(' '), photo: c.photoUrl || '' };
    },
    // Photo ajoutée, sinon celle du compte. Pour un proche, jamais celle du compte.
    photoFiche() { return this.fiche.photo || (this.fiche.pour === 'moi' ? this.compte.photo : ''); },
    estBibliotheque() { return this.demo ? this.compteDemo === 'bibliotheque' : this.maFiche?.statut === 'valide'; },

    // Tous les filtres sauf le pays : la carte doit compter tous les pays.
    personnesTousPays() {
      const f = this.filtres;
      return this.personnes.filter((p) =>
        (!f.categorie || p.sujets.some((s) => categorieDe(s) === f.categorie)) &&
        (!f.sujet || contient(p.sujets.map(raccourcir), raccourcir(f.sujet))) &&
        (!f.duree || p.durees.includes(f.duree)) &&
        (!f.format || p.formats.includes(f.format)) &&
        (!f.langue || contient(p.langues, f.langue)) &&
        this.correspond([p.nom, p.role, p.pays, ...p.langues, ...p.sujets]));
    },
    personnesFiltrees() {
      return this.personnesTousPays.filter((p) => !this.filtres.pays || dansPays(p.pays, this.filtres.pays));
    },
    demandesFiltrees() {
      const f = this.filtres;
      return this.demandes.filter((d) =>
        (!f.categorie || d.categorie === f.categorie) &&
        (!f.sujet || memeTexte(d.sujet, f.sujet)) &&
        (!f.duree || d.duree === f.duree) &&
        (!f.format || d.format === f.format || (d.format === 'Les deux' && ['En visio', 'En personne'].includes(f.format))) &&
        (!f.pays || dansPays(d.pays, f.pays)) &&
        (!f.langue || contient(d.langues, f.langue)) &&
        this.correspond([d.sujet, d.question, d.auteur, d.pays, ...d.langues]));
    },
    resultat() {
      if (this.affichage === 'demandes') return accorder(this.demandesFiltrees.length, 'demande');
      return accorder((this.affichage === 'carte' ? this.personnesTousPays : this.personnesFiltrees).length, 'résultat');
    },

    pastilles() {
      const f = this.filtres;
      return [
        { cle: 'categorie', texte: f.categorie && nomCategorie(f.categorie) },
        { cle: 'sujet', texte: f.sujet && raccourcir(f.sujet) },
        { cle: 'duree', texte: f.duree },
        { cle: 'format', texte: f.format },
        { cle: 'pays', texte: f.pays },
        { cle: 'langue', texte: f.langue },
      ].filter((p) => p.texte);
    },
    // Les sujets proposés par les membres, absents de la liste des 252.
    sujetsAutres() {
      const tous = [];
      [...this.personnes.flatMap((p) => p.sujets), ...this.demandes.filter((d) => d.categorie === 'autre').map((d) => d.sujet)]
        .forEach((s) => { if (this.estNouveau(s) && !contient(tous, s)) tous.push(s); });
      return trier(tous);
    },
    groupesCategorie() {
      const { categorie } = this.filtres;
      const nouveaux = this.sujetsAutres.length ? [{ categorie: 'autre', famille: '', sujets: this.sujetsAutres }] : [];
      return [...GROUPES_SUJETS, ...nouveaux].filter((g) => !categorie || g.categorie === categorie);
    },
    situation() { return SITUATIONS.find((s) => s.id === this.fiche.zone); },
    paysResidence() {
      const [afrique, ...hors] = this.groupesPays;
      // Un afrodescendant peut aussi vivre en Afrique.
      return { afrique: [afrique], diaspora: hors, afrodescendant: [...hors, afrique] }[this.fiche.zone] || [];
    },
    nombreCategorie() { return this.groupesCategorie.reduce((n, g) => n + g.sujets.length, 0); },
    sujetsQuestion() {
      const c = this.question.categorie;
      return SUJETS.filter((s) => !c || c === 'autre' || s.categorie === c);
    },

    // À côté de la carte : les pays mis en avant, plus ceux que les fiches font apparaître.
    paysHorsAfrique() {
      const tous = [...PAYS_DIASPORA];
      this.personnes.forEach(({ pays }) => {
        if (pays && !this.paysAfricain(pays) && !contient(tous, pays)) tous.push(pays);
      });
      return tous;
    },
    diasporas() {
      return this.paysHorsAfrique.map((nom) => ({ nom, nombre: this.compter(nom) })).sort((a, b) => b.nombre - a.nombre);
    },
    // Toute l'Afrique de A à Z. « Mayotte (Comores) » suit les Comores.
    paysAfrique() { return this.avecNombre([...PAYS_AFRIQUE.map((p) => p.nom), ...TERRITOIRES_AFRIQUE]); },
    // Le reste du monde, par partie du monde. Un pays inconnu de la liste va dans « Autres ».
    paysAilleurs() {
      const inconnus = this.paysHorsAfrique.filter((p) => !contient(PAYS_HORS_AFRIQUE, p));
      return [...ZONES_HORS_AFRIQUE, ...(inconnus.length ? [{ nom: 'Autres', pays: inconnus }] : [])]
        .map((z) => ({ nom: z.nom, pays: this.avecNombre(z.pays) }));
    },
    zoneActive() { return this.paysAilleurs.find((z) => z.nom === this.zone) || this.paysAilleurs[0]; },
    groupesPays() { return [{ nom: 'Afrique', pays: this.paysAfrique }, ...this.paysAilleurs]; },
    langues() {
      const toutes = [];
      [...this.personnes, ...this.demandes].flatMap((x) => x.langues).forEach((l) => { if (!contient(toutes, l)) toutes.push(l); });
      return trier(toutes);
    },

    carte() {
      return PAYS_AFRIQUE.map((p) => {
        const nombre = this.compter(p.nom);
        const ile = ILES[p.code];
        return {
          ...p, nombre, ile,
          agrandi: ile && `translate(${ile.x} ${ile.y}) scale(${ile.echelle}) translate(${-ile.cx} ${-ile.cy})`,
          classe: [SEUILS_CARTE.find((s) => nombre >= s.min).classe, { choisi: this.paysCarte?.code === p.code }],
        };
      });
    },
    personnesPaysCarte() { return this.paysCarte ? this.personnesTousPays.filter((p) => dansPays(p.pays, this.paysCarte.nom)) : []; },
    paysRepresentes() { return new Set(this.personnesTousPays.map((p) => simplifier(paysParent(p.pays)))).size; },

    suggestions() {
      const cherche = simplifier(this.saisieSujet);
      if (cherche.length < 2) return [];
      return SUJETS.map((s) => s.titre).filter((t) => simplifier(t).includes(cherche) && !contient(this.fiche.sujets, t)).slice(0, 6);
    },
    aujourdhui() {
      const d = new Date();
      return [d.getFullYear(), d.getMonth() + 1, d.getDate()].map((n) => String(n).padStart(2, '0')).join('-');
    },
  },

  methods: {
    accorder, raccourcir, categorie,
    compterSujets(id) { return id === 'autre' ? this.sujetsAutres.length : SUJETS.filter((s) => s.categorie === id).length; },
    nombreBibliotheques(n) { return `${n} ${n > 1 ? 'bibliothèques vivantes' : 'bibliothèque vivante'}`; },
    compterFormat(format) { return this.personnes.filter((p) => p.formats.includes(format)).length; },
    avecNombre(noms) { return trierPays(noms).map((nom) => ({ nom, nombre: this.compter(nom) })); },
    minutes(secondes) {
      const s = Math.floor(secondes || 0);
      const heures = Math.floor(s / 3600);
      return [...(heures ? [heures] : []), Math.floor(s / 60) % 60, s % 60].map((n) => String(n).padStart(2, '0')).join(':');
    },
    estNouveau(sujet) { return categorieDe(sujet) === 'autre'; },

    async charger() {
      this.chargement = true;
      this.erreurChargement = '';
      try {
        const [personnes, demandes, maFiche, recits] = await Promise.all([
          this.services.listerPersonnes(), this.services.listerDemandes(), this.services.maFiche(), this.services.mesRecits(),
        ]);
        Object.assign(this, { personnes: personnes.map(appliquerVerification), demandes, maFiche, recits: [...recits] });
      } catch (e) {
        this.erreurChargement = e.message;
      }
      this.chargement = false;
    },

    // Chaque mot tapé doit se trouver quelque part dans la fiche.
    correspond(champs) {
      const texte = simplifier(champs.join(' '));
      return simplifier(this.filtres.motCle).split(/\s+/).every((mot) => texte.includes(mot));
    },
    // Choix dans la liste à côté de la carte. Un pays hors d'Afrique n'a pas de tracé, seulement un nom.
    choisirPays(nom) { this.paysCarte = nom ? { ...this.paysAfricain(nom), nom } : null; },
    // Une couleur par lettre : on repère vite où l'on est dans l'alphabet.
    teinteLettre(nom) { return CATEGORIES[simplifier(nom).charCodeAt(0) % CATEGORIES.length].couleur; },
    ouvrirListe(nom) { this.aller('annuaire', { ...this.filtres, pays: nom }); },
    // Quelqu'un connaît le sujet : sa fiche. Sinon : on peut le demander.
    ouvrirSujet(sujet) {
      if (sujet.porteurs.length) return this.aller('annuaire', { categorie: categorieDe(sujet.titre), sujet: sujet.titre });
      Object.assign(this.question, { categorie: categorieDe(sujet.titre), sujet: sujet.titre });
      this.ouvrirQuestion('');
    },
    paysAfricain(nom) { return PAYS_AFRIQUE.find((p) => dansPays(nom, p.nom)); },
    compter(pays) { return this.personnesTousPays.filter((p) => dansPays(p.pays, pays)).length; },

    // --- Navigation ---
    lien(chemin) { return this.base ? this.base + (chemin && '/' + chemin) : '#/' + chemin; },
    // filtres : objet de filtres à appliquer, {} pour tout remettre à zéro, rien pour garder les filtres en cours.
    aller(chemin, filtres) {
      if (filtres) this.filtres = { ...FILTRES_VIDES, ...filtres };
      if (chemin !== this.adresse) this.avance = true;
      if (this.base) return this.$emit('naviguer', this.lien(chemin));
      this.defilements[this.adresse] = scrollY;
      this.defilements[chemin] = 0;
      if (chemin === this.adresse) scrollTo(0, 0); else location.hash = '#/' + chemin;
    },
    // Revient à la page d'avant. Si on est arrivé directement ici, va à l'accueil.
    retour() { if (this.pas > 0) history.back(); else this.aller(''); },
    // Appelé à chaque changement de page, boutons Précédent et Suivant compris.
    async entrer(adresse, ancienne) {
      Object.assign(this, { vueSavoir: 'sujets', famille: '', motSujet: '', voirProches: false, erreur: '' });
      if (this.page !== 'enregistrer') this.terminer();
      if (this.savoir) this.filtres = { ...FILTRES_VIDES, categorie: this.savoir === TOUS_SAVOIRS ? '' : this.savoir.id };
      if (this.page === 'accueil') this.toutEffacer();
      if (ancienne === undefined) return;
      this.pas = Math.max(0, this.pas + (this.avance ? 1 : -1));
      this.avance = false;
      await this.$nextTick();
      // Sur téléphone, la rangée des savoirs défile : on montre l'icône active.
      this.$el.querySelectorAll?.('.icones [aria-current]').forEach((a) => { a.parentElement.scrollLeft = a.offsetLeft - a.parentElement.clientWidth / 2; });
      // Entre fiches, carte et demandes, on reste à la même hauteur.
      const memeEspace = adresse.startsWith('annuaire') && ancienne.startsWith('annuaire');
      if (memeEspace) return;
      if (!this.base) scrollTo(0, this.defilements[adresse] || 0);
      this.$el.querySelector?.('h1')?.focus({ preventScroll: true });
    },
    nombreMenu(chemin) { return { annuaire: this.personnes.length, 'annuaire/demandes': this.demandes.length }[chemin]; },
    choisirCategorie(id) { Object.assign(this.filtres, { categorie: this.filtres.categorie === id ? '' : id, sujet: '' }); },
    retirer(cle) {
      this.filtres[cle] = '';
      if (cle === 'categorie') this.filtres.sujet = '';
    },
    toutEffacer() { this.filtres = copier(FILTRES_VIDES); },

    ilYA(date) {
      const jours = Math.floor((Date.now() - new Date(date)) / 864e5);
      if (jours < 1) return 'aujourd’hui';
      if (jours < 7) return 'il y a ' + accorder(jours, 'jour');
      if (jours < 30) return 'il y a ' + accorder(Math.floor(jours / 7), 'semaine');
      return 'le ' + new Date(date).toLocaleDateString('fr-FR');
    },

    // --- Fenêtres ---
    ouvrir(nom) { this.message = ''; this.fenetre = nom; },
    fermer() { this.fenetre = ''; this.suite = null; },

    // Lance l'action si la personne est connectée. Sinon demande la connexion, puis reprend.
    avecConnexion(action) {
      if (this.connecte) return action();
      this.suite = action;
      this.fenetre = 'connexion';
    },
    connecterDemo(role) {
      const action = this.suite;
      this.compteDemo = role;
      this.suite = null;
      if (action) action(); else if (this.fenetre) this.fermer();
    },
    // Sur la plateforme, se connecter change de page : on le demande avant la saisie pour ne rien perdre.
    ouvrirFormulaire(nom) {
      if (this.demo) this.ouvrir(nom); else this.avecConnexion(() => this.ouvrir(nom));
    },

    ouvrirQuestion(pays) {
      if (!this.question.categorie) this.question.categorie = this.filtres.categorie;
      if (pays) this.question.pays = pays;
      this.ouvrirFormulaire('question');
    },
    // Il faut être connecté : la fiche reprend le nom et la photo du compte.
    ouvrirInscription() { this.avecConnexion(() => this.ouvrir('inscription')); },
    // Recadre la photo en carré de 480 pixels, pour un envoi léger.
    async lirePhoto(evenement) {
      const [fichier] = evenement.target.files;
      evenement.target.value = '';
      if (!fichier) return;
      this.erreur = '';
      try {
        const image = await createImageBitmap(fichier);
        const cote = Math.min(image.width, image.height);
        const toile = Object.assign(document.createElement('canvas'), { width: 480, height: 480 });
        const dessin = toile.getContext('2d');
        dessin.fillStyle = '#FFF';
        dessin.fillRect(0, 0, 480, 480);
        dessin.drawImage(image, (image.width - cote) / 2, (image.height - cote) / 2, cote, cote, 0, 0, 480, 480);
        this.fiche.photo = toile.toDataURL('image/jpeg', 0.85);
      } catch {
        this.erreur = 'Cette photo ne s’ouvre pas. Choisissez une image JPG, PNG ou WebP.';
      }
    },
    ouvrirRencontre(personne) {
      const durees = personne.durees.length ? personne.durees : DUREES;
      const formats = personne.formats.length ? personne.formats : FORMATS.filter((f) => personne.verifiee || f !== 'En personne');
      this.avecConnexion(() => {
        this.cible = personne;
        this.rencontre = { durees, formats, duree: durees[0], format: formats[0], sujet: personne.sujets[0] || '', date: '', heure: '', mot: '', accord: false };
        this.ouvrir('rencontre');
      });
    },
    ouvrirReponse(demande) {
      this.avecConnexion(() => {
        this.cible = demande;
        this.texteReponse = '';
        this.ouvrir(this.estBibliotheque ? 'reponse' : 'reserve');
      });
    },
    ouvrirSignalement(demande) {
      this.avecConnexion(() => {
        this.cible = demande;
        this.motif = '';
        this.ouvrir('signalement');
      });
    },

    ajouterSujet(sujet = this.saisieSujet) {
      const titre = sujet.trim();
      if (titre && !contient(this.fiche.sujets, titre)) this.fiche.sujets.push(titre);
      this.saisieSujet = '';
    },

    // --- Studio : enregistrer un récit avec le micro ou la caméra ---
    async commencer() {
      const { type } = this.studio;
      this.erreur = '';
      if (!navigator.mediaDevices?.getUserMedia || !window.MediaRecorder) {
        this.erreur = 'Ce navigateur ne sait pas enregistrer. Choisissez plutôt un fichier.';
        return;
      }
      this.studio.attente = true;
      let flux;
      try {
        flux = await navigator.mediaDevices.getUserMedia({
          audio: { echoCancellation: true, noiseSuppression: true },
          video: type === 'video' && { width: { ideal: 640 }, height: { ideal: 480 } },
        });
      } catch (e) {
        this.erreur = e.name === 'NotAllowedError'
          ? 'L’accès au micro est refusé. Autorisez-le dans la barre d’adresse, puis recommencez.'
          : 'Aucun micro ou caméra disponible. Branchez-en un, ou choisissez un fichier.';
        return;
      } finally {
        this.studio.attente = false;
      }
      // On a changé de page pendant la demande d'autorisation.
      if (this.page !== 'enregistrer') return flux.getTracks().forEach((piste) => piste.stop());

      const format = FORMATS_FICHIER[type].find((f) => MediaRecorder.isTypeSupported(f));
      const appareil = new MediaRecorder(flux, { ...(format ? { mimeType: format } : {}), audioBitsPerSecond: 64000, videoBitsPerSecond: 900000 });
      const morceaux = [];
      appareil.ondataavailable = (e) => { if (e.data.size) morceaux.push(e.data); };
      appareil.onstop = () => {
        clearInterval(this.horloge);
        flux.getTracks().forEach((piste) => piste.stop());
        this.son.close();
        this.appareil = null;
        const nature = (appareil.mimeType || format || type + '/webm').split(';')[0];
        this.garder(new Blob(morceaux, { type: nature }), 'recit.' + nature.split('/')[1]);
      };

      // Le volume de la voix, mesuré dix fois par seconde, dessine l'onde.
      this.son = new AudioContext();
      const mesure = this.son.createAnalyser();
      this.son.createMediaStreamSource(flux).connect(mesure);
      const ondes = new Uint8Array(mesure.fftSize);
      let avant = Date.now();
      this.horloge = setInterval(() => {
        const maintenant = Date.now();
        if (this.studio.etat === 'direct') {
          this.studio.secondes += (maintenant - avant) / 1000;
          mesure.getByteTimeDomainData(ondes);
          const volume = Math.max(...ondes.map((n) => Math.abs(n - 128))) / 128;
          this.studio.niveaux.push(Math.round(6 + 94 * Math.min(1, volume * 1.6)));
          this.studio.niveaux.shift();
          if (this.studio.secondes >= DUREE_MAX[type]) this.terminer();
        }
        avant = maintenant;
      }, 100);

      Object.assign(this.studio, { etat: 'direct', secondes: 0, niveaux: Array(48).fill(6) });
      this.appareil = appareil;
      appareil.start(1000);
      await this.$nextTick();
      if (this.$refs.apercu) Object.assign(this.$refs.apercu, { muted: true, srcObject: flux });
    },
    pauseOuReprise() {
      const enPause = this.studio.etat === 'pause';
      if (enPause) this.appareil.resume(); else this.appareil.pause();
      this.studio.etat = enPause ? 'direct' : 'pause';
    },
    // Appelé aussi quand on quitte la page : le récit est gardé, on le retrouve en revenant.
    terminer() { if (this.appareil && this.appareil.state !== 'inactive') this.appareil.stop(); },
    garder(fichier, nomFichier) {
      this.fichierRecit = fichier;
      Object.assign(this.studio, { etat: 'pret', adresse: URL.createObjectURL(fichier), nomFichier });
    },
    choisirRecit(evenement) {
      const [fichier] = evenement.target.files;
      evenement.target.value = '';
      if (!fichier) return;
      this.erreur = !/^(audio|video)\//.test(fichier.type) ? 'Choisissez un fichier audio ou vidéo.'
        : fichier.size > TAILLE_MAX_MO * 1e6 ? `Ce fichier dépasse ${TAILLE_MAX_MO} Mo.` : '';
      if (this.erreur) return;
      Object.assign(this.studio, { type: fichier.type.split('/')[0], secondes: 0 });
      this.garder(fichier, fichier.name);
    },
    // Un fichier enregistré par le navigateur ne dit pas sa durée : aller à la fin la lui fait calculer.
    corrigerDuree({ target: lecteur }) {
      if (Number.isFinite(lecteur.duration)) {
        if (!this.studio.secondes) this.studio.secondes = lecteur.duration;
        return;
      }
      lecteur.addEventListener('durationchange', () => {
        if (!this.studio.secondes) this.studio.secondes = lecteur.duration;
        lecteur.currentTime = 0;
      }, { once: true });
      lecteur.currentTime = 1e9;
    },
    viderStudio() {
      URL.revokeObjectURL(this.studio.adresse);
      this.fichierRecit = null;
      this.studio = { ...copier(STUDIO_VIDE), type: this.studio.type };
    },
    recommencer() { if (confirm('Effacer cet enregistrement et recommencer ?')) this.viderStudio(); },
    async envoyerRecit() {
      const { type, secondes, nomFichier } = this.studio;
      const ok = await this.envoyer(
        () => this.services.envoyerRecit({ ...copier(this.recit), type, duree: Math.round(secondes), nomFichier, fichier: this.fichierRecit }),
        'Merci. Votre récit sera gardé dans Librafrica après validation par un modérateur ou un administrateur.');
      if (!ok) return;
      this.viderStudio();
      this.recit = copier(RECIT_VIDE);
    },

    // --- Envois ---
    async envoyer(action, merci) {
      this.envoi = true;
      this.erreur = '';
      try {
        await action();
      } catch (e) {
        this.erreur = e.message;
        return false;
      } finally {
        this.envoi = false;
      }
      this.fermer();
      this.message = merci;
      await this.charger();
      return true;
    },

    publierQuestion() {
      this.avecConnexion(async () => {
        this.fenetre = 'question';
        const { langue, ...reste } = this.question;
        const ok = await this.envoyer(
          () => this.services.publierDemande({ ...reste, langues: separer(langue) }),
          'Votre demande est publiée dans « Demandes ». Vous serez prévenu dès qu’une bibliothèque vivante accepte.');
        if (!ok) return;
        this.question = copier(QUESTION_VIDE);
        this.aller('annuaire/demandes', {});
      });
    },

    envoyerInscription() {
      const f = this.fiche;
      this.ajouterSujet();
      this.erreur =
        !f.sujets.length ? 'Ajoutez au moins un sujet à transmettre.' :
        !f.durees.length ? 'Cochez au moins une durée.' :
        !f.formats.length ? 'Cochez au moins un format.' : '';
      if (this.erreur) return;
      this.avecConnexion(async () => {
        this.fenetre = 'inscription';
        const ok = await this.envoyer(
          () => this.services.inscrire({ ...copier(f), photo: this.photoFiche, photoDuCompte: !f.photo && !!this.photoFiche, role: f.role || f.profil, langues: separer(f.langues) }),
          'Merci. La fiche sera publiée après validation par un modérateur ou un administrateur.');
        if (ok) this.fiche = copier(FICHE_VIDE);
      });
    },

    envoyerRencontre() {
      const { durees, formats, ...choix } = this.rencontre;
      const fuseau = Intl.DateTimeFormat().resolvedOptions().timeZone;
      this.envoyer(
        () => this.services.demanderRencontre({ ...choix, fuseau, bibliotheque: this.cible.id }),
        'Votre demande de rencontre est envoyée. Le créneau devient définitif quand la bibliothèque vivante l’accepte.');
    },
    envoyerReponse() {
      this.envoyer(
        () => this.services.repondre(this.cible.id, this.texteReponse),
        'Votre réponse est envoyée. La personne qui cherche est prévenue.');
    },
    envoyerSignalement() {
      this.envoyer(
        () => this.services.signaler(this.cible.id, this.motif),
        'Merci. L’équipe va examiner cette demande.');
    },

    async effacerDemo() {
      this.services.effacer();
      this.compteDemo = 'abonne';
      this.toutEffacer();
      await this.charger();
      this.message = 'La démonstration est remise à zéro.';
    },
  },
};
</script>

<style src="./style.css"></style>
