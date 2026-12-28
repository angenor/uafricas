<template>
<div class="ideaforces">

  <!-- En-tête de la démonstration : sur la plateforme, c'est celui d'AfricanS qui s'affiche. -->
  

  <!-- Barre : retour, trois mots, un bouton. Explorer et Participer ouvrent un petit menu. -->
  <nav class="barre" :class="{ seule: entete }" aria-label="Ideaforces">
    <div class="largeur">
      <div class="marque"><a v-if="entete" class="logo" :href="lien('')" @click.prevent="aller('')"><img src="/ideaforces/images/logo-africans.png" alt="AfricanS" width="150" height="60"></a><a class="nom-module" :href="lien('')" aria-label="Ideaforces, accueil" @click.prevent="aller('')"><span>Idea</span>forces</a></div>
      <div class="retour"><button v-if="page !== 'accueil'" type="button" aria-label="Retour à la page précédente" title="Retour" @click="retour"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M19 12H5M11 6l-6 6 6 6"></path></svg></button></div>
      <div class="mots">
        <details v-for="g in MENU" :key="g.id" class="menu-haut" name="menu-haut">
          <summary class="mot" :class="{ actif: g.liens.some((m) => m.chemin === menuActif) }"><img :src="'/ideaforces/images/icone-' + g.id + '.svg'" alt="" width="38" height="38">{{ g.nom }}<svg class="trait chevron" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 9l6 6 6-6"></path></svg></summary>
          <div class="volet raccourcis">
            <a v-for="m in g.liens" :key="m.chemin" :href="lien(m.chemin)" :aria-current="m.chemin === menuActif ? 'page' : null" @click.prevent="aller(m.chemin, {})"><span class="rond-icone"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="ICONES[m.chemin]"></path></svg></span><span><b>{{ m.nom }}</b><br>{{ m.texte }}</span></a>
          </div>
        </details>
        <a class="mot" :class="{ actif: page === 'observatoire' }" :href="lien('observatoire')" :aria-current="page === 'observatoire' ? 'page' : null" @click.prevent="aller('observatoire')"><img src="/ideaforces/images/icone-observatoire.svg" alt="" width="38" height="38">Observatoire</a>
      </div>
      <button v-if="page !== 'accueil'" type="button" class="bouton lancer" @click="proposer()"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="ICONES.idees"></path></svg>Proposer</button>
      <div v-if="entete" class="actions">
        <details class="menu-haut" name="menu-haut">
          <summary aria-label="Langue : français"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="themeDe('diasporas').icone"></path></svg>FR<svg class="trait chevron" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 9l6 6 6-6"></path></svg></summary>
          <div class="volet langues"><span v-for="(l, i) in LANGUES_SITE" :key="l" :class="{ actuelle: !i }">{{ l }}</span><p class="discret">La langue se change sur la plateforme.</p></div>
        </details>
        <template v-if="connecte">
          <details class="menu-haut" name="menu-haut">
            <summary class="rond-haut" :aria-label="'Notifications : ' + notifications.length"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 17V11a6 6 0 0 1 12 0v6l1.500 2h-15zM10 21.500h4"></path></svg><i v-if="notifications.length" class="point"></i></summary>
            <div class="volet"><p v-for="(n, i) in notifications" :key="i">{{ n }}</p><p v-if="!notifications.length" class="discret">Aucune notification.</p></div>
          </details>
          <details class="menu-haut" name="menu-haut">
            <summary><img class="avatar" :src="compte.photoUrl" alt=""><span class="nom-compte">{{ compte.prenom }} {{ compte.nom }}</span><svg class="trait chevron" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 9l6 6 6-6"></path></svg></summary>
            <div class="volet"><p class="discret">{{ admin ? 'Administrateur' : 'Abonné' }}</p><button type="button" @click="proposer()">Proposer une idée</button><button type="button" @click="connecteDemo = false">Se déconnecter</button></div>
          </details>
        </template>
        <button v-else type="button" class="bouton plein" @click="fenetre = 'connexion'">Se connecter</button>
        <button type="button" class="rond-haut" aria-label="Aide : c’est quoi Ideaforces ?" @click="ouvrirAide(0)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM9.500 9.500a2.500 2.500 0 1 1 3.500 2.300c-.7.300-1 .8-1 1.700M12 16.500v.1"></path></svg></button>
      </div>
    </div>
  </nav>

  <div v-if="!pret" class="page"><div class="largeur vide"><img src="/ideaforces/images/ampoule.svg" alt="" width="180" height="168"><p class="serif" role="status">{{ panne || 'Un instant…' }}</p><button v-if="panne" type="button" class="bouton plein" @click="charger">Réessayer</button></div></div>
  <div v-else :key="page + partie" class="page">

    <!-- ===== Accueil : tout tient sur un écran ===== -->
    <section v-if="page === 'accueil'" class="accueil v3 v4 largeur">
      <div class="appel">
        <div class="question">
          <p class="nom-page"><button type="button" class="quoi" @click="ouvrirAide(0)">C’est quoi Ideaforces ?</button></p>
          <h1 tabindex="-1">Qu’est-ce qui freine l’Afrique&nbsp;? <em><svg viewBox="0 0 300 20" preserveAspectRatio="none" aria-hidden="true"><path d="M3 13C60 5 120 4 170 7S260 12 297 6L294 14C240 19 200 14 150 14S50 15 5 18z"></path></svg><span>Proposez votre solution.</span></em></h1>
          <p class="promesse">Partagez vos idées et vos solutions aux défis qui entravent le développement de l’Afrique.</p>
        </div>
        <a class="consulter" :href="lien('idees')" @click.prevent="aller('idees', {})"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 6c-3-2-6-2.500-9-2v14c3-.5 6 0 9 2 3-2 6-2.500 9-2V4c-3-.5-6 0-9 2zM12 6v14"></path></svg><span><strong>Je consulte les idées</strong> {{ accorder(publiees.length, 'idée') }} déjà là, par thème ou par pays</span><svg class="trait fleche" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12h14M13 6l6 6-6 6"></path></svg></a>
        <img class="mascotte" src="/ideaforces/images/mascotte.svg" alt="" width="150" height="300">
        <form class="ma-phrase" :class="{ vierge: !phrase, ecoute: ecoute === 'phrase' }" :style="{ '--avance': Math.min(1, phrase.length / 70) }" @submit.prevent="proposer({ titre: phrase })">
          <div class="toile" aria-hidden="true"><span class="dessin fantome" v-html="dessinNu('accueil', 3)"></span><span class="dessin trace" v-html="dessinNu('accueil', 3)"></span></div>
          <div class="maniere" role="group" aria-label="Écrire ou dicter"><button type="button" :aria-pressed="ecoute !== 'phrase'" @click="arreterDictee(); $refs.phrase.focus()"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M4 20l1-4.500L16.500 4a2.100 2.100 0 0 1 3 3L8 18.500zM14.500 6l3 3"></path></svg><strong>J’écris</strong></button><button type="button" class="raconter" :class="{ ecoute: ecoute === 'phrase' }" :aria-pressed="ecoute === 'phrase'" @click="dicter('phrase', 140)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 15a3.500 3.500 0 0 0 3.500-3.500v-5a3.500 3.500 0 0 0-7 0v5A3.500 3.500 0 0 0 12 15zM5.500 11.500a6.500 6.500 0 0 0 13 0M12 18v3M8.500 21h7"></path></svg><span v-if="ecoute === 'phrase'" class="ondes" aria-hidden="true"><i v-for="n in 5" :key="n"></i></span><strong>{{ ecoute === 'phrase' ? 'J’ai fini' : 'Je dicte' }}</strong></button></div>
          <label class="feuille"><span class="masque">Mon idée en une phrase</span><textarea ref="phrase" v-model.trim="phrase" rows="3" maxlength="140" autocomplete="off" placeholder="J’écris ici : je propose que…" @keydown.enter.prevent="$event.target.form.requestSubmit()"></textarea></label>
          <p class="souffle" aria-live="polite">{{ ecoute === 'phrase' ? 'Je vous écoute. Le texte s’écrit tout seul.' : sansDictee ? 'Ici, touchez le micro de votre clavier, puis parlez.' : phrase.length >= 70 ? 'La figure est complète. On continue ?' : 'La ligne se trace avec vos mots.' }}</p>
          <button type="submit" class="bouton plein grand">Continuer<svg class="trait va" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12h14M13 6l6 6-6 6"></path></svg></button>
          <button type="button" class="lien seul-probleme" @click="arreterDictee(); proposer({ appel: true, titre: phrase })">Je pose seulement un problème</button>
        </form>
      </div>

      <section class="choix-defis"><div class="titre-bas"><h2>Choisissez un défi</h2><a :href="lien('sujets')" @click.prevent="aller('sujets')">Les {{ SUJETS.length }} défis</a></div>
        <div class="panneaux"><article v-for="f in FAMILLES" :key="f.id" :style="{ '--teinte': f.couleur }"><a :href="lien('sujets/' + f.id)" @click.prevent="aller('sujets/' + f.id)"><span class="tirage"><img :src="'/ideaforces/photos/' + PHOTOS_FAMILLES[f.id] + '.webp'" alt=""></span><strong>{{ f.nom }}</strong><b>{{ sujetsDe(f.id) }} défis</b></a><button type="button" @click="ouvrirSujet(defiSemaine(f.id))"><small>Cette semaine</small>{{ defiSemaine(f.id).titre }}</button></article></div>
      </section>

      <section class="bas"><div class="titre-bas"><h2>En débat cette semaine</h2><a :href="lien('idees')" @click.prevent="aller('idees', {})">Toutes les idées</a></div>
        <div class="trois"><a v-for="i in enTete" :key="i.id" class="resume" :style="{ '--teinte': themeDe(i.theme).couleur }" :href="lien('idee/' + i.id)" @click.prevent="aller('idee/' + i.id)"><span class="dessin" v-html="dessin(i)"></span><span><small>{{ themeDe(i.theme).nom }}</small><strong>{{ i.titre }}</strong><span class="discret">{{ i.auteur }} · <i v-if="estLarge(i.territoire)" class="carte-mini" v-html="carteRegion(i.territoire)"></i><i v-else class="drapeau mini" :style="drapeau(i.territoire)"></i>{{ i.territoire }}</span><b>{{ i.soutiens }} soutiens · {{ nbForces(i) }} forces sur 6</b></span></a></div>
      </section>
      <div class="grandir"><div class="a-completer"><a v-if="aCompleter" class="vedette" :href="lien('idee/' + aCompleter.id)" @click.prevent="aller('idee/' + aCompleter.id)">
        <span class="dessin" v-html="dessin(aCompleter)"></span>
        <span class="legende-vedette"><small>Une idée à compléter</small><strong>{{ aCompleter.titre }}</strong><span class="manque">Il manque {{ manques(aCompleter) }}.</span><b>Ajouter mon point<svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12h14M13 6l6 6-6 6"></path></svg></b></span>
      </a><a class="autres-completer" :href="lien('idees')" @click.prevent="aller('idees', { tri: 'completer' })">Toutes les idées à compléter</a></div>
      <section class="six" aria-label="Les six forces d’une idée"><div class="titre-bas"><h2>Faire grandir une idée</h2><button type="button" class="lien" @click="ouvrirAide(3)">D’où vient ce dessin ?</button></div><p class="sous-six">Six forces. À chacune, le dessin s’étend.</p><ol><li v-for="(f, n) in FORCES" :key="f.id" :class="'f-' + f.id"><span class="marche"><span class="dessin" v-html="dessinNu('six', n + 1)"></span></span><strong>{{ f.nom }}</strong><span class="court">{{ f.court }}</span></li></ol></section></div>
      <div class="jouer"><section class="etincelle-bande" aria-label="L’étincelle"><div class="mots-etincelle"><h2>L’étincelle</h2><p>Trois cartes, une idée neuve.</p><button type="button" class="bouton contour" @click="tirer"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M4 12a8 8 0 0 1 14-5l2 2M20 4v5h-5M20 12a8 8 0 0 1-14 5l-2-2M4 20v-5h5"></path></svg>Tirer</button><a :href="lien('etincelle')" @click.prevent="aller('etincelle')">Jouer en grand</a></div><ul class="cartes-etincelle"><li class="cliche"><span class="face"><img :src="'/ideaforces/photos/' + PHOTOS_FAMILLES[themeDe(tirage.sujet.theme).famille] + '.webp'" alt=""><small>Un défi</small><strong>{{ tirage.sujet.titre }}</strong></span></li><li><span class="face"><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M8 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM16 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM2 20a6 6 0 0 1 12 0M14 15a6 6 0 0 1 8 5"></path></svg></i><small>Des gens</small><strong>{{ tirage.gens }}</strong></span></li><li><span class="face"><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M13 2L4 14h6l-1 8 9-12h-6z"></path></svg></i><small>Une contrainte</small><strong>{{ tirage.contrainte }}</strong></span></li></ul></section>
      <div class="agenda">
        <a v-if="contenu.consultation" class="ticket" :href="lien('consultation')" @click.prevent="aller('consultation')"><span class="souche"><b>{{ joursMois || 1 }}</b>{{ joursMois > 1 ? 'jours' : 'jour' }}</span><span class="annonce"><small>Consultation du mois</small><strong>{{ contenu.consultation.question }}</strong></span><svg class="trait va" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12h14M13 6l6 6-6 6"></path></svg></a>
        <a v-if="contenu.concours" class="ticket" :href="lien('concours')" @click.prevent="aller('concours', {})"><span class="souche"><b>{{ 7 - jourSemaine || 1 }}</b>{{ 7 - jourSemaine > 1 ? 'jours' : 'jour' }}</span><span class="annonce"><small>Concours de la semaine</small><strong>{{ contenu.concours.question }}</strong></span><svg class="trait va" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12h14M13 6l6 6-6 6"></path></svg></a>
      </div></div>
      <a class="vers-goodways" :href="LIENS.goodways" target="_blank" rel="noopener"><span><b>Vous connaissez une pratique qui marche déjà ?</b> Elle a sa place sur Goodways. Ici, on cherche des solutions nouvelles.</span><strong>Aller sur Goodways ↗</strong></a>
    </section>

    <div v-else class="contenu largeur" :style="theme && { '--teinte': theme.couleur }">

      <!-- ===== Page d'un thème ===== -->
      <div v-if="theme" class="bandeau" :class="'motif-' + theme.famille">
        <span class="carreau"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="theme.icone"></path></svg></span>
        <div class="titre"><p v-if="famille" class="fil"><a :href="lien('sujets/' + famille.id)" @click.prevent="aller('sujets/' + famille.id)"><img :src="'/ideaforces/images/famille-' + famille.id + '.svg'" alt="" width="34" height="34">{{ famille.nom }}</a><span aria-hidden="true">›</span></p><h1 tabindex="-1">{{ theme.nom }}</h1><p>{{ theme.complet }}</p></div>
        <p class="chiffres"><span><b>{{ ideesTheme(theme.id).length }}</b> {{ ideesTheme(theme.id).length > 1 ? 'idées' : 'idée' }}</span><span><b>{{ ideesTheme(theme.id).reduce((n, i) => n + i.soutiens, 0).toLocaleString('fr-FR') }}</b> soutiens</span></p>
        <select aria-label="Changer de thème" :value="theme.id" @change="ouvrirTheme($event.target.value, onglet)"><optgroup v-for="f in FAMILLES" :key="f.id" :label="f.nom"><option v-for="t in themesDe(f.id)" :key="t.id" :value="t.id">{{ t.nom }}</option></optgroup></select>
      </div>

      <!-- ===== Titre des autres pages ===== -->
      <template v-else-if="familleSujets">
      <div class="bandeau famille-ouverte" :class="'motif-' + famille.id" :style="{ '--teinte': famille.couleur }">
        <img :src="'/ideaforces/images/famille-' + famille.id + '.svg'" alt="" width="92" height="92">
        <div class="titre"><p>Vous êtes dans</p><h1 tabindex="-1">{{ famille.nom }}</h1></div>
        <p class="total-famille"><b>{{ themesVus.length }}</b> thèmes · <b>{{ sujetsDe(famille.id) }}</b> défis</p>
      </div>
      <nav class="sous-themes" :class="'motif-' + famille.id" :style="{ '--teinte': famille.couleur }" :aria-label="'Les thèmes : ' + famille.nom"><a v-for="t in themesVus" :key="t.id" :href="lien('theme/' + t.id)" @click.prevent="ouvrirTheme(t.id, 'sujets')"><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="t.icone"></path></svg></i><span><b>{{ t.nom }}</b><small>{{ nombreSujets(t.id) }} défis</small></span></a></nav>
      </template>
      <div v-else-if="['sujets', 'idees', 'resultats', 'outils'].includes(page) && !(page === 'idees' && filtres.sujet)" class="titre-page">
        <h1 tabindex="-1">{{ { sujets: 'Ce qui nous freine', idees: 'Les idées en débat', resultats: 'Ce que disent les votes', outils: 'Les outils pour agir' }[page] }}</h1>
        <p v-if="page === 'outils'" class="discret">Des idées, pas des accusations : un fait précis se signale dans Goodways.</p>
      </div>

      <!-- ===== Concours de la semaine ===== -->
      <div v-if="['concours', 'consultation'].includes(page) && !contenu[page]" class="vide"><img src="/ideaforces/images/ampoule.svg" alt="" width="180" height="168"><h1 tabindex="-1" class="serif">{{ page === 'concours' ? 'Le prochain concours arrive bientôt' : 'La prochaine consultation arrive bientôt' }}</h1></div>
      <div v-if="page === 'concours' && contenu.concours" class="bandeau defi-semaine motif-gouvernance" style="--teinte: #A74916">
        <span class="carreau"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="ICONES.concours"></path></svg></span>
        <div class="titre"><p>Concours de la semaine</p><h1 tabindex="-1">{{ contenu.concours.question }}</h1></div>
        <div class="jours"><span>Jour {{ jourSemaine }} sur 7</span><i v-for="j in 7" :key="j" :class="{ passe: j <= jourSemaine }"></i></div>
        <button type="button" class="bouton ocre" @click="proposer({ sujet: contenu.concours.sujet, concours: true })">Participer</button><button type="button" class="bouton clair relais" @click="relayerPage(contenu.concours.question, 'concours', contenu.concours.theme, 'Concours de la semaine')"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 15V3M7 8l5-5 5 5M5 13v7h14v-7"></path></svg>Relayer</button>
      </div>
      <div v-if="page === 'concours' && contenu.concours" class="gains"><p><img src="/ideaforces/images/obs-notes.svg" alt="" width="44" height="44"><span><b>Dimanche soir</b><br>L’idée la plus soutenue passe sur Africalive</span></p><a :href="lien('recompenses')" @click.prevent="podiumVu = 'concours'; aller('recompenses')"><img src="/ideaforces/images/podium.svg" alt="" width="44" height="44"><span><b>Les 3 meilleurs votes</b><br>À l’honneur 3 jours sur la page des idées</span></a><p v-if="lotDe('concours')"><img src="/ideaforces/images/cadeau.svg" alt="" width="44" height="44"><span><b>{{ lotDe('concours').lot }}</b><br>Offert par {{ lotDe('concours').sponsor }} à l’idée la plus soutenue</span></p><button v-else type="button" @click="offrir('concours')"><img src="/ideaforces/images/cadeau.svg" alt="" width="44" height="44"><span><b>Offrir une récompense</b><br>Devenez sponsor</span></button></div>

      <!-- ===== Onglets et filtres ===== -->
      <a v-if="page === 'idees' && filtres.sujet" class="toutes" :href="lien('idees')" @click.prevent="aller('idees', {})">← Toutes les idées</a>
      <div v-if="page === 'idees' && filtres.sujet" class="le-probleme seul"><i class="ip"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24" v-html="iconeDefi({ titre: filtres.sujet, theme: sujetDe(filtres.sujet)?.theme || 'autres' })"></svg></i><div><small>Le problème</small><h1 tabindex="-1">{{ filtres.sujet }}</h1><p v-if="sujetDe(filtres.sujet)?.enjeu">{{ sujetDe(filtres.sujet).enjeu }}</p></div><button type="button" class="bouton plein" @click="proposer({ sujet: filtres.sujet })">Proposer mon idée</button></div>
      <section v-if="page === 'idees' && podium.visible && sansFiltre && numero === 1" class="honneur" aria-label="Les 3 meilleurs de la semaine">
        <div class="mot-honneur"><img src="/ideaforces/images/podium.svg" alt="" width="64" height="64"><h2>Les 3 meilleurs</h2><p>{{ podium.question }}</p><em>Encore {{ accorder(podium.reste, 'jour') }}</em></div>
        <ol><li v-for="(g, n) in podium.places" :key="g.auteur" :class="'place-' + (n + 1)"><span class="tete-honneur"><img v-if="g.photo" :src="g.photo" :alt="'Photo de ' + g.auteur"><b aria-hidden="true">{{ n + 1 }}</b></span><span><strong>{{ g.auteur }}</strong><small><i class="drapeau mini" :style="drapeau(g.pays)"></i>{{ g.pays }} · {{ g.votes }} votes</small><span>{{ g.texte }}</span></span></li></ol>
        <div class="offert"><p v-if="podium.cadeau"><img src="/ideaforces/images/cadeau.svg" alt="" width="40" height="40"><span><b>{{ podium.cadeau.lot }}</b>Offert au gagnant par {{ podium.cadeau.sponsor }}</span></p><p v-if="lotDe('concours')"><img src="/ideaforces/images/cadeau.svg" alt="" width="40" height="40"><span><b>{{ lotDe('concours').lot }}</b>À gagner cette semaine, offert par {{ lotDe('concours').sponsor }}</span></p><div><a :href="lien('concours')" class="bouton contour" @click.prevent="aller('concours', {})">Participer</a><button type="button" class="lien" @click="offrir()">Offrir une récompense</button></div></div>
      </section>

      <div v-if="theme || (['sujets', 'idees', 'resultats'].includes(page) && !(page === 'idees' && filtres.sujet))" class="rangee filtres outils-liste">
        <div v-if="theme" class="volets" role="group" aria-label="Afficher">
          <button type="button" :aria-pressed="onglet === 'idees'" @click="onglet = 'idees'"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="ICONES.idees"></path></svg>Idées</button>
          <button type="button" :aria-pressed="onglet === 'sujets'" @click="onglet = 'sujets'"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="ICONES.sujets"></path></svg>Les {{ nombreSujets(theme.id) }} défis</button>
          <button type="button" :aria-pressed="onglet === 'resultats'" @click="onglet = 'resultats'"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="ICONES.resultats"></path></svg>Résultats</button>
        </div>
        <div v-if="page === 'sujets'" class="volets familles" role="group" aria-label="Famille de thèmes">
          <button type="button" :aria-pressed="!familleSujets" @click="aller('sujets')">Tous</button>
          <button v-for="f in FAMILLES" :key="f.id" type="button" :aria-pressed="familleSujets === f.id" :style="familleSujets === f.id && { background: f.couleur, color: FAMILLES_CLAIRES.includes(f.id) ? '#2A251E' : '#FFFDF8' }" @click="aller('sujets/' + f.id)"><i :style="{ background: f.couleur }"></i>{{ f.nom }}</button>
        </div>
        <div v-if="page === 'resultats'" class="volets" role="group" aria-label="Type">
          <button v-for="t in ['', 'Consultation', 'Concours']" :key="t" type="button" :aria-pressed="typeResultat === t" @click="typeResultat = t">{{ t ? t + (t === 'Consultation' ? 's' : '') : 'Tous' }}</button>
        </div>

        <div v-if="page === 'sujets' || (theme && onglet === 'sujets')" class="recherche petite" role="search"><label><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"></circle><path d="M20 20l-4-4"></path></svg><input v-model="motSujet" type="search" aria-label="Chercher un défi" placeholder="Racket, déchets, visas…"></label></div>

        <template v-if="page === 'idees' || (theme && onglet === 'idees')">
          <div v-if="page === 'idees'" class="recherche petite" role="search"><label><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"></circle><path d="M20 20l-4-4"></path></svg><input v-model="filtres.mot" type="search" aria-label="Chercher une idée" placeholder="Chercher une idée"></label></div>
          <button type="button" class="ouvre-filtres" :aria-expanded="filtresOuverts" @click="filtresOuverts = !filtresOuverts"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M4 6h16M7 12h10M10 18h4"></path></svg>Filtrer<b v-if="nbFiltres">{{ nbFiltres }}</b></button>
          <div class="plus-filtres" :class="{ ouverts: filtresOuverts }"><button type="button" v-if="page === 'idees'" class="champ-liste" :class="{ plein: filtres.theme }" aria-haspopup="dialog" aria-label="Choisir un thème" @click="ouvrirListe('f-theme')"><svg class="trait globe" aria-hidden="true" viewBox="0 0 24 24"><path :d="choixFiltre('theme')?.icone || 'M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z'"></path></svg><span>{{ choixFiltre('theme')?.nom || 'Tous les thèmes' }}</span><svg class="trait chevron" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 9l6 6 6-6"></path></svg></button>
          <button type="button" class="champ-liste" :class="{ plein: filtres.territoire }" aria-haspopup="dialog" aria-label="Choisir un territoire" @click="ouvrirListe('filtre')"><i v-if="estLarge(filtres.territoire)" class="carte-mini moyen" v-html="carteRegion(filtres.territoire)"></i><i v-else-if="filtres.territoire" class="drapeau" :style="drapeau(filtres.territoire)"></i><svg v-else class="trait globe" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c3 3 3.500 6 3.500 9s-.5 6-3.500 9c-3-3-3.500-6-3.500-9S9 6 12 3z"></path></svg><span>{{ filtres.territoire || 'Tous les territoires' }}</span><svg class="trait chevron" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 9l6 6 6-6"></path></svg></button>
          <button type="button" class="champ-liste" :class="{ plein: filtres.echelle }" aria-haspopup="dialog" aria-label="Qui peut commencer" @click="ouvrirListe('f-echelle')"><svg class="trait globe" aria-hidden="true" viewBox="0 0 24 24"><path :d="choixFiltre('echelle')?.icone || 'M4 20h4v-5H4zM10 20h4V10h-4zM16 20h4V4h-4z'"></path></svg><span>{{ choixFiltre('echelle')?.nom || 'Toutes les échelles' }}</span><svg class="trait chevron" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 9l6 6 6-6"></path></svg></button>
          <button type="button" class="champ-liste" :class="{ plein: filtres.groupe }" aria-haspopup="dialog" aria-label="Proposé par" @click="ouvrirListe('f-groupe')"><svg class="trait globe" aria-hidden="true" viewBox="0 0 24 24"><path :d="choixFiltre('groupe')?.icone || 'M9 11a3.500 3.500 0 1 0 0-7 3.500 3.500 0 0 0 0 7zM2 20c0-3.500 3-5.500 7-5.500s7 2 7 5.500M16 4.500a3.500 3.500 0 0 1 0 6.500M18.500 15c2.200.700 3.500 2.300 3.500 5'"></path></svg><span>{{ choixFiltre('groupe')?.nom || 'Tous les auteurs' }}</span><svg class="trait chevron" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 9l6 6 6-6"></path></svg></button></div>
          <button type="button" class="champ-liste" :class="{ plein: filtres.tri }" aria-haspopup="dialog" aria-label="Trier" @click="ouvrirListe('f-tri')"><svg class="trait globe" aria-hidden="true" viewBox="0 0 24 24"><path :d="choixFiltre('tri')?.icone || 'M7 4v16M3 16l4 4 4-4M17 20V4M13 8l4-4 4 4'"></path></svg><span>{{ choixFiltre('tri')?.nom || 'Trier' }}</span><svg class="trait chevron" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 9l6 6 6-6"></path></svg></button>
          <button v-for="p in pastilles" :key="p[0]" type="button" class="pastille-filtre" :aria-label="'Retirer ' + p[1]" @click="filtres[p[0]] = ''">{{ p[1] }} <span aria-hidden="true">×</span></button>
        </template>
        <div v-if="nombrePages > 1" class="pager" :class="{ 'pager-haut': page === 'idees' }" role="group" aria-label="Pages"><button type="button" aria-label="Page précédente" :disabled="numero === 1" @click="changerRang(-1)">‹</button><span>{{ numero }} / {{ nombrePages }}</span><button type="button" aria-label="Page suivante" :disabled="numero === nombrePages" @click="changerRang(1)">›</button></div>
      </div>

      <!-- ===== Les sujets ===== -->
      <template v-if="vitrine && (page === 'sujets' || (theme && onglet === 'sujets'))">
        <section v-if="aLaUne.length" class="une"><h2>À la une <span>jusqu’au dimanche {{ dateLongue(finSemaine) }}</span></h2>
          <div><button v-for="s in aLaUne" :key="s.titre" type="button" :class="'motif-' + themeDe(s.theme).famille" :style="{ '--teinte': themeDe(s.theme).couleur }" @click="ouvrirSujet(s)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24" v-html="iconeDefi(s)"></svg><b>{{ s.titre }}</b><span>{{ lotDe(s.titre) ? 'À gagner' : ideesSujet(s.titre) ? accorder(ideesSujet(s.titre), 'idée') : 'Première idée ?' }}<i aria-hidden="true">→</i></span></button></div>
        </section>
        <section v-if="citoyensEnVue.length" class="une citoyens"><h2>Proposés par des citoyens</h2>
          <div><button v-for="s in citoyensEnVue" :key="s.titre" type="button" :style="{ '--teinte': themeDe(s.theme).couleur }" @click="ouvrirSujet(s)"><span class="portrait" aria-hidden="true">{{ initiales(s.auteur) }}</span><span><b>{{ s.titre }}</b><br><span class="discret">{{ s.auteur }} · {{ s.pays }}</span></span><small :class="{ retour: s.retour }">{{ s.note }}</small></button></div>
        </section>
      </template>
      <ul v-if="page === 'sujets' || (theme && onglet === 'sujets')" class="sujets">
        <li v-for="s in tranche" :key="s.titre" :style="{ '--teinte': themeDe(s.theme).couleur }">
          <button type="button" @click="ouvrirSujet(s)"><span class="carreau"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24" v-html="iconeDefi(s)"></svg></span><span class="nom">{{ s.titre }}</span><small v-if="s.nouveau">Nouveau</small><small v-else-if="lotDe(s.titre)" class="a-gagner"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="ICONES.recompenses"></path></svg>À gagner</small><small v-else-if="ideesSujet(s.titre)">{{ accorder(ideesSujet(s.titre), 'idée') }}</small><b aria-hidden="true">+</b></button>
        </li>
        <li v-if="numero === nombrePages" class="propre"><button type="button" @click="proposer({ theme: theme ? theme.id : 'autres', sujet: NOUVEAU_SUJET })"><span class="carreau"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"></path></svg></span><span class="nom">{{ tranche.length ? 'Votre défi n’est pas là ?' : 'Aucun défi trouvé.' }} Proposez-le.</span></button></li>
      </ul>

      <!-- ===== L'étincelle : un défi, des gens, une contrainte ===== -->
      <section v-if="page === 'etincelle'" class="etincelle">
        <div class="tete-page"><h1 tabindex="-1">L’étincelle</h1><p>Trois cartes au hasard. Gardez celles qui vous parlent, tirez les autres.</p></div>
        <ul class="cartes-etincelle"><li class="cliche"><span class="face"><img :src="'/ideaforces/photos/' + PHOTOS_FAMILLES[themeDe(tirage.sujet.theme).famille] + '.webp'" alt=""><small>Un défi</small><strong>{{ tirage.sujet.titre }}</strong></span><button type="button" class="garder" :aria-pressed="garde.sujet" @click="garde.sujet = !garde.sujet"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="garde.sujet ? 'M6 11h12v9H6zM8.500 11V8a3.500 3.500 0 0 1 7 0v3' : 'M6 11h12v9H6zM8.500 11V8a3.500 3.500 0 0 1 6.800-1.200'"></path></svg>{{ garde.sujet ? 'Gardée' : 'Garder' }}</button></li><li><span class="face"><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M8 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM16 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM2 20a6 6 0 0 1 12 0M14 15a6 6 0 0 1 8 5"></path></svg></i><small>Des gens</small><strong>{{ tirage.gens }}</strong></span><button type="button" class="garder" :aria-pressed="garde.gens" @click="garde.gens = !garde.gens"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="garde.gens ? 'M6 11h12v9H6zM8.500 11V8a3.500 3.500 0 0 1 7 0v3' : 'M6 11h12v9H6zM8.500 11V8a3.500 3.500 0 0 1 6.800-1.200'"></path></svg>{{ garde.gens ? 'Gardée' : 'Garder' }}</button></li><li><span class="face"><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M13 2L4 14h6l-1 8 9-12h-6z"></path></svg></i><small>Une contrainte</small><strong>{{ tirage.contrainte }}</strong></span><button type="button" class="garder" :aria-pressed="garde.contrainte" @click="garde.contrainte = !garde.contrainte"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="garde.contrainte ? 'M6 11h12v9H6zM8.500 11V8a3.500 3.500 0 0 1 7 0v3' : 'M6 11h12v9H6zM8.500 11V8a3.500 3.500 0 0 1 6.800-1.200'"></path></svg>{{ garde.contrainte ? 'Gardée' : 'Garder' }}</button></li></ul>
        <form class="et-si" @submit.prevent="proposer({ titre: phrase, theme: tirage.sujet.theme, sujet: tirage.sujet.titre })">
          <p class="serif">Et si on relevait ce défi, « {{ tirage.sujet.titre }} », {{ tirage.gens }}, {{ tirage.contrainte }}&nbsp;?</p>
          <label class="ligne"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M4 20l1-4.500L16.500 4a2.100 2.100 0 0 1 3 3L8 18.500zM14.500 6l3 3"></path></svg><span class="masque">Votre idée en une phrase</span><input v-model.trim="phrase" maxlength="140" autocomplete="off" placeholder="Je propose…"></label>
          <div class="rangee"><button type="submit" class="bouton plein grand">Proposer<svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12h14M13 6l6 6-6 6"></path></svg></button><button type="button" class="bouton contour grand" @click="tirer">Tirer d’autres cartes</button></div>
        </form>
      </section>

      
      
      <!-- ===== Les idées ===== -->
      <h2 v-if="page === 'idees' && filtres.sujet && ideesSujet(filtres.sujet)" class="dessous">{{ ideesSujet(filtres.sujet) > 1 ? 'Les ' + ideesSujet(filtres.sujet) + ' idées pour le résoudre' : 'L’idée pour le résoudre' }}</h2>
      <section v-if="['idees', 'concours'].includes(page) || (theme && onglet === 'idees')" class="idees" aria-label="Idées">
        <article v-for="i in tranche" :key="i.id" class="idee" :class="{ premiere: page === 'concours' && numero === 1 && i === tranche[0] && i.statut !== 'cachee' }" :style="{ '--teinte': themeDe(i.theme).couleur }">
          <div class="empreinte" aria-hidden="true"><span class="dessin" v-html="dessin(i)"></span><span class="six-points"><i v-for="f in forcesDe(i)" :key="f.id" :class="{ la: f.texte }"></i></span><b>{{ accorder(nbForces(i), 'force') }} sur 6</b></div>
          <div class="propos"><p class="repond-a"><button type="button" class="lien" :disabled="!sujetDe(i.sujet)" @click="ouvrirSujet(sujetDe(i.sujet))"><template v-if="!filtres.sujet"><span>Problème</span>{{ i.sujet }}</template></button><span v-if="i.appel && !forcesDe(i)[1].texte" class="etiquette-appel">Cherche une solution</span><span v-else-if="i.echelle === 'nous'" class="etiquette-nous">À faire nous-mêmes</span></p>
          <div class="phrase-idee"><h2><a :href="lien('idee/' + i.id)" @click.prevent="aller('idee/' + i.id)">{{ i.titre }}</a></h2><img v-if="i.image" :src="i.image" alt=""></div></div>
          <p class="auteur"><span class="portrait" aria-hidden="true">{{ initiales(i.auteur) }}</span><span><b>{{ i.auteur }}</b><svg v-if="i.verifie" class="trait verifie" role="img" aria-label="Institution confirmée" viewBox="0 0 24 24"><path d="M5 12.500l4.500 4.500L19 7.500"></path></svg><br><span class="discret">{{ i.typeAutre || typeDe(i.type).badge }} · <i v-if="estLarge(i.territoire)" class="carte-mini" v-html="carteRegion(i.territoire)"></i><i v-else class="drapeau mini" :style="drapeau(i.territoire)"></i>{{ i.territoire }} · {{ ilYA(i.date) }}</span><span v-if="i.aVerifier" class="a-verifier" title="L’adresse donnée ne suffit pas à confirmer cette institution">{{ i.aVerifier.nom }} : à vérifier</span></span><span v-if="i.statut !== 'debat'" class="statut" :class="i.statut">{{ statutDe(i.statut).nom }}</span></p>
          <div v-if="i.statut !== 'cachee'" class="soutiens-perles" :class="{ atteint: i.soutiens >= SEUIL_SYNTHESE }"><p><b>{{ i.soutiens.toLocaleString('fr-FR') }}</b><span>{{ i.soutiens > 1 ? 'soutiens' : 'soutien' }}<small>{{ i.soutiens >= SEUIL_SYNTHESE ? 'Objectif de ' + SEUIL_SYNTHESE + ' atteint' : 'sur ' + SEUIL_SYNTHESE }}</small></span><em><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3.500 2"></path></svg>{{ joursVote(i) ? accorder(joursVote(i), 'jour') + ' pour voter' : 'Vote terminé' }}</em></p><span class="rang-perles" aria-hidden="true"><i v-for="n in 10" :key="n" :style="{ '--plein': Math.max(0, Math.min(1, i.soutiens / SEUIL_SYNTHESE * 10 - n + 1)) }"></i></span></div>
          <div class="reactions">
            <button type="button" class="soutenir" :aria-pressed="i.soutenue" :disabled="i.statut === 'cachee' || !joursVote(i)" @click="basculer('soutient', i)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M3 10v4h3l8 4V6L6 10zM17.500 9a4 4 0 0 1 0 6M20 6.500a8 8 0 0 1 0 11"></path></svg>{{ i.soutenue ? 'Soutenue' : joursVote(i) || i.statut === 'cachee' ? 'Soutenir' : 'Vote terminé' }}<span v-if="fete === i.id" class="confettis" aria-hidden="true"><i v-for="n in 10" :key="n" :style="{ '--n': n }"></i></span></button>
            <div class="animaux" role="group" aria-label="Réagir"><button v-for="a in rapides(i)" :key="a.id" type="button" :class="{ saute: saut === i.id + a.id }" :aria-pressed="i.mien === a.id" :aria-label="a.nom" :title="a.nom" :disabled="i.statut === 'cachee'" @click="reagir(i, a.id)"><svg class="animal" aria-hidden="true" viewBox="0 0 128 128"><use :href="'#if-' + a.id"></use></svg></button><button type="button" class="plus" :aria-expanded="ronde === i.id" aria-label="Tous les animaux" title="Tous les animaux" :disabled="i.statut === 'cachee'" @click="ronde = ronde === i.id ? '' : i.id"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"></path></svg></button><span v-if="i.reactions" class="nombre"><span class="masque">Réactions : </span>{{ i.reactions }}</span></div>
            <button type="button" class="commenter" :aria-expanded="commentee === i.id" :aria-label="'Commenter : ' + accorder(i.commentaires.length, 'commentaire')" :disabled="i.statut === 'cachee'" @click="ouvrirCommentaires(i)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M4 5h16v11H9l-5 4V5z"></path></svg>{{ i.commentaires.length }}</button>
            <button type="button" class="rond fin" aria-label="Partager" title="Partager" :disabled="i.statut === 'cachee'" @click="partager(i)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 15V3M7 8l5-5 5 5M5 13v7h14v-7"></path></svg></button>
          </div>
          <div v-if="ronde === i.id" class="ronde" role="group" aria-label="Les douze animaux" @keydown.esc="ronde = ''"><button v-for="a in ANIMAUX" :key="a.id" type="button" :aria-pressed="i.mien === a.id" @click="reagir(i, a.id)"><svg class="animal" aria-hidden="true" viewBox="0 0 128 128"><use :href="'#if-' + a.id"></use></svg>{{ a.nom }}</button></div>
          <div v-if="commentee === i.id" class="debat fil-commentaires">
            <p v-for="(c, n) in i.commentaires.slice(-3)" :key="n" class="commentaire"><b>{{ c.auteur }}</b><button type="button" class="lien" @click="signaler({ id: c.id, titre: c.texte })">Signaler</button><br>{{ c.texte }}</p>
            <a v-if="i.commentaires.length > 3" :href="lien('idee/' + i.id)" @click.prevent="aller('idee/' + i.id)">Lire les {{ i.commentaires.length }} commentaires</a>
            <form @submit.prevent="commenter(i)"><input :id="'c-' + i.id" v-model.trim="texteCommentaire" required maxlength="300" aria-label="Votre commentaire" placeholder="Votre commentaire"><button type="submit" class="bouton plein">Envoyer</button></form>
          </div>
        </article>
        <div v-if="!tranche.length" class="vide"><img src="/ideaforces/images/ampoule.svg" alt="" width="180" height="168"><p class="serif">Pas encore d’idée ici. Lancez la première.</p><button type="button" class="bouton feu" @click="proposer({ territoire: filtres.territoire, ...(filtres.sujet ? { sujet: filtres.sujet } : filtres.theme ? { theme: filtres.theme } : {}) })">Proposer une idée</button></div>
      </section>
      <div v-if="page === 'idees' && nombrePages > 1" class="pager dessous-liste" role="group" aria-label="Pages"><button type="button" aria-label="Page précédente" :disabled="numero === 1" @click="changerRang(-1); remonter()">‹</button><span>{{ numero }} / {{ nombrePages }}</span><button type="button" aria-label="Page suivante" :disabled="numero === nombrePages" @click="changerRang(1); remonter()">›</button></div>

      <!-- ===== Une idée ===== -->
      <div v-if="page === 'idee' && (!idee || ideeInterdite)" class="vide"><h1 class="serif" tabindex="-1">{{ idee ? 'Cette idée est cachée.' : 'Cette idée n’existe pas.' }}</h1><a class="bouton plein" :href="lien('idees')" @click.prevent="aller('idees', {})">Voir les idées</a></div>
      <div v-if="idee && !ideeInterdite" class="detail" :style="{ '--teinte': themeDe(idee.theme).couleur }">
        <article class="lecture">
          <div class="le-probleme"><i class="ip"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24" v-html="iconeDefi({ titre: idee.sujet, theme: idee.theme })"></svg></i><div><small>Le problème</small><strong>{{ idee.sujet }}</strong><p v-if="sujetDe(idee.sujet)?.enjeu">{{ sujetDe(idee.sujet).enjeu }}</p></div><a v-if="ideesSujet(idee.sujet) > 1" :href="lien('idees')" @click.prevent="aller('idees', { sujet: idee.sujet })">Voir les {{ ideesSujet(idee.sujet) }} idées</a></div>
          <div class="haut" :class="'motif-' + themeDe(idee.theme).famille">
            <p class="fil"><a :href="lien('sujets/' + themeDe(idee.theme).famille)" @click.prevent="aller('sujets/' + themeDe(idee.theme).famille)"><img :src="'/ideaforces/images/famille-' + themeDe(idee.theme).famille + '.svg'" alt="" width="34" height="34">{{ FAMILLES.find((f) => f.id === themeDe(idee.theme).famille)?.nom }}</a><span aria-hidden="true">›</span></p>
            <a :href="lien('theme/' + idee.theme)" @click.prevent="ouvrirTheme(idee.theme)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="themeDe(idee.theme).icone"></path></svg>{{ themeDe(idee.theme).nom }}</a>
            <p class="est-idee"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M9 18h6M10 21h4M12 3a6 6 0 0 1 4 10.500c-.8.800-1 1.500-1 2.500H9c0-1-.2-1.700-1-2.500A6 6 0 0 1 12 3z"></path></svg>{{ idee.appel && !forcesDe(idee)[1].texte ? 'La question posée' : 'L’idée' }}</p>
            <h1 tabindex="-1">{{ idee.titre }}</h1>
            <p class="etiquettes-haut"><span v-if="idee.pour && idee.pour.length">Pour : {{ idee.pour.join(', ').toLowerCase() }}</span><span v-if="echelleDe(idee)">{{ echelleDe(idee).nom }}</span></p>
            <span class="dessin" v-html="dessin(idee)"></span>
          </div>
          <figure v-if="idee.image" class="image-idee"><img :src="idee.image" alt="Photo jointe à l’idée"></figure>
          <p v-if="idee.origine && origineDe(idee)" class="origine-idee">Née de <a :href="lien('idee/' + origineDe(idee).id)" @click.prevent="aller('idee/' + origineDe(idee).id)">{{ origineDe(idee).titre }}</a></p>
          <section v-if="idee.statut !== 'cachee' && idee.statut !== 'debat'" class="synthese">
            <template v-if="idee.statut === 'synthese' && estMienne(idee)"><h2>Bravo, 300 soutiens ! Relisez votre synthèse</h2><p>Elle est déjà écrite avec vos forces. Corrigez, puis ouvrez-la à tous.</p><textarea :value="texteSynthese || resume(idee)" rows="7" maxlength="1200" aria-label="Votre synthèse" @input="texteSynthese = $event.target.value"></textarea><button type="button" class="bouton feu" @click="ouvrirSynthese(idee)">Ouvrir ma synthèse à tous</button></template>
            <template v-else-if="idee.statut === 'synthese'"><h2>L’auteur relit sa synthèse</h2><p>Elle est déjà écrite avec les forces de l’idée. Sans réponse sous 14 jours, elle s’ouvre telle quelle.</p><button v-if="mode === 'demo'" type="button" class="lien" @click="vueAuteur = idee.id">Voir l’écran de l’auteur</button></template>
            <template v-else><h2>La synthèse</h2><p class="texte-synthese">{{ resume(idee) }}</p></template>
          </section>
          <div class="tete-forces"><h2 class="titre-forces">{{ nbForces(idee) === 6 ? 'Les six forces sont là' : nbForces(idee) + ' forces sur 6' }}</h2><ol class="fil-forces" aria-hidden="true"><li v-for="f in forcesDe(idee)" :key="f.id" :class="{ la: f.texte }" :title="f.nom"><svg class="trait" viewBox="0 0 24 24"><path :d="f.icone"></path></svg></li></ol></div>
          <ul class="forces"><li v-for="f in forcesDe(idee)" :key="f.id" :class="['f-' + f.id, { absente: !f.texte }]">
            <template v-if="f.texte"><i class="medaillon"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="f.icone"></path></svg></i><h3>{{ f.nom }}</h3>
              <button v-if="f.pratique" type="button" class="preuve" @click="voirPratique(f.pratique)"><span class="tirage"><img :src="'/ideaforces/photos/' + f.pratique.id + '.webp'" :alt="f.pratique.alt"></span><span><small>Vu sur Goodways · {{ f.pratique.lieu }}</small><strong>{{ f.pratique.titre }}</strong></span></button>
              <ol v-else-if="f.liste && f.liste.length > 1"><li v-for="p in f.liste" :key="p">{{ p }}</li></ol>
              <p v-else>{{ f.texte }}</p>
              <p v-if="f.par" class="apport"><span class="portrait" aria-hidden="true">{{ initiales(f.par) }}</span>Ajouté par {{ f.par }}</p></template>
            <button v-else type="button" :disabled="idee.statut === 'cachee'" @click="ajouterPoint(idee, f.id)"><i class="medaillon"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="f.icone"></path></svg></i><b>Il manque {{ f.manque }}</b><span>{{ f.question }}</span><em>J’ajoute<svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"></path></svg></em></button>
          </li></ul>
          <dl v-if="['objectif', 'acteurs', 'outils', 'chacun'].some((q) => idee.reponses[q])" class="reponses"><div v-for="q in QUESTIONS.filter((x) => !['probleme', 'solution'].includes(x.id) && idee.reponses[x.id])" :key="q.id" :class="q.id"><dt>{{ q.titre || q.nom }}</dt><dd>{{ idee.reponses[q.id] }}</dd></div></dl>
          <div v-if="idee.statut !== 'cachee'" class="memes-idees"><h2>{{ memeProbleme(idee).length ? 'D’autres idées pour ce problème' : 'Une autre idée pour ce problème ?' }}</h2>
            <a v-for="v in memeProbleme(idee)" :key="v.id" :href="lien('idee/' + v.id)" @click.prevent="aller('idee/' + v.id)"><strong>{{ v.titre }}</strong><span>{{ accorder(v.soutiens, 'soutien') }}</span></a>
            <button type="button" class="bouton contour" @click="proposer({ sujet: idee.sujet })">Proposer mon idée</button></div>
        </article>
        <aside class="cote">
          <div class="carte">
            <p class="auteur"><span class="portrait" aria-hidden="true">{{ initiales(idee.auteur) }}</span><span><b>{{ idee.auteur }}</b><svg v-if="idee.verifie" class="trait verifie" role="img" aria-label="Institution confirmée" viewBox="0 0 24 24"><path d="M5 12.500l4.500 4.500L19 7.500"></path></svg><small v-if="idee.domaine" class="domaine">Confirmée par @{{ idee.domaine }}</small><br><span class="discret">{{ idee.typeAutre || typeDe(idee.type).badge }} · <i v-if="estLarge(idee.territoire)" class="carte-mini" v-html="carteRegion(idee.territoire)"></i><i v-else class="drapeau mini" :style="drapeau(idee.territoire)"></i>{{ idee.territoire }} · {{ ilYA(idee.date) }}</span><span v-if="idee.aVerifier" class="a-verifier" title="L’adresse donnée ne suffit pas à confirmer cette institution">{{ idee.aVerifier.nom }} : à vérifier</span><button v-if="estAdmin && idee.aVerifier" type="button" class="lien" @click="confirmerInstitution(idee)">Confirmer l’institution</button></span></p>
            <template v-if="idee.statut === 'cachee'">
              <p class="avis"><b>Cette idée est cachée.</b> {{ estMienne(idee) ? 'Plusieurs membres l’ont signalée. Corrigez-la : elle reparaît aussitôt.' : 'Plusieurs membres l’ont signalée. Son auteur peut la corriger.' }}</p>
              <button v-if="estMienne(idee)" type="button" class="bouton feu" @click="corriger(idee)">Corriger mon idée</button>
              <button v-if="estAdmin" type="button" class="bouton contour" @click="cacher(idee, false)">Remettre en ligne</button>
            </template>
            <template v-else>
              <ol class="chemin" aria-label="Avancement"><li v-for="(s, n) in STATUTS" :key="s.id" :class="{ passe: n <= rangStatut(idee.statut) }" :aria-current="s.id === idee.statut ? 'step' : null" :title="s.aide">{{ s.nom }}</li></ol>
              <div class="soutiens-perles" :class="{ atteint: idee.soutiens >= SEUIL_SYNTHESE }"><p><b>{{ idee.soutiens.toLocaleString('fr-FR') }}</b><span>{{ idee.soutiens > 1 ? 'soutiens' : 'soutien' }}<small>{{ idee.soutiens >= SEUIL_SYNTHESE ? 'Objectif de ' + SEUIL_SYNTHESE + ' atteint' : 'sur ' + SEUIL_SYNTHESE }}</small></span><em><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3.500 2"></path></svg>{{ joursVote(idee) ? accorder(joursVote(idee), 'jour') + ' pour voter' : 'Vote terminé' }}</em></p><span class="rang-perles" aria-hidden="true"><i v-for="n in 10" :key="n" :style="{ '--plein': Math.max(0, Math.min(1, idee.soutiens / SEUIL_SYNTHESE * 10 - n + 1)) }"></i></span></div>
              <button type="button" class="bouton grand" :class="idee.soutenue ? 'ocre' : 'feu'" :aria-pressed="idee.soutenue" :disabled="!joursVote(idee)" @click="basculer('soutient', idee)">{{ idee.soutenue ? '✓ Soutenue' : joursVote(idee) ? 'Soutenir' : 'Vote terminé' }}</button>
              <div class="reactions-idee"><div class="animaux" role="group" aria-label="Réagir"><button v-for="a in rapides(idee)" :key="a.id" type="button" :class="{ saute: saut === idee.id + a.id }" :aria-pressed="idee.mien === a.id" :aria-label="a.nom" :title="a.nom" :disabled="idee.statut === 'cachee'" @click="reagir(idee, a.id)"><svg class="animal" aria-hidden="true" viewBox="0 0 128 128"><use :href="'#if-' + a.id"></use></svg></button><button type="button" class="plus" :aria-expanded="ronde === idee.id" aria-label="Tous les animaux" title="Tous les animaux" :disabled="idee.statut === 'cachee'" @click="ronde = ronde === idee.id ? '' : idee.id"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"></path></svg></button><span v-if="idee.reactions" class="nombre"><span class="masque">Réactions : </span>{{ idee.reactions }}</span></div><div v-if="ronde === idee.id" class="ronde" role="group" aria-label="Les douze animaux" @keydown.esc="ronde = ''"><button v-for="a in ANIMAUX" :key="a.id" type="button" :aria-pressed="idee.mien === a.id" @click="reagir(idee, a.id)"><svg class="animal" aria-hidden="true" viewBox="0 0 128 128"><use :href="'#if-' + a.id"></use></svg>{{ a.nom }}</button></div></div><div class="partage-idee"><button type="button" class="bouton contour" @click="partager(idee)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M4 4h16v16H4zM8 8h8M8 12h8M8 16h4"></path></svg>{{ memoire.fil.includes(idee.id) ? 'Sur mon fil ✓' : 'Partager sur mon fil' }}</button><a v-for="r in reseaux(idee).slice(0, 2)" :key="r.id" class="rond-reseau" :href="r.lien" target="_blank" rel="noopener" :aria-label="'Partager sur ' + r.nom" :title="r.nom"><span class="logo-reseau" aria-hidden="true" v-html="r.logo"></span></a><button type="button" class="rond-reseau" aria-label="Autres réseaux" title="Autres réseaux" @click="partager(idee)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 15V3M7 8l5-5 5 5M5 13v7h14v-7"></path></svg></button></div><p class="signaler-idee"><button type="button" class="lien" @click="signaler(idee)">Signaler cette idée</button><button v-if="estAdmin" type="button" class="lien" @click="cacher(idee, true)">Cacher (urgence)</button></p>
            </template>
          </div>
          <p v-if="idee.statut !== 'cachee'" class="libre"><b>Cette idée est à tous.</b> Citoyen ou décideur, inspirez-vous-en, discrètement ou publiquement.<a v-if="contour(idee.territoire)" class="vers-obs" :href="lien('observatoire/pays/' + idee.territoire)" @click.prevent="ouvrirEtat(idee.territoire)"><img src="/ideaforces/images/icone-observatoire.svg" alt="" width="30" height="30"><span>Noter ce pays : <b>{{ idee.territoire }}</b></span></a></p>
          <div v-if="idee.statut !== 'cachee'" class="carte suites"><button type="button" class="bouton contour" @click="proposer({ titre: idee.titre, theme: idee.theme, sujet: idee.sujet, origine: idee.id, territoire: '' })">L’adapter chez moi</button><button type="button" class="bouton contour" @click="ajouterPoint(idee, 'aide')"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M7 13V7.500a1.500 1.500 0 0 1 3 0V11V5a1.500 1.500 0 0 1 3 0v6V6.500a1.500 1.500 0 0 1 3 0V13v-2.500a1.500 1.500 0 0 1 3 0V15c0 4-2.500 6-6 6-4 0-5.500-2-8.500-6.500a1.500 1.500 0 0 1 2.500-1.500z"></path></svg>Je peux aider</button><p v-if="variantesDe(idee).length" class="discret">{{ accorder(variantesDe(idee).length, 'variante') }} : <template v-for="(v, n) in variantesDe(idee)" :key="v.id"><template v-if="n">, </template><a :href="lien('idee/' + v.id)" @click.prevent="aller('idee/' + v.id)">{{ v.titre }}</a></template></p></div>
          <div v-if="idee.statut !== 'cachee'" class="carte debat">
            <h2>{{ paroles(idee).length ? 'La palabre' : 'Ouvrez la palabre' }}</h2>
            <p v-for="(c, n) in paroles(idee)" :key="n" class="commentaire"><b>{{ c.auteur }}</b><span v-if="c.force === 'aide'" class="etiquette-nous">Peut aider</span><button type="button" class="lien" @click="signaler({ id: c.id, titre: c.texte })">Signaler</button><br>{{ c.texte }}</p>
            <form @submit.prevent="commenter(idee)"><input v-model.trim="texteCommentaire" required maxlength="300" aria-label="Votre commentaire" placeholder="Votre commentaire"><button type="submit" class="bouton plein" aria-label="Envoyer">→</button></form>
          </div>
        </aside>
      </div>

      <!-- ===== Résultats ===== -->
      <section v-if="page === 'resultats' || (theme && onglet === 'resultats')" aria-label="Résultats">
        <div v-if="listeResultats.length" class="resultats">
          <article v-for="r in listeResultats" :key="r.question" :class="r.type.toLowerCase() + '-fini'">
            <p class="periode"><span class="genre" :class="r.type.toLowerCase()">{{ r.type }}</span><span>{{ r.periode }}</span></p>
            <div class="coeur">
              <p v-if="r.favorables" class="anneau" :style="{ '--part': r.favorables + '%' }"><b>{{ r.favorables }}<small> %</small></b><span>pour</span></p>
              <img v-else src="/ideaforces/images/podium.svg" alt="" width="84" height="84">
              <div><h2>{{ r.question }}</h2><p v-if="r.resultat" class="gagnante"><span>Idée gagnante</span><b>{{ r.resultat }}</b></p><p v-if="r.participants" class="discret">{{ r.participants.toLocaleString('fr-FR') }} participants · {{ r.idees }} idées</p><p v-else class="discret">Votez jusqu’à dimanche.</p></div>
            </div>
            <p class="bas"><span class="suite">{{ r.suite }}</span><button type="button" class="rond-lien" :aria-label="'Relayer : ' + r.question" title="Relayer" @click="relayerPage(r.question, 'resultats', r.theme, r.type)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 15V3M7 8l5-5 5 5M5 13v7h14v-7"></path></svg></button><button type="button" class="rond-lien" :aria-label="'Idées sur ce thème : ' + r.question" title="Les idées liées" @click="versIdees([r.theme])"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M9 18h6M10 21h4M12 3a6 6 0 0 1 4 10.500c-.8.800-1 1.500-1 2.500H9c0-1-.2-1.700-1-2.500A6 6 0 0 1 12 3z"></path></svg></button><button v-if="r.regions" type="button" class="bouton contour" @click="ouvrirRegions(r)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="ICONES.carte"></path></svg>Voir la carte</button><button v-if="r.ouvert" type="button" class="bouton plein" @click="aller('concours', {})">Participer</button></p>
          </article>
        </div>
        <div v-else class="vide"><p class="serif">Pas encore de résultat pour ce thème.</p><button type="button" class="bouton plein" @click="onglet = 'idees'">Voir les idées</button></div>
      </section>

      <!-- ===== Carte ===== -->
      <template v-if="page === 'carte'">
        <h1 class="masque" tabindex="-1">Les idées sur la carte</h1>
        <div class="vue-carte" :class="{ geante: grandeCarte }">
          <div class="carte fond-carte">
            <p class="bilan"><strong>{{ territoiresActifs }}</strong> territoires · <strong>{{ publiees.length }}</strong> idées</p>
            <button type="button" class="agrandir" :aria-pressed="grandeCarte" @click="grandeCarte = !grandeCarte"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="grandeCarte ? 'M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5' : 'M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5'"></path></svg>{{ grandeCarte ? 'Réduire' : 'Agrandir' }}</button>
            <div class="cadre-carte">
            <svg viewBox="376 345 284 228" role="group" aria-label="Carte de l’Afrique : choisissez un pays">
              <path v-for="t in TRACES_NEUTRES" :key="t" :d="t" class="neutre"><title>Sahara occidental</title></path>
              <g v-for="p in carte" :key="p.code" role="button" tabindex="0" :aria-label="p.nom + ', ' + accorder(p.nombre, 'idée')" :aria-pressed="paysCarte === p.nom" @click="choisirPays(p.nom)" @dblclick="ouvrirPays(p.nom)" @keydown.enter="paysCarte === p.nom ? ouvrirPays(p.nom) : choisirPays(p.nom)" @keydown.space.prevent="choisirPays(p.nom)">
                <title>{{ p.nom }} : {{ p.nombre }}</title>
                <circle v-if="p.ile" class="mer" :cx="p.ile.x" :cy="p.ile.y" :r="p.ile.rayon"></circle>
                <path :d="p.trace" :class="[p.classe, { ile: p.ile }]" :transform="p.agrandi"></path>
                <text v-if="p.ile" :x="p.ile.tx" :y="p.ile.ty" :text-anchor="p.ile.ancre">{{ p.nom }}</text>
              </g>
            </svg>
            </div>
            <p class="legende"><strong>Idées publiées</strong><span><i class="choisi"></i>Sélectionné</span><span v-for="s in SEUILS_CARTE" :key="s.classe"><i :class="s.classe"></i>{{ s.libelle }}</span></p>
          </div>
          <div class="cote-carte">
            <div class="recherche petite" role="search"><label><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"></circle><path d="M20 20l-4-4"></path></svg><input v-model="motPays" type="search" aria-label="Pays ou région" placeholder="Pays ou région"></label></div>
            <div class="rangee serree"><select v-model="region" aria-label="Région"><option value="">Toutes les régions</option><option v-for="r in REGIONS" :key="r.nom" :value="r.nom">{{ r.nom }}</option></select><button type="button" class="bouton neutre" @click="reinitialiser">Réinitialiser</button></div>
            <div v-if="paysCarte" class="pays-choisi" aria-live="polite">
              <h2>{{ paysCarte }}</h2>
              <p>{{ ideesPays.length ? accorder(ideesPays.length, 'idée') : 'Pas encore d’idée. La vôtre ?' }}</p>
              <div v-if="themesPays.length" class="etiquettes"><a v-for="t in themesPays" :key="t.id" :href="lien('theme/' + t.id)" @click.prevent="aller('idees', { territoire: paysCarte, theme: t.id })">{{ t.nom }}</a></div>
              <div class="rangee"><button v-if="ideesPays.length" type="button" class="bouton ocre" @click="ouvrirPays(paysCarte)">Voir les idées</button><button type="button" class="bouton" :class="ideesPays.length ? 'contour-clair' : 'ocre'" @click="proposer({ territoire: paysCarte })">+ Idée ici</button></div>
            </div>
            <div v-else-if="trouves.length" class="carte"><div class="etiquettes"><button v-for="p in trouves" :key="p.code" type="button" class="puce" :class="{ offert: p.nombre }" @click="choisirPays(p.nom)">{{ p.nom }}{{ p.nombre ? ' · ' + p.nombre : '' }}</button></div></div>
            <p v-else class="carte geste"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M9 11V5a2 2 0 0 1 4 0v5l5 1.500c1.500.5 2 1.500 1.700 3L18.500 21H10l-5-6c-1-1.500 1-3 2.500-1.800z"></path></svg><span><strong>Cliquez</strong> pour choisir un pays.<br><strong>Double-cliquez</strong> pour lire ses idées.</span></p>
            <div v-if="publiees.some((i) => estLarge(i.territoire))" class="carte diasporas"><h2>À grande échelle</h2><div class="etiquettes"><button v-for="t in [...new Set(publiees.map((i) => i.territoire).filter(estLarge))]" :key="t" type="button" class="puce offert" @click="aller('idees', { territoire: t })">{{ t }}</button></div></div>
            <div class="carte diasporas"><h2>Diasporas et afrodescendants</h2><div class="etiquettes"><button v-for="d in horsAfrique" :key="d.nom" type="button" class="puce" :class="{ offert: d.nombre }" :aria-pressed="paysCarte === d.nom" @click="choisirPays(d.nom)">{{ d.nom }}{{ d.nombre ? ' · ' + d.nombre : '' }}</button></div></div>
          </div>
        </div>
      </template>

      <!-- ===== Consultation du mois ===== -->
      <div v-if="page === 'consultation' && contenu.consultation" class="page-avis">
        <div class="question"><p>Consultation du mois</p><h1 tabindex="-1">{{ contenu.consultation.question }}</h1><p class="delai"><b>{{ joursMois }}</b> {{ joursMois > 1 ? 'jours restants' : 'jour restant' }}</p></div>
        <div v-if="memoire.avis" class="carte reponse"><p class="serif">Merci ! Vous avez choisi « {{ memoire.avis.choix }} ».</p><p>Le résultat sera publié en pourcentage le {{ dateLongue(finMois) }}.</p><div class="rangee"><button type="button" class="bouton contour" @click="choixAvis = memoire.avis.choix; texteAvis = memoire.avis.texte; memoire.avis = ''">Changer mon avis</button><a class="bouton plein" :href="lien('resultats')" @click.prevent="aller('resultats')">Voir les derniers résultats</a></div>
          <div class="autres-avis"><h2>Soutenez les meilleurs avis</h2><p v-for="a in avisDesAutres" :key="a.id"><span class="portrait" aria-hidden="true">{{ initiales(a.auteur) }}</span><span><b>{{ a.texte }}</b><br><span class="discret">{{ a.auteur }} · {{ a.pays }} · {{ a.choix }}</span></span><button type="button" :aria-pressed="a.soutenu" @click="basculer('soutient', a)">{{ a.soutenu ? 'Soutenu' : 'Soutenir' }} · {{ a.votes }}</button></p></div></div>
        <form v-else class="carte reponse" @submit.prevent="donnerAvis">
          <div class="choix-avis" role="radiogroup" aria-label="Votre réponse"><label v-for="c in contenu.consultation.choix" :key="c"><input v-model="choixAvis" type="radio" name="avis" :value="c" required><span>{{ c }}</span></label></div>
          <label class="champ">Pourquoi ? <textarea v-model.trim="texteAvis" required rows="3" maxlength="600" placeholder="Votre avis, en quelques mots"></textarea></label>
          <label class="accord-photo"><input v-model="photoAvis" type="checkbox"><span>Si mon avis est dans les 3 premiers, affichez ma photo 3 jours.</span></label>
          <button type="submit" class="bouton grand vert">Donner mon avis</button>
        </form>
      </div>

      <section v-if="page === 'consultation' && contenu.consultation" class="suite-avis">
        <div class="titre-bas"><h2>Passez de l’avis à l’idée</h2><button type="button" class="bouton contour relais" @click="relayerPage(contenu.consultation.question, 'consultation', contenu.consultation.theme, 'Consultation du mois')"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 15V3M7 8l5-5 5 5M5 13v7h14v-7"></path></svg>Relayer</button></div>
        <div class="liees"><a v-for="i in ideesLiees([contenu.consultation.theme, 'communes', 'environnement']).slice(0, 2)" :key="i.id" :href="lien('idee/' + i.id)" @click.prevent="aller('idee/' + i.id)"><small>Une idée sur ce thème</small><strong>{{ i.titre }}</strong><span>{{ accorder(i.soutiens, 'soutien') }}</span></a>
          <button type="button" @click="proposer({ theme: contenu.consultation.theme, titre: (memoire.avis ? memoire.avis.texte : texteAvis).slice(0, 140) })"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M9 18h6M10 21h4M12 3a6 6 0 0 1 4 10.500c-.8.800-1 1.500-1 2.500H9c0-1-.2-1.700-1-2.500A6 6 0 0 1 12 3z"></path></svg><strong>{{ memoire.avis ? 'Faire de mon avis une idée' : 'Proposer mon idée' }}</strong><span>{{ memoire.avis ? 'Votre texte est déjà copié.' : 'Une phrase suffit.' }}</span></button></div>
      </section>

      <!-- ===== Récompenses : le podium, puis les cadeaux des sponsors ===== -->
      <div v-if="page === 'recompenses'" class="palmares">
        <section class="scene">
          <div class="tete-scene"><div><h1 tabindex="-1">Les 3 meilleurs votes</h1><p>{{ podium.question }}</p></div>
            <div class="volets" role="group" aria-label="Podium"><button type="button" :aria-pressed="podiumVu === 'concours'" @click="podiumVu = 'concours'">Concours</button><button type="button" :aria-pressed="podiumVu === 'consultation'" @click="podiumVu = 'consultation'">Consultation</button></div></div>
          <ol class="podium"><li v-for="(g, n) in podium.places" :key="podiumVu + n" :class="'rang-' + (n + 1)">
            <span class="photo"><svg v-if="!n" class="couronne" aria-hidden="true" viewBox="0 0 48 30"><path d="M4 26L1 7l12 8L24 1l11 14 12-8-3 19z"></path></svg><img v-if="g.photo" :src="g.photo" :alt="'Photo de ' + g.auteur"><b v-else aria-hidden="true">?</b></span>
            <strong>{{ g.auteur || 'Et si c’était vous ?' }}</strong><small>{{ g.pays || '&nbsp;' }}</small>
            <div class="marche"><b>{{ n + 1 }}</b><span v-if="g.votes">{{ g.votes }} votes</span></div><p>{{ g.texte }}</p>
          </li></ol>
          <p class="quand">{{ podium.quand }}</p>
        </section>
        <section class="cadeaux">
          <h2>Les cadeaux des sponsors</h2>
          <button v-for="r in recompenses" :key="r.id" type="button" class="cadeau" @click="ouvrirCible(r.cible)"><img src="/ideaforces/images/cadeau.svg" alt="" width="54" height="54"><span><b>{{ r.lot }}</b><span>{{ r.sponsor }}</span><small :style="{ '--teinte': themeCible(r.cible).couleur }"><i></i>{{ nomCible(r.cible) }}</small></span><em v-if="r.etat" :class="r.etat">{{ r.etat === 'remis' ? 'Remis ✓' : 'Promis' }}</em></button>
          <div class="devenir"><p><b>Vous êtes une entreprise, une fondation ?</b><br>Choisissez un défi et offrez une récompense. Elle est annoncée tout de suite. Le gagnant confirme quand il l’a reçue.</p><button type="button" class="bouton grand ocre" @click="offrir()">Devenir sponsor</button></div>
        </section>
      </div>

      <!-- ===== Outils ===== -->
      <div v-if="page === 'outils'" class="grille-outils">
        <a v-for="o in OUTILS" :key="o.nom" :href="o.lien" target="_blank" rel="noopener"><span class="carreau"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="o.icone"></path></svg></span><strong>{{ o.nom }}</strong><span>{{ o.texte }}</span></a>
        <a class="grand-outil" :href="lien('observatoire')" @click.prevent="aller('observatoire')"><span class="carreau"><img src="/ideaforces/images/icone-observatoire.svg" alt="" width="46" height="46"></span><strong>Observatoire de l’intégration africaine</strong><span>Indices, rapports et données ouvertes</span></a>
      </div>

      <!-- ===== Observatoire ===== -->
      <template v-if="page === 'observatoire'">
        <div v-if="volet === 'espace'" class="bandeau nuit">
          <span class="carreau"><img :src="'/ideaforces/images/' + indice.image + '.svg'" alt="" width="46" height="46"></span>
          <div class="titre"><h1 tabindex="-1">{{ indice.nom }}</h1><p>{{ indice.dimensions.map((d) => d.court).join(' · ') }}</p></div>
        </div>
        <div v-else class="bandeau nuit">
          <span class="carreau"><img src="/ideaforces/images/icone-observatoire.svg" alt="" width="46" height="46"></span>
          <div class="titre"><h1 tabindex="-1">Observatoire de l’intégration africaine</h1><p>Application effective de la ZLECAf, mobilité, diasporas, textes juridiques : mesurés et rendus visibles.</p></div>
        </div>
        <nav v-if="!['pays', 'espace'].includes(volet)" class="onglets" aria-label="Observatoire"><button v-for="v in VOLETS_OBSERVATOIRE" :key="v.id" type="button" :aria-pressed="volet === v.id" @click="aller('observatoire/' + v.id)"><img :src="'/ideaforces/images/obs-' + v.id + '.svg'" alt="" width="44" height="44">{{ v.nom }}</button></nav>

        <section v-if="volet === 'indice'" class="portes">
          <a v-for="x in INDICES" :key="x.id" class="porte" :href="lien('observatoire/' + x.id)" @click.prevent="aller('observatoire/' + x.id)">
            <span class="porte-image"><img :src="'/ideaforces/images/' + x.image + '.svg'" alt="" width="104" height="104"></span>
            <span class="porte-texte"><strong>{{ x.nom }}</strong><span>Noté par les usagers dès maintenant. Indice des experts : {{ PREMIER_INDICE }}</span><em>Voir les pays <svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12h14M13 6l6 6-6 6"></path></svg></em></span>
          </a>
        </section>
        <section v-if="volet === 'indice'" class="agir-obs"><h2>À vous</h2><div><button type="button" @click="ouvrirListe('etat')"><img src="/ideaforces/images/icone-explorer.svg" alt="" width="52" height="52"><span><strong>Je note un pays</strong>Sept points, de 1 à 5.</span><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12h14M13 6l6 6-6 6"></path></svg></button><button type="button" @click="aller('observatoire/barometre')"><img src="/ideaforces/images/obs-barometre.svg" alt="" width="52" height="52"><span><strong>Je réponds au baromètre</strong>Trois questions.</span><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12h14M13 6l6 6-6 6"></path></svg></button><button type="button" @click="aller('consultation')"><img src="/ideaforces/images/icone-participer.svg" alt="" width="52" height="52"><span><strong>Je donne mon avis</strong>La consultation du mois.</span><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12h14M13 6l6 6-6 6"></path></svg></button><button type="button" @click="aller('concours', {})"><img src="/ideaforces/images/podium.svg" alt="" width="52" height="52"><span><strong>Je participe au concours</strong>Une récompense à gagner.</span><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12h14M13 6l6 6-6 6"></path></svg></button><button type="button" @click="aller('observatoire/rapports')"><img src="/ideaforces/images/obs-rapports.svg" alt="" width="52" height="52"><span><strong>Je contribue à une étude</strong>Un témoignage, un chiffre.</span><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12h14M13 6l6 6-6 6"></path></svg></button><button type="button" @click="proposer()"><img src="/ideaforces/images/ampoule.svg" alt="" width="52" height="52"><span><strong>Je propose une idée</strong>Pour un pays ou pour tous.</span><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12h14M13 6l6 6-6 6"></path></svg></button></div></section>

        <!-- L'espace d'un indice : la carte, la liste, la méthode -->
        <section v-if="volet === 'espace'" class="bloc">
          <div class="rangee filtres outils-liste"><button type="button" class="bouton contour" @click="aller('observatoire')"><img src="/ideaforces/images/obs-indice.svg" alt="" width="24" height="24">Les indices</button>
            <div class="volets" role="group" aria-label="Affichage"><button type="button" :aria-pressed="vueIndice === 'carte'" @click="vueIndice = 'carte'"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="ICONES.carte"></path></svg>Carte</button><button type="button" :aria-pressed="vueIndice === 'liste'" @click="vueIndice = 'liste'"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="ICONES.sujets"></path></svg>Liste</button></div>
            <select v-model="regionIndice" aria-label="Région"><option value="">Toutes les régions</option><option v-for="r in REGIONS" :key="r.nom" :value="r.nom">{{ r.nom }}</option></select><button type="button" class="bouton contour" @click="fenetre = 'methode'">Méthodologie</button>
            <button v-if="vueIndice === 'carte'" type="button" class="autre-indice" @click="aller('observatoire/' + autreIndice.id)"><img :src="'/ideaforces/images/' + autreIndice.image + '.svg'" alt="" width="30" height="30">{{ autreIndice.court }}<svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12h14M13 6l6 6-6 6"></path></svg></button>
            <div v-if="vueIndice === 'liste' && nombrePages > 1" class="pager" role="group" aria-label="Pages"><button type="button" aria-label="Page précédente" :disabled="numero === 1" @click="changerRang(-1)">‹</button><span>{{ numero }} / {{ nombrePages }}</span><button type="button" aria-label="Page suivante" :disabled="numero === nombrePages" @click="changerRang(1)">›</button></div></div>
          <div v-if="vueIndice === 'carte'" class="carte-indice" :class="{ geante: grandeCarte }">
            <div class="carte fond-carte"><button type="button" class="agrandir" :aria-pressed="grandeCarte" @click="grandeCarte = !grandeCarte"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="grandeCarte ? 'M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5' : 'M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5'"></path></svg>{{ grandeCarte ? 'Réduire' : 'Agrandir' }}</button><div class="cadre-carte"><svg viewBox="376 345 284 228" role="group" :aria-label="indice.nom + ' : choisissez un État'">
              <path v-for="t in TRACES_NEUTRES" :key="t" :d="t" class="neutre"><title>Sahara occidental</title></path>
              <g v-for="p in carte" :key="p.code" role="link" tabindex="0" :aria-label="p.nom" :opacity="etatsIndice.includes(p.nom) ? 1 : .25" @click="ouvrirEtat(p.nom)" @keydown.enter="ouvrirEtat(p.nom)" @mouseenter="survol = p.nom" @mouseleave="survol = ''" @focus="survol = p.nom" @blur="survol = ''">
                <circle v-if="p.ile" class="mer" :cx="p.ile.x" :cy="p.ile.y" :r="p.ile.rayon"></circle>
                <path :d="p.trace" :class="{ ile: p.ile }" :transform="p.agrandi" :fill="couleurNote(p.nom)"></path>
                <text v-if="p.ile" :x="p.ile.tx" :y="p.ile.ty" :text-anchor="p.ile.ancre">{{ p.nom }}</text>
              </g>
            </svg></div>
              <div class="cle-indice" role="group" aria-label="Légende"><b>Légende</b><span>Note des usagers, sur 5</span><span v-for="(p, n) in PALIERS_INDICE" :key="p.min"><i :style="{ background: p.couleur }"></i>{{ ['3,8 à 5', '2,5 à 3,7', '1,3 à 2,4', 'moins de 1,3'][n] }}</span><span><i style="background: #EAD3BF"></i>Pas assez d’avis</span></div>
            </div>
            <div class="guide-carte">
              <svg v-if="survol && contour(survol)" v-bind="{ viewBox: contour(survol).cadre }" class="silhouette-guide" aria-hidden="true"><path :d="contour(survol).trace"></path></svg><img v-else class="silhouette-guide" src="/ideaforces/images/icone-explorer.svg" alt="" width="120" height="120">
              <p class="serif" aria-live="polite">{{ survol || 'Choisissez un État' }}</p>
              <p>{{ survol ? (scoreDe(survol) === null ? 'Usagers : ' + noteIndice(survol).texte + ' / 5, ' + noteIndice(survol).avis + ' avis' : 'Score : ' + scoreDe(survol) + ' / 100') : 'Touchez un pays pour le noter' }}</p>
              <button type="button" class="champ-liste" :class="{ plein: '' }" aria-haspopup="dialog" aria-label="Choisir un État" @click="ouvrirListe('etat')"><i v-if="''" class="drapeau" :style="drapeau('')"></i><svg v-else class="trait globe" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c3 3 3.500 6 3.500 9s-.5 6-3.500 9c-3-3-3.500-6-3.500-9S9 6 12 3z"></path></svg><span>{{ '' || 'Choisir un État' }}</span><svg class="trait chevron" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 9l6 6 6-6"></path></svg></button>
            </div>
          </div>
          <table v-else class="indice">
            <thead><tr><th><span><img src="/ideaforces/images/icone-explorer.svg" alt="" width="46" height="46">État</span></th><th v-for="d in indice.dimensions" :key="d.id"><span><img :src="'/ideaforces/images/' + d.image + '.svg'" alt="" width="46" height="46">{{ d.nom }}</span></th><th class="score"><span><img src="/ideaforces/images/obs-indice.svg" alt="" width="46" height="46">Usagers, sur 5</span></th></tr></thead>
            <tbody><tr v-for="p in tranche" :key="p"><th scope="row"><a :href="lien('observatoire/pays/' + p)" @click.prevent="ouvrirEtat(p)">{{ p }}</a></th><td v-for="d in indice.dimensions" :key="d.id" :data-nom="d.court"><i role="img" :aria-label="'Usagers : ' + noteUsagers(p, [d]).texte + ' sur 5'"><i :style="{ width: (noteUsagers(p, [d]).moyenne || 0) * 20 + '%' }"></i></i></td><td class="score"><b>{{ noteIndice(p).texte }}</b></td></tr></tbody>
          </table>
        </section>

        <!-- La page d'un État -->
        <section v-if="volet === 'pays'" class="bloc fiche-etat">
          <div class="rangee filtres"><button type="button" class="bouton contour" @click="vueIndice = 'carte'; aller('observatoire/' + indice.id)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="ICONES.carte"></path></svg>Tous les pays</button><button type="button" class="champ-liste" :class="{ plein: etatVu.nom }" aria-haspopup="dialog" aria-label="Changer d’État" @click="ouvrirListe('etat')"><i v-if="etatVu.nom" class="drapeau" :style="drapeau(etatVu.nom)"></i><svg v-else class="trait globe" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c3 3 3.500 6 3.500 9s-.5 6-3.500 9c-3-3-3.500-6-3.500-9S9 6 12 3z"></path></svg><span>{{ etatVu.nom || '' }}</span><svg class="trait chevron" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 9l6 6 6-6"></path></svg></button><button v-if="estAdmin" type="button" class="bouton ocre" @click="saisirNotes">Saisir les données</button>
            <button type="button" class="bouton contour relais" @click="relayerPage('La note de ' + etatVu.nom + ' par ses usagers', 'observatoire/pays/' + etatVu.nom, 'unite', 'Observatoire')"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 15V3M7 8l5-5 5 5M5 13v7h14v-7"></path></svg>Relayer</button><div class="pager" role="group" aria-label="États"><button type="button" :aria-label="'État précédent : ' + etatVu.avant" :title="etatVu.avant" @click="ouvrirEtat(etatVu.avant)">‹</button><button type="button" :aria-label="'État suivant : ' + etatVu.apres" :title="etatVu.apres" @click="ouvrirEtat(etatVu.apres)">›</button></div></div>
          <div class="etat">
            <div class="identite">
              <svg v-bind="{ viewBox: etatVu.cadre }" aria-hidden="true"><path :d="etatVu.trace"></path></svg>
              <h2>{{ etatVu.nom }}</h2><p>{{ etatVu.region }}</p>
              <div v-for="x in etatVu.indices" :key="x.id" class="note-globale"><p class="anneau" :style="{ '--part': (noteUsagers(etatVu.nom, x.dimensions).moyenne || 0) * 20 + '%' }"><b>{{ noteUsagers(etatVu.nom, x.dimensions).texte }}</b></p><p><b>{{ x.court }}</b><br>{{ accorder(noteUsagers(etatVu.nom, x.dimensions).avis, 'note') }} d’usagers<br><small>{{ x.score === null ? 'Indice des experts : ' + PREMIER_INDICE : 'Indice des experts : ' + x.score + ' / 100' }}</small></p></div>
              <button v-if="alertesEtat" type="button" class="alerte-etat" @click="voletEtat = 'documents'"><img src="/ideaforces/images/note-alerte.svg" alt="" width="30" height="30">{{ accorder(alertesEtat, 'alerte') }}</button>
            </div>
            <div class="dossier">
              <nav class="volets-pays" :aria-label="'Les données : ' + etatVu.nom">
                <p><svg v-bind="{ viewBox: etatVu.cadre }" aria-hidden="true"><path :d="etatVu.trace"></path></svg>{{ etatVu.nom }}</p>
                <button v-for="v in [{ id: 'indice', nom: 'Ses notes' }, { id: 'barometre', nom: 'Son baromètre' }, { id: 'documents', nom: 'Ses rapports et alertes', image: 'notes' }, { id: 'idees', nom: 'Ses idées et votes', image: 'comite' }]" :key="v.id" type="button" :aria-pressed="voletEtat === v.id" @click="voletEtat = v.id"><img :src="'/ideaforces/images/obs-' + (v.image || v.id) + '.svg'" alt="" width="34" height="34">{{ v.nom }}<em v-if="v.id === 'documents' && documentsEtat.length" :class="{ rouge: alertesEtat }">{{ documentsEtat.length }}</em></button>
              </nav>

              <p v-if="voletEtat === 'indice'" class="consigne-note"><b>Votre avis compte.</b> Touchez les perles pour noter, de 1 à 5.</p>
              <div v-if="voletEtat === 'indice'" class="deux-indices">
              <section v-for="x in INDICES" :key="x.id"><h3>{{ x.nom }}</h3>
              <article v-for="d in x.dimensions" :key="d.id" class="dimension"><span class="pastille"><img :src="'/ideaforces/images/' + d.image + '.svg'" alt="" width="40" height="40"></span><h4>{{ d.nom }}</h4><p v-if="etatVu.notes[d.id] !== undefined" class="rond-note" title="Indice des experts" :style="{ '--part': etatVu.notes[d.id] + '%' }" :aria-label="etatVu.notes[d.id] + ' sur 100'"><b>{{ etatVu.notes[d.id] }}</b></p><div class="usagers"><span class="perles-note" role="group" :aria-label="'Votre note : ' + d.nom"><button v-for="n in 5" :key="n" type="button" :class="{ pleine: n <= (maNote(etatVu.nom, d) || Math.round(noteUsagers(etatVu.nom, [d]).moyenne || 0)), mienne: maNote(etatVu.nom, d) }" :aria-pressed="maNote(etatVu.nom, d) === n" :aria-label="n + ' sur 5'" @click="noter(etatVu.nom, d, n)"></button></span><span class="moyenne"><b>{{ noteUsagers(etatVu.nom, [d]).texte }}</b> / 5 · {{ noteUsagers(etatVu.nom, [d]).avis }} avis</span><button type="button" class="lien vers-idees" @click="versIdees(d.themes, etatVu.nom)">{{ motIdees(d.themes, etatVu.nom) }}</button></div></article></section>
              </div>

              <div v-else-if="voletEtat === 'barometre'" class="barometre-etat">
                <div class="rangee filtres"><div class="volets themes-barometre" role="group" aria-label="Thème du baromètre"><button v-for="g in GROUPES_BAROMETRE" :key="g.id" type="button" :aria-pressed="groupeBarometre === g.id" @click="groupeBarometre = g.id"><img :src="'/ideaforces/images/' + g.image + '.svg'" alt="" width="30" height="30">{{ g.nom }}</button></div><p>{{ accorder(barometreEtat.total, 'réponse') }} · prochain point le {{ dateLongue(prochainPoint) }}</p><button type="button" class="bouton contour" @click="aller('observatoire/barometre')">Répondre</button></div>
                <div v-if="barometreEtat.assez" class="trois"><article v-for="s in barometreEtat.cartes" :key="s.id"><h4><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="s.icone"></path></svg>{{ s.nom }}</h4><p class="grand-chiffre"><b>{{ s.accord }}<small> %</small></b><span>d’accord<br>{{ etatVu.region }} : {{ s.region }} %</span></p>
                  <ol><li v-for="(b, n) in s.barres" :key="n" :class="{ oui: n > 2 }" :aria-label="'Note ' + (n + 1) + ' : ' + b.part + ' %'"><span>{{ b.part }} %</span><i :style="{ '--h': b.hauteur / 100 }"></i><b>{{ n + 1 }}</b></li></ol></article></div>
                <div v-else class="vide"><img src="/ideaforces/images/obs-barometre.svg" alt="" width="90" height="90"><p class="serif">Pas encore assez de réponses</p><p>{{ barometreEtat.total }} sur {{ MINIMUM_BAROMETRE }}. Répondez et invitez vos amis.</p></div>
              </div>

              <div v-else-if="voletEtat === 'documents'" class="documents">
                <div class="rangee filtres"><h3>Ce qui concerne directement : {{ etatVu.nom }}</h3><button v-if="estAdmin" type="button" class="bouton ocre" @click="fenetre = 'document'">+ Ajouter un document</button></div>
                <ul v-if="documentsEtat.length"><li v-for="d in documentsEtat" :key="d.id" :class="d.type.toLowerCase()"><img :src="'/ideaforces/images/' + { Alerte: 'note-alerte', Note: 'jeu-ratification', Rapport: 'obs-rapports' }[d.type] + '.svg'" alt="" width="46" height="46"><span><small>{{ d.type }}</small><b>{{ d.titre }}</b></span><a v-if="d.lien" class="bouton contour" :href="d.lien" target="_blank" rel="noopener">Ouvrir</a><button v-if="estAdmin" type="button" class="lien" @click="retirerDocument(d)">Retirer</button></li></ul>
                <p v-else class="calme"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM8 12.500l3 3 5-6"></path></svg><span><b>Aucune alerte publiée</b><br>Les rapports et notes sur ce pays paraîtront ici.</span></p>
                <h3>Pour tous les États</h3>
                <ul class="generaux"><li v-for="n in contenu.notes.filter((x) => x.type === 'Note')" :key="n.titre"><img :src="'/ideaforces/images/' + n.image + '.svg'" class="sombre" alt="" width="46" height="46"><span><small>Note</small><b>{{ n.titre }}</b></span></li><li v-for="x in OBSERVATOIRE.etudes.slice(1, 3)" :key="x.titre"><img src="/ideaforces/images/obs-rapports.svg" alt="" width="46" height="46"><span><small>Étude · à venir</small><b>{{ x.titre }}</b></span></li></ul>
              </div>

              <div v-else class="voix">
            <article><h3>La voix des citoyens</h3>
              <p class="bilan-etat"><span><b>{{ etatVu.idees.length }}</b> {{ etatVu.idees.length > 1 ? 'idées' : 'idée' }}</span><span><b>{{ etatVu.soutiens.toLocaleString('fr-FR') }}</b> soutiens</span></p>
              <a v-if="etatVu.phare" class="phare" :href="lien('idee/' + etatVu.phare.id)" @click.prevent="aller('idee/' + etatVu.phare.id)"><span>La plus soutenue</span><b>{{ etatVu.phare.titre }}</b></a><p v-else class="serif">Soyez la première voix.</p>
              <div class="rangee"><button v-if="etatVu.idees.length" type="button" class="bouton contour" @click="ouvrirPays(etatVu.nom)">Lire les idées</button><button type="button" class="bouton feu" @click="proposer({ territoire: etatVu.nom })">+ Idée ici</button></div></article>
            <article><h3>Les votes en {{ etatVu.region }}</h3><ul><li v-for="v in etatVu.votes" :key="v.question"><span>{{ v.question }}</span><b>{{ v.part }} %</b><i><i :style="{ width: v.part + '%' }"></i></i></li></ul></article>
          </div>
            </div>
          </div>
        </section>

        <section v-if="volet === 'barometre'" class="bloc">
          <div class="rangee filtres"><div class="volets themes-barometre" role="group" aria-label="Thème du baromètre"><button v-for="g in GROUPES_BAROMETRE" :key="g.id" type="button" :aria-pressed="groupeBarometre === g.id" @click="groupeBarometre = g.id"><img :src="'/ideaforces/images/' + g.image + '.svg'" alt="" width="30" height="30">{{ g.nom }}</button></div><p v-if="groupeBarometre === 'diasporas'">{{ GROUPES_BAROMETRE[1].aide }}</p></div>
          <form v-if="!barometreFait" class="barometre" @submit.prevent="repondreBarometre">
            <fieldset v-for="b in questionsBarometre" :key="b.id" class="carte"><legend class="masque">{{ b.nom }}</legend><h2><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="b.icone"></path></svg>{{ b.nom }}</h2><p>{{ b.question }}</p><div class="echelle"><label v-for="n in 5" :key="n"><input v-model="reponsesBarometre[b.id]" type="radio" :name="b.id" :value="n" required><span>{{ n }}</span></label></div><p class="discret bornes"><span>Pas du tout</span><span>Tout à fait</span></p></fieldset>
            <button type="submit" class="bouton grand vert">Répondre au baromètre</button>
          </form>
          <p v-else class="deja"><b>Merci ! Vos réponses sont comptées.</b><button type="button" class="bouton contour" @click="refaireBarometre">Répondre à nouveau</button></p>
          <div class="stats">
            <div class="rangee filtres"><h2>Ce que disent les citoyens</h2><p>{{ accorder(statsBarometre[0].total, 'réponse') }} · ouvert toute l’année · prochain point le {{ dateLongue(prochainPoint) }}</p><select v-model="regionBarometre" aria-label="Réponses par région"><option value="">Toutes les régions</option><option v-for="r in REGIONS" :key="r.nom">{{ r.nom }}</option><option>Diasporas</option></select></div>
            <div class="trois"><article v-for="s in statsBarometre" :key="s.id"><h3>{{ s.nom }}</h3>
              <p class="grand-chiffre"><b>{{ s.accord }}<small> %</small></b><span>d’accord<br>Moyenne {{ s.moyenne }} / 5</span></p>
              <ol><li v-for="(b, n) in s.barres" :key="n" :class="{ oui: n > 2, moi: b.moi }" :aria-label="'Note ' + (n + 1) + ' : ' + b.part + ' %'"><span>{{ b.part }} %</span><i :style="{ '--h': b.hauteur / 100 }"></i><b>{{ b.moi ? 'Vous' : n + 1 }}</b></li></ol></article></div>
          </div>
        </section>

        <section v-if="volet === 'rapports'" class="rapports">
          <div class="rapport">
            <div class="couverture" aria-hidden="true"><img src="/ideaforces/images/icone-explorer.svg" alt="" width="84" height="84"><b>L’état de l’intégration africaine</b><span>AfricanS</span></div>
            <div><h2>Le rapport de l’année</h2><p>Le bilan et les recommandations aux États.</p>
              <div class="rangee"><button type="button" class="bouton plein" :aria-pressed="suivi(RAPPORT)" @click="suivre(RAPPORT)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 17V11a6 6 0 0 1 12 0v6l1.500 2h-15zM10 21.500h4"></path></svg>{{ suivi(RAPPORT) ? 'Vous serez prévenu' : 'Me prévenir' }}</button><a class="bouton contour" :href="LIENS.librafrica" target="_blank" rel="noopener">Librafrica</a></div></div>
          </div>
          <div class="etudes">
            <div class="rangee filtres"><h2>Études</h2><div class="volets" role="group" aria-label="Thème des études"><button v-for="t in ['', 'ZLECAf', 'Mobilité', 'Diasporas']" :key="t" type="button" :aria-pressed="typeEtude === t" @click="typeEtude = t">{{ t || 'Toutes' }}</button></div></div>
            <div class="grille-etudes">
              <article v-for="e in OBSERVATOIRE.etudes.filter((x) => !typeEtude || x.type === typeEtude)" :key="e.titre"><img :src="'/ideaforces/images/' + { ZLECAf: 'jeu-echanges', Mobilité: 'jeu-circulation', Diasporas: 'jeu-diasporas' }[e.type] + '.svg'" alt="" width="54" height="54"><div><span class="genre" :class="simplifier(e.type)">{{ e.type }}</span><h3>{{ e.titre }}</h3></div><p class="actions-etude"><button type="button" class="principal" @click="contribuer(e)">Contribuer<b v-if="contributionsDe(e.titre).length">{{ contributionsDe(e.titre).length }}</b></button><button type="button" :aria-pressed="suivi(e.titre)" :aria-label="'Me prévenir : ' + e.titre" @click="suivre(e.titre)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 17V11a6 6 0 0 1 12 0v6l1.500 2h-15zM10 21.500h4"></path></svg>{{ suivi(e.titre) ? 'Suivie' : 'Me prévenir' }}</button><button type="button" class=" relais" @click="relayerPage(e.titre, 'observatoire/rapports', THEMES_ETUDES[e.type][0], 'Étude')"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 15V3M7 8l5-5 5 5M5 13v7h14v-7"></path></svg>Relayer</button><button type="button" @click="versIdees(THEMES_ETUDES[e.type])"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M9 18h6M10 21h4M12 3a6 6 0 0 1 4 10.500c-.8.800-1 1.500-1 2.500H9c0-1-.2-1.700-1-2.500A6 6 0 0 1 12 3z"></path></svg>{{ motIdees(THEMES_ETUDES[e.type]) }}</button></p></article>
            </div>
          </div>
        </section>

        <section v-if="volet === 'notes'" class="bloc"><h2>Pour les États et l’Union africaine</h2><div class="notes"><article v-for="n in toutesNotes" :key="n.titre" :class="n.type.toLowerCase()"><div><span>{{ n.type }}</span><img :src="'/ideaforces/images/' + n.image + '.svg'" alt="" width="84" height="84"></div><h3>{{ n.titre }}</h3><p><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M4 20V10l8-6 8 6v10M2 20h20M9 20v-6h6v6"></path></svg>Pour : <b>{{ n.pour }}</b></p><div class="pied-note"><button type="button" class="lien relais" @click="relayerPage(n.titre, 'observatoire/notes', 'unite', 'Note de l’observatoire')"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 15V3M7 8l5-5 5 5M5 13v7h14v-7"></path></svg>Relayer</button><button type="button" class="lien" @click="versIdees(['circulation', 'diasporas'])"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M9 18h6M10 21h4M12 3a6 6 0 0 1 4 10.500c-.8.800-1 1.500-1 2.500H9c0-1-.2-1.700-1-2.500A6 6 0 0 1 12 3z"></path></svg>Les idées liées</button></div></article></div><p class="discret">Titres donnés à titre d’exemple.</p></section>

        <section v-if="volet === 'donnees'" class="bloc">
          <div class="rangee filtres"><h2>Téléchargement libre</h2><div class="recherche petite" role="search"><label><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"></circle><path d="M20 20l-4-4"></path></svg><input v-model="motDonnees" type="search" aria-label="Chercher un jeu de données" placeholder="Chercher un jeu de données"></label></div></div>
          <div class="jeux"><article v-for="d in jeux" :key="d.titre"><img :src="'/ideaforces/images/' + d.image + '.svg'" alt="" width="64" height="64"><div><h3>{{ d.titre }}</h3><p>{{ d.texte }}</p></div><p class="formats"><span v-for="f in d.formats" :key="f">{{ f }}</span><em>Bientôt</em></p></article><p v-if="!jeux.length">Aucun jeu de données trouvé.</p></div>
        </section>

        <section v-if="volet === 'comite'" class="bloc">
          <h2>Le comité directeur</h2>
          <div class="comite">
            <div v-for="m in comite" :key="m.id" class="carte"><img v-if="m.photo" class="portrait" :src="m.photo" alt=""><span v-else class="portrait" aria-hidden="true">{{ m.nom ? initiales(m.nom) : '?' }}</span><span class="qui"><b>{{ m.nom || 'À nommer' }}</b><br><span class="discret">{{ m.fonction }}</span></span><button v-if="estAdmin" type="button" class="bouton contour" :aria-label="(m.nom ? 'Modifier : ' : 'Nommer : ') + m.fonction" @click="ouvrirMembre(m)">{{ m.nom ? 'Modifier' : 'Nommer' }}</button></div>
            <button v-if="estAdmin" type="button" class="ajouter" @click="ouvrirMembre()">+ Ajouter un membre</button>
          </div>
          <h2>Contribuer</h2>
          <div class="contribuer">
            <a :href="LIENS.diapertise" target="_blank" rel="noopener" style="--teinte: #1C8C1C" class="motif-territoires"><img src="/ideaforces/images/agir-expert.svg" alt="" width="72" height="72"><span><b>Rejoindre les experts</b><br>Partagez votre savoir.</span><i aria-hidden="true">→</i></a>
            <button type="button" style="--teinte: #2B2D6E" class="motif-services" @click="proposer({ theme: 'diasporas' })"><img src="/ideaforces/images/jeu-diasporas.svg" alt="" width="72" height="72"><span><b>Raconter mon retour</b><br>Votre vécu aide les suivants.</span><i aria-hidden="true">→</i></button>
            <a :href="LIENS.goodways" target="_blank" rel="noopener" style="--teinte: #A74916" class="motif-gouvernance"><img src="/ideaforces/images/agir-pratique.svg" alt="" width="72" height="72"><span><b>Encourager une bonne pratique</b><br>Montrez ce qui marche.</span><i aria-hidden="true">→</i></a>
          </div>
        </section>
      </template>
    </div>
  </div>

  <p v-if="mode === 'demo'" class="discret pied">Idées, auteurs et chiffres donnés à titre d’exemple. <button type="button" class="lien" @click="effacerDemo">Remettre la démonstration à zéro</button><template v-if="connecte"> · <button type="button" class="lien" @click="admin = !admin">{{ admin ? 'Revenir à la vue du public' : 'Voir comme administrateur' }}</button></template></p>
  <p class="message" role="status"><span v-if="message" class="avis succes"><span>{{ message }}</span><button type="button" class="lien" @click="message = ''">Fermer</button></span></p>

  <!-- ===== Fenêtres ===== -->
  <dialog ref="boite" :class="'fen-' + fenetre" aria-labelledby="t-fenetre" @close="$refs.boite.open || fermer()">
    <div v-if="fenetre === 'aide'" class="accueil-guide">
      <div class="tete-guide"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="ICONES.idees"></path></svg><h2 id="t-fenetre" tabindex="-1">Ideaforces</h2><p>Un laboratoire d’intelligence collective pour l’Afrique</p><button type="button" class="croix" aria-label="Fermer" @click="fermer"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 5l14 14M19 5L5 19"></path></svg></button></div>
      <div class="ecran-guide" aria-live="polite">
        <div v-if="ecranAide === 0" class="avec-dessin"><p class="grand">L’Afrique regorge d’idées et de talents. <b>Ideaforces</b> est le lieu où l’on partage ses <b>idées</b> et ses <b>solutions</b> aux défis qui entravent le développement de l’Afrique.</p><img src="/ideaforces/images/mascotte.svg" alt="" width="160" height="320"></div>
        <div v-else-if="ecranAide === 1"><h3>Ideaforces ou Goodways ?</h3><div class="deux-lieux"><p class="ici"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="ICONES.idees"></path></svg><strong>Ideaforces</strong><b>Ce qu’il faut inventer</b><span>Un défi reste sans réponse. Vous proposez une idée, une solution nouvelle.</span><em>« Et si on… »</em></p><p><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12.500l4.500 4.500L19 7.500"></path></svg><strong>Goodways</strong><b>Ce qui marche déjà</b><span>Vous avez vu une bonne pratique. Vous la racontez pour qu’on la copie.</span><em>« Chez nous, on fait… »</em></p></div></div>
        <div v-else-if="ecranAide === 2"><h3>Ce que vous pouvez y faire</h3><ul class="gestes-guide"><li v-for="a in AIDE.gestes" :key="a.nom"><button type="button" @click="suivreAide(a.chemin)"><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="a.icone"></path></svg></i><span><b>{{ a.nom }}</b><br>{{ a.texte }}</span></button></li></ul></div>
        <div v-else-if="ecranAide === 3" class="avec-dessin"><div><h3>Une idée a six forces</h3><p class="grand">{{ FORCES.map((f) => f.nom.toLowerCase()).join(', ') }}.</p><p class="grand">Vous commencez. <b>La communauté ajoute ce qui manque</b>, et le dessin de l’idée grandit.</p><p class="source-guide">Une seule ligne relie tous les points, comme les <i>sona</i> tracés dans le sable en Angola. <a href="https://ich.unesco.org/en/RL/sona-drawings-and-geometric-figures-on-sand-01994" target="_blank" rel="noopener">UNESCO, 2023 ↗</a></p></div><span class="dessin" v-html="dessinNu('sona', 6)"></span></div>
        <div v-else-if="ecranAide === 4"><h3>À qui servent ces idées ?</h3><ul class="gestes-guide publics"><li><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M4 21h16M6 21V10M18 21V10M10 21V10M14 21V10M3 10h18L12 4z"></path></svg></i><span><b>Gouvernants et élus</b><br>Des pistes venues du terrain.</span></li><li><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M4 11l4 9h8l4-9M8 11l4-8 4 8M3 11h18"></path></svg></i><span><b>Partis et candidats</b><br>De quoi nourrir un programme.</span></li><li><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M2 9l10-5 10 5-10 5zM6 11.500V17c3 2.500 9 2.500 12 0v-5.500M22 9v6"></path></svg></i><span><b>Écoles de gouvernance</b><br>Des cas réels à étudier.</span></li><li><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M4 5c3-1 6-1 8 1 2-2 5-2 8-1v14c-3-1-6-1-8 1-2-2-5-2-8-1zM12 6v14"></path></svg></i><span><b>Jeunes apprenants</b><br>Un sujet d’exposé, un premier projet.</span></li><li><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M8 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM16 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM2 20a6 6 0 0 1 12 0M14 15a6 6 0 0 1 8 5"></path></svg></i><span><b>Associations et ONG</b><br>Des actions prêtes à essayer.</span></li><li><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM16 16l5 5"></path></svg></i><span><b>Chercheurs et médias</b><br>Ce que les citoyens proposent.</span></li></ul><p class="libre"><b>Chaque idée est à tous.</b> Chacun s’en inspire librement, discrètement ou publiquement.</p></div>
        <div v-else><h3>Notre objectif</h3><ul class="gestes-guide seul"><li v-for="o in AIDE.objectifs" :key="o.fort"><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="o.icone"></path></svg></i><span><b>{{ o.fort }}</b> {{ o.suite }}</span></li></ul></div>
      </div>
      <div class="pied-guide"><div class="pastilles-guide"><button v-for="n in 6" :key="n" type="button" :aria-label="'Écran ' + n + ' sur 6'" :aria-current="n - 1 === ecranAide ? 'step' : null" @click="ecranAide = n - 1"></button></div><button v-if="ecranAide === 5" type="button" class="bouton contour grand" @click="fermer">J’ai compris</button><button v-if="ecranAide < 5" type="button" class="bouton plein grand" @click="ecranAide++"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12h14M13 6l6 6-6 6"></path></svg>Suivant</button><button v-else type="button" class="bouton plein grand" @click="suivreAide('')">Proposer une idée</button></div>
    </div>

    <form v-else-if="fenetre === 'idee'" class="lancement" @submit.prevent="etapeSuivante">
      <!-- À gauche, le dessin de l'idée grandit à chaque force. -->
      <div class="atelier" :class="'eclat-' + etape">
        <p>Proposer une idée</p>
        <ol :aria-label="'Étape ' + etape + ' sur 3'"><li v-for="(nom, n) in ['Le défi', 'L’idée', 'Ses forces']" :key="nom" :class="{ passe: n + 1 < etape }" :aria-current="n + 1 === etape ? 'step' : null"><button type="button" :disabled="n + 1 >= etape" @click="etape = n + 1">{{ nom }}</button></li></ol>
        <div class="croissance"><span class="dessin" v-html="dessinNu(formulaire.titre || 'brouillon', forcesFormulaire)"></span><p aria-live="polite"><b>{{ forcesFormulaire }}</b> {{ forcesFormulaire > 1 ? 'forces' : 'force' }} sur 6</p></div>
      </div>
      <div class="formulaire">
      <div class="tete"><h2 id="t-fenetre" tabindex="-1">{{ { 1: 'De quoi s’agit-il ?', 2: formulaire.appel ? 'Votre question' : 'Votre idée', 3: 'Donnez-lui des forces' }[etape] }}</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <template v-if="etape === 1">
        <div v-if="agentOuvert && !agent.pret && !formulaire.corrige" class="agent" :aria-busy="agent.travaille">
          <img src="/ideaforces/images/ampoule.svg" alt="" width="64" height="64">
          <label><b>Racontez. L’agent remplit la fiche.</b><small>Votre texte passe par un service d’intelligence artificielle.</small><span class="avec-micro"><textarea v-model.trim="agent.texte" rows="3" maxlength="1500" placeholder="Le problème, le pays, ce que vous proposez…"></textarea><button type="button" class="dicter" :class="{ ecoute: ecoute === 'texte' }" :aria-label="ecoute === 'texte' ? 'Arrêter la dictée' : 'Dicter'" title="Dicter" @click.prevent="dicter('texte', 1500)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 15a3.500 3.500 0 0 0 3.500-3.500v-5a3.500 3.500 0 0 0-7 0v5A3.500 3.500 0 0 0 12 15zM5.500 11.500a6.500 6.500 0 0 0 13 0M12 18v3M8.500 21h7"></path></svg></button></span></label>
          <button type="button" class="bouton feu" :disabled="agent.travaille" @click="preparerFiche">{{ agent.travaille ? 'Je range vos mots…' : 'Remplir pour moi' }}</button>
        </div>
        <p v-if="agentOuvert && !agent.pret && !formulaire.corrige" class="ou-seul">Ou choisissez vous-même</p>
        <p v-if="agent.pret && !(formulaire.sujet && formulaire.territoire)" class="agent-pret" role="status"><b>Presque prêt.</b> Il manque {{ !formulaire.sujet && !formulaire.territoire ? 'le défi et le pays' : !formulaire.sujet ? 'le défi' : 'le pays' }}.</p>
        <p v-if="formulaire.concours && contenu.concours" class="avis">Concours de la semaine : {{ contenu.concours.question }}</p>
        <div v-if="!formulaire.theme" class="palette" role="group" aria-label="Choisir un thème"><div v-for="f in FAMILLES" :key="f.id" :style="{ '--teinte': f.couleur }"><h3>{{ f.nom }}</h3><button v-for="t in themesDe(f.id)" :key="t.id" type="button" @click="formulaire.theme = t.id"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="t.icone"></path></svg>{{ t.nom }}</button></div></div>
        <template v-else>
          <p class="theme-choisi" :class="'motif-' + themeDe(formulaire.theme).famille" :style="{ '--teinte': themeDe(formulaire.theme).couleur }"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="themeDe(formulaire.theme).icone"></path></svg><strong>{{ themeDe(formulaire.theme).nom }}</strong><button type="button" @click="formulaire.theme = ''">Changer</button></p>
          <div v-if="formulaire.theme !== 'autres'" class="champ"><span>Défi</span><button type="button" class="champ-liste" :class="{ plein: formulaire.sujet }" aria-haspopup="dialog" @click="ouvrirListe('defi')"><svg class="trait globe" aria-hidden="true" viewBox="0 0 24 24" v-html="iconeDefi({ titre: formulaire.sujet, theme: formulaire.theme })"></svg><span>{{ formulaire.sujet === NOUVEAU_SUJET ? 'Un nouveau défi' : formulaire.sujet || 'Choisir un défi' }}</span><svg class="trait chevron" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 9l6 6 6-6"></path></svg></button></div>
          <label v-if="formulaire.sujet === NOUVEAU_SUJET" class="nouveau">Votre nouveau défi <input v-model.trim="formulaire.nouveauSujet" required maxlength="120" placeholder="Ex. : Les coupures d’Internet pendant les examens"><span class="discret">Il paraît tout de suite. S’il plaît, il reste dans la liste.</span></label>
          <div class="deux lieu-idee">
            <div class="champ"><span>Pays ou territoire</span><button type="button" class="champ-liste" :class="{ plein: formulaire.territoire }" aria-haspopup="dialog" aria-label="Choisir un pays" @click="ouvrirListe('idee')"><i v-if="estLarge(formulaire.territoire)" class="carte-mini moyen" v-html="carteRegion(formulaire.territoire)"></i><i v-else-if="formulaire.territoire" class="drapeau" :style="drapeau(formulaire.territoire)"></i><svg v-else class="trait globe" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c3 3 3.500 6 3.500 9s-.5 6-3.500 9c-3-3-3.500-6-3.500-9S9 6 12 3z"></path></svg><span>{{ formulaire.territoire || 'Choisir un pays' }}</span><svg class="trait chevron" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 9l6 6 6-6"></path></svg></button></div>
            <div class="champ"><span>Vous proposez en tant que</span><button type="button" class="champ-liste plein" aria-haspopup="dialog" @click="ouvrirListe('auteur')"><svg class="trait globe" aria-hidden="true" viewBox="0 0 24 24"><path :d="typeFormulaire.icone"></path></svg><span>{{ formulaire.typeAutre && formulaire.type === 'autre' ? formulaire.typeAutre : typeFormulaire.nom }}</span><svg class="trait chevron" aria-hidden="true" viewBox="0 0 24 24"><path d="M6 9l6 6 6-6"></path></svg></button></div>
            <label><span>Ville ou quartier <span class="discret">(facultatif)</span></span><input v-model.trim="formulaire.lieu" maxlength="120"></label>
            
          </div>
          <div v-if="institution" class="officiel confirmee" :class="{ doute: institution.doute }"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="typeFormulaire.icone"></path></svg><p><b>{{ institution.nom }}</b><span v-if="institution.doute">À vérifier. {{ institution.doute }} Votre idée paraît quand même, avec cette mention.</span><span v-else>✓ Confirmée par @{{ institution.domaine }}, jusqu’au {{ dateLongue(new Date(institution.fin)) }} {{ new Date(institution.fin).getFullYear() }}</span></p><button type="button" class="lien" @click="quitterInstitution">Changer</button></div>
          <div v-else-if="typeFormulaire.institution" class="officiel" role="group" aria-label="Confirmer l’institution">
            <p><b>Parlez en son nom officiel.</b> Un code part à son courriel. Votre adresse reste cachée.</p>
            <template v-if="!officiel.envoye">
              <div class="deux"><label>Nom officiel <input v-model.trim="officiel.nom" maxlength="90" placeholder="Ex. : Mairie de…" @keydown.enter.prevent="demanderCode"></label><label>Courriel officiel <input v-model.trim="officiel.courriel" type="email" maxlength="120" autocomplete="email" placeholder="nom@ville.gouv.sn" @keydown.enter.prevent="demanderCode"></label></div>
              <button type="button" class="bouton contour" :disabled="envoi" @click="demanderCode">Recevoir le code</button>
            </template>
            <template v-else>
              <label>Le code reçu à {{ officiel.courriel }} <input ref="code" v-model.trim="officiel.code" class="code" inputmode="numeric" autocomplete="one-time-code" maxlength="6" placeholder="······" @keydown.enter.prevent="confirmerCode"></label>
              <p v-if="mode === 'demo'" class="discret">Démonstration : aucun courriel ne part. Le code est 123456.</p>
              <div class="rangee"><button type="button" class="bouton contour" :disabled="envoi" @click="confirmerCode">Confirmer</button><button type="button" class="lien" @click="Object.assign(officiel, { envoye: false, erreur: '' })">Changer d’adresse</button></div>
            </template>
            <p v-if="officiel.erreur" class="erreur" role="alert">{{ officiel.erreur }}</p>
            <p class="sans-code">Sans code, votre idée paraît sous « Citoyen ». En cas de doute, l’institution porte la mention « à vérifier ».</p>
          </div>
          <fieldset class="champ-force"><legend>Qui peut commencer ? <span class="discret">(facultatif)</span></legend><div class="echelles"><label v-for="e in ECHELLES" :key="e.id"><input type="checkbox" class="masque" :checked="formulaire.echelle === e.id" @change="formulaire.echelle = formulaire.echelle === e.id ? '' : e.id"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="e.icone"></path></svg><span>{{ e.nom }}</span></label></div></fieldset>
        </template>
      </template>
      <template v-if="etape === 2">
        <div v-if="agent.pret" class="agent-pret" role="status"><p><b>Fiche préparée avec vos mots.</b> Relisez et corrigez.</p><p class="trouve"><i v-if="estLarge(formulaire.territoire)" class="carte-mini" v-html="carteRegion(formulaire.territoire)"></i><i v-else class="drapeau mini" :style="drapeau(formulaire.territoire)"></i><span>{{ formulaire.territoire }} · {{ formulaire.sujet }}</span><button type="button" class="lien" @click="etape = 1">Changer</button></p><p v-if="agent.choix.length > 1" class="plutot"><span>Ou plutôt :</span><button v-for="t in agent.choix.filter((x) => x !== formulaire.sujet)" :key="t" type="button" @click="Object.assign(formulaire, { theme: sujetDe(t).theme, sujet: t })">{{ t }}</button></p></div>
        <p v-if="sujetDe(formulaire.sujet)" class="guide">{{ sujetDe(formulaire.sujet).question }}</p>
        <div class="deuxmodes" role="group" aria-label="Avec ou sans solution"><button type="button" :aria-pressed="!formulaire.appel" @click="formulaire.appel = false">J’ai une solution</button><button type="button" :aria-pressed="formulaire.appel" @click="formulaire.appel = true">J’ai seulement le problème</button></div>
        
        <label class="phrase">{{ formulaire.appel ? 'Votre question en une phrase' : 'Votre idée en une phrase' }} <span class="avec-micro"><input v-model.trim="formulaire.titre" required maxlength="140" :placeholder="formulaire.appel ? 'Comment…' : 'Je propose…'"><button type="button" class="dicter" :class="{ ecoute: ecoute === 'titre' }" :aria-label="ecoute === 'titre' ? 'Arrêter la dictée' : 'Dicter'" title="Dicter" @click.prevent="dicter('titre', 140)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 15a3.500 3.500 0 0 0 3.500-3.500v-5a3.500 3.500 0 0 0-7 0v5A3.500 3.500 0 0 0 12 15zM5.500 11.500a6.500 6.500 0 0 0 13 0M12 18v3M8.500 21h7"></path></svg></button></span><span class="discret compte">{{ formulaire.titre.length }} / 140</span></label>
        <p v-if="sansDictee" class="guide">Pour dicter, touchez le micro de votre clavier, puis parlez.</p>
        <div class="deux quatre">
        <label v-for="q in QUESTIONS.filter((x) => x.etape === 2 && x.id !== 'objectif' && !(formulaire.appel && x.id === 'solution'))" :key="q.id"><span>{{ q.nom }} <span v-if="!q.obligatoire" class="discret">(facultatif)</span></span><span class="avec-micro"><textarea v-model.trim="formulaire[q.id]" :required="q.obligatoire" rows="2" maxlength="1000"></textarea><button type="button" class="dicter" :class="{ ecoute: ecoute === q.id }" :aria-label="ecoute === q.id ? 'Arrêter la dictée' : 'Dicter'" title="Dicter" @click.prevent="dicter(q.id, 1000)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 15a3.500 3.500 0 0 0 3.500-3.500v-5a3.500 3.500 0 0 0-7 0v5A3.500 3.500 0 0 0 12 15zM5.500 11.500a6.500 6.500 0 0 0 13 0M12 18v3M8.500 21h7"></path></svg></button></span></label>
        <fieldset class="pour-qui"><legend>Pour qui ? <span class="discret">(facultatif)</span></legend><div class="choix"><label v-for="b in BENEFICIAIRES" :key="b"><input v-model="formulaire.pour" type="checkbox" :value="b"><span>{{ b }}</span></label></div></fieldset>
        <div class="champ-photo"><span>Une photo <span class="discret">(facultatif)</span></span>
          <p v-if="formulaire.image" class="choisie"><img :src="formulaire.image" alt="Photo choisie"><button type="button" class="bouton contour" @click="formulaire.image = ''">Retirer</button></p>
          <label v-else><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M4 7h4l2-3h4l2 3h4v13H4zM12 17a4 4 0 1 0 0-8 4 4 0 0 0 0 8z"></path></svg><span><b>Ajouter une photo</b><br>Ni nudité, ni insulte, ni moquerie d’une religion.</span><input type="file" class="masque" accept="image/jpeg,image/png,image/webp" @change="joindrePhoto"></label>
        </div>
        </div>
        <p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p>
      </template>
      <template v-if="etape === 3">
        <p class="guide-forces">Tout est facultatif. Ce qui manque, d’autres pourront l’ajouter.</p>
        <div class="deux quatre">
          <div class="champ-force"><span>Le premier pas : que faire dès lundi ?</span><label v-for="(p, n) in formulaire.pas" :key="n" class="etape-pas"><i>{{ n + 1 }}</i><input v-model.trim="formulaire.pas[n]" maxlength="200" :aria-label="'Étape ' + (n + 1)" :placeholder="n ? 'Et ensuite ?' : 'Réunir, demander, essayer…'"></label><button v-if="formulaire.pas.length < 10" type="button" class="lien" @click="formulaire.pas.push('')">+ Une étape</button></div>
          <fieldset class="champ-force"><legend>Le coût : que faut-il réunir ?</legend><div class="choix colonne"><label v-for="x in COUTS" :key="x"><input v-model="formulaire.cout" type="radio" name="cout" :value="x"><span>{{ x }}</span></label></div></fieldset>
          <fieldset v-if="exemplesFormulaire.length" class="champ-force"><legend>La preuve : une pratique vue sur Goodways</legend><div class="exemples"><label v-for="p in exemplesFormulaire" :key="p.id"><input type="checkbox" class="masque" :checked="formulaire.exemple === p.id" @change="formulaire.exemple = formulaire.exemple === p.id ? '' : p.id"><img :src="'/ideaforces/photos/' + p.id + '.webp'" alt=""><span><b>{{ p.titre }}</b><br>{{ p.lieu }}</span></label></div></fieldset>
          <label v-else class="champ-force"><span>La preuve : qu’est-ce qui montre que c’est possible ?</span><textarea v-model.trim="formulaire.exemple" rows="3" maxlength="300"></textarea></label>
          <label class="champ-force"><span>La limite : qu’est-ce qui peut mal tourner ?</span><textarea v-model.trim="formulaire.limite" rows="4" maxlength="400" placeholder="Une idée honnête est plus forte."></textarea></label>
        </div>
        <details class="plus-loin"><summary>Aller plus loin</summary>
        <label>L’objectif <textarea v-model.trim="formulaire.objectif" rows="2" maxlength="1000"></textarea></label>
        <label>Les personnes à réunir <input v-model.trim="formulaire.acteurs" maxlength="300" placeholder="Voisins, écoles, artisans…"></label>
        <fieldset><legend>Les outils d’AfricanS utiles</legend><div class="choix outillage"><label v-for="o in OUTILS" :key="o.nom"><input v-model="formulaire.outils" type="checkbox" :value="o.nom"><span><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="o.icone"></path></svg>{{ o.nom }}</span></label></div></fieldset>
        <label>Ce que chacun peut faire <textarea v-model.trim="formulaire.chacun" rows="2" maxlength="600"></textarea></label></details>
        <label class="case"><input v-model="formulaire.accord" type="checkbox" required><span>Je ne mets en cause aucune personne nommée.</span></label>
        <label v-if="formulaire.image" class="case"><input v-model="formulaire.imageSure" type="checkbox" required><span>Ma photo respecte chacun : ni nudité, ni insulte, ni moquerie d’une religion.</span></label>
        <label class="case"><input v-model="formulaire.fil" type="checkbox"><span>Relayer mon idée sur mon fil d’actualité.</span></label>
        <label v-if="formulaire.concours" class="case"><input v-model="formulaire.photo" type="checkbox"><span>Si je gagne, affichez ma photo 3 jours. <span class="discret">(facultatif)</span></span></label>
      </template>
      <div v-if="formulaire.theme" class="rangee pied-form"><button v-if="etape > 1" type="button" class="bouton contour" @click="etape--">Retour</button><button type="submit" class="bouton feu">{{ etape < 3 ? 'Continuer →' : formulaire.corrige ? 'Remettre mon idée en ligne' : 'Mettre mon idée en ligne' }}</button></div>
      </div>
    </form>

    <div v-else-if="fenetre === 'merci'" class="formulaire centre">
      <div class="carte-idee" :style="{ '--teinte': themeDe(cible.theme).couleur }"><span class="dessin" v-html="dessin(cible)"></span><strong>{{ cible.titre }}</strong></div><h2 id="t-fenetre">Votre idée a son dessin !</h2><p v-if="nbForces(cible) < 6">Il lui manque {{ manques(cible) }}. La communauté pourra l’aider.</p>
      <p><b>Elle est déjà en ligne.</b> Partagez-la pour ses premiers soutiens.</p>
      <div class="rangee"><button type="button" class="bouton plein" @click="partager(cible)">Partager mon idée</button><button type="button" class="bouton contour" @click="fermer(); aller('idee/' + cible.id)">La voir</button></div>
    </div>

    <form v-else-if="fenetre === 'point'" class="formulaire ajout-point" :style="{ '--teinte': themeDe(cible.theme).couleur }" @submit.prevent="envoyerPoint">
      <div class="tete"><h2 id="t-fenetre" tabindex="-1">{{ forceVue ? forceVue.nom : 'Je peux aider' }}</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <div class="avant-apres" aria-hidden="true"><span class="dessin" v-html="dessin(cible)"></span><template v-if="forceVue"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12h14M13 6l6 6-6 6"></path></svg><span class="dessin" v-html="dessinNu(cible.titre, nbForces(cible) + 1)"></span></template></div>
      <p class="discret">{{ cible.titre }}</p>
      <label>{{ forceVue ? forceVue.question : 'Que pouvez-vous apporter ?' }} <span class="avec-micro"><textarea v-model.trim="textePoint" required rows="3" maxlength="400" :placeholder="forceVue ? forceVue.aide : 'Du temps, un métier, un contact…'"></textarea><button type="button" class="dicter" :class="{ ecoute: ecoute === 'textePoint' }" :aria-label="ecoute === 'textePoint' ? 'Arrêter la dictée' : 'Dicter'" title="Dicter" @click.prevent="dicter('textePoint', 400)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 15a3.500 3.500 0 0 0 3.500-3.500v-5a3.500 3.500 0 0 0-7 0v5A3.500 3.500 0 0 0 12 15zM5.500 11.500a6.500 6.500 0 0 0 13 0M12 18v3M8.500 21h7"></path></svg></button></span></label>
      <template v-if="point === 'exemple' && pratiquesDe(cible.theme, cible.sujet).length"><p>Ou reliez une pratique vue sur Goodways :</p><div class="exemples"><button v-for="p in pratiquesDe(cible.theme, cible.sujet).slice(0, 3)" :key="p.id" type="button" @click="textePoint = p.titre + ', ' + p.lieu + '.'"><img :src="'/ideaforces/photos/' + p.id + '.webp'" alt=""><span><b>{{ p.titre }}</b><br>{{ p.lieu }}</span></button></div></template>
      <button type="submit" class="bouton plein grand">{{ forceVue ? 'Ajouter mon point' : 'Proposer mon aide' }}</button>
    </form>

    <div v-else-if="fenetre === 'pratique'" class="fiche-pratique"><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button>
      <figure><span class="tirage"><img :src="'/ideaforces/photos/' + cible.id + '.webp'" :alt="cible.alt"></span><figcaption>{{ cible.credit }}</figcaption></figure>
      <div class="corps"><p class="surtitre">{{ cible.lieu }}</p><h2 id="t-fenetre">{{ cible.titre }}</h2><p class="gros"><b>{{ cible.chiffre }}</b> {{ cible.legende }}</p><p>{{ cible.recit }}</p><p class="limite"><b>Sa limite.</b> {{ cible.limite }}</p><p class="discret">{{ cible.preuve }} · <a :href="cible.lien" target="_blank" rel="noopener">{{ cible.source }} ↗</a></p>
      <div class="rangee"><a class="bouton contour grand" :href="LIENS.goodways" target="_blank" rel="noopener">Voir sur Goodways ↗</a></div></div>
    </div>

    <div v-else-if="fenetre === 'sujet'" class="fiche-sujet" :style="{ '--teinte': themeDe(cible.theme).couleur }">
      <div class="haut" :class="'motif-' + themeDe(cible.theme).famille"><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button><p><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="themeDe(cible.theme).icone"></path></svg>{{ themeDe(cible.theme).nom }}</p><h2 id="t-fenetre">{{ cible.titre }}</h2></div>
      <div class="corps"><p v-if="cible.enjeu">{{ cible.enjeu }}</p><p v-if="cible.question" class="question">{{ cible.question }}</p><p v-if="cible.auteur" class="origine">Proposé par <b>{{ cible.auteur }}</b>, {{ cible.pays }}<template v-if="cible.avis"> · <b>{{ cible.part }} %</b> d’avis positifs sur {{ cible.avis }}</template><br><span class="discret">{{ cible.retour ? 'Très apprécié : il revient en vue cette semaine.' : cible.enVue ? cible.note + ' en vue.' : 'Sa semaine en vue est passée.' }}</span></p>
        <p v-if="lotDe(cible.titre)" class="gain"><img src="/ideaforces/images/cadeau.svg" alt="" width="44" height="44"><span><b>{{ lotDe(cible.titre).lot }}</b><br>Offert par {{ lotDe(cible.titre).sponsor }} à l’idée la plus soutenue</span></p>
        <button v-else-if="!cible.nouveau" type="button" class="lien" @click="offrir(cible.titre)">Offrir une récompense sur ce défi</button>
        <div class="rangee"><button type="button" class="bouton grand feu" @click="proposer(cible.nouveau ? { theme: cible.theme, sujet: NOUVEAU_SUJET, nouveauSujet: cible.titre } : { sujet: cible.titre })">Proposer une idée</button><button v-if="ideesSujet(cible.titre)" type="button" class="bouton grand contour" @click="fermer(); aller('idees', { sujet: cible.titre })">Lire {{ accorder(ideesSujet(cible.titre), 'idée') }}</button></div>
        </div>
    </div>

    <form v-else-if="fenetre === 'sponsor'" class="formulaire" @submit.prevent="envoyerOffre">
      <div class="tete"><img src="/ideaforces/images/cadeau.svg" alt="" width="62" height="62"><h2 id="t-fenetre" tabindex="-1">Offrir une récompense</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <label>Votre organisation <input v-model.trim="offre.sponsor" required maxlength="80"></label>
      <label>S’associer à <select v-model="offre.cible" required><option value="" disabled>Choisir</option><optgroup label="En ce moment"><option value="concours">Concours de la semaine</option><option value="consultation">Consultation du mois</option></optgroup><optgroup v-for="t in THEMES.filter((x) => x.id !== 'autres')" :key="t.id" :label="t.nom"><option v-for="s in SUJETS.filter((x) => x.theme === t.id)" :key="s.titre" :value="s.titre">{{ s.titre }}</option></optgroup></select></label>
      <label>Votre récompense <input v-model.trim="offre.lot" required maxlength="80" placeholder="Ex. : une bourse, un stage, un téléphone"></label>
      <label class="case"><input v-model="offre.accord" type="checkbox" required><span>Le vote décide du gagnant. Je ne l’influence pas.</span></label>
      <div class="rangee pied-form"><button type="submit" class="bouton feu">Proposer ma récompense</button></div>
    </form>

    <form v-else-if="fenetre === 'document'" class="formulaire" @submit.prevent="ajouterDocument">
      <div class="tete"><h2 id="t-fenetre">{{ etatVu.nom }} : un document</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <label>Type <select v-model="document.type"><option>Note</option><option>Alerte</option><option>Rapport</option></select></label>
      <label>Titre <input v-model.trim="document.titre" required maxlength="140"></label>
      <label><span>Lien <span class="discret">(facultatif)</span></span><input v-model.trim="document.lien" type="url" placeholder="https://"></label>
      <div class="rangee pied-form"><button type="submit" class="bouton feu">Publier</button></div>
    </form>

    <form v-else-if="fenetre === 'notes'" class="formulaire" @submit.prevent="enregistrerNotes">
      <div class="tete"><h2 id="t-fenetre">{{ etatVu.nom }}</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <p class="discret">Notes sur 100. Laissez vide si la donnée n’est pas connue.</p>
      <fieldset v-for="x in INDICES" :key="x.id"><legend>{{ x.nom }}</legend><label v-for="d in x.dimensions" :key="d.id">{{ d.nom }} <input v-model.number="saisie[d.id]" type="number" min="0" max="100" step="1"></label></fieldset>
      <div class="rangee pied-form"><button type="submit" class="bouton feu">Enregistrer</button></div>
    </form>

    <form v-else-if="fenetre === 'membre'" class="formulaire" @submit.prevent="enregistrerMembre">
      <div class="tete"><h2 id="t-fenetre">{{ membre.nouveau ? 'Ajouter un membre' : 'Membre du comité' }}</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <label>Nom et prénom <input v-model.trim="membre.nom" required maxlength="80"></label>
      <label>Fonction <input v-model.trim="membre.fonction" required maxlength="90"></label>
      <div class="photo-membre"><img v-if="membre.photo" class="portrait" :src="membre.photo" alt="Photo choisie"><label>Photo (facultatif) <input type="file" accept="image/jpeg,image/png,image/webp" @change="choisirPhoto"></label></div>
      <p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p>
      <div class="rangee pied-form"><button v-if="!membre.nouveau" type="button" class="bouton contour" @click="retirerMembre">Retirer</button><button type="submit" class="bouton feu">Enregistrer</button></div>
    </form>

    <div v-else-if="fenetre === 'partage'" class="formulaire partager">
      <div class="tete"><h2 id="t-fenetre" tabindex="-1">{{ cible.genre ? 'Relayer' : 'Partager cette idée' }}</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <div class="apercu" :style="{ '--teinte': themeDe(cible.theme).couleur }"><img v-if="cible.image" :src="cible.image" alt=""><p v-else class="sans-photo"><span class="dessin" v-html="cible.genre ? dessinNu(cible.titre, 5) : dessin(cible)"></span></p><div><p class="discret">{{ cible.sujet }}</p><p class="serif">{{ cible.titre }}</p><p class="discret">{{ cible.auteur }} · {{ cible.territoire }}</p></div></div>
      <div class="sur-fil"><template v-if="!memoire.fil.includes(cible.id)"><label>Un mot pour vos amis <span class="discret">(facultatif)</span><textarea v-model.trim="motPartage" rows="2" maxlength="500" :placeholder="cible.genre ? 'Un mot pour donner envie' : 'Pourquoi cette idée vous parle ?'"></textarea></label><button type="button" class="bouton grand feu" @click="relayer(cible)"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M4 4h16v16H4zM8 8h8M8 12h8M8 16h4"></path></svg>Partager sur mon fil d’actualité</button></template><p v-else class="deja-fil"><b>✓ C’est sur votre fil.</b><button type="button" class="lien" @click="relayer(cible)">La retirer</button></p></div>
      <h3>Ou sur un autre réseau</h3>
      <div class="reseaux"><a v-for="r in reseaux(cible)" :key="r.id" :href="r.lien" target="_blank" rel="noopener"><i><span class="logo-reseau" aria-hidden="true" v-html="r.logo"></span></i>{{ r.nom }}</a><a :href="courriel(cible)"><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M3 5h18v14H3zM3 6l9 7 9-7"></path></svg></i>Courriel</a><button type="button" @click="copier(cible)"><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M10 14a4 4 0 0 0 6 .500l3-3a4 4 0 0 0-5.700-5.700l-1.500 1.500M14 10a4 4 0 0 0-6-.500l-3 3a4 4 0 0 0 5.700 5.700l1.500-1.500"></path></svg></i>Copier le lien</button><button v-if="partageNatif" type="button" @click="partageTelephone(cible)"><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 15V3M7 8l5-5 5 5M5 13v7h14v-7"></path></svg></i>Autres</button></div>
    </div>

    <div v-else-if="fenetre === 'regions'" class="vote-regions">
      <div class="tete"><h2 id="t-fenetre">{{ cible.question }}</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <div class="deux">
        <svg viewBox="376 345 284 228" role="img" aria-label="Part d’avis favorables dans chaque région d’Afrique">
          <path v-for="t in TRACES_NEUTRES" :key="t" :d="t" fill="#D9D2C7"></path>
          <path v-for="p in carte" :key="p.code" :d="p.trace" :transform="p.agrandi" :fill="voteDuPays(p.nom).couleur" :class="{ ile: p.ile, efface: regionVue && regionVue !== voteDuPays(p.nom).nom }" @mouseenter="regionVue = voteDuPays(p.nom).nom" @mouseleave="regionVue = ''"><title>{{ voteDuPays(p.nom).nom }} : {{ voteDuPays(p.nom).part }} %</title></path>
        </svg>
        <ul><li v-for="v in votesRegions" :key="v.nom" :class="{ vue: regionVue === v.nom }" @mouseenter="regionVue = v.nom === 'Diasporas' ? '' : v.nom" @mouseleave="regionVue = ''"><span>{{ v.nom }}</span><b>{{ v.part }} %</b><i><i :style="{ width: v.part + '%', background: v.couleur }"></i></i><small>{{ accorder(v.participants, 'participant') }}</small></li></ul>
      </div>
      <p class="legende"><strong>Favorables</strong><span v-for="p in PALIERS_AVIS" :key="p.min"><i :style="{ background: p.couleur }"></i>{{ p.libelle }}</span></p>
    </div>

    <form v-else-if="fenetre === 'etude'" class="formulaire" @submit.prevent="envoyerContribution">
      <div class="tete"><h2 id="t-fenetre" tabindex="-1">Contribuer à l’étude</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <p class="serif">{{ cible.titre }}</p>
      <div class="genres" role="group" aria-label="Votre contribution"><button v-for="g in ['Témoignage', 'Chiffre', 'Document']" :key="g" type="button" :aria-pressed="contribution.genre === g" @click="contribution.genre = g">{{ g }}</button></div>
      <label>{{ { Témoignage: 'Ce que vous avez vécu', Chiffre: 'Le chiffre, et d’où il vient', Document: 'Ce que dit ce document' }[contribution.genre] }}<span class="avec-micro"><textarea v-model.trim="contribution.texte" required rows="3" maxlength="600"></textarea></span></label>
      <label v-if="contribution.genre !== 'Témoignage'">Le lien <input v-model.trim="contribution.lien" type="url" :required="contribution.genre === 'Document'" placeholder="https://"></label>
      <button type="submit" class="bouton grand feu">Envoyer ma contribution</button>
      <div v-if="contributionsDe(cible.titre).length" class="recues"><h3>Déjà reçues</h3><p v-for="(c, n) in contributionsDe(cible.titre)" :key="n"><small>{{ c.genre }}</small>{{ c.texte }} <a v-if="c.lien" :href="c.lien" target="_blank" rel="noopener">Ouvrir</a><span class="discret">{{ c.auteur }}{{ c.pays ? ' · ' + c.pays : '' }}</span></p></div>
    </form>

    <form v-else-if="fenetre === 'signalement'" class="formulaire" @submit.prevent="envoyerSignalement">
      <div class="tete"><h2 id="t-fenetre">Signaler</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <p class="serif">{{ cible.titre }}</p>
      <label>Motif <select v-model="motif" required><option value="" disabled>Choisir un motif</option><option v-for="m in motifs" :key="m">{{ m }}</option></select></label>
      <button type="submit" class="bouton plein">Envoyer</button>
    </form>

    <div v-else-if="fenetre === 'methode'" class="formulaire fiche-methode">
      <div class="tete"><h2 id="t-fenetre">La méthode de l’indice</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <ul class="dimensions-methode"><li v-for="d in indice.dimensions" :key="d.id"><img :src="'/ideaforces/images/' + d.image + '.svg'" alt="" width="42" height="42"><span><b>{{ d.nom }}</b><br>{{ d.texte }}</span></li></ul>
      <p class="calcul">Chaque dimension est notée sur 100. <b>Le score est la moyenne des dimensions.</b></p>
      <ul class="garanties"><li v-for="g in GARANTIES" :key="g"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 12.500l4.500 4.500L19 7.500"></path></svg>{{ g }}</li></ul>
      <p class="avis"><span>Le comité directeur indiquera les détails de la méthode.<br><b>Parution de la première édition : {{ PREMIER_INDICE }}</b></span></p>
    </div>

    <div v-else-if="fenetre === 'connexion'" class="formulaire">
      <div class="tete"><h2 id="t-fenetre">Connectez-vous</h2><button type="button" class="fermer" aria-label="Fermer" @click="fermer">×</button></div>
      <p>Il faut un compte pour proposer, aimer, soutenir et commenter. Lire et partager restent ouverts à tous.</p>
      <button type="button" class="bouton plein" @click="seConnecter">Continuer comme {{ compte.prenom }} {{ compte.nom }}</button>
      <p class="discret">Démonstration : aucun compte réel n’est utilisé.</p>
    </div>
    <p v-if="erreur && (['document', 'notes', 'sponsor', 'signalement'].includes(fenetre) || (fenetre === 'idee' && etape !== 2))" class="erreur" role="alert">{{ erreur }}</p>
  </dialog>

  <!-- ===== Listes : pays avec drapeaux, ou défis d'un thème ===== -->
  <svg class="planche" aria-hidden="true" width="0" height="0" v-html="PLANCHE_ANIMAUX"></svg>
  <dialog ref="liste" class="fen-liste" :class="{ large: ['defi', 'auteur', 'f-theme'].includes(liste), courte: ['f-echelle', 'f-groupe', 'f-tri'].includes(liste) }" aria-labelledby="t-liste" @close="liste = ''" @click.self="fermerListe">
    <div v-if="liste === 'defi'" class="choisir-defi" :style="{ '--teinte': themeDe(formulaire.theme).couleur }">
      <aside :class="{ sombre: FAMILLES_CLAIRES.includes(themeDe(formulaire.theme).famille) }">
        <figure v-if="photoTheme"><span class="tirage"><img :src="'/ideaforces/photos/' + photoTheme.id + '.webp'" :alt="photoTheme.alt"></span><figcaption>{{ photoTheme.credit }}</figcaption></figure>
        <h2 id="t-liste">{{ themeDe(formulaire.theme).nom }}</h2>
        <p class="question-defi" aria-live="polite">{{ defiVu ? defiVu.question : 'Quel défi voulez-vous relever ?' }}</p>
        <button type="button" class="autre-defi" @click="prendre(NOUVEAU_SUJET)"><i aria-hidden="true">+</i>Mon défi n’est pas là</button>
      </aside>
      <div class="cote-defis">
        <div class="haut-defis"><label class="cherche"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM16 16l5 5"></path></svg><span class="masque">Chercher un défi</span><input ref="cherche" v-model.trim="chercheListe" type="search" autocomplete="off" placeholder="Chercher un défi" @keydown.enter.prevent="premierDeListe"></label><button type="button" class="croix" aria-label="Fermer la liste" @click="fermerListe"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 5l14 14M19 5L5 19"></path></svg></button></div>
        <div class="rang-vues"><div class="vues" role="group" aria-label="Affichage"><button v-for="v in ['Cartes', 'Liste']" :key="v" type="button" :aria-pressed="vueListe === v" @click="vueListe = v"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="v === 'Liste' ? 'M9 6h12M9 12h12M9 18h12M4 6h.01M4 12h.01M4 18h.01' : 'M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z'"></path></svg>{{ v }}</button></div></div><ul class="tuiles-defis" :class="{ lignes: vueListe === 'Liste' }"><li v-for="s in defisListe" :key="s.titre"><button type="button" :aria-pressed="s.titre === formulaire.sujet" @mouseenter="defiSurvol = s" @mouseleave="defiSurvol = null" @focus="defiSurvol = s" @blur="defiSurvol = null" @click="prendre(s.titre)"><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24" v-html="iconeDefi(s)"></svg></i><span><strong>{{ s.titre }}</strong><em v-if="vueListe === 'Liste'">{{ s.question }}</em><small v-if="ideesSujet(s.titre)">{{ accorder(ideesSujet(s.titre), 'idée') }}</small></span></button></li><li class="autre-tuile"><button type="button" @click="prendre(NOUVEAU_SUJET)"><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"></path></svg></i><span><strong>Autre défi</strong><small>Je l’écris moi-même</small></span></button></li></ul>
        <p v-if="!defisListe.length" class="rien">Aucun défi à ce nom. Proposez le vôtre.</p>
      </div>
    </div>
    <div v-else-if="fenetreFiltre" class="choisir-auteur"><div class="tete-auteur"><h2 id="t-liste">{{ fenetreFiltre.titre }}</h2><button type="button" class="croix" aria-label="Fermer la liste" @click="fermerListe"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 5l14 14M19 5L5 19"></path></svg></button></div>
      <div class="corps-liste"><button v-if="fenetreFiltre.tous" type="button" class="tout" :aria-pressed="!filtres[fenetreFiltre.cle]" @click="prendre('')">{{ fenetreFiltre.tous }}</button>
        <section v-for="g in fenetreFiltre.groupes" :key="g.nom" :style="g.couleur && { '--teinte': g.couleur, '--sur': FAMILLES_CLAIRES.includes(g.id) ? '#2A251E' : '#FFFDF8' }"><h3 v-if="g.nom">{{ g.nom }}</h3><div class="tuiles-auteur" :class="{ teintees: g.couleur }"><button v-for="t in g.choix" :key="t.id" type="button" :aria-pressed="filtres[fenetreFiltre.cle] === t.id" @click="prendre(t.id)"><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="t.icone"></path></svg></i><span>{{ t.nom }}<small v-if="t.nombre">{{ accorder(t.nombre, 'idée') }}</small></span></button></div></section></div>
    </div>
    <div v-else-if="liste === 'auteur'" class="choisir-auteur"><div class="tete-auteur"><h2 id="t-liste">Vous proposez en tant que…</h2><button type="button" class="croix" aria-label="Fermer la liste" @click="fermerListe"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 5l14 14M19 5L5 19"></path></svg></button></div>
      <div class="corps-liste"><section v-for="s in SORTES_AUTEUR" :key="s.id"><h3>{{ s.nom }}</h3><div class="tuiles-auteur"><button v-for="t in TYPES_AUTEUR.filter((x) => x.sorte === s.id)" :key="t.id" type="button" :aria-pressed="formulaire.type === t.id" @click="prendre(t.id)"><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="t.icone"></path></svg></i><span>{{ t.nom }}</span></button></div></section>
        <form class="autre-auteur" @submit.prevent="formulaire.typeAutre && prendre('autre')"><i><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="typeDe('autre').icone"></path></svg></i><label>Autre<input v-model.trim="formulaire.typeAutre" maxlength="40" autocomplete="off" placeholder="Artisan, chef coutumier, sportive…"></label><button type="submit" class="bouton contour" :disabled="!formulaire.typeAutre">Choisir</button></form></div>
    </div>
    <div v-else-if="liste" class="choisir">
      <div class="tete-liste"><h2 id="t-liste">{{ { filtre: 'Quel territoire ?', etat: 'Quel État ?' }[liste] || 'Quel pays ?' }}</h2><button type="button" class="croix" aria-label="Fermer la liste" @click="fermerListe"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M5 5l14 14M19 5L5 19"></path></svg></button>
        <label class="cherche"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path d="M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM16 16l5 5"></path></svg><span class="masque">Chercher</span><input ref="cherche" v-model.trim="chercheListe" type="search" autocomplete="off" placeholder="Chercher un pays" @keydown.enter.prevent="premierDeListe"></label>
        <div class="rang-vues"><div v-if="liste !== 'etat' && !chercheListe" class="zones" role="group" aria-label="Zone"><button v-for="z in ZONES_LISTE" :key="z.nom" type="button" :aria-pressed="zoneListe === z.nom" @click="zoneListe = z.nom">{{ z.nom }}</button></div><div class="vues" role="group" aria-label="Affichage"><button v-for="v in ['Cartes', 'Liste']" :key="v" type="button" :aria-pressed="vueListe === v" @click="vueListe = v"><svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="v === 'Liste' ? 'M9 6h12M9 12h12M9 18h12M4 6h.01M4 12h.01M4 18h.01' : 'M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z'"></path></svg>{{ v }}</button></div></div></div>
      <div class="corps-liste" :class="{ lignes: vueListe === 'Liste' }">
        <button v-if="liste === 'filtre' && !chercheListe" type="button" class="tout" :aria-pressed="!filtres.territoire" @click="prendre('')">Tous les territoires</button>
        <section v-if="largesListe.length" class="larges"><h3 v-if="!chercheListe && zoneListe === 'Afrique'">À grande échelle</h3><div><button v-for="t in largesListe" :key="t" type="button" :aria-pressed="t === valeurListe" @click="prendre(t)"><i v-if="t !== DIASPORAS" v-html="carteRegion(t)"></i><span>{{ t }}</span><small v-if="nombreDans(t)">{{ accorder(nombreDans(t), 'idée') }}</small></button></div></section>
        <section v-for="g in groupesVus" :key="g.nom"><h3 v-if="g.nom">{{ g.nom }}</h3><div class="pays-liste"><button v-for="p in g.pays" :key="p" type="button" :aria-pressed="p === valeurListe" @click="prendre(p)"><i class="drapeau grand" :style="drapeau(p)"></i><span>{{ p }}<small v-if="ideesDe(p).length">{{ accorder(ideesDe(p).length, 'idée') }}</small></span><svg v-if="silhouette(p)" class="silhouette" aria-hidden="true" :viewBox="silhouette(p).cadre"><path :d="silhouette(p).trace"></path></svg></button></div></section>
        <p v-if="!groupesListe.length && !largesListe.length" class="rien">Rien à ce nom.</p>
        
      </div>
    </div>
  </dialog>
</div>
</template>

<script>
import { LIENS, JOURS_VOTE, SEUIL_SYNTHESE, SEUILS_CARTE, FAMILLES, THEMES, TYPES_AUTEUR, SORTES_AUTEUR, GROUPES_AUTEUR, STATUTS, TRIS, QUESTIONS, JOURS_HONNEUR, AGENT_ACTIF, DOMAINES_OFFICIELS, MOIS_CONFIRMATION, THEMES_ETUDES, MINIMUM_NOTES, PREMIER_INDICE, GARANTIES, INDICES, OUTILS, LANGUES_SITE, PALIERS_AVIS, VUE_CITOYENNE, PALIERS_INDICE, REGIONS, ILES, TERRITOIRES_AFRIQUE, ZONES_HORS_AFRIQUE, MINIMUM_BAROMETRE, GROUPES_BAROMETRE, OBSERVATOIRE } from './reference.js';
import { SUJETS_PAR_THEME } from './sujets.js';
import { PAYS_AFRIQUE, TRACES_NEUTRES } from './carte.js';
import { PRATIQUES, PRATIQUES_THEMES, PRATIQUES_SUJETS } from './pratiques.js';
import { DESSINS_DEFIS, ICONES_DEFIS } from './icones-defis.js';
import { COLONNES_DRAPEAUX, LIGNES_DRAPEAUX, DRAPEAUX } from './drapeaux.js';
import { dessinerSona } from './sona.js';
import { FORCES, ECHELLES, COUTS, BENEFICIAIRES, GENS, CONTRAINTES } from './forces.js';
import { ANIMAUX, PLANCHE_ANIMAUX } from './animaux.js';
import { partDuPays } from './exemples.js';
import { CONTENU_VIDE, memoireVide, creerServices } from './services.js';

// Page Ideaforces : navigation, filtres, carte, formulaire et réactions.
// Dans la démonstration, les adresses se trouvent après le # : #/theme/police, #/idee/ex1, #/carte…
// Sur la plateforme, la page Nuxt donne « base » et « chemin » : /universite/gouvernance/ideaforces/theme/police.

const SUJETS = Object.entries(SUJETS_PAR_THEME).flatMap(([theme, liste]) => liste.map(([titre, enjeu, question]) => ({ titre, enjeu, question, theme })));
const PAYS = PAYS_AFRIQUE.map((p) => p.nom).sort((a, b) => a.localeCompare(b, 'fr'));
const paysParent = (p) => (/\((.+)\)$/.exec(p) || [0, p])[1];
// Un défi peut toucher tout le continent, une région, ou toutes les diasporas.
const TOUTE_AFRIQUE = 'Toute l’Afrique', DIASPORAS = 'Afrodescendants et diasporas';
const TERRITOIRES_LARGES = [TOUTE_AFRIQUE, ...REGIONS.map((r) => r.nom), DIASPORAS];
// Un territoire est-il compris dans un autre ? Le Mali est dans l'Afrique de l'Ouest, et dans toute l'Afrique.
function estDans(lieu, zone) {
  const pays = paysParent(lieu);
  if (lieu === zone || pays === paysParent(zone)) return true;
  if (zone === TOUTE_AFRIQUE) return PAYS.includes(pays) || REGIONS.some((r) => r.nom === lieu);
  if (zone === DIASPORAS) return ZONES_HORS_AFRIQUE.some((z) => z.pays.includes(lieu));
  return REGIONS.some((r) => r.nom === zone && r.pays.includes(pays));
}
// Le tracé commence par un « m » : on le rend absolu pour pouvoir mettre les pays bout à bout.
const tracesPays = (l) => l.map((p) => p.trace.trim().replace(/^m\s*([-\d.e]+[ ,]+[-\d.e]+)\s*(.*)$/s, (_, a, b) => 'M' + a + (/^[-\d.]/.test(b) ? 'l' : '') + b)).join('');
const cartesRegions = {};
function carteRegion(nom) {
  if (cartesRegions[nom]) return cartesRegions[nom];
  const region = REGIONS.find((r) => r.nom === nom), dedans = PAYS_AFRIQUE.filter((p) => nom === TOUTE_AFRIQUE || (region && region.pays.includes(p.nom)));
  const iles = dedans.filter((p) => ILES[p.code]).map((p) => `<circle cx="${ILES[p.code].cx}" cy="${ILES[p.code].cy}" r="2.6"></circle>`).join('');
  return cartesRegions[nom] = `<svg viewBox="400 345 246 260" aria-hidden="true"><path class="fond" d="${tracesPays(PAYS_AFRIQUE)}"></path><g class="vif"><path d="${tracesPays(dedans)}"></path>${iles}</g></svg>`;
}
// Les listes de pays : l'Afrique par région, puis les Afrodescendants et les diasporas.
const ZONES_LISTE = [{ nom: 'Afrique', groupes: REGIONS }, { nom: 'Caraïbes', zones: ['Caraïbes'] }, { nom: 'Amériques', zones: ['Amérique du Nord', 'Amérique centrale et du Sud'] }, { nom: 'Europe', zones: ['Europe'] }, { nom: 'Asie', zones: ['Asie et Moyen-Orient'] }, { nom: 'Océanie', zones: ['Océanie'] }]
  .map((z) => ({ nom: z.nom, groupes: z.groupes ? z.groupes.map((r) => ({ nom: r.nom, pays: r.nom === 'Afrique de l’Est' ? [...r.pays, ...TERRITOIRES_AFRIQUE].sort((a, b) => a.localeCompare(b, 'fr')) : r.pays })) : ZONES_HORS_AFRIQUE.filter((x) => z.zones.includes(x.nom)) }));
const GROUPES_PAYS = [{ nom: 'Afrique', pays: [...PAYS, ...TERRITOIRES_AFRIQUE].sort((a, b) => a.localeCompare(b, 'fr')) }, ...ZONES_HORS_AFRIQUE];
const NOUVEAU_SUJET = '+';
const CLE = 'ideaforces-demo';

const ICONES = {
  sujets: 'M9 6h11M9 12h11M9 18h11M4.500 6h.1M4.500 12h.1M4.500 18h.1',
  carte: 'M12 21c5-5 7-8 7-11a7 7 0 0 0-14 0c0 3 2 6 7 11zM12 12.500a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5z',
  idees: 'M9 18h6M10 21h4M12 3a6 6 0 0 1 4 10.500c-.8.800-1 1.500-1 2.500H9c0-1-.2-1.700-1-2.500A6 6 0 0 1 12 3z',
  resultats: 'M7 4h10v5a5 5 0 0 1-10 0zM7 6H3c0 3 1.500 5 4 5M17 6h4c0 3-1.500 5-4 5M12 14v4M8 21h8M9 18h6',
  consultation: 'M4 5h16v11H9l-5 4V5zM8.500 10.500l2.500 2.500 4.500-5',
  concours: 'M12 14a5 5 0 1 0 0-10 5 5 0 0 0 0 10zM8.500 13L7 21l5-2.500L17 21l-1.500-8',
  recompenses: 'M4 9h16v4H4zM5 13h14v8H5zM12 9v12M12 9c-5 0-6-6-3-6 2 0 3 3 3 6zM12 9c5 0 6-6 3-6-2 0-3 3-3 6z',
  outils: 'M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z',
  etincelle: 'M13 2L4 14h6l-1 8 9-12h-6z',
  observatoire: 'M4 20V11h4v9zM10 20V4h4v16zM16 20v-7h4v7zM2 20h20',
};

// La barre du haut : deux mots qui ouvrent chacun un petit menu.
const MENU = [
  {
    id: 'explorer', nom: 'Explorer',
    liens: [
      { chemin: 'idees', nom: 'Idées', texte: 'Lire, soutenir, compléter.' },
      { chemin: 'carte', nom: 'Carte', texte: 'Les idées, pays par pays.' },
      { chemin: 'sujets', nom: 'Défis', texte: 'Les défis à relever.' },
      { chemin: 'resultats', nom: 'Résultats', texte: 'Ce que disent les votes.' },
    ],
  },
  {
    id: 'participer', nom: 'Participer',
    liens: [
      { chemin: 'etincelle', nom: 'L’étincelle', texte: 'Trois cartes, une idée.' },
      { chemin: 'concours', nom: 'Concours', texte: 'Le défi de la semaine.' },
      { chemin: 'consultation', nom: 'Avis', texte: 'La question du mois.' },
      { chemin: 'recompenses', nom: 'Récompenses', texte: 'Gagnants et cadeaux.' },
      { chemin: 'outils', nom: 'Outils', texte: 'Pour passer à l’action.' },
    ],
  },
];
// La fenêtre « C'est quoi Ideaforces ? », d'après le texte de la page en ligne.
const AIDE = {
  gestes: [
    { chemin: '', nom: 'Proposer une idée', texte: 'Une solution nouvelle à un défi.', icone: ICONES.idees },
    { chemin: 'sujets', nom: 'Choisir un défi', texte: 'Gouvernance, éducation, santé, environnement…', icone: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 16.500a4.500 4.500 0 1 0 0-9 4.500 4.500 0 0 0 0 9zM12 12h.1' },
    { chemin: 'carte', nom: 'Explorer les propositions', texte: 'Par thème et par territoire.', icone: ICONES.carte },
    { chemin: 'idees', nom: 'Diffuser à la communauté', texte: 'Partagez les idées qui vous inspirent.', icone: 'M12 15V3M7 8l5-5 5 5M5 13v7h14v-7' },
  ],
  objectifs: [
    { fort: 'Faire émerger', suite: 'des solutions nouvelles aux défis de l’Afrique', icone: 'M12 21v-9M12 14c0-4-3-6-7-6 0 4 3 6 7 6zM12 11c0-4 3-7 7-7 0 4-3 7-7 7z' },
    { fort: 'Élargir', suite: 'la participation citoyenne aux grandes réflexions', icone: 'M3 10v4h3l8 4V6L6 10zM17.500 9a4 4 0 0 1 0 6M20 6.500a8 8 0 0 1 0 11' },
    { fort: 'Rapprocher', suite: 'experts, institutions et citoyens', icone: 'M8 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM16 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM2 20a6 6 0 0 1 12 0M14 15a6 6 0 0 1 8 5' },
  ],
};
const PHOTOS_FAMILLES = { gouvernance: 'budget', services: 'soignantes', territoires: 'arbres', economie: 'wecyclers', image: 'setsetal' };
// Ces deux domaines ont une couleur claire : le texte s'y écrit en foncé.
const FAMILLES_CLAIRES = ['economie', 'image'];
const PAGES = ['sujets', 'theme', 'idees', 'idee', 'carte', 'resultats', 'consultation', 'concours', 'recompenses', 'outils', 'observatoire', 'etincelle'];
const TITRES = { etincelle: 'L’étincelle', sujets: 'Choisir un défi', idees: 'Les idées en débat', carte: 'Les idées sur la carte', resultats: 'Les résultats', consultation: 'La consultation du mois', concours: 'Le concours de la semaine', recompenses: 'Les récompenses', outils: 'Les outils pour agir', observatoire: 'Observatoire de l’intégration africaine' };
const VOLETS_OBSERVATOIRE = [
  { id: 'indice', nom: 'Indices' },
  { id: 'barometre', nom: 'Baromètre' },
  { id: 'rapports', nom: 'Rapports' },
  { id: 'notes', nom: 'Notes et alertes' },
  { id: 'donnees', nom: 'Données ouvertes' },
  { id: 'comite', nom: 'Comité directeur' },
];

const FILTRES_VIDES = { echelle: '', mot: '', territoire: '', groupe: '', theme: '', sujet: '', tri: 'soutiens' };
const FORMULAIRE_VIDE = { theme: '', sujet: '', nouveauSujet: '', territoire: '', type: 'citoyen', typeAutre: '', titre: '', probleme: '', objectif: '', solution: '', acteurs: '', outils: [], chacun: '', image: '', imageSure: false, fil: true, accord: false, photo: false, concours: false, lieu: '', pour: [], echelle: '', appel: false, corrige: '', origine: '', pas: [''], cout: '', exemple: '', limite: '' };

const SPONSOR_VIDE = { sponsor: '', cible: '', lot: '', accord: false };

// Modération par la communauté, sans file d'attente pour l'équipe.
const SIGNALEMENTS_MIN = 3, SIGNALEMENTS_PART = 0.05;
// Un numéro ou une adresse serait visible de tous : on le dit avant l'envoi.
const COORDONNEES = /(\+?\d[\s.\-]?){8,}|[^\s@]+@[^\s@]+\.[a-z]{2,}/i;

const simplifier = (texte) => texte.normalize('NFD').replace(/[̀-ͯ]/g, '').replace(/[’']/g, ' ').toLowerCase();
// « Mayotte (France) » compte avec la France.
const accorder = (n, mot) => `${n.toLocaleString('fr-FR')} ${mot}${n > 1 ? 's' : ''}`;
const lireMemoire = () => { try { return JSON.parse(localStorage.getItem(CLE)) || {}; } catch { return {}; } };

// Redessine la photo : elle devient légère et perd ses données cachées (lieu, appareil).
async function reduirePhoto(fichier, taille, carre) {
  const image = await createImageBitmap(fichier), { width: l, height: h } = image;
  const cote = Math.min(l, h), toile = document.createElement('canvas'), dessin = toile.getContext('2d');
  const echelle = carre ? taille / cote : Math.min(1, taille / Math.max(l, h));
  toile.width = carre ? taille : Math.round(l * echelle);
  toile.height = carre ? taille : Math.round(h * echelle);
  dessin.fillStyle = '#FFF';
  dessin.fillRect(0, 0, toile.width, toile.height);
  dessin.drawImage(image, (toile.width - l * echelle) / 2, (toile.height - h * echelle) / 2, l * echelle, h * echelle);
  return toile.toDataURL('image/jpeg', .82);
}

// Logos des réseaux : Font Awesome Free (CC BY 4.0), comme sur la plateforme.
const LOGOS_RESEAUX = {"whatsapp": [448, 512, "M380.9 97.1c-41.9-42-97.7-65.1-157-65.1-122.4 0-222 99.6-222 222 0 39.1 10.2 77.3 29.6 111L0 480 117.7 449.1c32.4 17.7 68.9 27 106.1 27l.1 0c122.3 0 224.1-99.6 224.1-222 0-59.3-25.2-115-67.1-157zm-157 341.6c-33.2 0-65.7-8.9-94-25.7l-6.7-4-69.8 18.3 18.6-68.1-4.4-7c-18.5-29.4-28.2-63.3-28.2-98.2 0-101.7 82.8-184.5 184.6-184.5 49.3 0 95.6 19.2 130.4 54.1s56.2 81.2 56.1 130.5c0 101.8-84.9 184.6-186.6 184.6zM325.1 300.5c-5.5-2.8-32.8-16.2-37.9-18-5.1-1.9-8.8-2.8-12.5 2.8s-14.3 18-17.6 21.8c-3.2 3.7-6.5 4.2-12 1.4-32.6-16.3-54-29.1-75.5-66-5.7-9.8 5.7-9.1 16.3-30.3 1.8-3.7 .9-6.9-.5-9.7s-12.5-30.1-17.1-41.2c-4.5-10.8-9.1-9.3-12.5-9.5-3.2-.2-6.9-.2-10.6-.2s-9.7 1.4-14.8 6.9c-5.1 5.6-19.4 19-19.4 46.3s19.9 53.7 22.6 57.4c2.8 3.7 39.1 59.7 94.8 83.8 35.2 15.2 49 16.5 66.6 13.9 10.7-1.6 32.8-13.4 37.4-26.4s4.6-24.1 3.2-26.4c-1.3-2.5-5-3.9-10.5-6.6z"], "facebook": [320, 512, "M80 299.3l0 212.7 116 0 0-212.7 86.5 0 18-97.8-104.5 0 0-34.6c0-51.7 20.3-71.5 72.7-71.5 16.3 0 29.4 .4 37 1.2l0-88.7C291.4 4 256.4 0 236.2 0 129.3 0 80 50.5 80 159.4l0 42.1-66 0 0 97.8 66 0z"], "x": [448, 512, "M357.2 48L427.8 48 273.6 224.2 455 464 313 464 201.7 318.6 74.5 464 3.8 464 168.7 275.5-5.2 48 140.4 48 240.9 180.9 357.2 48zM332.4 421.8l39.1 0-252.4-333.8-42 0 255.3 333.8z"], "linkedin": [448, 512, "M100.3 448l-92.9 0 0-299.1 92.9 0 0 299.1zM53.8 108.1C24.1 108.1 0 83.5 0 53.8 0 39.5 5.7 25.9 15.8 15.8s23.8-15.8 38-15.8 27.9 5.7 38 15.8 15.8 23.8 15.8 38c0 29.7-24.1 54.3-53.8 54.3zM447.9 448l-92.7 0 0-145.6c0-34.7-.7-79.2-48.3-79.2-48.3 0-55.7 37.7-55.7 76.7l0 148.1-92.8 0 0-299.1 89.1 0 0 40.8 1.3 0c12.4-23.5 42.7-48.3 87.9-48.3 94 0 111.3 61.9 111.3 142.3l0 164.3-.1 0z"], "telegram": [512, 512, "M256 8a248 248 0 1 0 0 496 248 248 0 1 0 0-496zM371 176.7c-3.7 39.2-19.9 134.4-28.1 178.3-3.5 18.6-10.3 24.8-16.9 25.4-14.4 1.3-25.3-9.5-39.3-18.7-21.8-14.3-34.2-23.2-55.3-37.2-24.5-16.1-8.6-25 5.3-39.5 3.7-3.8 67.1-61.5 68.3-66.7 .2-.7 .3-3.1-1.2-4.4s-3.6-.8-5.1-.5c-2.2 .5-37.1 23.5-104.6 69.1-9.9 6.8-18.9 10.1-26.9 9.9-8.9-.2-25.9-5-38.6-9.1-15.5-5-27.9-7.7-26.8-16.3 .6-4.5 6.7-9 18.4-13.7 72.3-31.5 120.5-52.3 144.6-62.3 68.9-28.6 83.2-33.6 92.5-33.8 2.1 0 6.6 .5 9.6 2.9 2 1.7 3.2 4.1 3.5 6.7 .5 3.2 .6 6.5 .4 9.8z"]};

export default {
  name: 'Ideaforces',
  emits: ['naviguer', 'connexion', 'titre'],

  props: {
    mode: { type: String, default: 'demo' },       // 'demo' ou 'api'
    entete: { type: Boolean, default: false },     // en-tête de la démonstration (inutile sur la plateforme)
    utilisateur: { type: Object, default: null },  // personne connectée : { prenom, nom, photoUrl, admin }
    jeton: { type: String, default: '' },
    // Renouvelle le jeton d'accès (rend le nouveau, ou une chaîne vide).
    rafraichir: { type: Function, default: null },
    // Vrai : le formulaire s'ouvre d'emblée (lien « Proposer une idée » du site).
    ouvrirFormulaire: { type: Boolean, default: false },
    api: { type: String, default: '/api' },        // adresse du serveur
    base: { type: String, default: '' },
    chemin: { type: String, default: '' },
  },

  data() {
    return {
      cheminLocal: '',        // adresse après le #, quand « base » est vide
      contenu: CONTENU_VIDE, pret: false, panne: '', envoi: false,
      defilements: {}, pas: 0, avance: false,
      connecteDemo: true,
      admin: false,           // démonstration seulement : voir comme un administrateur
      membre: null,           // membre du comité en cours de modification
      memoire: { ...memoireVide(), ...(this.mode === 'demo' ? lireMemoire() : {}) },
      phrase: '', officiel: { nom: '', courriel: '', code: '', envoye: false, erreur: '' }, agent: { texte: '', travaille: false, pret: false, choix: [] }, ecoute: '', sansDictee: false,
      liste: '', vueListe: 'Cartes', chercheListe: '', defiSurvol: null, zoneListe: 'Afrique',
      ecranAide: 0, point: '', textePoint: '',
      tirage: this.tirageDuJour(), garde: { sujet: false, gens: false, contrainte: false },
      filtres: { ...FILTRES_VIDES },
      numero: 1,
      petitEcran: false,
      motSujet: '',
      onglet: 'idees',        // page d'un thème : idees, sujets ou resultats
      paysCarte: null, region: '', motPays: '', grandeCarte: false,
      typeResultat: '', regionVue: '',
      voletEtat: 'indice', document: { type: 'Note', titre: '', lien: '' },
      typeEtude: '', indiceVu: 'diasporas', vueIndice: 'carte', survol: '', saisie: {}, regionBarometre: '',
      regionIndice: '', motDonnees: '',
      reponsesBarometre: {}, groupeBarometre: 'integration',
      choixAvis: '', texteAvis: '', photoAvis: false,
      podiumVu: 'concours', offre: { ...SPONSOR_VIDE },
      fete: '',               // idée qu'on vient de soutenir : petits confettis
      motPartage: '', partageNatif: typeof navigator !== 'undefined' && !!navigator.share, filtresOuverts: false, contribution: { genre: 'Témoignage', texte: '', lien: '' }, vueAuteur: '', texteSynthese: '', ronde: '', saut: '',   // ronde des animaux ouverte, animal qui saute
      commentee: '', texteCommentaire: '',   // idée dont les commentaires sont ouverts dans la liste
      fenetre: '', etape: 1, suite: null, cible: null, motif: '', erreur: '', message: '',
      formulaire: { ...FORMULAIRE_VIDE, outils: [], pour: [], pas: [''] },
    };
  },

  created() {
    Object.assign(this, {
      LIENS, FAMILLES, THEMES, ANIMAUX, PLANCHE_ANIMAUX, TYPES_AUTEUR, SORTES_AUTEUR, GROUPES_AUTEUR, STATUTS, TRIS, QUESTIONS, OUTILS, LANGUES_SITE, REGIONS, SEUILS_CARTE, PALIERS_AVIS, PALIERS_INDICE, SEUIL_SYNTHESE, JOURS_VOTE, JOURS_HONNEUR, THEMES_ETUDES, PREMIER_INDICE, GARANTIES,
      RAPPORT: 'L’état de l’intégration africaine', MENU, AIDE, ICONES, INDICES, VOLETS_OBSERVATOIRE, ZONES_LISTE, TOUTE_AFRIQUE, DIASPORAS, TRACES_NEUTRES, OBSERVATOIRE, NOUVEAU_SUJET, SUJETS, PAYS, MINIMUM_BAROMETRE, GROUPES_BAROMETRE,
      MOIS_CONFIRMATION, AGENT_ACTIF, PHOTOS_FAMILLES, FAMILLES_CLAIRES, FORCES, ECHELLES, COUTS, BENEFICIAIRES,
      motifs: ['Une personne est nommée', 'Propos haineux ou insultants', 'Photo choquante : nudité, insulte', 'Moquerie d’une religion', 'Information fausse', 'Hors sujet ou publicité'],
      refusPhoto: ['nudité ou contenu sexuel', 'insulte ou haine', 'moquerie d’une religion', 'violence'],
    });
    this.services = creerServices(this.mode, this.api, () => this.jeton, () => this.rafraichir?.());
    this.contenu = this.services.contenu;
    this.pret = this.mode === 'demo';
  },

  mounted() {
    if (!this.base) {
      this.lireAdresse = () => { this.cheminLocal = decodeURIComponent(location.hash.replace(/^#\/?/, '')).replace(/\/$/, ''); };
      this.lireAdresse();
      addEventListener('hashchange', this.lireAdresse);
    }
    this.fermerMenus = (e) => document.querySelectorAll('.ideaforces .menu-haut[open]').forEach((m) => {
      if (!m.contains(e.target) || e.target.closest('.volet :is(a, button)')) m.open = false;
    });
    addEventListener('click', this.fermerMenus);
    this.echapper = (e) => {
      if (e.key !== 'Escape' || this.fenetre) return;
      this.grandeCarte = false;
      document.querySelectorAll('.ideaforces .menu-haut[open]').forEach((m) => { m.open = false; });
    };
    addEventListener('keydown', this.echapper);
    this.ecran = matchMedia('(max-width: 700px)');
    this.suivreEcran = () => { this.petitEcran = this.ecran.matches; };
    this.suivreEcran();
    this.ecran.addEventListener('change', this.suivreEcran);
    this.charger();
  },
  beforeUnmount() {
    if (this.lireAdresse) removeEventListener('hashchange', this.lireAdresse);
    removeEventListener('click', this.fermerMenus);
    removeEventListener('keydown', this.echapper);
    this.ecran.removeEventListener('change', this.suivreEcran);
    document.documentElement.style.overflow = '';
  },

  watch: {
    adresse: 'entrer',
    cleListe() { this.numero = 1; },
    titrePage: { immediate: true, handler(t) { this.$emit('titre', t); } },
    jeton() { this.charger(); },
    pret(oui) { if (oui && this.ouvrirFormulaire) this.proposer(); },
    ouvrirFormulaire(oui) { if (oui && this.pret) this.proposer(); },
    memoire: { deep: true, handler(m) { if (this.mode === 'demo') try { localStorage.setItem(CLE, JSON.stringify(m)); } catch { /* stockage bloqué : on continue sans garder */ } } },
    fenetre(nom) {
      const boite = this.$refs.boite;
      this.erreur = '';
      if (!nom) return boite.close();
      if (!boite.open) boite.showModal();
      if (nom === 'idee') this.$nextTick(() => document.getElementById('t-fenetre')?.focus());
      boite.scrollTop = 0;
    },
    etape() { this.erreur = ''; this.$refs.boite.scrollTop = 0; },
    'formulaire.theme'(theme) {
      const { sujet } = this.formulaire;
      if (!theme) this.formulaire.sujet = '';
      else if (theme === 'autres') this.formulaire.sujet = NOUVEAU_SUJET;
      else if (sujet !== NOUVEAU_SUJET && this.sujetDe(sujet)?.theme !== theme) this.formulaire.sujet = '';
    },
    async grandeCarte(oui) {
      document.documentElement.style.overflow = oui ? 'hidden' : '';
      await this.$nextTick();
      const cadre = document.querySelector('.ideaforces .cadre-carte');
      if (cadre) cadre.scrollLeft = (cadre.scrollWidth - cadre.clientWidth) / 2;
    },
  },

  computed: {
    // --- Page affichée ---
    adresse() { return this.base ? this.chemin.replace(/\/$/, '') : this.cheminLocal; },
    connecte() { return this.mode === 'demo' ? this.connecteDemo : !!this.utilisateur; },
    agentOuvert() { return AGENT_ACTIF && (this.mode === 'demo' || !!this.contenu.agent); },
    // L'institution confirmée, si elle correspond au choix « Vous proposez en tant que ».
    institution() { const i = this.memoire.institution; return i && i.type === this.formulaire.type && i.fin > Date.now() ? i : null; },
    compte() { return this.utilisateur || this.services.compte || { prenom: '', nom: '' }; },
    page() { const p = this.adresse.split('/')[0]; return PAGES.includes(p) ? p : 'accueil'; },
    partie() { return this.adresse.split('/')[1] || ''; },
    theme() { return this.page === 'theme' ? THEMES.find((t) => t.id === this.partie) || THEMES[0] : null; },
    // La famille fait partie de l'adresse : #/sujets/gouvernance.
    famille() { return FAMILLES.find((f) => f.id === (this.theme ? this.theme.famille : this.page === 'sujets' && this.partie)) || null; },
    familleSujets() { return this.page === 'sujets' && this.famille ? this.famille.id : ''; },
    idee() { return this.page === 'idee' ? this.idees.find((i) => i.id === this.partie) : null; },
    paysVu() { const p = this.adresse.split('/'); return this.page === 'observatoire' && p[1] === 'pays' && PAYS_AFRIQUE.find((x) => x.nom === p[2]) || null; },
    volet() { if (this.paysVu) return 'pays'; if (INDICES.some((x) => x.id === this.partie)) return 'espace'; return VOLETS_OBSERVATOIRE.some((v) => v.id === this.partie) ? this.partie : 'indice'; },
    menuActif() { return { theme: 'sujets', idee: 'idees' }[this.page] || this.page; },
    titrePage() {
      const nom = (this.volet === 'espace' && this.indice.nom) || this.theme?.nom || this.famille?.nom || this.idee?.titre || TITRES[this.page];
      return (nom ? nom + ' | ' : '') + 'Ideaforces | AfricanS';
    },

    // --- Idées ---
    idees() {
      const { animaux, soutient, commentaires, idees, signales, caches, syntheses } = this.memoire;
      return [...idees, ...this.contenu.idees].map((i) => {
        const mien = animaux[i.id] || '', soutenue = soutient.includes(i.id);
        return {
          ...i, mien, soutenue,
          theme: this.sujetDe(i.sujet)?.theme || i.theme,
          // « J’aime pas » n'est jamais compté, comme sur le fil.
          reactions: i.aime + (mien && mien !== 'pasaime' ? 1 : 0), soutiens: i.soutiens + soutenue, synthese: syntheses[i.id] || i.synthese || '',
          statut: this.estCachee({ ...i, signalements: (i.signalements || 0) + signales.includes(i.id) }, caches[i.id]) ? 'cachee' : syntheses[i.id] && i.statut === 'synthese' ? 'consulter' : i.statut,
          commentaires: [...i.commentaires, ...commentaires.filter((c) => c.idee === i.id)],
        };
      });
    },
    enTete() { return [...this.publiees].filter((i) => this.joursVote(i)).sort((a, b) => b.soutiens - a.soutiens).slice(0, 3); },
    // L'idée mise en avant : la plus soutenue à qui il manque une ou deux forces.
    aCompleter() { const l = [...this.publiees].filter((i) => this.joursVote(i) && this.nbForces(i) < 6).sort((a, b) => b.soutiens - a.soutiens); return l.find((i) => this.nbForces(i) >= 4) || l[0]; },
    valeurListe() { return this.liste === 'filtre' ? this.filtres.territoire : this.liste === 'defi' ? this.formulaire.sujet : this.liste === 'idee' ? this.formulaire.territoire : this.liste === 'etat' && this.etatVu ? this.etatVu.nom : ''; },
    defisListe() { const mot = simplifier(this.chercheListe); return this.sujetsFormulaire.filter((s) => !mot || simplifier(s.titre + ' ' + (s.enjeu || '')).includes(mot)); },
    defiVu() { return this.defiSurvol || this.sujetsFormulaire.find((s) => s.titre === this.formulaire.sujet) || null; },
    // Une photo par thème, sinon celle du domaine.
    photoTheme() { const t = this.themeDe(this.formulaire.theme), id = (PRATIQUES_THEMES[t.id] || [PHOTOS_FAMILLES[t.famille]])[0]; return { id, ...PRATIQUES[id] }; },
    // Les grandes échelles, montrées avant les pays.
    largesListe() {
      if (this.liste === 'etat') return [];
      const mot = simplifier(this.chercheListe);
      if (mot) return TERRITOIRES_LARGES.filter((t) => simplifier(t).includes(mot));
      return this.zoneListe === 'Afrique' ? TERRITOIRES_LARGES.filter((t) => t !== DIASPORAS) : [DIASPORAS];
    },
    // La fenêtre d'un filtre : thème, échelle, auteur ou tri.
    fenetreFiltre() {
      const cle = this.liste.startsWith('f-') && this.liste.slice(2), nombre = (t) => ({ ...t, nombre: this.ideesTheme(t.id).length });
      return cle && {
        cle,
        titre: { theme: 'Quel thème ?', echelle: 'Qui peut commencer ?', groupe: 'Proposé par…', tri: 'Montrer d’abord…' }[cle],
        tous: { theme: 'Tous les thèmes', echelle: 'Toutes les échelles', groupe: 'Tous les auteurs' }[cle],
        groupes: cle === 'theme' ? FAMILLES.map((f) => ({ id: f.id, nom: f.nom, couleur: f.couleur, choix: this.themesDe(f.id).map(nombre) })) : [{ nom: '', choix: { echelle: ECHELLES, groupe: GROUPES_AUTEUR, tri: TRIS }[cle] }],
      };
    },
    // En liste, les pays de la zone se suivent de A à Z ; en cartes, ils restent rangés par région.
    groupesVus() {
      const g = this.groupesListe;
      return this.vueListe !== 'Liste' || g.length < 2 ? g : [{ nom: 'De A à Z', pays: g.flatMap((x) => x.pays).sort((a, b) => a.localeCompare(b, 'fr')) }];
    },
    groupesListe() {
      const mot = simplifier(this.chercheListe), garder = (l) => l.filter((p) => !mot || simplifier(p).includes(mot));
      const l = this.liste === 'etat' ? REGIONS
          : mot ? ZONES_LISTE.flatMap((z) => z.groupes) : ZONES_LISTE.find((z) => z.nom === this.zoneListe).groupes;
      return l.map((g) => ({ nom: g.nom, pays: garder(g.pays) })).filter((g) => g.pays.length);
    },
    forceVue() { return FORCES.find((f) => f.id === this.point) || null; },
    forcesFormulaire() {
      const f = this.formulaire;
      return Math.max(1, [f.probleme, !f.appel && f.solution, f.pas.some(Boolean), f.cout, f.exemple, f.limite].filter(Boolean).length);
    },
    exemplesFormulaire() {
      const f = this.formulaire, l = this.pratiquesDe(f.theme, f.sujet);
      return (PRATIQUES[f.exemple] ? [{ id: f.exemple, ...PRATIQUES[f.exemple] }, ...l.filter((p) => p.id !== f.exemple)] : l).slice(0, 3);
    },
    publiees() { return this.idees.filter((i) => i.statut !== 'cachee'); },
    totalSoutiens() { return this.publiees.reduce((t, i) => t + i.soutiens, 0); },
    listeIdees() {
      const f = this.filtres, mots = simplifier(f.mot).split(/\s+/).filter(Boolean);
      const theme = this.theme?.id || f.theme;
      const trier = { soutiens: (a, b) => b.soutiens - a.soutiens, recentes: (a, b) => b.date - a.date, commentees: (a, b) => b.commentaires.length - a.commentaires.length, completer: (a, b) => this.nbForces(a) - this.nbForces(b) || b.soutiens - a.soutiens };
      return this.idees.filter((i) => (i.statut !== 'cachee' || this.estMienne(i) || this.estAdmin) && (this.page !== 'concours' || i.concours)
        && (!theme || i.theme === theme)
        && (!f.sujet || i.sujet === f.sujet)
        && (!f.territoire || estDans(i.territoire, f.territoire))
        && (!f.echelle || i.echelle === f.echelle)
        && (!f.groupe || this.typeDe(i.type).groupe === f.groupe)
        && mots.every((m) => simplifier([i.titre, i.sujet, i.territoire, i.reponses.probleme, i.reponses.solution].join(' ')).includes(m)))
        .sort((a, b) => (b.statut === 'cachee') - (a.statut === 'cachee') || trier[f.tri](a, b));
    },
    ideeInterdite() { return this.idee?.statut === 'cachee' && !this.estMienne(this.idee) && !this.estAdmin; },
    nbFiltres() { const f = this.filtres; return [this.page === 'idees' && f.theme, f.territoire, f.echelle, f.groupe].filter(Boolean).length; },
    pastilles() {
      const f = this.filtres;
      return [['sujet', f.sujet], ['mot', f.mot && '« ' + f.mot + ' »']].filter((p) => p[1]);
    },

    // --- Sujets ---
    sujetsCitoyens() {
      const { idees, animaux } = this.memoire, vus = new Set();
      const miens = this.mode === 'api' ? [] : idees.filter((i) => i.sujetPropose && !vus.has(i.sujet) && vus.add(i.sujet)).map((i) => ({
        titre: i.sujet, theme: i.theme, enjeu: '', question: '', auteur: i.auteur, pays: i.territoire, nouveau: false,
        date: i.publieLe || i.date, aime: +!!(animaux[i.id] && animaux[i.id] !== 'pasaime'), naime: +(animaux[i.id] === 'pasaime'),
      }));
      return [...miens, ...this.contenu.sujets].map((s) => ({ ...s, ...this.vueCitoyenne(s) }));
    },
    tousSujets() { return [...SUJETS, ...this.sujetsCitoyens]; },
    themesVus() { return this.theme ? [this.theme] : THEMES.filter((t) => this.nombreSujets(t.id) && (!this.familleSujets || t.famille === this.familleSujets)); },
    // Cinq sujets par liste, chaque semaine les cinq suivants. Sur la page générale, les thèmes passent à tour de rôle.
    aLaUne() {
      const n = this.themesVus.length, debut = this.theme ? 0 : this.semaine * 5 % n, choix = [];
      const listes = this.themesVus.map((t) => {
        const l = SUJETS.filter((s) => s.theme === t.id), d = this.semaine % Math.ceil(l.length / 5) * 5;
        return l.length ? [0, 1, 2, 3, 4].slice(0, l.length).map((i) => l[(d + i) % l.length]) : [];
      });
      for (let rang = 0; rang < 5; rang++) for (let i = 0; i < n; i++) choix.push(listes[(debut + i) % n][rang]);
      return choix.filter(Boolean).slice(0, 5);
    },
    citoyensEnVue() { return this.sujetsCitoyens.filter((s) => s.enVue && (this.theme ? s.theme === this.theme.id : !this.familleSujets || this.themeDe(s.theme).famille === this.familleSujets)); },
    vitrine() { return !this.motSujet.trim() && this.numero === 1; },
    listeSujets() {
      const mots = simplifier(this.motSujet).split(/\s+/).filter(Boolean), enVue = mots.length ? [] : [...this.aLaUne, ...this.citoyensEnVue];
      return this.tousSujets.filter((s) => {
        const t = this.themeDe(s.theme);
        return (this.theme ? s.theme === this.theme.id : !this.familleSujets || t.famille === this.familleSujets)
          && !enVue.includes(s)
          && mots.every((m) => simplifier([s.titre, s.enjeu, t.nom].join(' ')).includes(m));
      });
    },
    sujetsFormulaire() { return this.tousSujets.filter((s) => !s.nouveau).filter((s) => s.theme === this.formulaire.theme); },

    // --- Résultats ---
    listeResultats() {
      return this.contenu.resultats.filter((r) => (!this.theme || r.theme === this.theme.id) && (!this.typeResultat || r.type === this.typeResultat));
    },

    // Le vote d'une consultation, région par région.
    votesRegions() {
      if (!this.cible?.regions) return [];
      return this.cible.regions.map(([participants, part], i) => ({ nom: REGIONS[i]?.nom || 'Diasporas', participants, part, couleur: PALIERS_AVIS.find((p) => part >= p.min).couleur }))
        .sort((a, b) => b.part - a.part);
    },

    // --- Pagination : une page courte plutôt qu'une longue liste ---
    enCours() {
      if (this.page === 'sujets' || (this.theme && this.onglet === 'sujets')) return this.listeSujets;
      if (['idees', 'concours'].includes(this.page) || (this.theme && this.onglet === 'idees')) return this.listeIdees;
      if (this.page === 'observatoire' && this.volet === 'espace') return this.etatsIndice;
      return [];
    },
    parPage() {
      if (this.enCours === this.listeSujets) return this.petitEcran ? 8 : 12;
      if (this.enCours === this.etatsIndice) return this.petitEcran ? 4 : 9;
      return this.petitEcran ? 3 : 4;
    },
    nombrePages() { return Math.max(1, Math.ceil(this.enCours.length / this.parPage)); },
    tranche() { return this.enCours.slice((this.numero - 1) * this.parPage, this.numero * this.parPage); },
    cleListe() { return JSON.stringify([this.adresse, this.filtres, this.familleSujets, this.motSujet, this.onglet, this.regionIndice, this.parPage]); },

    // --- Carte ---
    carte() {
      const mot = simplifier(this.motPays.trim());
      const region = REGIONS.find((r) => r.nom === this.region);
      return PAYS_AFRIQUE.map((p) => {
        const nombre = this.ideesDe(p.nom).length, ile = ILES[p.code];
        const regionPays = REGIONS.find((r) => r.pays.includes(p.nom)).nom;
        const visible = (!region || region.pays.includes(p.nom)) && (!mot || simplifier(p.nom + ' ' + regionPays).includes(mot));
        return {
          ...p, nombre, ile, visible,
          agrandi: ile && `translate(${ile.x} ${ile.y}) scale(${ile.echelle}) translate(${-ile.cx} ${-ile.cy})`,
          classe: [SEUILS_CARTE.find((s) => nombre >= s.min).classe, { choisi: this.paysCarte === p.nom, efface: !visible }],
        };
      });
    },
    trouves() { return this.motPays || this.region ? this.carte.filter((p) => p.visible) : []; },
    ideesPays() { return this.paysCarte ? this.ideesDe(this.paysCarte) : []; },
    themesPays() {
      const n = {};
      this.ideesPays.forEach((i) => { n[i.theme] = (n[i.theme] || 0) + 1; });
      return Object.keys(n).sort((a, b) => n[b] - n[a]).slice(0, 3).map(this.themeDe);
    },
    territoiresActifs() { return new Set(this.publiees.map((i) => i.territoire).filter((t) => !TERRITOIRES_LARGES.includes(t)).map(paysParent)).size; },
    horsAfrique() {
      const avec = [...new Set(this.publiees.map((i) => i.territoire))].filter((p) => !PAYS.includes(paysParent(p)) && !TERRITOIRES_LARGES.includes(p));
      return [...new Set([...avec, 'Brésil', 'États-Unis', 'Haïti', 'France', 'Cuba', 'Canada'])].map((nom) => ({ nom, nombre: this.ideesDe(nom).length }));
    },

    // --- Consultation et concours ---
    finMois() { const d = new Date(); return new Date(d.getFullYear(), d.getMonth() + 1, 0); },
    prochainPoint() { const d = new Date(); return new Date(d.getFullYear(), d.getMonth() + 1, 1); },   // baromètre : un point par mois
    joursMois() { return Math.max(0, this.finMois.getDate() - new Date().getDate()); },
    // --- Récompenses ---
    finSemaine() { const d = new Date(); d.setDate(d.getDate() + 7 - this.jourSemaine); return d; },
    // Les 3 meilleurs sont à l'honneur 3 jours : du lundi au mercredi pour le concours, du 1er au 3 pour la consultation.
    // Vrai tant que la personne ne cherche rien de précis : les 3 meilleurs s'effacent dès qu'elle filtre.
    sansFiltre() { return Object.keys(FILTRES_VIDES).every((k) => k === 'tri' || this.filtres[k] === FILTRES_VIDES[k]); },
    podium() {
      const d = new Date(), concours = this.podiumVu === 'concours', { question, podium, cadeau } = this.contenu.gagnants[this.podiumVu];
      const jour = concours ? this.jourSemaine : d.getDate(), visible = podium.length > 0 && (this.mode === 'demo' || jour <= JOURS_HONNEUR);
      const reste = jour <= JOURS_HONNEUR ? JOURS_HONNEUR - jour + 1 : 2, prochain = concours ? this.finSemaine : new Date(d.getFullYear(), d.getMonth() + 1, 1);
      return { visible, question, cadeau, reste, places: podium.length ? podium.map((g) => (visible ? g : { ...g, photo: '' })) : [{}, {}, {}], quand: visible ? 'À l’honneur sur la page des idées : encore ' + accorder(reste, 'jour') : 'Prochain podium le ' + this.dateLongue(prochain) };
    },
    recompenses() { return [...this.memoire.sponsors, ...this.contenu.recompenses]; },
    avisDesAutres() { return this.contenu.avis.map((a) => { const soutenu = this.memoire.soutient.includes(a.id); return { ...a, soutenu, votes: a.votes + (soutenu ? 1 : 0) }; }); },
    semaine() { return Math.floor((Date.now() / 864e5 + 3) / 7); },   // change chaque lundi
    jourSemaine() { return (new Date().getDay() + 6) % 7 + 1; },   // lundi = 1

    // --- Observatoire ---
    comite() { return this.memoire.comite || OBSERVATOIRE.comite.map((fonction, id) => ({ id, fonction, nom: '', photo: '' })); },
    estAdmin() { return this.connecte && (this.mode === 'demo' ? this.admin : !!this.utilisateur.admin); },
    etatsIndice() { const r = REGIONS.find((x) => x.nom === this.regionIndice); return PAYS.filter((p) => !r || r.pays.includes(p)); },
    // Chaque indice a son espace : #/observatoire/diasporas. Sur la page d'un État, on garde le dernier consulté.
    indice() { return INDICES.find((x) => x.id === this.partie) || INDICES.find((x) => x.id === this.indiceVu); },
    autreIndice() { return INDICES.find((x) => x.id !== this.indice.id); },
    etatVu() {
      const { nom, trace, cadre } = this.paysVu, region = REGIONS.findIndex((r) => r.pays.includes(nom)), idees = this.ideesDe(nom), n = PAYS.indexOf(nom);
      const indices = INDICES.map((x) => {
        const score = this.scoreDe(nom, x.id), classes = PAYS.map((p) => this.scoreDe(p, x.id)).filter((s) => s !== null);
        return { ...x, score, rang: classes.filter((s) => s > score).length + 1, classes: classes.length };
      });
      return {
        nom, trace, cadre, region: REGIONS[region].nom, notes: this.memoire.indices[nom] || {}, indices,
        idees, soutiens: idees.reduce((t, i) => t + i.soutiens, 0), phare: [...idees].sort((a, b) => b.soutiens - a.soutiens)[0],
        votes: this.contenu.resultats.filter((r) => r.regions?.[region]?.[0]).map((r) => ({ question: r.question, part: r.regions[region][1] })),
        avant: PAYS[(n + PAYS.length - 1) % PAYS.length], apres: PAYS[(n + 1) % PAYS.length],
      };
    },
    // Les trois questions du thème choisi, et si la personne y a déjà répondu.
    questionsBarometre() { return OBSERVATOIRE.barometre.filter((b) => b.groupe === this.groupeBarometre); },
    barometreFait() { return !!this.memoire.barometre && this.questionsBarometre.every((b) => this.memoire.barometre[b.id]); },
    // Le baromètre d'un État. En dessous de 20 réponses, on ne montre rien : ce serait trompeur.
    barometreEtat() {
      const { nom } = this.paysVu, r = REGIONS.findIndex((x) => x.pays.includes(nom)), pays = REGIONS[r].pays, rang = pays.indexOf(nom);
      const cartes = this.questionsBarometre.map((b) => {
        const { barometre, barometrePays, partDuPays } = this.contenu, region = barometre[b.id]?.[r] || [0, 0, 0, 0, 0];
        const notes = partDuPays ? partDuPays(region, pays.length, rang) : barometrePays?.[nom]?.[b.id] || [0, 0, 0, 0, 0];
        return { ...b, ...this.compterNotes(notes), region: this.compterNotes(region).accord };
      });
      return { cartes, total: cartes[0].total, assez: cartes[0].total >= MINIMUM_BAROMETRE };
    },
    documentsEtat() { return this.memoire.documents.filter((d) => d.pays === this.paysVu.nom); },
    alertesEtat() { return this.documentsEtat.filter((d) => d.type === 'Alerte').length; },
    toutesNotes() { return [...this.memoire.documents.filter((d) => d.type !== 'Rapport').map((d) => ({ ...d, image: d.type === 'Alerte' ? 'note-alerte' : 'jeu-ratification', pour: d.pays })), ...this.contenu.notes]; },
    statsBarometre() {
      const r = this.regionBarometre, n = r === 'Diasporas' ? REGIONS.length : REGIONS.findIndex((x) => x.nom === r), mien = this.mode === 'demo' && this.memoire.barometre;   // sur la plateforme, le serveur l'a déjà compté
      return this.questionsBarometre.map((b) => {
        const regions = this.contenu.barometre[b.id] || [], lignes = r ? [regions[n] || [0, 0, 0, 0, 0]] : regions;
        const notes = [0, 1, 2, 3, 4].map((i) => lignes.reduce((t, l) => t + l[i], 0) + (!r && mien && mien[b.id] === i + 1 ? 1 : 0));
        const total = notes.reduce((a, x) => a + x, 0), part = (x) => (total ? x / total : 0), parts = notes.map((x) => Math.round(part(x) * 100)), haut = Math.max(...notes, 1);
        return { ...b, total, accord: Math.round(part(notes[3] + notes[4]) * 100), moyenne: part(notes.reduce((t, x, i) => t + x * (i + 1), 0)).toLocaleString('fr-FR', { minimumFractionDigits: 1, maximumFractionDigits: 1 }), barres: parts.map((part, i) => ({ part, hauteur: notes[i] / haut * 100, moi: !!mien && mien[b.id] === i + 1 })) };
      });
    },
    jeux() { const m = simplifier(this.motDonnees); return OBSERVATOIRE.donnees.filter((d) => simplifier(d.titre + ' ' + d.texte).includes(m)); },

    notifications() { return [...this.memoire.idees.flatMap((i) => [i.refus && `Photo refusée : ${i.refus}. Vous pouvez en proposer une autre.`, this.idees.find((x) => x.id === i.id)?.statut === 'cachee' ? `« ${i.titre} » est cachée. Corrigez-la, elle reparaît aussitôt.` : `« ${i.titre} » est en ligne.`].filter(Boolean)), ...this.memoire.sponsors.map((s) => `Votre récompense « ${s.lot} » est annoncée. Remettez-la au gagnant sous 14 jours.`)]; },
    typeFormulaire() { return this.typeDe(this.formulaire.type); },
  },

  methods: {
    accorder, simplifier,
    // --- Preuves venues de Goodways ---
    pratiquesDe(theme, sujet) {
      const l = PRATIQUES_THEMES[theme] || [], premier = PRATIQUES_SUJETS[sujet];
      return [...new Set([...(premier ? [premier] : []), ...l])].map((id) => ({ id, ...PRATIQUES[id] }));
    },
    voirPratique(p) { this.cible = p; this.fenetre = 'pratique'; },
    // --- Les six forces ---
    dessinNu(cle, forces) { return dessinerSona(cle, forces); },
    dessin(idee) { return dessinerSona(idee.titre, this.nbForces(idee)); },
    // Une force vient de l'auteur, sinon du premier membre qui l'a ajoutée.
    forcesDe(idee) {
      return FORCES.map((f) => {
        const brut = idee.reponses[f.id], liste = Array.isArray(brut) ? brut.filter(Boolean) : null, sien = liste ? liste[0] : brut;
        if (sien) return { ...f, texte: sien, liste, pratique: f.id === 'exemple' && PRATIQUES[sien] ? { id: sien, ...PRATIQUES[sien] } : null };
        const apport = idee.commentaires.find((c) => c.force === f.id);
        return { ...f, texte: apport?.texte || '', par: apport?.auteur };
      });
    },
    nbForces(idee) { return this.forcesDe(idee).filter((f) => f.texte).length; },
    manques(idee) { const l = this.forcesDe(idee).filter((f) => !f.texte).map((f) => f.manque); return l.length > 1 ? l.slice(0, -1).join(', ') + ' et ' + l[l.length - 1] : l[0] || ''; },
    // La palabre : les avis, les offres d'aide, et les apports qui doublent une force déjà donnée.
    paroles(idee) { const pris = this.forcesDe(idee).filter((f) => f.par).map((f) => f.texte); return idee.commentaires.filter((c) => !c.force || !pris.includes(c.texte)); },
    echelleDe(idee) { return ECHELLES.find((e) => e.id === idee.echelle); },
    origineDe(idee) { return this.idees.find((i) => i.id === idee.origine || i.titre === idee.origine); },
    variantesDe(idee) { return this.publiees.filter((i) => i.origine && (i.origine === idee.id || i.origine === idee.titre)); },
    ajouterPoint(idee, force) { this.cible = idee; this.point = force; this.textePoint = ''; this.fenetre = 'point'; },
    envoyerPoint() {
      const idee = this.cible, force = this.point, texte = this.textePoint;
      this.siConnecte(() => this.soumettre('POST', '/idees/' + idee.id + '/commentaires', { texte, force }, () => {
        this.memoire.commentaires.push({ idee: idee.id, auteur: this.compte.prenom + ' ' + this.compte.nom, texte, force });
        this.fermer();
        this.dire(force === 'aide' ? 'Merci. Votre aide est proposée.' : 'Merci. Le dessin de l’idée a grandi.');
      }));
    },
    // Un défi par domaine, qui change chaque semaine.
    defiSemaine(famille) { const l = SUJETS.filter((s) => this.themeDe(s.theme).famille === famille); return l[this.semaine * 7 % l.length]; },
    // --- Listes de pays et de défis ---
    choixFiltre(cle) { return { theme: THEMES, echelle: ECHELLES, groupe: GROUPES_AUTEUR, tri: TRIS }[cle].find((x) => x.id === this.filtres[cle]); },
    iconeDefi(s) { return DESSINS_DEFIS[ICONES_DEFIS[s.titre]] || `<path d="${this.themeDe(s.theme).icone}"></path>`; },
    estLarge(t) { return TERRITOIRES_LARGES.includes(t); },
    carteRegion,
    silhouette(pays) { return PAYS_AFRIQUE.find((p) => p.nom === pays); },
    nombreDans(t) { return this.publiees.filter((i) => estDans(i.territoire, t)).length; },
    drapeau(pays) {
      const n = DRAPEAUX[pays];
      return n === undefined ? { visibility: 'hidden' } : { backgroundPosition: `${n % COLONNES_DRAPEAUX * 100 / (COLONNES_DRAPEAUX - 1)}% ${Math.floor(n / COLONNES_DRAPEAUX) * 100 / (LIGNES_DRAPEAUX - 1)}%` };
    },
    ouvrirListe(quoi) {
      this.liste = quoi; this.chercheListe = ''; this.defiSurvol = null;
      const z = ZONES_LISTE.find((x) => x.groupes.some((g) => g.pays.includes(this.valeurListe))) || (this.valeurListe === DIASPORAS && ZONES_LISTE[1]);
      this.zoneListe = z ? z.nom : 'Afrique';
      this.$refs.liste.showModal();
      // Au téléphone, le clavier cacherait la liste : on ne l'ouvre pas tout seul.
      if (!this.petitEcran) this.$nextTick(() => this.$refs.cherche?.focus());
    },
    fermerListe() { this.$refs.liste.close(); },
    premierDeListe() {
      const d = this.liste === 'defi' ? this.defisListe[0]?.titre : this.largesListe[0] || this.groupesListe[0]?.pays[0];
      if (this.chercheListe && d) this.prendre(d);
    },
    prendre(p) {
      const quoi = this.liste;
      this.fermerListe();
      if (quoi.startsWith('f-')) this.filtres[quoi.slice(2)] = p;
      else if (quoi === 'filtre') this.filtres.territoire = p;
      else if (quoi === 'defi') this.formulaire.sujet = p;
      else if (quoi === 'auteur') this.formulaire.type = p;
      else if (quoi === 'etat') this.ouvrirEtat(p);
      else this.formulaire.territoire = p;
      this.erreur = '';
    },
    // La présentation, en six écrans.
    ouvrirAide(n) { this.ecranAide = n; this.fenetre = 'aide'; },
    // --- L'étincelle ---
    tirageDuJour() { const n = Math.floor(Date.now() / 864e5); return { sujet: SUJETS[n * 37 % SUJETS.length], gens: GENS[n % GENS.length], contrainte: CONTRAINTES[n % CONTRAINTES.length] }; },
    tirer() {
      const t = this.tirage, g = this.garde, autre = (liste, actuel, garder) => { let x = actuel; while (!garder && x === actuel) x = liste[Math.floor(Math.random() * liste.length)]; return x; };
      this.tirage = { sujet: autre(SUJETS, t.sujet, g.sujet), gens: autre(GENS, t.gens, g.gens), contrainte: autre(CONTRAINTES, t.contrainte, g.contrainte) };
    },
    // La dictée du téléphone ou du navigateur : la personne parle, le texte s'écrit dans le champ.
    // Aucun son n'est gardé ni envoyé à AfricanS. Sans dictée, on indique le micro du clavier.
    dicter(champ, max) {
      if (this.ecoute) { const meme = this.ecoute === champ; this.arreterDictee(); if (meme) return; }
      const Reconnaissance = window.SpeechRecognition || window.webkitSpeechRecognition, absente = () => { this.sansDictee = true; this.arreterDictee(); };
      if (!Reconnaissance) { absente(); return; }
      const ou = champ in this.formulaire ? this.formulaire : champ === 'texte' ? this.agent : this, debut = ou[champ].trim(), r = this.dictee = new Reconnaissance();
      Object.assign(r, { lang: 'fr-FR', continuous: true, interimResults: true });
      r.onresult = (e) => { ou[champ] = (debut + ' ' + [...e.results].map((x) => x[0].transcript).join(' ')).trim().slice(0, max); };
      r.onerror = absente;
      r.onend = () => { if (this.dictee === r) this.ecoute = ''; };
      try { r.start(); this.ecoute = champ; this.sansDictee = false; } catch { absente(); }
    },
    arreterDictee() { const r = this.dictee; this.dictee = null; this.ecoute = ''; if (r) r.stop(); },
    themeDe(id) { return THEMES.find((t) => t.id === id) || THEMES[THEMES.length - 1]; },
    sujetDe(titre) { return this.tousSujets.find((s) => s.titre === titre); },
    typeDe(id) { return TYPES_AUTEUR.find((t) => t.id === id); },
    statutDe(id) { return STATUTS.find((s) => s.id === id) || { id: 'cachee', nom: 'Cachée', aide: 'Plusieurs membres l’ont signalée.' }; },
    rangStatut(id) { return STATUTS.findIndex((s) => s.id === id); },
    themesDe(famille) { return THEMES.filter((t) => t.famille === famille); },
    vueCitoyenne({ date, aime, naime }) {
      const v = VUE_CITOYENNE, jours = Math.floor((Date.now() - date) / 864e5), avis = aime + naime, part = avis ? Math.round(aime / avis * 100) : 0;
      if (jours < v.jours) return { avis, part, enVue: true, note: 'Encore ' + accorder(v.jours - jours, 'jour') };
      const retour = part >= v.part && avis >= v.avis && Math.floor(jours / 7) % v.retour === 0;
      return { avis, part, enVue: retour, retour, note: retour ? 'De retour' : '' };
    },
    sujetsDe(famille) { return this.themesDe(famille).reduce((n, t) => n + this.nombreSujets(t.id), 0); },
    contour(nom) { return PAYS_AFRIQUE.find((p) => p.nom === nom); },
    nombreSujets(theme) { return (SUJETS_PAR_THEME[theme] || []).length; },
    ideesDe(pays) { return this.publiees.filter((i) => paysParent(i.territoire) === paysParent(pays)); },
    memeProbleme(idee) { return this.publiees.filter((i) => i.sujet === idee.sujet && i.id !== idee.id).sort((a, b) => b.soutiens - a.soutiens).slice(0, 3); },
    ideesSujet(titre) { return this.publiees.filter((i) => i.sujet === titre).length; },
    ideesTheme(id) { return this.publiees.filter((i) => i.theme === id); },
    initiales(nom) { return nom.replace(/\(.*\)/, '').split(/[\s.]+/).filter(Boolean).slice(0, 2).map((m) => m[0]).join('').toUpperCase(); },
    avancee(i) { return Math.min(100, Math.round(i.soutiens / SEUIL_SYNTHESE * 100)); },
    // Jours qui restent pour soutenir une idée. 0 : le vote est terminé.
    joursVote(i) { return Math.max(0, JOURS_VOTE - Math.floor((Date.now() - (i.publieLe || i.date)) / 864e5)); },
    ilYA(date) {
      const j = Math.floor((Date.now() - date) / 864e5);
      if (j < 1) return 'aujourd’hui';
      if (j < 7) return 'il y a ' + accorder(j, 'jour');
      return 'il y a ' + accorder(Math.floor(j / 7), 'semaine');
    },
    dateLongue(d) { return d.toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' }).replace(/^1 /, '1er '); },

    // --- Échanges avec le serveur (sans effet dans la démonstration) ---
    async charger() {
      try {
        const { contenu, memoire } = await this.services.charger();
        if (contenu) this.contenu = contenu;
        if (memoire) this.memoire = memoire;
        Object.assign(this, { pret: true, panne: '' });
      } catch (e) { if (this.pret) this.dire(e.message); else this.panne = e.message; }
    },
    // Rend la réponse du serveur, ou null si l'envoi a échoué.
    async envoyer(methode, chemin, corps) {
      try { return await this.services.envoyer(methode, chemin, corps); } catch (e) { this.erreur = e.message; this.dire(e.message); return null; }
    },
    // Pour les formulaires : un seul envoi à la fois. « reussi » ne s'exécute que si le serveur a accepté.
    async soumettre(methode, chemin, corps, reussi) {
      if (this.envoi) return;
      Object.assign(this, { envoi: true, erreur: '' });
      const retour = await this.envoyer(methode, chemin, corps);
      this.envoi = false;
      if (!retour) return;
      reussi(retour);
      if (this.mode === 'api') this.charger();
    },
    // Pour les boutons : la page change tout de suite, et revient en arrière si l'envoi échoue.
    async signifier(methode, chemin, corps) { if (!await this.envoyer(methode, chemin, corps)) this.charger(); },

    // --- Navigation ---
    lien(chemin) { return this.base ? this.base + (chemin && '/' + chemin.split('/').map(encodeURIComponent).join('/')) : '#/' + chemin; },
    // filtres : ceux à appliquer, {} pour repartir de zéro, rien pour garder les filtres en cours.
    aller(chemin, filtres) {
      if (filtres) this.filtres = { ...FILTRES_VIDES, ...filtres };
      this.defilements[this.adresse] = scrollY;
      this.defilements[chemin] = 0;
      if (chemin === this.adresse) return scrollTo(0, 0);
      this.avance = true;
      if (this.base) this.$emit('naviguer', this.lien(chemin)); else location.hash = '#/' + chemin;
    },
    // Depuis l'accueil d'Ideaforces, la flèche ramène à la rubrique du site.
    retour() {
      if (this.pas > 0) history.back();
      else if (this.page === 'accueil') this.$emit('naviguer', LIENS.novagouv);
      else this.aller('');
    },
    async entrer(adresse, ancienne) {
      Object.assign(this, { erreur: '', grandeCarte: false, motSujet: '', commentee: '', ronde: '', texteCommentaire: '' });
      if (adresse.split('/')[0] === 'theme' && this.avance && !this.ongletDemande) this.onglet = 'idees';
      this.ongletDemande = false;
      this.pas = Math.max(0, this.pas + (this.avance ? 1 : -1));
      this.avance = false;
      await this.$nextTick();
      const memeLieu = [adresse, ancienne].every((a) => a === 'observatoire' || VOLETS_OBSERVATOIRE.some((v) => a === 'observatoire/' + v.id));
      if (!memeLieu) scrollTo(0, this.defilements[adresse] || 0);
      document.querySelector('.ideaforces h1')?.focus({ preventScroll: true });
    },
    ouvrirTheme(id, onglet) { this.ongletDemande = !!onglet; if (onglet) this.onglet = onglet; this.aller('theme/' + id, {}); },
    changerRang(pas) { this.numero += pas; if (this.petitEcran) document.querySelector('.ideaforces .outils-liste')?.scrollIntoView(); },

    // --- Fenêtres ---
    fermer() { this.arreterDictee(); this.fenetre = ''; this.suite = null; },
    suivreAide(chemin) { this.fermer(); if (chemin) this.aller(chemin, {}); else this.$nextTick(() => this.proposer()); },
    compterNotes(notes) {
      const total = notes.reduce((a, x) => a + x, 0), haut = Math.max(...notes, 1);
      return { total, accord: total ? Math.round((notes[3] + notes[4]) / total * 100) : 0, barres: notes.map((x) => ({ part: total ? Math.round(x / total * 100) : 0, hauteur: x / haut * 100 })) };
    },
    ajouterDocument() {
      const { type, titre, lien } = this.document;
      const nouveau = { pays: this.etatVu.nom, type, titre, lien: /^https?:\/\//i.test(lien) ? lien : '' };
      this.soumettre('POST', '/documents', nouveau, () => {
        this.memoire.documents.unshift({ id: 'd' + Date.now(), ...nouveau });
        this.document = { type: 'Note', titre: '', lien: '' };
        this.fermer();
        this.dire('Document ajouté.');
      });
    },
    retirerDocument(d) {
      this.soumettre('DELETE', '/documents/' + d.id, null, () => { this.memoire.documents = this.memoire.documents.filter((x) => x.id !== d.id); this.dire('Document retiré.'); });
    },
    // Un État n'a un score que si toutes les notes de l'indice sont connues.
    scoreDe(nom, indice = this.indice.id) {
      const n = this.memoire.indices[nom], v = n && INDICES.find((x) => x.id === indice).dimensions.map((d) => n[d.id]);
      return v && v.every((x) => typeof x === 'number') ? Math.round(v.reduce((a, b) => a + b, 0) / v.length) : null;
    },
    couleurScore(nom) { const s = this.scoreDe(nom); return s === null ? '#EAD3BF' : PALIERS_INDICE.find((p) => s >= p.min).couleur; },
    ouvrirEtat(nom) { Object.assign(this, { survol: '', indiceVu: this.indice.id }); this.aller('observatoire/pays/' + nom); },
    saisirNotes() { this.saisie = { ...this.etatVu.notes }; this.fenetre = 'notes'; },
    enregistrerNotes() {
      const { nom } = this.etatVu, notes = Object.fromEntries(Object.entries(this.saisie).filter(([, v]) => typeof v === 'number'));
      this.soumettre('PUT', '/indices/' + encodeURIComponent(nom), notes, () => { this.memoire.indices[nom] = notes; this.fermer(); this.dire('Données enregistrées.'); });
    },
    ouvrirRegions(r) { this.cible = r; this.regionVue = ''; this.fenetre = 'regions'; },
    voteDuPays(nom) { const region = REGIONS.find((r) => r.pays.includes(nom)).nom; return this.votesRegions.find((v) => v.nom === region); },
    ouvrirSujet(s) { this.cible = s; this.fenetre = 'sujet'; },
    dire(texte) { this.message = texte; clearTimeout(this.minuterie); this.minuterie = setTimeout(() => { this.message = ''; }, 6000); },
    // Fait l'action si la personne est connectée. Sinon demande la connexion, puis reprend.
    siConnecte(action) { if (this.connecte) return action(); if (this.mode === 'api') return this.$emit('connexion'); this.fenetre = 'connexion'; this.suite = action; },
    seConnecter() { this.connecteDemo = true; const suite = this.suite; this.fermer(); if (suite) this.$nextTick(suite); },

    // --- Proposer une idée ---
    // Le brouillon reste si on ferme la fenêtre. Seuls les champs donnés ici changent.
    proposer(prerempli = {}) {
      const { sujet } = prerempli;
      const theme = prerempli.theme || this.sujetDe(sujet)?.theme || this.theme?.id;
      Object.assign(this.formulaire, { concours: false, appel: false, origine: '', corrige: '' }, prerempli, theme ? { theme } : {});
      this.agent = { texte: this.formulaire.titre, travaille: false, pret: false, choix: [] };
      this.etape = 1;
      this.fenetre = 'idee';
    },
    // L'agent range les mots de la personne dans la fiche. Il n'écrit rien à sa place et ne met rien en ligne.
    async preparerFiche() {
      this.arreterDictee();
      const { texte } = this.agent;
      if (texte.length < 20) { this.erreur = 'Écrivez au moins une phrase entière.'; return; }
      if (COORDONNEES.test(texte)) { this.erreur = 'Retirez le numéro ou l’adresse : tout le monde les verrait.'; return; }
      this.erreur = ''; this.agent.travaille = true;
      try {
        const r = await this.services.preparer(texte), f = this.formulaire, sujet = this.sujetDe(r.sujet);
        if (this.fenetre !== 'idee') return;
        if (sujet) Object.assign(f, { theme: sujet.theme, sujet: sujet.titre });
        Object.assign(f, { territoire: r.territoire || f.territoire, titre: r.titre || f.titre, probleme: r.probleme || f.probleme, solution: r.solution || f.solution, appel: Boolean(r.appel), pour: r.pour?.length ? r.pour : f.pour });
        this.agent.pret = true;
        this.agent.choix = [r.sujet, ...(r.autres || [])].filter((t) => this.sujetDe(t));
        if (f.sujet && f.territoire) this.etape = 2;
      } catch { this.erreur = 'L’agent ne répond pas. Remplissez la fiche vous-même, votre texte est gardé.'; }
      finally { this.agent.travaille = false; }
    },
    // Deux doutes possibles : l'adresse n'est pas officielle, ou elle ne ressemble pas au nom écrit.
    douteInstitution(nom, domaine) {
      const simple = (t) => t.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, ''), communs = ['mairie', 'commune', 'ville', 'ministere', 'republique', 'direction', 'gouvernement', 'departement', 'national', 'nationale', 'agence', 'conseil', 'region', 'pour', 'dans', 'avec'];
      if (!DOMAINES_OFFICIELS.some((d) => d.test(domaine))) return 'L’adresse n’est pas officielle.';
      const mots = simple(nom).split(/[^a-z]+/).filter((m) => m.length > 3 && !communs.includes(m)), adresse = simple(domaine).replace(/[^a-z]/g, '');
      return mots.some((m) => adresse.includes(m)) ? '' : 'Le nom ne se retrouve pas dans l’adresse.';
    },
    // --- Institution : un code part à son courriel officiel. Personne chez AfricanS n'intervient. ---
    demanderCode() {
      const o = this.officiel, courriel = o.courriel.toLowerCase();
      o.erreur = o.nom.length < 3 ? 'Écrivez le nom officiel de l’institution.'
        : !/^[^\s@]+@[^\s@]+\.[a-z]{2,}$/.test(courriel) ? 'Vérifiez l’adresse de courriel.' : '';
      if (o.erreur) return;
      this.siConnecte(() => {
        this.fenetre = 'idee';
        this.soumettre('POST', '/institutions/code', { nom: o.nom, type: this.formulaire.type, courriel }, () => { Object.assign(o, { envoye: true, code: '' }); this.$nextTick(() => this.$refs.code?.focus()); });
      });
    },
    confirmerCode() {
      const o = this.officiel;
      o.erreur = !/^\d{6}$/.test(o.code) ? 'Le code a six chiffres.' : this.mode === 'demo' && o.code !== '123456' ? 'Ce code n’est pas le bon.' : '';
      if (o.erreur) return;
      this.soumettre('POST', '/institutions/confirmer', { code: o.code }, (r) => {
        const fin = new Date(); fin.setMonth(fin.getMonth() + MOIS_CONFIRMATION);
        const domaine = o.courriel.toLowerCase().split('@')[1];
        this.memoire.institution = r.institution || { nom: o.nom, type: this.formulaire.type, domaine, doute: this.douteInstitution(o.nom, domaine), fin: fin.getTime() };
        this.officiel = { nom: '', courriel: '', code: '', envoye: false, erreur: '' };
        this.dire(this.memoire.institution.doute ? 'Code accepté. L’institution paraîtra avec la mention « à vérifier ».' : 'C’est confirmé. Votre idée paraîtra au nom de l’institution.');
      });
    },
    quitterInstitution() { this.memoire.institution = null; this.signifier('DELETE', '/institutions/moi'); },
    etapeSuivante() {
      this.arreterDictee();
      const f = this.formulaire;
      if (this.etape === 1 && f.theme !== 'autres' && !f.sujet) { this.erreur = 'Choisissez un défi.'; return; }
      if (this.etape === 1 && !f.territoire) { this.erreur = 'Choisissez un pays ou un territoire.'; return; }
      if (this.etape >= 2 && [f.titre, f.probleme, f.solution, f.limite].some((x) => COORDONNEES.test(x || ''))) { this.erreur = 'Retirez le numéro ou l’adresse : tout le monde les verrait.'; return; }
      if (this.etape < 3) { this.etape++; return; }
      this.siConnecte(this.publier);
    },
    publier() {
      const f = this.formulaire, nouveau = f.sujet === NOUVEAU_SUJET, sure = this.institution?.doute ? null : this.institution;
      const idee = {
        titre: f.titre, sujet: nouveau ? f.nouveauSujet : f.sujet, sujetPropose: nouveau, theme: f.theme,
        auteur: sure?.nom || this.compte.prenom + ' ' + this.compte.nom, verifie: Boolean(sure), domaine: sure?.domaine || '', aVerifier: !sure && this.institution ? { nom: this.institution.nom, type: this.institution.type } : null, type: this.typeFormulaire.institution && !sure ? 'citoyen' : f.type, typeAutre: f.type === 'autre' ? f.typeAutre : '', territoire: f.territoire,
        date: Date.now(), aime: 0, soutiens: 0, statut: 'debat', signalements: 0, corrigee: false, concours: f.concours, photo: f.photo, image: f.image, commentaires: [],
        lieu: f.lieu, pour: [...f.pour], echelle: f.echelle, appel: f.appel, origine: f.origine,
        reponses: { probleme: f.probleme, objectif: f.objectif, solution: f.appel ? '' : f.solution, pas: f.pas.filter(Boolean), cout: f.cout, exemple: f.exemple, limite: f.limite, acteurs: f.acteurs, outils: f.outils.join(', '), chacun: f.chacun },
      };
      this.soumettre('POST', '/idees', { ...idee, typeDemande: f.type, fil: f.fil }, ({ id = 'moi-' + Date.now() }) => {
        const v = this.memoire.idees.findIndex((i) => i.id === f.corrige);
        if (v >= 0) { delete this.memoire.caches[f.corrige]; this.memoire.idees[v] = { ...this.memoire.idees[v], ...idee, id: f.corrige, date: this.memoire.idees[v].date, corrigee: true }; this.cible = this.memoire.idees[v]; this.formulaire = { ...FORMULAIRE_VIDE, outils: [], pour: [], pas: [''] }; this.fermer(); this.dire('Votre idée corrigée est de nouveau en ligne.'); return; }
        this.memoire.idees.unshift({ id, ...idee });
        this.cible = this.memoire.idees[0];
        if (f.fil) this.memoire.fil.push(id);
        this.formulaire = { ...FORMULAIRE_VIDE, outils: [], pour: [], pas: [''] };
        this.fenetre = 'merci';
      });
    },

    // --- Réactions ---
    basculer(liste, idee) {
      this.siConnecte(() => {
        const l = this.memoire[liste], n = l.indexOf(idee.id);
        if (n < 0) l.push(idee.id); else l.splice(n, 1);
        if (liste === 'soutient') {
          this.fete = n < 0 ? idee.id : '';
          clearTimeout(this.finFete);
          this.finFete = setTimeout(() => { this.fete = ''; }, 1200);
          if (n < 0) this.dire('Merci ! Vous êtes le soutien n° ' + (idee.soutiens + 1) + '.');
        }
        this.signifier('POST', '/reactions', { cible: idee.id, type: liste, actif: n < 0 });
      });
    },
    // Trois animaux sous l'idée ; celui que j'ai choisi prend la troisième place.
    rapides(idee) {
      const t = ANIMAUX.slice(0, 3), m = ANIMAUX.find((a) => a.id === idee.mien);
      return !m || t.includes(m) ? t : [t[0], t[1], m];
    },
    // Toucher le même animal le retire ; un autre le remplace.
    reagir(idee, animal) {
      this.siConnecte(() => {
        const m = this.memoire.animaux, retrait = m[idee.id] === animal;
        if (retrait) delete m[idee.id]; else m[idee.id] = animal;
        this.ronde = '';
        this.saut = retrait ? '' : idee.id + animal;
        clearTimeout(this.finSaut);
        this.finSaut = setTimeout(() => { this.saut = ''; }, 1000);
        this.signifier(retrait ? 'DELETE' : 'PUT', '/reactions/' + idee.id, { animal });
      });
    },
    partager(idee) { this.cible = idee; this.motPartage = ''; this.fenetre = 'partage'; },
    relayer(idee) {
      this.siConnecte(() => {
        const l = this.memoire.fil, n = l.indexOf(idee.id);
        if (n < 0) l.push(idee.id); else l.splice(n, 1);
        this.signifier('POST', '/fil', { idee: idee.id, mot: this.motPartage, actif: n < 0 });
        this.fermer();
        this.dire(n < 0 ? 'C’est sur votre fil d’actualité.' : 'C’est retiré de votre fil.');
      });
    },
    // --- Photo d'une idée ---
    async lirePhoto(e, taille, carre) {
      const fichier = e.target.files[0];
      e.target.value = '';
      if (!fichier) return '';
      this.erreur = '';
      try { return await reduirePhoto(fichier, taille, carre); } catch { this.erreur = 'Cette photo ne s’ouvre pas. Choisissez un fichier JPG ou PNG.'; return ''; }
    },
    async joindrePhoto(e) { const image = await this.lirePhoto(e, 960); if (image) Object.assign(this.formulaire, { image, imageSure: false }); },
    // Une idée se cache seule. Plus elle est soutenue, plus il faut de signalements : un petit groupe ne peut pas la faire taire.
    remonter() { this.$nextTick(() => document.querySelector('.ideaforces .idees')?.scrollIntoView({ block: 'start' })); },
    seuilSignalements(i) { return Math.max(SIGNALEMENTS_MIN, Math.ceil(i.soutiens * SIGNALEMENTS_PART)); },
    estCachee(i, force) { return force === undefined ? (i.signalements || 0) >= this.seuilSignalements(i) : force; },
    estMienne(i) { return this.memoire.idees.some((x) => x.id === i.id) || this.vueAuteur === i.id; },
    // Facultatif : un administrateur qui connaît l'institution peut la confirmer. Rien n'attend son accord.
    confirmerInstitution(idee) {
      this.soumettre('POST', '/idees/' + idee.id + '/institution', {}, () => { const i = this.memoire.idees.find((x) => x.id === idee.id); if (i) Object.assign(i, { auteur: i.aVerifier.nom, type: i.aVerifier.type, verifie: true, aVerifier: null }); this.dire('Institution confirmée.'); });
    },
    // Réservé aux administrateurs, pour une urgence : cacher ou remettre. Rien n'attend leur accord.
    cacher(idee, oui) {
      this.soumettre('POST', '/idees/' + idee.id + '/cacher', { cacher: oui }, () => { this.memoire.caches[idee.id] = oui; this.dire(oui ? 'Idée cachée. L’auteur est prévenu.' : 'Idée remise en ligne.'); });
    },
    // L'auteur corrige : son idée reparaît aussitôt.
    corriger(idee) { this.proposer({ ...idee.reponses, outils: [], pas: idee.reponses.pas?.length ? [...idee.reponses.pas] : [''], titre: idee.titre, sujet: idee.sujet, territoire: idee.territoire, type: idee.type, pour: [...(idee.pour || [])], echelle: idee.echelle || '', appel: !!idee.appel, corrige: idee.id }); },
    // À 300 soutiens : la synthèse est déjà écrite avec les forces, l'auteur la relit et l'ouvre à tous.
    resume(idee) { return idee.synthese || this.forcesDe(idee).filter((f) => f.texte).map((f) => f.nom + ' : ' + (f.pratique ? f.pratique.titre : (f.liste || [f.texte]).join(', ')).replace(/\.$/, '') + '.').join('\n'); },
    ouvrirSynthese(idee) {
      const texte = this.texteSynthese.trim() || this.resume(idee);
      this.soumettre('POST', '/idees/' + idee.id + '/synthese', { texte }, () => { this.memoire.syntheses[idee.id] = texte; this.texteSynthese = ''; this.vueAuteur = ''; this.dire('Merci. Votre synthèse est ouverte à tous.'); });
    },
    adressePublique(idee) { const chemin = idee.chemin || 'idee/' + idee.id; return this.base ? location.origin + this.lien(chemin) : LIENS.ideaforces + '#/' + encodeURI(chemin); },
    // Mêmes réseaux que « construireReseaux » de la plateforme (usePartageExterne.ts).
    reseaux(idee) {
      const adresse = this.adressePublique(idee), url = encodeURIComponent(adresse), mots = '« ' + idee.titre + (idee.genre ? ' » À voir sur Ideaforces, AfricanS.' : ' » Une idée à lire sur Ideaforces, AfricanS.'), texte = encodeURIComponent(mots);
      return [
        { id: 'whatsapp', nom: 'WhatsApp', lien: `https://wa.me/?text=${texte}%20${url}` },
        { id: 'facebook', nom: 'Facebook', lien: `https://www.facebook.com/sharer/sharer.php?u=${url}` },
        { id: 'x', nom: 'X', lien: `https://twitter.com/intent/tweet?url=${url}&text=${texte}` },
        { id: 'linkedin', nom: 'LinkedIn', lien: `https://www.linkedin.com/sharing/share-offsite/?url=${url}` },
        { id: 'telegram', nom: 'Telegram', lien: `https://t.me/share/url?url=${url}&text=${texte}` },
      ].map((r) => ({ ...r, logo: `<svg viewBox="0 0 ${LOGOS_RESEAUX[r.id][0]} ${LOGOS_RESEAUX[r.id][1]}"><path d="${LOGOS_RESEAUX[r.id][2]}"></path></svg>` }));
    },
    courriel(idee) { return 'mailto:?subject=' + encodeURIComponent(idee.titre) + '&body=' + encodeURIComponent(idee.titre + ' ' + this.adressePublique(idee)); },
    // La feuille de partage du téléphone : Instagram, TikTok, SMS et le reste.
    async partageTelephone(idee) { try { await navigator.share({ title: idee.titre, text: idee.titre, url: this.adressePublique(idee) }); } catch { /* annulé : rien à dire */ } },
    async copier(idee) {
      try { await navigator.clipboard.writeText(this.adressePublique(idee)); this.dire('Lien copié.'); } catch { this.dire('Copie impossible ici : ' + this.adressePublique(idee)); }
    },
    async ouvrirCommentaires(i) {
      this.commentee = this.commentee === i.id ? '' : i.id;
      this.texteCommentaire = '';
      await this.$nextTick();
      document.getElementById('c-' + this.commentee)?.focus();
    },
    commenter(idee) {
      const texte = this.texteCommentaire;
      this.siConnecte(() => this.soumettre('POST', '/idees/' + idee.id + '/commentaires', { texte }, () => {
        this.memoire.commentaires.push({ idee: idee.id, auteur: this.compte.prenom + ' ' + this.compte.nom, texte });
        this.texteCommentaire = '';
      }));
    },
    signaler(cible) { this.cible = cible; this.motif = ''; this.fenetre = 'signalement'; },
    envoyerSignalement() {
      const { id = '', titre = '', texte = '' } = this.cible;
      if (id && this.memoire.signales.includes(id)) { this.fermer(); this.dire('Vous l’avez déjà signalée.'); return; }
      this.soumettre('POST', '/signalements', { cible: id, extrait: titre || texte, motif: this.motif }, () => {
        if (id) this.memoire.signales.push(id);
        const vue = this.idees.find((i) => i.id === id);
        this.fermer();
        this.dire(vue?.statut === 'cachee' ? 'Merci. Assez de membres l’ont signalée : l’idée est cachée.' : 'Merci. Après plusieurs signalements, elle se cachera toute seule.');
      });
    },

    // --- Carte ---
    choisirPays(nom) { this.paysCarte = nom || null; },
    ouvrirPays(nom) { this.aller('idees', { territoire: nom }); },
    reinitialiser() { Object.assign(this, { paysCarte: null, region: '', motPays: '' }); },

    // --- Consultation, baromètre ---
    donnerAvis() {
      const avis = { choix: this.choixAvis, texte: this.texteAvis, photo: this.photoAvis };
      this.siConnecte(() => this.soumettre('PUT', '/avis', avis, () => { this.memoire.avis = avis; }));
    },
    // --- Récompenses ---
    // cible : « concours », « consultation » ou le titre d'un sujet.
    lotDe(cible) { return this.recompenses.find((r) => r.cible === cible); },
    nomCible(cible) { return { concours: 'Concours de la semaine', consultation: 'Consultation du mois' }[cible] || cible; },
    themeCible(cible) { return this.themeDe({ concours: this.contenu.concours?.theme, consultation: this.contenu.consultation?.theme }[cible] || this.sujetDe(cible)?.theme); },
    ouvrirCible(cible) { if (['concours', 'consultation'].includes(cible)) this.aller(cible, {}); else this.ouvrirSujet(this.sujetDe(cible)); },
    offrir(cible = '') { Object.assign(this.offre, cible ? { cible } : {}); this.fenetre = 'sponsor'; },
    envoyerOffre() {
      this.siConnecte(() => {
        const { sponsor, cible, lot } = this.offre;
        this.soumettre('POST', '/sponsors', { sponsor, cible, lot }, () => {
          this.memoire.sponsors.unshift({ id: 's' + Date.now(), sponsor, cible, lot, etat: 'promis' });
          this.offre = { ...SPONSOR_VIDE };
          this.fermer();
          this.dire('Merci ! Votre récompense est annoncée. Le gagnant confirmera l’avoir reçue.');
          this.aller('recompenses');
        });
      });
    },
    // --- Observatoire : la note des usagers, de 1 à 5. Elle reste séparée de l'indice des experts. ---
    noteUsagers(pays, dimensions) {
      let avis = 0, somme = 0;
      for (const d of dimensions) {
        const [n, t] = this.contenu.appreciation ? this.contenu.appreciation(pays, d.id) : this.contenu.appreciations[pays]?.[d.id] || [0, 0], mienne = this.memoire.notesUsagers[pays + '|' + d.id] || 0;
        avis += n + (mienne ? 1 : 0); somme += t + mienne;
      }
      return { avis, moyenne: avis >= MINIMUM_NOTES ? somme / avis : null, texte: avis >= MINIMUM_NOTES ? (somme / avis).toFixed(1).replace('.', ',') : '—' };
    },
    noteIndice(pays) { return this.noteUsagers(pays, this.indice.dimensions); },
    couleurNote(pays) { if (this.scoreDe(pays) !== null) return this.couleurScore(pays); const m = this.noteIndice(pays).moyenne; return m === null ? '#EAD3BF' : PALIERS_INDICE.find((p) => m * 20 >= p.min).couleur; },
    maNote(pays, d) { return this.memoire.notesUsagers[pays + '|' + d.id] || 0; },
    noter(pays, d, n) {
      this.siConnecte(() => {
        const cle = pays + '|' + d.id, retrait = this.memoire.notesUsagers[cle] === n;
        if (retrait) delete this.memoire.notesUsagers[cle]; else this.memoire.notesUsagers[cle] = n;
        this.signifier(retrait ? 'DELETE' : 'PUT', '/observatoire/notes', { pays, dimension: d.id, note: n });
        this.dire(retrait ? 'Votre note est retirée.' : 'Merci. Votre note est comptée.');
      });
    },
    // Les idées qui répondent à un point de l'observatoire, dans un pays ou partout.
    ideesLiees(themes, pays) { return this.publiees.filter((i) => themes.includes(i.theme) && (!pays || paysParent(i.territoire) === paysParent(pays))).sort((a, b) => b.soutiens - a.soutiens); },
    versIdees(themes, pays) {
      const l = this.ideesLiees(themes, pays);
      if (l.length) this.aller('idees', { theme: l[0].theme, ...(pays ? { territoire: pays } : {}) }); else this.proposer({ theme: themes[0], ...(pays ? { territoire: pays } : {}) });
    },
    motIdees(themes, pays) { const n = this.ideesLiees(themes, pays).length; return n ? accorder(n, 'idée') : '+ Idée'; },
    // Relayer autre chose qu'une idée : une page de l'observatoire, une consultation, un concours, une étude.
    relayerPage(titre, chemin, theme, genre) { this.partager({ id: 'page-' + chemin, titre, chemin, theme, genre, sujet: genre, auteur: 'Ideaforces', territoire: 'AfricanS' }); },
    // --- Contribuer à une étude : un témoignage, un chiffre ou un document, visible par tous ---
    contributionsDe(titre) { return [...this.memoire.contributions, ...this.contenu.contributions].filter((c) => c.etude === titre); },
    contribuer(e) { this.cible = e; this.contribution = { genre: 'Témoignage', texte: '', lien: '' }; this.fenetre = 'etude'; },
    envoyerContribution() {
      const { genre, texte, lien } = this.contribution, etude = this.cible.titre;
      if (COORDONNEES.test(texte)) { this.erreur = 'Retirez le numéro ou l’adresse : tout le monde les verrait.'; return; }
      this.siConnecte(() => this.soumettre('POST', '/etudes/contributions', { etude, genre, texte, lien }, () => {
        this.memoire.contributions.unshift({ etude, genre, texte, lien: /^https?:\/\//i.test(lien) ? lien : '', auteur: this.compte.prenom + ' ' + this.compte.nom, pays: '' });
        this.contribution = { genre: 'Témoignage', texte: '', lien: '' };
        this.dire('Merci. Votre contribution rejoint l’étude.');
      }));
    },
    // --- Rapports et études : être prévenu de la parution ---
    suivi(titre) { return this.memoire.suivis.includes(titre); },
    suivre(titre) {
      this.siConnecte(() => {
        const l = this.memoire.suivis, n = l.indexOf(titre);
        if (n < 0) l.push(titre); else l.splice(n, 1);
        this.signifier('POST', '/suivis', { titre, actif: n < 0 });
        this.dire(n < 0 ? 'C’est noté. Vous serez prévenu à la parution.' : 'Alerte retirée.');
      });
    },
    // --- Comité directeur : réservé aux administrateurs ---
    ouvrirMembre(m) { this.membre = m ? { ...m } : { id: Date.now(), fonction: '', nom: '', photo: '', nouveau: true }; this.fenetre = 'membre'; },
    // La photo est réduite à un carré de 240 px avant d'être gardée.
    async choisirPhoto(e) { this.membre.photo = await this.lirePhoto(e, 240, true) || this.membre.photo; },
    enregistrerMembre() {
      const { nouveau, ...m } = this.membre;
      this.changerComite(nouveau ? [...this.comite, m] : this.comite.map((x) => (x.id === m.id ? m : x)), 'Comité directeur mis à jour.');
    },
    retirerMembre() { this.changerComite(this.comite.filter((x) => x.id !== this.membre.id), 'Membre retiré.'); },
    changerComite(comite, texte) { this.soumettre('PUT', '/comite', { comite }, () => { this.memoire.comite = comite; this.fermer(); this.dire(texte); }); },
    repondreBarometre() {
      const reponses = Object.fromEntries(this.questionsBarometre.map((b) => [b.id, this.reponsesBarometre[b.id]]));
      const envoyer = () => this.soumettre('PUT', '/barometre', reponses, () => { this.memoire.barometre = { ...this.memoire.barometre, ...reponses }; });
      if (this.mode === 'api') this.siConnecte(envoyer); else envoyer();
    },

    refaireBarometre() { const ids = this.questionsBarometre.map((b) => b.id); this.memoire.barometre = Object.fromEntries(Object.entries(this.memoire.barometre).filter(([id]) => !ids.includes(id))); },
    effacerDemo() { try { localStorage.removeItem(CLE); } catch { /* rien à effacer */ } location.hash = '#/'; location.reload(); },
  },
};
</script>

<style src="./style.css"></style>
