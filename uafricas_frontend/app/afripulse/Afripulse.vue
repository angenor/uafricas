<template>
<div class="afripulse" :class="'p-' + page">

  <!-- En-tête de la démonstration : sur la plateforme, c'est celui d'AfricanS qui s'affiche. -->
  <header v-if="entete" class="entete">
    <div class="largeur">
      <a class="logo" :href="lien('')" @click.prevent="aller('')"><img src="/afripulse/images/logo-africans.png" alt="AfricanS" width="150" height="60"></a>
      <div class="actions">
        <details class="menu-haut" name="menu-haut">
          <summary aria-label="Langue : français"><icone nom="monde"></icone>FR<icone nom="bas" class="chevron"></icone></summary>
          <div class="volet langues"><span v-for="(l, i) in LANGUES_SITE" :key="l" :class="{ actuelle: !i }">{{ l }}</span><p class="discret">La langue se change sur la plateforme.</p></div>
        </details>
        <template v-if="connecte">
          <details class="menu-haut" name="menu-haut">
            <summary class="rond-haut" :aria-label="'Notifications : ' + notifications.length"><icone nom="cloche"></icone><i v-if="notifications.length" class="pastille-point"></i></summary>
            <div class="volet"><p v-for="(n, i) in notifications" :key="i">{{ n }}</p><p v-if="!notifications.length" class="discret">Aucune notification.</p></div>
          </details>
          <details class="menu-haut" name="menu-haut">
            <summary><img class="avatar" :src="compte.photo" alt="" width="38" height="38"><span class="nom-compte">{{ compte.prenom }} {{ compte.nom }}</span><icone nom="bas" class="chevron"></icone></summary>
            <div class="volet"><button type="button" @click="aller('passeport')">Mon passeport</button><button v-if="estAdmin" type="button" @click="aller('moderation')">Relecture<b v-if="aRelire.length"> ({{ aRelire.length }})</b></button><button v-if="estAdmin" type="button" @click="aller('moderation/pub')">Publicités et prix<b v-if="aPayer"> ({{ aPayer }})</b></button><button type="button" @click="connecteDemo = false">Se déconnecter</button></div>
          </details>
        </template>
        <button v-else type="button" class="bouton plein" @click="ouvrir('connexion')">Se connecter</button>
        <button type="button" class="rond-haut" aria-label="Aide : c’est quoi Afripulse ?" @click="ouvrir('aide')"><icone nom="aide"></icone></button>
      </div>
    </div>
  </header>

  <nav class="barre" aria-label="Afripulse">
    <div class="largeur">
      <div class="retour">
        <button type="button" aria-label="Retour à la page précédente" title="Retour" @click="retour"><icone nom="retour"></icone></button>
        <a :href="lien('')" @click.prevent="aller('')">Afripulse</a>
      </div>
      <div class="mots"><a v-for="m in MENU" :key="m.id" class="mot" :class="{ actif: menuActif === m.id }" :href="lien(m.id)" :aria-current="menuActif === m.id ? 'page' : null" @click.prevent="aller(m.id)"><illus :nom="m.illus"></illus><span>{{ m.nom }}</span></a></div>
      <button v-if="page !== 'contribuer'" type="button" class="contribuer" :class="{ vibre: page === 'accueil' }" @click="aller('contribuer' + (code ? '/' + code : ''))"><i><icone nom="plume"></icone></i><span>Contribuer<small>{{ code ? nomPays(code) : pro ? 'Votre activité' : 'Gagnez des points' }}</small></span></button>
    </div>
  </nav>

  <div v-if="!pret" class="largeur vide"><p class="serif" role="status">{{ panne || 'Un instant…' }}</p><button v-if="panne" type="button" class="bouton plein" @click="charger">Réessayer</button></div>
  <main v-else :key="page + code" class="page">

    <!-- ===== Accueil : l'Afrique en photos ===== -->
    <section v-if="page === 'accueil'" class="heros">
      <div class="promesse">
        <h1 tabindex="-1">Afripulse</h1>
        <button type="button" class="quoi" @click="ouvrir('aide')">C’est quoi Afripulse ?</button>
        <p class="devise">54 pays vous attendent.<br><em>Par où commencer ?</em></p>
        <fieldset class="vie">
          <legend><icone nom="lieu"></icone>Où vivez-vous ?</legend>
          <div class="deux-vies" role="radiogroup" aria-label="Où vivez-vous ?">
            <button type="button" role="radio" :aria-checked="vit === 'monde'" @click="choisirVie('monde')"><i class="rond"></i><illus nom="monde"></illus>Hors d’Afrique</button>
            <em>ou</em>
            <button type="button" role="radio" :aria-checked="vit === 'afrique'" @click="choisirVie('afrique')"><i class="rond"></i><illus nom="voisins"></illus>En Afrique</button>
          </div>
          <div class="suite-vie" :class="{ vu: vit }">
            <choix-pays :key="vit" :groupes="groupesDepart" :valeur="depart" :invite="vit === 'monde' ? 'France, Haïti, Brésil…' : 'Sénégal, Gabon, Kenya…'" nom="Le pays où vous vivez" @choisir="choisirDepart"></choix-pays>
            <button type="button" class="bouton grand plein" :class="{ appel: depart }" :disabled="!depart" @click="aller('partir')">Voir où partir<icone nom="suite"></icone></button>
          </div>
        </fieldset>
      </div>

      <div class="afrique-photos">
        <carte-afrique photos fixe :choisi="vedette" @pays="aller('pays/' + $event)" @survol="survolAccueil = $event"></carte-afrique>
        <transition name="carte-postale"><button v-if="pubVue" :key="pubVue.id" type="button" class="postale publicite" @click="aller(pubVue.de.rubrique === 'circuits' ? 'composer/agences' : pubVue.de.rubrique === 'secteurs' ? 'pays/' + pubVue.pays + '/rester' : 'pays/' + pubVue.pays + '/' + pubVue.de.rubrique + '/' + pubVue.de.id)"><em class="sponsor">Publicité</em><photo :de="pubVue.de.valeurs" :pays="pubVue.pays" dessin="hebergement"></photo><span><b>{{ pubVue.de.valeurs.nom }}</b><span class="ou-pub"><drapeau :code="pubVue.pays"></drapeau>{{ [pubVue.de.rubrique === 'circuits' ? '' : pubVue.de.valeurs.ville, nomPays(pubVue.pays)].filter(Boolean).join(', ') }}</span></span></button><button v-else :key="vedette" type="button" class="postale" @click="aller('pays/' + vedette)"><photo :de="ficheDe(vedette).sites[0]" :pays="vedette" petite></photo><span><b><drapeau :code="vedette"></drapeau>{{ nomPays(vedette) }}</b>{{ ficheDe(vedette).sites[0].nom }}</span></button></transition>
      </div>

      <div class="portes">
        <button type="button" class="porte or" @click="surprendre"><illus nom="weekend"></illus><span><b>Surprenez-moi</b>Un pays au hasard</span></button>
        <button type="button" class="porte vert" @click="aller('jeu')"><illus nom="souvenirs"></illus><span><b>Où est-ce ?</b>Le jeu des 54 pays</span></button>
        <button type="button" class="porte brun" @click="aller('composer')"><illus nom="carte"></illus><span><b>Composer un voyage</b>Un circuit en un clic</span></button>
        <button type="button" class="porte nuit" @click="aller('racines')"><illus nom="memoire"></illus><span><b>Routes de la mémoire</b>{{ LIEUX_MEMOIRE.length }} lieux</span></button>
        <button type="button" class="porte creme" @click="moisVu = feteDuMois.mois; aller('agenda')"><illus nom="festival"></illus><span><b>L’Afrique en {{ MOIS[feteDuMois.mois].toLowerCase() }}</b>{{ feteDuMois.nom }}, {{ nomPays(feteDuMois.pays) }}</span></button>
      </div>
    </section>

    <!-- ===== Partir : la carte des visas, de la météo, des lieux ===== -->
    <section v-else-if="page === 'partir'" class="partir">
      <aside class="choix">
        <h1 tabindex="-1">Où partir ?</h1>
        <div class="billet-depart">
          <label>Je vis</label>
          <choix-pays :groupes="[...GROUPES_AFRIQUE.map((g) => ({ ...g, nom: 'Afrique' })), ...GROUPES_MONDE]" :valeur="depart" nom="Le pays où je vis" @choisir="choisirDepart"></choix-pays>
          <template v-if="depart">
            <button v-if="!autrePasseport && !memoire.passeport" type="button" class="lien petit" @click="autrePasseport = true">Mon passeport est d’un autre pays</button>
            <template v-else><label>Mon passeport</label><choix-pays :groupes="[...GROUPES_AFRIQUE.map((g) => ({ ...g, nom: 'Afrique' })), ...GROUPES_MONDE]" :valeur="memoire.passeport || depart" nom="Le pays de mon passeport" @choisir="memoire.passeport = $event === depart ? '' : $event; autrePasseport = false"></choix-pays></template>
          </template>
        </div>
        <div v-if="horsAfrique" class="objets" role="group" aria-label="Je voyage en tant que">
          <button v-for="o in OBJETS" :key="o.id" type="button" :aria-pressed="memoire.objet === o.id" @click="memoire.objet = o.id"><illus :nom="o.illus"></illus>{{ o.nom }}</button>
        </div>
        <div v-if="horsAfrique && memoire.objet === 'diaspora'" class="billet-depart"><label>Mon pays d’origine</label><choix-pays :groupes="GROUPES_AFRIQUE" :valeur="memoire.origine" nom="Mon pays d’origine" @choisir="memoire.origine = $event"></choix-pays></div>
        <div class="quand"><h2>Quand ?</h2><div class="mois"><button v-for="(m, i) in MOIS" :key="m" type="button" :aria-pressed="mois === i" :aria-label="m" @click="memoire.mois = i">{{ m.slice(0, 3) }}</button></div></div>
        <div><h2>Envie de…</h2><div class="envies"><button v-for="e in ENVIES" :key="e.id" type="button" :aria-pressed="envies.includes(e.id)" @click="basculer(envies, e.id)"><illus :nom="e.illus"></illus>{{ e.nom }}</button></div></div>
        <button v-if="depart" type="button" class="interrupteur" role="switch" :aria-checked="facile" @click="facile = !facile"><i></i>Sans demande de visa avant le départ</button>
      </aside>

      <div class="plan">
        <div class="couches" role="group" aria-label="Ce que montre la carte"><button v-for="x in COUCHES" :key="x.id" type="button" :aria-pressed="couche === x.id" @click="couche = x.id"><illus :nom="x.illus"></illus>{{ x.nom }}</button></div>
        <carte-afrique :couleurs="couleurs" :eteints="eteints" :depart="depart" :vers="couche === 'visa' ? feuilleVue.map((r) => r.c) : []" :points="pointsCarte" :detail="bulle" noms @pays="aller('pays/' + $event)" @point="aller"></carte-afrique>
        <p class="legende"><span v-for="l in legende" :key="l.nom"><i :style="{ background: l.couleur }"></i>{{ l.nom }}</span><button v-if="couche === 'visa' || couche === 'meteo'" type="button" class="lien petit" @click="ouvrir('sources')">Sources</button></p>
        <p v-if="!depart && couche === 'visa'" class="invite-carte"><illus nom="passeport"></illus>Dites où vous vivez : la carte montre vos visas.</p>
      </div>

      <aside class="trouves" aria-live="polite">
        <p class="total"><b>{{ accorder(resultats.length, 'pays', 'pays') }}</b><template v-if="depart && !filtresActifs"> dont {{ nbLibres }} sans demande</template><button v-if="filtresActifs" type="button" class="lien petit" @click="envies = []; facile = false; region = ''">Tout effacer</button></p>
        <a v-for="r in feuilleVue" :key="r.c" class="destination" :href="lien('pays/' + r.c)" @click.prevent="aller('pays/' + r.c)">
          <photo :de="ficheDe(r.c).sites[0]" :pays="r.c" petite></photo>
          <span><b>{{ nomPays(r.c) }}</b><visa v-if="r.regime" :regime="r.regime"></visa><small><i :style="{ background: r.meteo.couleur }"></i>{{ r.meteo.nom }}, {{ degres(r.c) }} °C</small><small v-if="r.vol"><icone nom="avion"></icone>≈ {{ r.vol.duree }}</small></span>
        </a>
        <div v-if="!resultats.length" class="rien"><illus nom="carte"></illus><p>Aucun pays ne répond à tous vos choix. Retirez-en un.</p></div>
        <div v-if="nbFeuilles > 1" class="pages"><button type="button" aria-label="Pays précédents" :disabled="!feuille" @click="feuille -= 1"><icone nom="retour"></icone></button>{{ feuille + 1 }} / {{ nbFeuilles }}<button type="button" aria-label="Pays suivants" :disabled="feuille >= nbFeuilles - 1" @click="feuille += 1"><icone nom="suite"></icone></button></div>
        <div class="rangee duo"><button type="button" class="bouton contour" @click="aller('comparer')"><icone nom="comparer"></icone>Comparer</button><button type="button" class="bouton contour" @click="aller('composer')"><icone nom="valise"></icone>Composer</button></div>
      </aside>
    </section>

    <!-- ===== Une recette ===== -->
    <section v-else-if="recette" :key="'r-' + code + element.id" class="cuisine">
      <header class="plat-vedette">
        <photo :de="element" :pays="code" dessin="gastronomie" credit></photo>
        <div>
          <p class="fil"><a :href="lien('pays/' + code + '/' + onglet)" @click.prevent="aller('pays/' + code + '/' + onglet)"><drapeau :code="code"></drapeau>{{ nomPays(code) }}</a></p>
          <h1 tabindex="-1">{{ element.nom }}</h1>
          <p class="ou-mange"><icone nom="lieu"></icone>{{ element.ou }}</p>
          <p class="histoire">{{ element.texte }}</p>
          <div class="rangee">
            <span class="pouces"><button type="button" :aria-pressed="memoire.reactions[cleElement] === 'aime'" @click="reagir(cleElement, 'aime')"><icone nom="pouce"></icone>J’aime</button><button type="button" class="non" aria-label="Je n’aime pas" title="Je n’aime pas" :aria-pressed="memoire.reactions[cleElement] === 'non'" @click="reagir(cleElement, 'non')"><icone nom="non"></icone></button></span>
            <button type="button" class="bouton" @click="partager(element.nom)"><icone nom="partager"></icone>Partager</button>
          </div>
        </div>
      </header>
      <div class="panier">
        <h2><illus nom="gastronomie"></illus>Le panier<span>{{ panier.length }} / {{ recette.produits.length }}</span></h2>
        <ul><li v-for="(p, i) in recette.produits" :key="i"><button type="button" :aria-pressed="panier.includes(i)" @click="cocher(i)"><svg class="produit" aria-hidden="true" viewBox="0 0 48 48" v-html="p.dessin"></svg><span><b v-if="p.combien">{{ p.combien }}</b>{{ p.quoi }}<small v-if="p.detail">{{ p.detail }}</small></span><i><icone nom="coche"></icone></i></button></li></ul>
      </div>
      <div class="fourneaux">
        <h2>En cuisine<span class="avancee" aria-hidden="true"><i v-for="(e, i) in recette.etapes" :key="i" :class="{ faite: i < pasCuisine }"></i></span></h2>
        <ol v-if="recette.etapes.length"><li v-for="(e, i) in recette.etapes" :key="i" :class="{ faite: i < pasCuisine, ici: i === pasCuisine }"><button type="button" :aria-pressed="i < pasCuisine" @click="pasCuisine = i < pasCuisine ? i : i + 1"><em><icone v-if="i < pasCuisine" nom="coche"></icone><template v-else>{{ i + 1 }}</template></em><span>{{ e }}</span></button></li></ol>
        <p v-else class="discret">Les étapes ne sont pas encore écrites.</p>
        <div v-if="recette.etapes.length && pasCuisine === recette.etapes.length" class="a-table" role="status"><div class="confettis" aria-hidden="true"><i v-for="n in 24" :key="n" :style="{ '--n': n }"></i></div><illus nom="gastronomie"></illus><p><b>À table !</b>Bon appétit. Donnez votre note juste en dessous.</p><button type="button" class="bouton ocre" @click="pasCuisine = 0">Recommencer</button></div>
        <form class="gouter" @submit.prevent="laisserRetour">
          <p><b>Alors, c’est bon ?</b><etoiles choix :note="retour5" nom="Votre note sur 5" @choisir="retour5 = $event"></etoiles><span class="moyenne"><span v-if="noteDe(element).n"><etoiles :note="noteDe(element).note"></etoiles>{{ noteDe(element).note.toLocaleString('fr-FR', { maximumFractionDigits: 1 }) }} sur 5</span><template v-else>Soyez le premier à noter</template><button v-if="retours.length" type="button" class="lien petit" @click="ouvrir('retours')">{{ retours.length > 1 ? 'Lire les ' + retours.length + ' appréciations' : 'Lire l’appréciation' }}</button></span></p>
          <blockquote v-for="r in retours.filter((x) => x.texte).slice(0, 1)" :key="r.id">« {{ r.texte }} » <cite>{{ r.auteur }}</cite></blockquote>
          <div class="ecrire"><input v-model="motRetour" type="text" maxlength="300" placeholder="Votre appréciation, votre astuce…" aria-label="Votre appréciation"><button class="bouton plein" :disabled="occupe">Publier</button></div>
        </form>
        <footer>
          <div><button type="button" class="lien" @click="autrePlat"><icone nom="de"></icone>Un autre plat</button><button v-if="!element.auteur" type="button" class="lien" @click="aller('contribuer/' + code + '/plats/corriger/' + element.id)">Corriger</button></div>
        </footer>
      </div>
    </section>

    <!-- ===== Un élément : un lieu, une personnalité, une adresse ===== -->
    <section v-else-if="page === 'pays' && element" :key="element.id" class="element">
      <photo :de="element" :pays="code" :dessin="{ plats: 'gastronomie', gens: 'famille', adresses: 'hebergement', memoires: 'memoire', savoirs: 'origines', fetes: 'festival', sites: 'souvenirs', infos: 'passeport', secteurs: 'budget' }[element.rubrique]" credit></photo>
      <article>
        <p class="fil"><a :href="lien('pays/' + code + '/' + onglet)" @click.prevent="aller('pays/' + code + '/' + onglet)"><drapeau :code="code"></drapeau>{{ nomPays(code) }}</a><em v-if="enAvant[element.id]" class="sponsor">Mis en avant</em><span v-if="element.genre">{{ element.genre }}</span><span v-if="element.annees">{{ element.annees }}</span><span v-if="element.ville || element.ou"><icone nom="lieu"></icone>{{ element.ville || element.ou }}</span></p>
        <h1 tabindex="-1">{{ element.nom }}<verifie v-if="element.verifie"></verifie></h1>
        <div class="texte">
          <p>{{ element.texte }}</p>
          <p v-if="element.geste" class="geste"><illus nom="memoire"></illus>{{ element.geste }}</p>
          <dl v-if="element.quand || element.acces || element.horaires || element.conseil || element.prix || element.contact || element.telephone || element.courriel || element.gestionnaire"><template v-for="[n, v] in [['Quand', element.quand], ['Y aller', element.acces], ['Horaires et tarif', element.horaires], ['Le conseil', element.conseil], ['Prix', element.prix], ['Gestionnaire', element.gestionnaire], ['Contact', element.contact], ['Téléphone', element.telephone], ['Courriel', element.courriel]].filter((x) => x[1])" :key="n"><dt>{{ n }}</dt><dd>{{ v }}</dd></template></dl>
          <p v-if="element.exemple" class="discret">Annonce fictive, pour montrer le rendu.</p>
          <p v-else-if="element.auteur" class="discret">Proposé par {{ element.auteur }}<template v-if="element.profil">, {{ profilDe(element.profil).nom.toLowerCase() }}</template>. Relu par l’équipe.</p>
        </div>
        <div class="rangee">
          <span class="pouces"><button type="button" :aria-pressed="memoire.reactions[cleElement] === 'aime'" @click="reagir(cleElement, 'aime')"><icone nom="pouce"></icone>J’aime</button><button type="button" class="non" aria-label="Je n’aime pas" title="Je n’aime pas" :aria-pressed="memoire.reactions[cleElement] === 'non'" @click="reagir(cleElement, 'non')"><icone nom="non"></icone></button></span>
          <button type="button" class="bouton contour" @click="partager(element.nom)"><icone nom="partager"></icone>Partager</button>
          <a v-if="element.lat" class="bouton contour" :href="'https://www.openstreetmap.org/?mlat=' + element.lat + '&amp;mlon=' + element.lon + '#map=11/' + element.lat + '/' + element.lon" target="_blank" rel="noopener"><icone nom="lieu"></icone>Plan</a>
          <a v-if="element.lien" class="bouton contour" :href="element.lien" target="_blank" rel="noopener"><icone nom="dehors"></icone>En savoir plus</a>
          <button v-if="!element.auteur && !['memoires', 'savoirs'].includes(element.rubrique)" type="button" class="lien" @click="aller('contribuer/' + code + '/' + element.rubrique + '/corriger/' + element.id)">Corriger</button>
        </div>
        <form class="retours" @submit.prevent="laisserRetour">
          <h2>Vos appréciations <span v-if="seNote && noteDe(element).n"><etoiles :note="noteDe(element).note"></etoiles>{{ noteDe(element).note.toLocaleString('fr-FR', { maximumFractionDigits: 1 }) }} sur 5, {{ accorder(noteDe(element).n, 'avis', 'avis') }}</span><button v-if="retours.length" type="button" class="lien petit" @click="ouvrir('retours')">{{ retours.length > 1 ? 'Lire les ' + retours.length + ' appréciations' : 'Lire l’appréciation' }}</button></h2>
          <p v-for="r in retours.slice(0, 1)" :key="r.id" class="retour-lu"><b>{{ r.auteur }}</b><etoiles v-if="r.note" :note="r.note"></etoiles>{{ r.texte }}</p>
          <div class="ecrire"><etoiles v-if="seNote" choix :note="retour5" nom="Votre note sur 5" @choisir="retour5 = $event"></etoiles><input v-model="motRetour" type="text" maxlength="300" placeholder="Votre appréciation en une phrase" aria-label="Votre appréciation"><button class="bouton plein" :disabled="occupe">Publier</button></div>
        </form>
        <div v-if="element.voisins.length" class="aussi"><h2>À voir aussi<a v-if="element.liste || element.rubrique === 'adresses'" class="lien petit" :href="lien('pays/' + code + (element.liste ? '/liste/' + element.liste.id : '/sortir'))" @click.prevent="aller('pays/' + code + (element.liste ? '/liste/' + element.liste.id : '/sortir'))">Voir les {{ element.voisins.length + 1 }}</a></h2><div><a v-for="v in element.voisins.slice(0, 3)" :key="v.id" :href="lien(v.va)" @click.prevent="aller(v.va)"><photo :de="v" :pays="code"></photo>{{ v.nom }}</a></div></div>
      </article>
    </section>

    <!-- ===== La fiche d'un pays ===== -->
    <section v-else-if="page === 'pays'" class="fiche">
      <header class="couverture">
        <photo :de="fiche.sites[0]" :pays="code" credit></photo>
        <silhouette :code="code"></silhouette>
        <div class="identite">
          <p><b class="sigle">{{ code.toUpperCase() }}</b>{{ REGIONS[fiche.region] }}</p>
          <h1 tabindex="-1">{{ fiche.nom }}</h1>
          <blockquote v-if="fiche.devise">« {{ fiche.devise }} »</blockquote>
          <button type="button" class="idee-accueil" @click="ouvrir('idees')"><icone nom="etoile"></icone><span v-if="avisPays.length">{{ noteMoyenne.toLocaleString('fr-FR', { maximumFractionDigits: 1 }) }}</span>Vos idées pour mieux accueillir</button>
        </div>
        <div class="gestes">
          <button type="button" :aria-pressed="memoire.visites.includes(code)" @click="marquer('visites', code, 'Un tampon de plus dans votre passeport !')"><icone nom="tampon"></icone>J’y suis allé</button>
          <button type="button" :aria-pressed="memoire.reves.includes(code)" @click="marquer('reves', code, 'Ajouté à vos rêves de voyage.')"><icone nom="coeur"></icone>J’en rêve</button>
          <button type="button" @click="comparerAvec(code)"><icone nom="comparer"></icone>Comparer</button>
          <button type="button" @click="partager(fiche.nom)"><icone nom="partager"></icone>Partager</button>
        </div>
      </header>

      <div class="contenu-fiche">
        <div class="portails" role="tablist"><button v-for="o in ONGLETS" :key="o.id" type="button" role="tab" :aria-selected="onglet === o.id" :style="{ '--p': o.couleur }" @click="aller('pays/' + code + '/' + o.id)"><illus :nom="o.illus"></illus><span><b>{{ o.nom }}</b><small>{{ o.aide }}</small></span></button></div>

        <!-- Une liste complète -->
        <div v-if="listeVue" class="liste-pays">
          <nav class="tout-voir" aria-label="Les listes"><a v-for="l in listes" :key="l.id" :href="lien('pays/' + code + '/liste/' + l.id)" @click.prevent="aller('pays/' + code + '/liste/' + l.id)" :title="l.nom" :aria-current="l.id === listeVue.id ? 'page' : null"><illus :nom="l.illus"></illus>{{ l.court || l.nom }}<em>{{ l.liste.length }}</em></a></nav>
          <div :key="listeVue.id + listeVue.f" class="cartes">
            <a v-for="x in listeVue.vus" :key="x.va" class="vue" :href="lien(x.va)" @click.prevent="aller(x.va)"><photo :de="x" :pays="code" :dessin="listeVue.illus"></photo><span><b>{{ x.nom }}</b>{{ x.sous }}</span><em v-if="enAvant[x.id]" class="sponsor">Mis en avant</em></a>
            <button v-if="listeVue.vus.length < 8" type="button" class="ajouter-carte" @click="aller('contribuer/' + code + '/' + listeVue.ajout)"><illus nom="contribuer"></illus><b>{{ listeVue.liste.length ? 'Il en manque ?' : 'Soyez le premier' }}</b><span><icone nom="plus"></icone>Ajouter</span></button>
          </div>
          <div v-if="listeVue.n > 1" class="pages"><button type="button" aria-label="Page précédente" :disabled="!listeVue.f" @click="feuilleListe = listeVue.f - 1"><icone nom="retour"></icone></button>{{ listeVue.f + 1 }} / {{ listeVue.n }}<button type="button" aria-label="Page suivante" :disabled="listeVue.f === listeVue.n - 1" @click="feuilleListe = listeVue.f + 1"><icone nom="suite"></icone></button></div>
        </div>

        <!-- Découvrir -->
        <div v-else-if="onglet === 'decouvrir'" class="vitrine">
          <div class="lieux"><a v-for="s in fiche.sites.slice(0, 4)" :key="s.id" class="vue" :href="lien('pays/' + code + '/sites/' + s.id)" @click.prevent="aller('pays/' + code + '/sites/' + s.id)"><photo :de="s" :pays="code" dessin="souvenirs"></photo><span><b>{{ s.nom }}</b>{{ s.genre }}</span></a></div>
          <div class="bas-vitrine">
            <a v-if="fiche.plats[0]" class="vue plat" :href="lien('pays/' + code + '/plats/' + fiche.plats[0].id)" @click.prevent="aller('pays/' + code + '/plats/' + fiche.plats[0].id)"><photo :de="fiche.plats[0]" :pays="code" dessin="gastronomie"></photo><span><b>{{ fiche.plats[0].nom }}</b>La recette</span></a>
            <div class="gens"><a v-for="g in fiche.gens.slice(0, 3)" :key="g.id" :href="lien('pays/' + code + '/gens/' + g.id)" @click.prevent="aller('pays/' + code + '/gens/' + g.id)"><photo :de="g" dessin="famille"></photo><span><b>{{ g.nom }}</b>{{ g.genre }}</span><icone nom="suite"></icone></a></div>
          </div>
          <nav class="tout-voir" aria-label="Tout voir"><b>Tout voir</b><a v-for="l in listes.slice(0, 4)" :key="l.id" :href="lien('pays/' + code + '/liste/' + l.id)" @click.prevent="aller('pays/' + code + '/liste/' + l.id)"><illus :nom="l.illus"></illus>{{ l.nom }}<em>{{ l.liste.length }}</em></a></nav>
          <aside class="carte-identite">
            <header><img v-if="officiel.armoiries" :src="'/afripulse/images/armoiries/' + code + '.webp'" alt="Armoiries" class="armoiries"><img :src="'/afripulse/images/drapeaux/' + code + '.webp'" alt="Drapeau" class="grand-drapeau"></header>
            <p class="teintes"><span v-for="c in officiel.couleurs" :key="c[0]"><i :style="{ background: c[0] }"></i>{{ c[1] }}</span></p>
            <dl><div><dt>Sigle</dt><dd>{{ code.toUpperCase() }}</dd></div><div><dt>Capitale</dt><dd>{{ fiche.capitale }}</dd></div><div><dt>Population</dt><dd>{{ fiche.population }}</dd></div><div><dt>Superficie</dt><dd>{{ fiche.superficie }}</dd></div><div><dt>Langues</dt><dd>{{ fiche.langues.slice(0, 3).join(', ') }}</dd></div><div v-if="officiel.hymne"><dt>Hymne</dt><dd>{{ officiel.hymne }}</dd></div></dl>
          </aside>
        </div>

        <!-- Préparer son voyage -->
        <div v-else-if="onglet === 'preparer'" class="preparer">
          <div class="embarquement" :style="{ '--c': regime ? regime.couleur : '#A74916' }">
            <template v-if="depart && depart !== code">
              <div class="trajet"><span><small>De</small><b>{{ nomPays(depart) }}</b></span><i><icone nom="avion"></icone></i><span><small>À</small><b>{{ fiche.nom }}</b></span></div>
              <dl><div><dt>Distance</dt><dd>{{ vol.km.toLocaleString('fr-FR') }} km</dd></div><div><dt>En avion</dt><dd>≈ {{ vol.duree }}</dd></div><div v-if="vol.voisin"><dt>Frontière</dt><dd>Commune</dd></div><div><dt>Décalage</dt><dd>{{ decalage }}</dd></div></dl>
              <div v-if="regime" class="cachet"><b>{{ regime.nom }}</b><span>{{ regime.texte }}</span><small>Passeport : {{ nomPays(memoire.passeport || depart) }}</small><a v-if="demarche" class="vers-site" :href="demarche.site" target="_blank" rel="noopener"><span><b>{{ demarche.titre }}</b>{{ demarche.nom }}</span><icone nom="dehors"></icone></a><p v-else class="sans-site">Demandez à l’ambassade. <button type="button" class="lien petit" @click="aller('contribuer/' + code + '/infos/type/Visa')">Proposer le site officiel</button></p></div>
            </template>
            <div v-else-if="depart" class="trajet"><span><b>Vous êtes chez vous.</b>Faites découvrir {{ lePays(code) }} aux voyageurs.</span><button type="button" class="bouton ocre" @click="aller('contribuer/' + code)">Contribuer</button></div>
            <div v-else class="trajet sans"><span><b>Faut-il un visa ?</b>Dites où vous vivez.</span><choix-pays :groupes="[...GROUPES_MONDE, ...GROUPES_AFRIQUE.map((g) => ({ ...g, nom: 'Afrique' }))]" :valeur="depart" nom="Le pays où je vis" @choisir="choisirDepart"></choix-pays><a v-if="demarche" class="vers-site" :href="demarche.site" target="_blank" rel="noopener"><span><b>{{ demarche.titre }}</b>{{ demarche.nom }}</span><icone nom="dehors"></icone></a><p v-else class="sans-site">Demandez à l’ambassade. <button type="button" class="lien petit" @click="aller('contribuer/' + code + '/infos/type/Visa')">Proposer le site officiel</button></p></div>
          </div>
          <div class="pratique">
            <div class="bloc"><h2><illus nom="saison"></illus>Quand partir ?</h2><p class="beaux">{{ beaux }}</p><climat :pays="code" :mois="mois" @mois="memoire.mois = $event"></climat><p class="discret">{{ MOIS[mois] }} à {{ fiche.capitale }} : <b>{{ meteo(code).nom.toLowerCase() }}</b></p></div>
            <div class="essentiel">
              <article v-for="e in essentiel" :key="e.nom" :class="{ fort: e.fort, manque: !e.valeur }"><illus :nom="e.illus"></illus><p><small>{{ e.nom }}</small><a v-if="e.valeur && e.lien" :href="e.lien" class="dehors" target="_blank" rel="noopener">{{ e.valeur }}<icone nom="dehors"></icone></a><b v-else>{{ e.valeur || 'À renseigner' }}</b><span v-if="e.valeur">{{ e.plus }}</span></p><button type="button" :aria-label="(e.valeur ? 'Corriger : ' : 'Proposer : ') + e.nom" :title="e.valeur ? 'Corriger' : 'Proposer'" @click="aller('contribuer/' + code + '/infos/type/' + e.sujet)"><icone :nom="e.valeur ? 'plume' : 'plus'"></icone></button></article>
            </div>
          </div>
          <div class="pied-pratique"><b>{{ fiche.voisins.length ? 'Et à côté' : 'Une île : on y arrive par les airs ou par la mer.' }}</b><div class="voisins"><a v-for="v in fiche.voisins.slice(0, 5)" :key="v" :href="lien('pays/' + v)" @click.prevent="aller('pays/' + v)"><drapeau :code="v"></drapeau>{{ nomPays(v) }}<i v-if="regimes[v]" :style="{ background: regimes[v].couleur }" :title="regimes[v].nom"></i></a><button v-if="fiche.voisins.length > 5" type="button" class="lien petit" @click="voirTous('Les pays voisins', fiche.voisins)">Voir les {{ fiche.voisins.length }}</button></div><button type="button" class="lien petit" @click="ouvrir('sources')">Sources</button></div>
        </div>

        <!-- Dormir, goûter, sortir -->
        <div v-else-if="onglet === 'sortir'" class="sortir">
          <a v-if="fiche.plats[0]" class="vue grande" :href="lien('pays/' + code + '/plats/' + fiche.plats[0].id)" @click.prevent="aller('pays/' + code + '/plats/' + fiche.plats[0].id)"><photo :de="fiche.plats[0]" :pays="code" dessin="gastronomie" credit></photo><span><b>{{ fiche.plats[0].nom }}</b>{{ accorder(fiche.plats[0].ingredients?.length || 0, 'ingrédient') }}<em>Voir la recette<icone nom="suite"></icone></em></span></a>
          <div class="adresses">
            <header><h2>Les bonnes adresses</h2><button type="button" class="bouton contour" @click="tirerAdresse"><icone nom="de"></icone>Au hasard</button><button type="button" class="bouton plein" @click="aller('contribuer/' + code + '/adresses' + (genreVu ? '/type/' + genreVu : ''))"><icone nom="plus"></icone>Ajouter</button></header>
            <div class="genres"><button v-for="g in GENRES_ADRESSE" :key="g.nom" type="button" :aria-pressed="genreVu === g.nom" :style="{ '--p': g.couleur }" @click="genreVu = genreVu === g.nom ? '' : g.nom; feuilleAdresses = 0"><illus :nom="g.illus"></illus>{{ g.nom }}</button></div>
            <div class="annonces">
              <article v-for="a in adressesFeuille.liste" :key="a.id" class="annonce-lieu" :class="{ tiree: hasard === a.id }" :style="{ '--p': genreDe(a.genre).couleur }">
                <a :href="lien('pays/' + code + '/adresses/' + a.id)" @click.prevent="aller('pays/' + code + '/adresses/' + a.id)"><photo v-if="a.photo" :de="a"></photo><span v-else class="enseigne"><illus :nom="genreDe(a.genre).illus"></illus></span><em v-if="a.exemple">Exemple</em><em v-else-if="enAvant[a.id]" class="sponsor">Mis en avant</em></a>
                <div><h3><a :href="lien('pays/' + code + '/adresses/' + a.id)" @click.prevent="aller('pays/' + code + '/adresses/' + a.id)">{{ a.nom }}</a><verifie v-if="a.verifie"></verifie></h3><p class="etoiles-lieu"><etoiles :note="noteDe(a).note"></etoiles><span v-if="noteDe(a).n">{{ noteDe(a).n }}</span><span v-else>Nouveau</span></p><p class="mot-lieu">{{ a.texte }}</p>
                  <footer><button type="button" aria-label="J’aime" :aria-pressed="memoire.reactions[code + '/adresses/' + a.id] === 'aime'" @click="reagir(code + '/adresses/' + a.id, 'aime')"><icone nom="pouce"></icone></button><button type="button" class="non" aria-label="Je n’aime pas" :aria-pressed="memoire.reactions[code + '/adresses/' + a.id] === 'non'" @click="reagir(code + '/adresses/' + a.id, 'non')"><icone nom="non"></icone></button><button type="button" aria-label="Commenter" @click="aller('pays/' + code + '/adresses/' + a.id)"><icone nom="message"></icone></button><p class="par"><illus :nom="profilDe(a.profil).illus"></illus>{{ a.profil === 'office' || a.profil === 'agence' ? profilDe(a.profil).nom : a.auteur }}</p></footer></div>
              </article>
              <div v-if="!adressesVues.length" class="rien"><illus nom="hebergement"></illus><p>Pas encore d’adresse ici. La vôtre sera la première !</p></div>
            </div>
            <div v-if="adressesFeuille.n > 1" class="pages"><button type="button" aria-label="Adresses précédentes" :disabled="!adressesFeuille.f" @click="feuilleAdresses = adressesFeuille.f - 1"><icone nom="retour"></icone></button>{{ adressesFeuille.f + 1 }} / {{ adressesFeuille.n }}<button type="button" aria-label="Adresses suivantes" :disabled="adressesFeuille.f === adressesFeuille.n - 1" @click="feuilleAdresses = adressesFeuille.f + 1"><icone nom="suite"></icone></button></div>
          </div>
        </div>

        <!-- Racines -->
        <div v-else-if="onglet === 'racines'" class="racines-pays">
          <div class="tresors">
            <section v-for="t in tresors" :key="t.id" :style="{ '--p': t.couleur }">
              <h2><a :href="lien('pays/' + code + '/liste/' + t.id)" @click.prevent="aller('pays/' + code + '/liste/' + t.id)"><illus :nom="t.illus"></illus>{{ t.nom }}<em v-if="t.liste.length">{{ t.liste.length }}</em></a></h2>
              <template v-if="t.liste.length">
                <a class="vue" :href="lien(t.liste[0].va)" @click.prevent="aller(t.liste[0].va)"><photo :de="t.liste[0]" :pays="code" :dessin="t.illus"></photo><span><b>{{ t.liste[0].nom }}</b>{{ t.liste[0].sous }}</span></a>
                <a class="voir-liste" :href="lien('pays/' + code + '/liste/' + t.id)" @click.prevent="aller('pays/' + code + '/liste/' + t.id)">{{ t.liste.length > 1 ? 'Voir les ' + t.liste.length : 'Voir la liste' }}<icone nom="suite"></icone></a>
              </template>
              <button v-else type="button" class="a-offrir" @click="aller('contribuer/' + code + '/' + t.ajout)"><illus :nom="t.illus"></illus><b>{{ t.invite }}</b><span><icone nom="plume"></icone>Je raconte</span></button>
            </section>
          </div>
          <div class="bas-racines">
            <p class="peuples"><b>Les peuples</b><span v-for="p in fiche.peuples.slice(0, 7)" :key="p">{{ p }}</span><button v-if="fiche.peuples.length > 7" type="button" class="lien petit" @click="voirTous('Les peuples', fiche.peuples)">Voir les {{ fiche.peuples.length }}</button></p>
            <nav class="applis" aria-label="Les applis AfricanS"><p>Les applis<b>AfricanS</b></p><button v-for="k in ['rootstree', 'africonnect', 'humantech']" :key="k" type="button" :title="MODULES[k].texte" @click="ouvrirModule(MODULES[k])"><illus :nom="MODULES[k].illus"></illus><span><b>{{ MODULES[k].nom }}</b>{{ MODULES[k].texte }}</span><icone nom="dehors"></icone></button></nav>
          </div>
        </div>

        <!-- Opportunités -->
        <div v-else class="rester">
          <header><h2 class="grand-titre">Investir {{ auPays(code) }}</h2><p v-if="officiel.eco.cr" class="croissance"><b>{{ (officiel.eco.cr[0] > 0 ? '+' : '') + officiel.eco.cr[0].toLocaleString('fr-FR') }} %</b>de croissance en {{ officiel.eco.cr[1] }}</p></header>
          <p v-if="investir.ventes.length" class="ventes"><b>Il vend au monde</b><span v-for="(v, i) in investir.ventes" :key="v"><i>{{ i + 1 }}</i>{{ v }}</span></p>
          <div class="barre-investir"><div class="deux-vues" role="group" aria-label="Quels secteurs"><button v-for="v in investir.vues" :key="v.id" type="button" :aria-pressed="investir.vue.id === v.id" @click="vueInvestir = v.id"><illus :nom="v.illus"></illus>{{ v.nom }}<em>{{ v.liste.length }}</em></button></div><button v-if="investir.vue.liste.length > 5" type="button" class="lien petit" @click="aller('contribuer/' + code + '/secteurs')"><icone nom="plus"></icone>Proposer</button><button type="button" class="lien petit" @click="ouvrir('sources')">Sources</button></div>
          <div class="opportunites"><button v-for="s in investir.vue.liste" :key="s.cle" type="button" @click="secteurVu = s; ouvrir('secteur')"><img :src="'/afripulse/images/secteurs/' + s.secteur.image + '.svg'" alt="" width="52" height="52"><span><b>{{ s.nom }}</b><template v-if="s.type === 'onu'">Rentable en {{ s.temps }}</template><template v-else-if="s.type === 'pilier'">{{ s.produits.join(', ') }}</template><template v-else>{{ [s.secteur.nom, s.ville].filter(Boolean).join(', ') }}</template></span><em v-if="s.type === 'onu'"><b>{{ s.taux }}</b>rendement estimé</em><em v-else-if="s.rang"><b>N° {{ s.rang }}</b>à l’export</em><small v-else-if="s.type === 'pilier'">{{ s.secteur.texte }}</small><em v-else-if="enAvant[s.id]" class="sponsor">Mis en avant</em></button><button v-if="investir.vue.liste.length < 6" type="button" class="ajouter-carte" @click="aller('contribuer/' + code + '/secteurs')"><illus nom="contribuer"></illus><b>Une autre idée ?</b><span><icone nom="plus"></icone>Proposer</span></button></div>
          <nav class="applis" aria-label="Les applis AfricanS"><p>Les applis<b>AfricanS</b></p><button v-for="k in ['afroback', 'diapertise', 'sabbafrica', 'marche']" :key="k" type="button" :title="MODULES[k].texte" @click="ouvrirModule(MODULES[k])"><illus :nom="MODULES[k].illus"></illus><span><b>{{ MODULES[k].nom }}</b>{{ MODULES[k].texte }}</span><icone nom="dehors"></icone></button></nav>
        </div>
      </div>
    </section>

    <!-- ===== Les routes de la mémoire ===== -->
    <section v-else-if="page === 'racines'" class="memoire">
      <div class="recit">
        <h1 tabindex="-1">Les routes de la mémoire</h1>
        <div class="routes" role="group" aria-label="Choisir une route"><button type="button" :aria-pressed="!routeVue" @click="routeVue = ''">Toutes</button><button v-for="(n, r) in ROUTES" :key="r" type="button" :class="r" :aria-pressed="routeVue === r" @click="routeVue = r"><i></i>{{ n }}</button></div>
        <carte-afrique sombre fixe :points="pointsMemoire" :couleurs="{ [etape.pays]: '#8A4A22' }" @point="allerEtape" @pays="aller('pays/' + $event + '/racines')"></carte-afrique>
      </div>
      <article :key="etape.id" class="halte">
        <photo :de="etape" :pays="etape.pays" dessin="memoire" credit></photo>
        <div>
          <p class="fil"><drapeau :code="etape.pays"></drapeau>{{ etape.ville }}, {{ nomPays(etape.pays) }}</p>
          <h2>{{ etape.nom }}</h2>
          <p class="resume">{{ etape.texte }}</p>
          <p class="geste"><illus nom="memoire"></illus>{{ etape.geste }}</p>
          <div class="rangee"><button type="button" class="bouton ocre" @click="aller('pays/' + etape.pays + '/preparer')">Préparer ce voyage</button><span class="pages"><button type="button" aria-label="Lieu précédent" @click="avancer(-1)"><icone nom="retour"></icone></button>{{ etapes.indexOf(etape) + 1 }} / {{ etapes.length }}<button type="button" aria-label="Lieu suivant" @click="avancer(1)"><icone nom="suite"></icone></button></span></div>
        </div>
      </article>
      <nav class="applis" aria-label="Les applis AfricanS"><p>Les applis<b>AfricanS</b></p><button v-for="k in ['rootstree', 'africonnect', 'afroback', 'africalive']" :key="k" type="button" :title="MODULES[k].texte" @click="ouvrirModule(MODULES[k])"><illus :nom="MODULES[k].illus"></illus><span><b>{{ MODULES[k].nom }}</b>{{ MODULES[k].texte }}</span><icone nom="dehors"></icone></button></nav>
    </section>

    <!-- ===== L'agenda ===== -->
    <section v-else-if="page === 'agenda'" class="largeur agenda">
      <div class="calendrier">
        <header><button type="button" aria-label="Mois précédent" @click="moisSuivant(-1)"><icone nom="retour"></icone></button><h1 tabindex="-1">L’Afrique en <em :key="moisVu">{{ MOIS[moisVu].toLowerCase() }}</em></h1><button type="button" aria-label="Mois suivant" @click="moisSuivant(1)"><icone nom="suite"></icone></button></header>
        <div class="mois grand"><button v-for="(m, i) in MOIS" :key="m" type="button" :aria-pressed="moisVu === i" :aria-label="m + ', ' + accorder(fetesDe(i), 'fête')" @click="moisVu = i"><b>{{ m }}</b><span><i v-for="n in fetesDe(i)" :key="n"></i></span></button></div>
      </div>
      <div class="deux-agenda">
        <div class="fetes">
          <article v-for="a in fetesMois" :key="a.id" class="fete" :class="a.genre">
            <photo :de="a.photo ? a : ficheDe(a.pays).sites[0]" :pays="a.pays" petite></photo>
            <div><p class="fil"><drapeau :code="a.pays"></drapeau>{{ a.ville }}<em v-if="enAvant[a.id]" class="sponsor">Mis en avant</em></p><h2><a :href="lien('pays/' + a.pays + '/fetes/' + a.id)" @click.prevent="aller('pays/' + a.pays + '/fetes/' + a.id)">{{ a.nom }}</a></h2><p class="mot-fete">{{ a.texte }}</p><p class="quand-fete"><icone nom="calendrier"></icone>{{ a.quand }}</p>
              <div class="rangee"><button type="button" class="bouton contour" :aria-pressed="memoire.rappels.includes(a.id)" @click="marquer('rappels', a.id, 'Nous vous le rappellerons.')"><icone :nom="memoire.rappels.includes(a.id) ? 'coche' : 'cloche'"></icone>{{ memoire.rappels.includes(a.id) ? 'Rappel prêt' : 'Me le rappeler' }}</button><button type="button" class="lien" @click="memoire.mois = a.mois; aller('pays/' + a.pays + '/preparer')">Y aller</button></div></div>
          </article>
        </div>
        <aside class="bloc beau"><h2><illus nom="saison"></illus>Il fait beau</h2><a v-for="b in beauxPays" :key="b.c" :href="lien('pays/' + b.c)" @click.prevent="aller('pays/' + b.c)"><drapeau :code="b.c"></drapeau><b>{{ nomPays(b.c) }}</b><span>{{ b.t }} °C</span><i v-if="b.regime" :style="{ background: b.regime.couleur }" :title="b.regime.nom"></i></a><button type="button" class="bouton plein" @click="memoire.mois = moisVu; couche = 'meteo'; aller('partir')">Voir la carte</button></aside>
      </div>
      <p class="discret pied-agenda">Périodes habituelles, à confirmer auprès des organisateurs.<button type="button" class="lien petit" @click="aller('contribuer/' + (CODES.includes(depart) ? depart : 'pays') + '/fetes')"><icone nom="plus"></icone>Ajouter une fête</button></p>
    </section>

    <!-- ===== Composer un voyage ===== -->
    <section v-else-if="page === 'composer'" class="composer" :class="{ agences: vueCircuits === 'agences' }">
      <aside class="choix">
        <h1 tabindex="-1">Composer mon voyage</h1>
        <div><h2>{{ projet.jours }} jours</h2><input v-model.number="projet.jours" type="range" min="3" max="21" aria-label="Nombre de jours"></div>
        <div class="objets deux"><button type="button" :aria-pressed="projet.etendue === 'un'" @click="projet.etendue = 'un'"><illus nom="local"></illus>Un pays</button><button type="button" :aria-pressed="projet.etendue === 'plusieurs'" @click="projet.etendue = 'plusieurs'"><illus nom="bus"></illus>Plusieurs pays</button></div>
        <div class="quand"><h2>Quand ?</h2><div class="mois"><button v-for="(m, i) in MOIS" :key="m" type="button" :aria-pressed="mois === i" :aria-label="m" @click="memoire.mois = i">{{ m.slice(0, 3) }}</button></div></div>
        <div><h2>Envie de…</h2><div class="envies"><button v-for="e in ENVIES" :key="e.id" type="button" :aria-pressed="projet.envies.includes(e.id)" @click="basculer(projet.envies, e.id)"><illus :nom="e.illus"></illus>{{ e.nom }}</button></div></div>
        <button type="button" class="bouton grand plein" @click="projet.graine += 1; vueCircuits = 'idee'"><icone nom="de"></icone>Une autre idée</button>
      </aside>
      <div class="itineraire">
        <div class="deux-vues" role="group" aria-label="Quels circuits"><button type="button" :aria-pressed="vueCircuits === 'idee'" @click="vueCircuits = 'idee'"><illus nom="carte"></illus>Mon idée</button><button type="button" :aria-pressed="vueCircuits === 'agences'" @click="vueCircuits = 'agences'"><illus nom="bus"></illus>Circuits d’agences<em>{{ circuitsAgences.length }}</em></button><span v-if="vueCircuits === 'agences' && circuitsFeuille.n > 1" class="pages"><button type="button" aria-label="Circuits précédents" :disabled="!circuitsFeuille.f" @click="feuilleCircuits = circuitsFeuille.f - 1"><icone nom="retour"></icone></button>{{ circuitsFeuille.f + 1 }} / {{ circuitsFeuille.n }}<button type="button" aria-label="Circuits suivants" :disabled="circuitsFeuille.f === circuitsFeuille.n - 1" @click="feuilleCircuits = circuitsFeuille.f + 1"><icone nom="suite"></icone></button></span></div>
        <template v-if="vueCircuits === 'agences'">
        <div class="catalogue"><article v-for="c in circuitsFeuille.liste" :key="c.id"><photo :de="c.photo ? c : ficheDe(c.pays[0]).sites[0]" :pays="c.pays[0]"></photo><div><p class="fil"><span><drapeau v-for="p in c.pays" :key="p" :code="p"></drapeau></span><span>{{ c.jours }} jours</span><em v-if="c.exemple">Exemple</em><em v-else-if="enAvant[c.id]" class="sponsor">Mis en avant</em></p><h2>{{ c.nom }}<verifie v-if="c.verifie"></verifie></h2><p class="parcours">{{ c.etapes.join(' → ') }}</p><p class="par"><illus :nom="profilDe(c.profil).illus"></illus>{{ c.gestionnaire }}<b v-if="c.prix">{{ c.prix }}</b></p><p v-if="c.site || c.telephone || c.courriel" class="rangee"><a v-if="c.site" class="lien petit" :href="c.site" target="_blank" rel="noopener"><icone nom="dehors"></icone>Site web</a><a v-if="c.telephone" class="lien petit" :href="'tel:' + c.telephone"><icone nom="telephone"></icone>{{ c.telephone }}</a><a v-if="c.courriel" class="lien petit" :href="'mailto:' + c.courriel"><icone nom="lettre"></icone>Écrire</a></p></div></article>
          <button type="button" class="ajout-circuit" @click="aller('contribuer/' + ((CODES.includes(depart) && depart) || 'activite') + '/circuits')"><illus nom="bus"></illus><span><b>Agence ou office de tourisme ?</b>Ajoutez votre circuit</span><icone nom="plus"></icone></button></div>
        </template>
        <template v-else>
        <header><h2>{{ circuit.etapes.map((e) => nomPays(e.c)).join(' · ') }}</h2><div class="rangee"><button type="button" class="bouton contour" :aria-pressed="circuitGarde" :disabled="circuitGarde" @click="garderCircuit"><icone :nom="circuitGarde ? 'coche' : 'valise'"></icone>{{ circuitGarde ? 'Gardé' : 'Garder' }}</button><button type="button" class="bouton contour" aria-label="Imprimer" @click="imprimer"><icone nom="imprimer"></icone></button></div></header>
        <div class="etapes">
          <article v-for="e in circuit.etapes" :key="circuit.id + e.c">
            <p class="jours"><b>{{ e.n }}</b>{{ e.debut === e.fin ? 'Jour ' + e.debut : 'Jours ' + e.debut + ' à ' + e.fin }}<small v-if="e.saut">{{ e.saut.toLocaleString('fr-FR') }} km depuis {{ nomPays(circuit.etapes[e.n - 2].c) }}</small></p>
            <a class="vue" :href="lien('pays/' + e.c)" @click.prevent="aller('pays/' + e.c)"><photo :de="e.lieux[0]" :pays="e.c"></photo><span><b>{{ nomPays(e.c) }}</b>{{ meteo(e.c).nom }}, {{ degres(e.c) }} °C</span></a>
            <ul><li v-for="l in e.lieux" :key="l.id"><a :href="lien('pays/' + e.c + '/' + l.r + '/' + l.id)" @click.prevent="aller('pays/' + e.c + '/' + l.r + '/' + l.id)"><icone nom="lieu"></icone>{{ l.nom }}</a></li><li v-if="e.plat"><a :href="lien('pays/' + e.c + '/plats/' + e.plat.id)" @click.prevent="aller('pays/' + e.c + '/plats/' + e.plat.id)"><illus nom="gastronomie"></illus>{{ e.plat.nom }}</a></li></ul>
            <visa v-if="regimes[e.c]" :regime="regimes[e.c]"></visa>
          </article>
        </div>
        <p class="discret">Distances à vol d’oiseau entre les capitales. Vérifiez les frontières ouvertes et les conseils aux voyageurs.</p>
        </template>
      </div>
      <carte-afrique v-if="vueCircuits === 'idee'" fixe :couleurs="couleursCircuit" :route="circuit.etapes" :autour="circuit.etapes.map((e) => e.c)" noms @pays="aller('pays/' + $event)"></carte-afrique>
    </section>

    <!-- ===== Comparer ===== -->
    <section v-else-if="page === 'comparer'" class="largeur comparer">
      <h1 tabindex="-1">Comparer</h1>
      <div class="colonnes">
        <article v-for="(c, i) in compares" :key="i">
          <a class="vue" :href="lien('pays/' + c)" @click.prevent="aller('pays/' + c)"><photo :de="ficheDe(c).sites[0]" :pays="c"></photo><span><b>{{ nomPays(c) }}</b>{{ ficheDe(c).sites[0].nom }}</span></a>
          <choix-pays :groupes="GROUPES_AFRIQUE" :valeur="c" :nom="'Pays ' + (i + 1)" @choisir="remplacer(i, $event)"></choix-pays>
          <dl>
            <div><dt>Entrée</dt><dd><visa v-if="regimes[c]" :regime="regimes[c]"></visa><button v-else type="button" class="lien petit" @click="aller('partir')">Dire où je vis</button></dd></div>
            <div><dt>Voyage</dt><dd>{{ volVers(c) ? '≈ ' + volVers(c).duree + ' de vol' : '—' }}</dd></div>
            <div><dt>Beaux mois</dt><dd>{{ beauxMois(c) }}</dd></div>
            <div><dt>{{ MOIS[mois] }}</dt><dd>{{ meteo(c).nom }}, {{ degres(c) }} °C</dd></div>
            <div><dt>Monnaie</dt><dd>{{ ficheDe(c).monnaie }}</dd></div>
            <div><dt>À table</dt><dd>{{ ficheDe(c).plats[0]?.nom }}</dd></div>
          </dl>
        </article>
      </div>
    </section>

    <!-- ===== Le jeu ===== -->
    <section v-else-if="page === 'jeu'" class="jeu">
      <template v-if="question">
        <div class="image-jeu" :key="jeu.rang + jeu.mode"><photo :de="jeu.mode === 'formes' ? {} : question" :pays="question.c" :credit="!!jeu.reponse"></photo></div>
        <div class="question">
          <div class="modes" role="group" aria-label="Type de question"><button v-for="m in JEUX" :key="m.id" type="button" :aria-pressed="jeu.mode === m.id" @click="jouer(m.id)"><illus :nom="m.illus"></illus>{{ m.nom }}</button></div>
          <p class="suivi" :aria-label="'Question ' + (jeu.rang + 1) + ' sur ' + jeu.questions.length"><i v-for="(q, i) in jeu.questions" :key="i" :class="{ fait: i < jeu.rang, ici: i === jeu.rang }"></i></p>
          <h1 tabindex="-1">{{ JEUX.find((m) => m.id === jeu.mode).question }}</h1>
          <div class="reponses"><button v-for="c in question.choix" :key="c" type="button" :disabled="!!jeu.reponse" :class="{ juste: jeu.reponse && c === question.c, faux: jeu.reponse === c && c !== question.c }" @click="repondre(c)"><drapeau v-if="jeu.mode !== 'formes' || jeu.reponse" :code="c"></drapeau>{{ nomPays(c) }}<icone v-if="jeu.reponse && c === question.c" nom="coche"></icone></button></div>
          <div v-if="jeu.reponse" class="revelation" aria-live="polite"><tampon v-if="jeu.reponse === question.c" :pays="question.c" obtenu></tampon><div><b>{{ jeu.reponse === question.c ? 'Bravo, un tampon de plus !' : 'C’est ' + lePays(question.c) + '.' }}</b><p>{{ jeu.mode === 'formes' ? '' : question.nom + '. ' }}{{ question.texte }}</p></div></div>
          <div v-if="jeu.reponse" class="rangee"><button type="button" class="bouton grand plein" @click="suivante">{{ jeu.rang < jeu.questions.length - 1 ? 'Suivant' : 'Mon score' }}<icone nom="suite"></icone></button><button type="button" class="lien" @click="aller('pays/' + question.c)">Découvrir {{ lePays(question.c) }}</button></div>
        </div>
      </template>
      <div v-else class="score">
        <illus :nom="jeu.justes > 5 ? 'monde' : jeu.justes > 2 ? 'carte' : 'local'"></illus>
        <h1 tabindex="-1">{{ jeu.justes }} sur {{ jeu.questions.length }}</h1>
        <p class="serif">{{ jeu.justes > 6 ? 'L’Afrique n’a plus de secret pour vous.' : jeu.justes > 3 ? 'Beau voyage ! Encore un tour ?' : 'Chaque erreur est un pays à découvrir.' }}</p>
        <div class="tampons-gagnes"><tampon v-for="q in jeu.questions.filter((x) => tampons[x.c].obtenu).slice(0, 6)" :key="q.c" :pays="q.c" obtenu></tampon></div>
        <div class="rangee"><button type="button" class="bouton grand plein" @click="jouer(jeu.mode)"><icone nom="jeu"></icone>Rejouer</button><button type="button" class="bouton grand contour" @click="aller('passeport')">Mon passeport</button></div>
      </div>
    </section>

    <!-- ===== Le passeport ===== -->
    <section v-else-if="page === 'passeport'" class="largeur passeport">
      <div class="livret">
        <div class="garde">
          <p class="serif">Passeport<br>Afripulse</p>
          <img :src="compte.photo" alt="" width="96" height="96">
          <h1 tabindex="-1">{{ compte.prenom || 'Voyageur' }}</h1>
          <p v-if="depart" class="vit"><drapeau :code="depart"></drapeau>{{ nomPays(depart) }}</p>
          <div class="grade"><illus :nom="grade.illus"></illus><div><b>{{ grade.nom }}</b><span>{{ accorder(points, 'point') }}</span></div></div>
          <div class="barre-points" :aria-label="avancee + ' %'"><i :style="{ width: avancee + '%' }"></i></div>
          <p v-if="gradeSuivant" class="discret">Encore {{ gradeSuivant.seuil - points }} pour devenir {{ gradeSuivant.nom }}</p>
          <button type="button" class="bouton ocre" @click="aller('jeu')"><icone nom="jeu"></icone>Gagner des tampons</button>
        </div>
        <div class="feuillets">
          <div class="onglets" role="tablist"><button v-for="[id, n] in [['tampons', 'Tampons ' + nbTampons + ' / 54'], ['voyages', 'Voyages'], ['envois', 'Contributions']]" :key="id" type="button" role="tab" :aria-selected="pagePasseport === id" @click="pagePasseport = id">{{ n }}</button></div>
          <template v-if="pagePasseport === 'tampons'">
            <div class="regions"><button v-for="(n, r) in REGIONS" :key="r" type="button" :aria-pressed="regionTampons === r" @click="regionTampons = r">{{ n.replace(/^Afrique (de l’|du |)/, '').replace(/^./, (x) => x.toUpperCase()) }}</button></div>
            <div class="planche"><button v-for="c in CODES.filter((x) => ficheDe(x).region === regionTampons)" :key="c" type="button" @click="aller('pays/' + c)"><tampon :pays="c" v-bind="tampons[c]"></tampon></button></div>
          </template>
          <div v-else-if="pagePasseport === 'voyages'" class="listes">
            <div><h2>Voyages gardés</h2><p v-for="v in memoire.voyages" :key="v.id" class="ligne"><span><b>{{ v.jours }} jours</b>{{ v.pays.map(nomPays).join(', ') }}, en {{ MOIS[v.mois].toLowerCase() }}</span><button type="button" class="rond-haut" aria-label="Retirer" @click="oublierVoyage(v)"><icone nom="croix"></icone></button></p><p v-if="!memoire.voyages.length" class="discret">Rien encore.</p><button type="button" class="bouton contour" @click="aller('composer')">Composer un voyage</button></div>
            <div><h2>J’en rêve</h2><div class="voisins"><a v-for="c in memoire.reves" :key="c" :href="lien('pays/' + c)" @click.prevent="aller('pays/' + c)"><drapeau :code="c"></drapeau>{{ nomPays(c) }}</a></div><p v-if="!memoire.reves.length" class="discret">Sur la fiche d’un pays, touchez « J’en rêve ».</p></div>
          </div>
          <div v-else class="listes">
            <div><h2>Mes contributions</h2><p v-for="c in memoire.contributions" :key="c.id" class="ligne"><drapeau :code="c.pays"></drapeau><span><b>{{ c.valeurs.nom }}</b>{{ c.cible ? 'Correction' : nomRubrique(c.rubrique) }}, {{ nomPays(c.pays) }}</span><button v-if="profilDe(c.profil).verifiable && !c.cible && c.statut !== 'refusee'" type="button" class="lien petit" @click="proposerPromo(c)">{{ enAvant[c.id] ? 'En avant jusqu’au ' + jourDe(enAvant[c.id].fin) : promoDe(c.id) ? 'Paiement attendu' : 'Mettre en avant' }}</button><em :class="c.statut">{{ { attente: 'En relecture', publiee: c.points ? '+' + c.points + ' points' : 'Publié', refusee: 'Non retenu' }[c.statut] }}</em></p><p v-if="!memoire.contributions.length" class="discret">Rien encore. Un lieu, un plat, une histoire : commencez par votre pays.</p><button type="button" class="bouton plein" @click="aller('contribuer')"><icone nom="plume"></icone>Contribuer</button></div>
          </div>
        </div>
      </div>
    </section>

    <!-- ===== Contribuer ===== -->
    <section v-else-if="page === 'contribuer'" class="largeur contribution">
      <div v-if="envoi.fini" class="merci">
        <div class="confettis" aria-hidden="true"><i v-for="n in 24" :key="n" :style="{ '--n': n }"></i></div>
        <illus nom="contribuer"></illus><h1 tabindex="-1">Merci !</h1>
        <p class="serif">« {{ envoi.fini.valeurs.nom }} » part en relecture.</p><p v-if="envoi.fini.points" class="gain">+{{ envoi.fini.points }} points dès la publication</p><button v-else-if="!envoi.fini.cible" type="button" class="offre-pro" @click="proposerPromo(envoi.fini)"><illus nom="avis"></illus><span><b>Une semaine en avant</b>{{ promoDe(envoi.fini.id) ? 'Demande envoyée' : 'Soyez vu en premier' }}</span><icone nom="suite"></icone></button>
        <div class="rangee"><button type="button" class="bouton grand plein" @click="envoi = { pays: envoi.pays, rubrique: '', valeurs: {}, cible: null, fini: null }">Ajouter autre chose</button><button type="button" class="bouton grand contour" @click="aller('pays/' + envoi.fini.pays)">Voir {{ lePays(envoi.fini.pays) }}</button></div>
      </div>
      <template v-else>
        <aside class="pays-envoi">
          <div class="qui"><h2>Vous êtes…</h2><div><button v-for="p in PROFILS" :key="p.id" type="button" :aria-pressed="memoire.profil === p.id" @click="choisirProfil(p.id)"><illus :nom="p.illus"></illus>{{ p.nom }}</button></div></div>
          <div><h2>Le pays</h2><choix-pays :groupes="GROUPES_AFRIQUE" :valeur="envoi.pays" nom="Le pays à enrichir" @choisir="envoi.pays = $event; envoi.cible = null"></choix-pays></div>
          <div v-if="envoi.pays" class="etat-fiche"><silhouette :key="envoi.pays" :code="envoi.pays"></silhouette><p><b>{{ avancement(envoi.pays) }} %</b>de la fiche</p><i><u :style="{ width: avancement(envoi.pays) + '%' }"></u></i></div>
        </aside>
        <div v-if="!rubrique" class="offres">
          <div class="deux-portes"><button type="button" class="pays" :aria-pressed="porte === 'pays'" @click="choisirPorte('pays')"><illus nom="monde"></illus><span><h1 tabindex="-1">Faites connaître {{ envoi.pays ? lePays(envoi.pays) : 'votre pays' }}</h1>Ses lieux, ses saveurs, sa mémoire</span></button><button type="button" class="activite" :aria-pressed="porte === 'activite'" @click="choisirPorte('activite')"><illus nom="hebergement"></illus><span><b>Faites connaître votre activité touristique</b>Gratuit, avec votre site et vos contacts</span></button></div>
          <div v-if="porte === 'pays'" class="tuiles"><button v-for="r in RUBRIQUES.filter((x) => !x.pro)" :key="r.id" type="button" :disabled="!envoi.pays" :style="{ '--p': r.couleur }" @click="envoi.rubrique = r.id; envoi.valeurs = {}"><illus :nom="r.illus"></illus><b>{{ r.nom }}</b><span v-if="envoi.pays">{{ ficheDe(envoi.pays)[r.id].length ? 'Déjà ' + ficheDe(envoi.pays)[r.id].length : 'Soyez le premier' }}</span><em v-if="!pro">+{{ r.points }}</em></button></div>
          <div v-else class="tuiles activites"><button v-for="g in GENRES_ADRESSE" :key="g.nom" type="button" :disabled="!envoi.pays" :style="{ '--p': g.couleur }" @click="envoi.rubrique = 'adresses'; envoi.valeurs = { genre: g.nom }"><illus :nom="g.illus"></illus><b>{{ g.nom }}</b></button><button type="button" :disabled="!envoi.pays" class="large" style="--p: #BFE0D2" @click="envoi.rubrique = 'circuits'; envoi.valeurs = {}"><illus nom="bus"></illus><b>Un circuit organisé</b><span>Agences et offices</span></button></div>
          <p class="promesse-coche"><template v-if="!envoi.pays">Choisissez d’abord le pays, à gauche.</template><template v-else-if="porte === 'activite'"><verifie></verifie>L’équipe contrôle votre numéro d’enregistrement, puis vous donne la coche verte.<template v-if="pro && prixDe('avant')"> Option : une semaine en avant, {{ prixDe('avant') }}.</template></template><template v-else>Chaque contribution est relue avant publication.</template></p>
        </div>
        <form v-else class="bloc formulaire" @submit.prevent="envoyer">
          <header><button type="button" class="rond-haut" aria-label="Changer de rubrique" @click="envoi.rubrique = ''; envoi.cible = null"><icone nom="retour"></icone></button><illus :nom="rubrique.illus"></illus><h2>{{ envoi.cible ? 'Corriger « ' + envoi.cible.nom + ' »' : rubrique.question }}</h2><p class="par"><illus :nom="profilDe(memoire.profil).illus"></illus>{{ profilDe(memoire.profil).nom }}</p></header>
          <div class="champs" :class="{ trois: champs.length > 8 }">
            <label v-for="c in champs" :key="c.id" :class="'c-' + c.type"><span>{{ c.nom }}<i v-if="c.requis" aria-hidden="true"> *</i><em v-else-if="!pro">+2</em></span>
              <select v-if="c.type === 'choix'" v-model="envoi.valeurs[c.id]" :required="c.requis"><option :value="undefined" disabled>Choisir…</option><option v-for="o in c.options" :key="o">{{ o }}</option></select>
              <textarea v-else-if="c.type === 'long'" v-model="envoi.valeurs[c.id]" rows="3" :required="c.requis" :placeholder="c.aide"></textarea>
              <span v-else-if="c.type === 'photo'" class="depot"><input type="file" accept="image/*" class="masque" @change="lirePhoto($event, c.id)"><img v-if="envoi.valeurs[c.id]" :src="envoi.valeurs[c.id]" alt="Votre photo"><icone v-else nom="photo"></icone>{{ envoi.valeurs[c.id] ? 'Changer' : 'Ajouter une photo prise par vous' }}</span>
              <span v-else-if="c.type === 'position'" class="position"><input v-model="envoi.valeurs[c.id]" type="text" placeholder="Latitude, longitude"><button type="button" aria-label="Utiliser ma position" title="Utiliser ma position" @click.prevent="meLocaliser(c.id)"><icone nom="lieu"></icone></button></span>
              <input v-else v-model="envoi.valeurs[c.id]" type="text" :required="c.requis" :placeholder="c.aide">
            </label>
          </div>
          <footer><button class="bouton grand plein" :disabled="!envoiPret || occupe">Envoyer<b v-if="!pro" class="gain-bouton">+{{ pointsEnvoi }}</b></button><p class="discret">Relu par l’équipe avant publication.</p></footer>
        </form>
      </template>
    </section>

    <!-- ===== Relecture (administrateurs) ===== -->
    <section v-else class="largeur moderation">
      <header class="tete-moderation"><h1 tabindex="-1">{{ vueModeration === 'pub' ? 'Publicités et prix' : 'Relecture' }}</h1><div v-if="estAdmin" class="deux-vues" role="group" aria-label="Que gérer"><button type="button" :aria-pressed="vueModeration === 'relire'" @click="aller('moderation')"><illus nom="passeport"></illus>À relire<em>{{ aRelire.length }}</em></button><button type="button" :aria-pressed="vueModeration === 'pub'" @click="aller('moderation/pub')"><illus nom="avis"></illus>Publicités<em>{{ aPayer }}</em></button></div></header>
      <p v-if="!estAdmin" class="serif">Cette page est réservée à l’équipe.</p>
      <div v-else-if="vueModeration === 'pub'" class="regie">
        <form class="bloc prix" @submit.prevent="garderPrix">
          <h2>Vos prix pour une semaine</h2>
          <label v-for="f in FORMULES" :key="f.id"><illus :nom="f.illus"></illus><span><b>{{ f.nom }}</b>{{ f.texte }}</span><span class="montant"><input v-model="prix[f.id]" type="text" inputmode="numeric" placeholder="Montant" :aria-label="'Prix : ' + f.nom"><i>{{ prix.devise }}</i></span></label>
          <label class="simple"><span>Monnaie</span><select v-model="prix.devise"><option v-for="d in ['FCFA', 'euros', 'dollars']" :key="d">{{ d }}</option></select></label>
          <label class="simple"><span>Comment payer ?</span><input v-model="prix.payer" type="text" maxlength="160" placeholder="Mobile Money au…, virement…"></label>
          <button class="bouton grand plein" :disabled="occupe">Enregistrer mes prix</button>
          <p class="discret">Vide : pas en vente. 0 : offert.</p>
        </form>
        <div class="demandes"><h2>Les demandes</h2>
          <article v-for="p in demandes" :key="p.id" class="bloc"><drapeau :code="p.pays"></drapeau><div><h3>{{ p.nom }}</h3><p>{{ FORMULES.find((f) => f.id === p.formule).nom }}, {{ ecrirePrix(p) }}. {{ profilDe(p.profil).nom }}, {{ p.auteur }}</p></div>
            <template v-if="p.statut === 'attente'"><button v-if="publiee(p.publication)" type="button" class="bouton vert" @click="reglerPromo(p, 'active')">Payé, lancer la semaine</button><button v-else type="button" class="bouton contour" @click="aller('moderation')">À relire d’abord</button><button type="button" class="lien" @click="reglerPromo(p, 'refusee')">Refuser</button></template>
            <template v-else-if="p.fin > heure"><em class="publiee">Jusqu’au {{ jourDe(p.fin) }}</em><button type="button" class="lien" @click="reglerPromo(p, 'refusee')">Arrêter</button></template>
            <em v-else>Terminé</em></article>
          <div v-if="!demandes.length" class="rien"><illus nom="avis"></illus><p>Aucune demande pour l’instant.</p></div>
        </div>
      </div>
      <template v-else>
        <article v-for="c in aRelire" :key="c.id" class="bloc"><photo v-if="c.valeurs.photo" :de="{ photo: c.valeurs.photo }"></photo><div><p class="fil"><drapeau :code="c.pays"></drapeau>{{ nomPays(c.pays) }}, {{ c.cible ? 'correction de « ' + c.cible.nom + ' »' : nomRubrique(c.rubrique).toLowerCase() }}, par {{ c.auteur }}</p><h2>{{ c.valeurs.nom }}</h2><p>{{ c.valeurs.texte }}</p></div><p v-if="c.profil" class="par"><illus :nom="profilDe(c.profil).illus"></illus>{{ profilDe(c.profil).nom }}<b v-if="c.valeurs.registre">{{ c.valeurs.registre }}</b></p><div class="rangee"><button type="button" class="bouton vert" @click="decider(c, 'publiee')">Publier</button><button v-if="c.profil && profilDe(c.profil).verifiable" type="button" class="bouton contour" @click="decider(c, 'publiee', true)"><icone nom="coche"></icone>Publier et vérifier</button><button type="button" class="bouton contour" @click="decider(c, 'refusee')">Refuser</button></div></article>
        <div v-if="!aRelire.length" class="rien"><illus nom="avis"></illus><p class="serif">Tout est relu.</p></div>
      </template>
    </section>
  </main>

  <p v-if="entete && pret && page === 'accueil'" class="pied">Démonstration. Photos : auteurs cités sur chaque fiche. <button type="button" class="lien petit" @click="ouvrir('sources')">Sources</button> <button type="button" class="lien petit" @click="recommencer">Remettre à zéro</button></p>

  <p v-if="message" class="annonce" role="status">{{ message }}</p>

  <div v-if="fenetre" class="voile" @click.self="fenetre = ''" @keydown.esc="fenetre = ''">
    <div class="fenetre" :class="'f-' + fenetre" role="dialog" aria-modal="true" aria-labelledby="t-fenetre">
      <button type="button" class="rond-haut fermer" aria-label="Fermer" @click="fenetre = ''"><icone nom="croix"></icone></button>
      <template v-if="fenetre === 'aide'">
        <h2 id="t-fenetre">Afripulse, c’est le pouls de l’Afrique.</h2>
        <div class="aide">
          <button type="button" @click="aller('partir')"><illus nom="avion"></illus><span><b>Partir</b>Visa, météo et envies sur une carte</span></button>
          <button type="button" @click="aller('racines')"><illus nom="racines"></illus><span><b>Revenir</b>Les lieux de mémoire et le retour</span></button>
          <button type="button" @click="aller('jeu')"><illus nom="souvenirs"></illus><span><b>Jouer</b>Devinez, gagnez des tampons</span></button>
          <button type="button" @click="aller('contribuer')"><illus nom="contribuer"></illus><span><b>Partager</b>Enrichissez la fiche de votre pays</span></button>
        </div>
      </template>
      <template v-else-if="fenetre === 'sources'">
        <h2 id="t-fenetre">D’où viennent ces informations ?</h2>
        <dl class="sources">
          <dt>Visas</dt><dd>Passport Index (janvier 2025), corrigé pour le Bénin, la Gambie, le Kenya, le Rwanda et le Togo avec l’<a href="https://www.visaopenness.org/" target="_blank" rel="noopener">Indice d’ouverture sur les visas en Afrique</a> (décembre 2026). Les règles changent : vérifiez sur le site officiel du pays ou au consulat.</dd>
          <dt>Météo</dt><dd>Moyennes 2015-2024 dans la capitale, <a href="https://open-meteo.com/" target="_blank" rel="noopener">Open-Meteo</a> (ERA5). Le climat peut être différent ailleurs dans le pays.</dd>
          <dt>Vols</dt><dd>Durée estimée à partir de la distance, sans escale. Ce n’est pas un horaire.</dd>
          <dt>Pays, lieux, plats, portraits</dt><dd>Les fiches d’AfricanS, relevées le 16 décembre 2026.</dd>
          <dt>Vaccins, urgences, hymnes</dt><dd>Liste de l’OMS reprise par Wikipédia, Wikidata. Les règles changent : vérifiez avant de partir.</dd>
          <dt>Secteurs rentables</dt><dd><a href="https://sdgprivatefinance.undp.org/leveraging-capital/sdg-investor-platform" target="_blank" rel="noopener">Plateforme SDG Investor du PNUD</a> (ONU), rendements estimés. Exportations 2023 : <a href="https://www.cia.gov/the-world-factbook/" target="_blank" rel="noopener">World Factbook</a>, chiffres de l’OEC.</dd>
          <dt>Figures historiques</dt><dd>Dates vérifiées sur Wikipédia et Wikidata, à relire par l’équipe.</dd>
          <dt>Savoir-faire</dt><dd>Listes de Wikipédia, d’après le <a href="https://ich.unesco.org/fr/listes" target="_blank" rel="noopener">Patrimoine culturel immatériel de l’UNESCO</a>.</dd>
          <dt>Économie</dt><dd><a href="https://data.worldbank.org/" target="_blank" rel="noopener">Banque mondiale</a>, dernière année connue.</dd>
          <dt>Santé et sécurité</dt><dd>Consultez l’<a href="https://www.who.int/fr/travel-advice" target="_blank" rel="noopener">OMS</a> avant de partir. La situation de chaque pays : <a href="https://reliefweb.int/countries" target="_blank" rel="noopener">ReliefWeb</a>, service de l’ONU, en anglais.</dd>
        </dl>
      </template>
      <template v-else-if="fenetre === 'tous' && tousVus">
        <h2 id="t-fenetre">{{ tousVus.titre }} : {{ nomPays(code) }}</h2>
        <p v-if="CODES.includes(tousVus.liste[0])" class="voisins"><a v-for="v in tousVus.liste" :key="v" :href="lien('pays/' + v)" @click.prevent="aller('pays/' + v)"><drapeau :code="v"></drapeau>{{ nomPays(v) }}</a></p>
        <p v-else class="produits"><span v-for="v in tousVus.liste" :key="v">{{ v }}</span></p>
      </template>
      <template v-else-if="fenetre === 'promo' && promo">
        <h2 id="t-fenetre">Une semaine en avant</h2>
        <p>« {{ promo.valeurs.nom }} », {{ nomPays(promo.pays) }}</p>
        <div v-if="promoDe(promo.id)" class="promo-faite"><icone nom="coche"></icone><p v-if="enAvant[promo.id]"><b>En avant jusqu’au {{ jourDe(enAvant[promo.id].fin) }}</b>Vous pourrez recommencer ensuite.</p><p v-else><b>Demande envoyée : {{ ecrirePrix(promoDe(promo.id)) }}</b>{{ memoire.tarifs.payer || 'L’équipe vous contacte pour le paiement.' }}</p></div>
        <template v-else>
          <div class="formules" role="radiogroup" aria-label="La formule"><button v-for="f in FORMULES" :key="f.id" type="button" role="radio" :aria-checked="formule === f.id && !!prixDe(f.id)" :disabled="!prixDe(f.id)" @click="formule = f.id"><illus :nom="f.illus"></illus><b>{{ f.nom }}</b><span>{{ f.texte }}</span><strong>{{ prixDe(f.id) || 'Bientôt' }}<small v-if="prixDe(f.id)"> la semaine</small></strong></button></div>
          <div class="rangee"><button type="button" class="bouton grand plein" :disabled="!prixDe(formule) || occupe" @click="demanderPromo">Demander ma semaine</button><button v-if="estAdmin" type="button" class="lien" @click="aller('moderation/pub')">Fixer les prix</button></div>
          <p class="discret">Rien n’est débité ici. La semaine commence quand l’équipe a reçu le paiement.</p>
        </template>
      </template>
      <template v-else-if="fenetre === 'retours' && element">
        <h2 id="t-fenetre">{{ element.nom }} : vos appréciations</h2>
        <blockquote v-for="r in retours" :key="r.id" class="mot-voyageur"><etoiles v-if="r.note" :note="r.note"></etoiles><p v-if="r.texte">« {{ r.texte }} »</p><footer>{{ r.auteur }}</footer></blockquote>
      </template>
      <template v-else-if="fenetre === 'partage' && partage">
        <h2 id="t-fenetre">Partager « {{ partage.titre }} »</h2>
        <div class="reseaux"><a v-for="v in partage.vers" :key="v.nom" :href="v.adresse" target="_blank" rel="noopener" :style="{ '--p': v.couleur }">{{ v.nom }}</a></div>
        <div class="copie"><input ref="lienPartage" type="text" readonly :value="partage.url" aria-label="Le lien" @focus="$event.target.select()"><button type="button" class="bouton" :class="partage.copie ? 'vert' : 'plein'" @click="copierLien"><icone :nom="partage.copie ? 'coche' : 'lien'"></icone>{{ partage.copie ? 'Copié' : 'Copier' }}</button></div>
      </template>
      <template v-else-if="fenetre === 'secteur' && secteurVu">
        <header class="tete-secteur"><img :src="'/afripulse/images/secteurs/' + secteurVu.secteur.image + '.svg'" alt="" width="92" height="92"><div><h2 id="t-fenetre">{{ secteurVu.nom }}</h2><p>{{ secteurVu.type === 'pilier' ? 'Secteur porteur ' + auPays(code) : [secteurVu.secteur.nom, secteurVu.lieu || secteurVu.ville, nomPays(code)].filter(Boolean).join(', ') }}</p></div></header>
        <template v-if="secteurVu.type === 'onu'">
          <dl class="chiffres"><div><dt>Rendement estimé</dt><dd>{{ secteurVu.taux }}</dd><dd class="discret">{{ MESURES[secteurVu.mesure] }}</dd></div><div><dt>Rentable en</dt><dd>{{ secteurVu.temps }}</dd></div></dl>
          <p class="discret">C’est une estimation du PNUD, agence de l’ONU, pas une promesse.</p>
          <p><a class="lien" :href="FICHE_ONU + secteurVu.id" target="_blank" rel="noopener"><icone nom="dehors"></icone>La fiche de l’ONU (en anglais)</a></p>
        </template>
        <template v-else-if="secteurVu.type === 'pilier'">
          <p class="produits"><span v-for="p in secteurVu.produits" :key="p">{{ p }}</span></p>
          <p><b>{{ secteurVu.secteur.texte }}</b><template v-if="secteurVu.secteur.an"> (Banque mondiale, {{ secteurVu.secteur.an }})</template></p>
          <p><b>Des pistes :</b> {{ secteurVu.secteur.idees }}</p>
        </template>
        <template v-else><p>{{ secteurVu.texte }}</p><p v-if="secteurVu.contact"><b>Contact :</b> {{ secteurVu.contact }}</p><p v-if="secteurVu.source" class="discret">Source : {{ secteurVu.source }}</p><p class="discret">Proposé par {{ secteurVu.auteur }}. Relu par l’équipe.</p></template>
        <div class="rangee"><button type="button" class="bouton plein" @click="aller('contribuer/' + code + '/secteurs/type/' + secteurVu.secteur.nom)"><icone nom="plume"></icone>Proposer une opportunité</button><button type="button" class="bouton contour" @click="ouvrirModule(MODULES.diapertise)">Trouver un expert</button></div>
      </template>
      <template v-else-if="fenetre === 'idees' && code">
        <h2 id="t-fenetre">Aidons {{ lePays(code) }} à mieux accueillir</h2>
        <form class="idees" @submit.prevent="donnerAvis">
          <section v-for="c in CRITERES" :key="c.id" :class="{ ouvert: note.ouvert === c.id }"><div @click="note.ouvert = c.id"><illus :nom="c.illus"></illus><b>{{ c.nom }}</b><etoiles choix :note="note.criteres[c.id] || 0" :nom="c.nom" @choisir="note.criteres[c.id] = $event; note.ouvert = c.id"></etoiles></div><input v-if="note.ouvert === c.id" v-model="note.propositions[c.id]" type="text" maxlength="300" :placeholder="c.aide" :aria-label="'Votre proposition : ' + c.nom"></section>
          <div class="rangee"><button class="bouton plein" :disabled="occupe">Envoyer mes idées</button><button type="button" class="lien" @click="ouvrirModule(MODULES.goodways)">Signaler une tracasserie</button></div>
        </form>
        <blockquote v-for="a in avisPays.slice(0, 2)" :key="a.id" class="mot-voyageur"><etoiles :note="a.note"></etoiles><p v-if="a.texte">« {{ a.texte }} »</p><footer>{{ a.auteur }}<template v-if="a.vit">, {{ a.vit }}</template><em v-if="a.exemple">Exemple</em><em v-else-if="a.statut === 'attente'">En relecture</em></footer></blockquote>
      </template>
      <template v-else-if="fenetre === 'connexion'">
        <h2 id="t-fenetre">Connectez-vous</h2>
        <p>Tout se lit sans compte. Il en faut un pour contribuer et garder vos voyages.</p>
        <button type="button" class="bouton grand plein" @click="connecteDemo = true; fenetre = ''">Continuer comme {{ services.compte?.prenom }}</button>
      </template>
    </div>
  </div>
</div>
</template>

<script>
import { MOIS, REGIONS, LANGUES_SITE, REGIMES, ENVIES, OBJETS, ONGLETS, CRITERES, MODULES, GENRES_ADRESSE, PROFILS, FORMULES, SEMAINE, SECTEURS, RUBRIQUES, GRADES, SANS_MER, ANNONCES_EXEMPLES, CIRCUITS_EXEMPLES } from './reference.js';
import { FORMES } from './carte.js';
import { PAYS } from './pays.js';
import { CODES_VISA, VISAS, MONDE } from './visas.js';
import { MEMOIRE, ROUTES } from './memoire.js';
import { AGENDA, GENRES_AGENDA } from './agenda.js';
import { OFFICIEL, SAVOIRS, VISA_OFFICIEL } from './officiel.js';
import { SAVOIRS_UNESCO, FIGURES } from './patrimoine.js';
import { INVESTIR, MESURES, FICHE_ONU } from './investir.js';
import { lireIngredient } from './cuisine.js';
import Icone from './Icone.vue';
import Illus from './Illus.vue';
import Drapeau from './Drapeau.vue';
import Photo from './Photo.vue';
import Visa from './Visa.vue';
import Climat from './Climat.vue';
import ChoixPays from './ChoixPays.vue';
import Etoiles from './Etoiles.vue';
import Verifie from './Verifie.vue';
import Silhouette from './Silhouette.vue';
import Tampon from './Tampon.vue';
import { accorder, nomPays, trierPays, auPays, duPays, lePays, adressePhoto, METEOS, meteoDe, beauxMois } from './composants.js';
import CarteAfrique from './CarteAfrique.vue';
import { placer, ILES } from './carte-afrique.js';
import { memoireVide, creerServices } from './services.js';

// Afripulse : la logique de la page. Les textes et les listes sont dans donnees/, l'affichage dans index.html.

const PAGES = ['partir', 'pays', 'racines', 'agenda', 'composer', 'comparer', 'jeu', 'passeport', 'contribuer', 'moderation'];
const TITRES = { partir: 'Où partir', racines: 'Les routes de la mémoire', agenda: 'Agenda', composer: 'Composer mon voyage', comparer: 'Comparer', jeu: 'Où est-ce ?', passeport: 'Mon passeport', contribuer: 'Contribuer', moderation: 'Relecture' };
const MENU = [
  { id: 'partir', nom: 'Partir', illus: 'avion', pages: ['partir', 'pays', 'composer', 'comparer'] },
  { id: 'racines', nom: 'Racines', illus: 'racines', pages: ['racines'] },
  { id: 'agenda', nom: 'Agenda', illus: 'agenda', pages: ['agenda'] },
  { id: 'passeport', nom: 'Passeport', illus: 'passeport', pages: ['passeport', 'jeu'] },
];
const COUCHES = [
  { id: 'visa', nom: 'Visa', illus: 'passeport' },
  { id: 'meteo', nom: 'Météo', illus: 'saison' },
  { id: 'lieux', nom: 'Lieux', illus: 'souvenirs' },
  { id: 'memoire', nom: 'Mémoire', illus: 'memoire' },
  { id: 'agenda', nom: 'Fêtes', illus: 'festival' },
];
const JEUX = [
  { id: 'lieux', nom: 'Lieux', illus: 'souvenirs', question: 'Dans quel pays êtes-vous ?' },
  { id: 'plats', nom: 'Plats', illus: 'gastronomie', question: 'De quel pays vient ce plat ?' },
  { id: 'visages', nom: 'Visages', illus: 'famille', question: 'Quel pays l’a vu naître ou grandir ?' },
  { id: 'formes', nom: 'Formes', illus: 'carte', question: 'Quel est ce pays ?' },
];
const POINTS = { devine: 5, visite: 5 };
const CODES = trierPays(Object.keys(PAYS));
const ZONES = ['Europe', 'Amériques', 'Caraïbes', 'Asie et Moyen-Orient', 'Océan Indien', 'Océanie'];
const GROUPES_AFRIQUE = [{ nom: '', codes: CODES }];
const GROUPES_MONDE = ZONES.map((z) => ({ nom: z, codes: trierPays(Object.keys(MONDE).filter((c) => MONDE[c].zone === z)) }));
const ONGLET_DE = { sites: 'decouvrir', gens: 'decouvrir', fetes: 'decouvrir', infos: 'preparer', plats: 'sortir', adresses: 'sortir', memoires: 'racines', savoirs: 'racines', secteurs: 'rester' };

const LIEUX_MEMOIRE = MEMOIRE.map((m) => {
  const s = m.site ? PAYS[m.pays].sites.find((x) => x.id === m.site) : m;
  return { ...s, ...m, id: m.pays + '-' + (m.site || m.id), court: m.site || m.id, nom: s.nom, ...placer(s.lat, s.lon) };
});
const melanger = (l) => { const t = [...l]; for (let i = t.length - 1; i > 0; i -= 1) { const j = Math.floor(Math.random() * (i + 1)); [t[i], t[j]] = [t[j], t[i]]; } return t; };
// Un hasard qui se répète : la même graine donne le même voyage.
const hasard = (texte) => { let n = 2166136261; for (const c of texte) n = Math.imul(n ^ c.charCodeAt(0), 16777619); return ((n >>> 0) % 1000) / 1000; };
const distance = (a, b) => { const r = Math.PI / 180, h = Math.sin((b.lat - a.lat) * r / 2) ** 2 + Math.cos(a.lat * r) * Math.cos(b.lat * r) * Math.sin((b.lon - a.lon) * r / 2) ** 2; return 12742 * Math.asin(Math.sqrt(h)); };
const ecrireDuree = (h) => { const q = Math.max(3, Math.round(h * 4)), m = (q % 4) * 15; return q < 4 ? `${m} min` : `${Math.floor(q / 4)} h${m ? ' ' + m : ''}`; };

// Ce qui est à moi, puis ce qui vient des autres, sans doublon
const reunir = (mien, autres) => [...mien, ...autres.filter((a) => !mien.some((m) => m.id === a.id))];

export default {
  components: { Icone, Illus, Drapeau, Photo, Visa, Climat, ChoixPays, Etoiles, Tampon, CarteAfrique, Verifie, Silhouette },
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

  data() {
    return {
      MENU, COUCHES, JEUX, MOIS, REGIONS, ENVIES, OBJETS, ONGLETS, PROFILS, SECTEURS, OFFICIEL, FORMES, CRITERES, MODULES, GENRES_ADRESSE, RUBRIQUES, GRADES, ROUTES, GENRES_AGENDA, METEOS, LANGUES_SITE, CODES, GROUPES_AFRIQUE, GROUPES_MONDE, LIEUX_MEMOIRE,
      services: creerServices(this.mode, this.api, () => this.jeton, () => this.rafraichir?.()),
      communs: { avis: [], contributions: [], commentaires: [], promotions: [] }, memoire: memoireVide(), pret: false, panne: '',
      panier: [], pasCuisine: 0, // La recette : produits cochés, étapes faites
      cheminLocal: '', pas: 0, defilements: {}, connecteDemo: true,
      // Accueil
      vit: '', tour: Math.floor(Math.random() * 54), survolAccueil: '', tirage: '',
      // Partir
      couche: 'visa', envies: [], facile: false, region: '', feuille: 0, autrePasseport: false,
      // Racines, agenda, comparer
      arret: 0, routeVue: '', moisVu: new Date().getMonth(), compares: ['sn', 'bj', 'gh'],
      // Composer
      vueCircuits: 'idee',
      projet: { jours: 10, etendue: 'plusieurs', envies: [], graine: 1 },
      // Jeu
      jeu: { mode: 'lieux', questions: [], rang: 0, reponse: '', justes: 0 },
      // Contribuer
      envoi: { pays: '', rubrique: '', valeurs: {}, cible: null, fini: null },
      porte: 'pays', note: { criteres: {}, propositions: {}, ouvert: 'arrivee' },
      // Adresses, réactions, partage
      genreVu: '', feuilleAdresses: 0, hasard: '', retour5: 0, motRetour: '', partage: null, secteurVu: null, vueInvestir: '', feuilleListe: 0, feuilleCircuits: 0, tousVus: null,
      // Mises en avant payantes
      promo: null, formule: 'avant', vueModeration: 'relire', prix: { avant: '', pub: '', devise: 'FCFA', payer: '' }, FORMULES, FICHE_ONU, MESURES,
      pagePasseport: 'tampons', regionTampons: 'ouest',
      heure: Date.now(), fenetre: '', erreur: '', occupe: false, message: '', minuteur: 0, horloge: 0,
    };
  },

  computed: {
    // --- Page affichée ---
    adresse() { return this.base ? this.chemin.replace(/\/$/, '') : this.cheminLocal; },
    morceaux() { return this.adresse.split('/'); },
    page() { const p = this.morceaux[0]; return PAGES.includes(p) && (p !== 'pays' || PAYS[this.morceaux[1]]) ? p : 'accueil'; },
    code() { return this.page === 'pays' ? this.morceaux[1] : ''; },
    element() {
      const [, c, r, id] = this.morceaux;
      if (this.page !== 'pays' || !ONGLET_DE[r] || !id) return null;
      const x = this.ficheDe(c)[r]?.find((e) => e.id === id), liste = this.listes.find((l) => l.liste.some((e) => e.va === `pays/${c}/${r}/${id}`));
      return x ? { ...x, rubrique: r, liste, voisins: liste ? liste.liste.filter((e) => e.va !== `pays/${c}/${r}/${id}`) : this.ficheDe(c)[r].filter((e) => e.id !== id).map((e) => ({ ...e, va: `pays/${c}/${r}/${e.id}` })) } : null;
    },
    recette() { const e = this.element; return e?.rubrique === 'plats' && e.ingredients?.length ? { produits: e.ingredients.map(lireIngredient), etapes: e.etapes || [] } : null; },
    onglet() { const m = this.morceaux, l = m[2] === 'liste' ? m[3] : this.element?.liste?.id || m[2], o = l === 'figures' ? 'memoires' : l; return ONGLET_DE[o] || (ONGLETS.some((x) => x.id === o) ? o : 'decouvrir'); },
    menuActif() { return MENU.find((m) => m.pages.includes(this.page))?.id; },
    titrePage() { const t = this.element?.nom || (this.code && PAYS[this.code].nom) || TITRES[this.page]; return (t ? t + ' | ' : '') + 'Afripulse | AfricanS'; },
    connecte() { return this.mode === 'demo' ? this.connecteDemo : !!this.utilisateur; },
    compte() { const c = this.utilisateur || this.services.compte || { prenom: '', nom: '' }; return { ...c, photo: c.photo || '/afripulse/images/compte.svg' }; },
    // Mes envois et ceux des autres. Le serveur n'envoie ce qui attend une relecture qu'à son auteur et à l'administrateur.
    publications() { return reunir(this.memoire.contributions, this.communs.contributions); },
    promotions() { return reunir(this.memoire.promotions, this.communs.promotions); },
    appreciations() { return reunir(this.memoire.commentaires, this.communs.commentaires); },
    tousAvis() { return reunir(this.memoire.avis, this.communs.avis); },
    estAdmin() { return this.connecte && !!this.compte.admin; },
    notifications() {
      const m = new Date().getMonth();
      return [...this.memoire.rappels.map((id) => this.agenda.find((a) => a.id === id)).filter((a) => a && [m, (m + 1) % 12].includes(a.mois)).map((a) => `${a.nom}, ${a.quand.toLowerCase()}`), ...this.memoire.contributions.filter((c) => c.statut === 'publiee').slice(0, 2).map((c) => `Publié : ${c.valeurs.nom} ${c.points ? `(+${c.points} points)` : ''}`)];
    },

    // --- Le voyageur ---
    depart() { return this.memoire.depart; },
    horsAfrique() { return !!MONDE[this.depart]; },
    passeport() { const p = this.memoire.passeport || this.depart; return MONDE[p]?.passeport || p; },
    lieuDepart() { return PAYS[this.depart] || MONDE[this.depart] || null; },
    mois() { return this.memoire.mois; },
    regimes() { const v = VISAS[this.passeport]; return Object.fromEntries(CODES.map((c) => [c, v ? REGIMES[v[CODES_VISA.indexOf(c)]] || REGIMES.R : null])); },
    nbLibres() { return CODES.filter((c) => c !== this.passeport && this.regimes[c]?.facile).length; },
    aVivre() { return this.horsAfrique && this.memoire.objet !== 'touriste'; },

    // --- Accueil ---
    // Une publicité en cours passe une fois sur trois dans la carte postale de l'accueil
    pubs() { return this.promotions.filter((p) => p.formule === 'pub' && this.enAvant[p.publication]?.id === p.id).map((p) => ({ ...p, de: this.publications.find((c) => c.id === p.publication && c.statut === 'publiee') })).filter((p) => p.de); },
    pubVue() { return this.pubs.length && !this.survolAccueil && !this.tirage && this.tour % 3 === 0 ? this.pubs[Math.floor(this.tour / 3) % this.pubs.length] : null; },
    vedette() { const l = CODES.filter((c) => PAYS[c].sites[0].photo); if (this.pubVue) return this.pubVue.pays; return this.survolAccueil || this.tirage || l[(this.tour * 17) % l.length]; },
    groupesDepart() { return this.vit === 'monde' ? GROUPES_MONDE : GROUPES_AFRIQUE; },
    feteDuMois() { const m = new Date().getMonth(); for (let i = 0; i < 12; i += 1) { const a = this.agenda.filter((x) => x.mois === (m + i) % 12); if (a.length) return a[new Date().getDate() % a.length]; } return AGENDA[0]; },

    // --- Partir : les pays qui répondent à tous les choix ---
    resultats() {
      const libres = { L: 0, A: 1, T: 2, E: 3, R: 4 };
      return CODES.filter((c) => c !== this.depart
        && (!this.region || PAYS[c].region === this.region)
        && this.envies.every((e) => this.enviesDe(c).includes(e))
        && (!this.facile || this.regimes[c]?.facile))
        .map((c) => ({ c, regime: this.regimes[c], meteo: meteoDe(c, this.mois), vol: this.volVers(c) }))
        .map((r) => ({ ...r, score: (r.meteo.id === 'beau' ? 3 : r.meteo.id === 'averses' ? 1.5 : 0) - (libres[Object.keys(REGIMES).find((k) => REGIMES[k] === r.regime)] ?? 2) * .8 - (r.vol ? r.vol.heures * .25 : 0) + (this.aVivre && LIEUX_MEMOIRE.some((m) => m.pays === r.c) ? 3 : 0) + (r.c === this.memoire.origine && this.memoire.objet === 'diaspora' ? 20 : 0) }))
        .sort((a, b) => b.score - a.score);
    },
    eteints() { const l = this.resultats.map((r) => r.c); return CODES.filter((c) => !l.includes(c) && c !== this.depart); },
    nbFeuilles() { return Math.max(1, Math.ceil(this.resultats.length / 4)); },
    feuilleVue() { const f = Math.min(this.feuille, this.nbFeuilles - 1); return this.resultats.slice(f * 4, f * 4 + 4); },
    couleurs() {
      return Object.fromEntries(CODES.map((c) => [c, {
        visa: this.regimes[c]?.couleur || '#E4D8C2',
        meteo: meteoDe(c, this.mois).couleur,
        lieux: c === this.depart ? '#4A4238' : '#E9B877',
        memoire: LIEUX_MEMOIRE.some((m) => m.pays === c) ? '#C9854F' : '#E4D8C2',
        agenda: this.agenda.some((a) => a.pays === c && a.mois === this.mois) ? '#FF8746' : '#E4D8C2',
      }[this.couche]]));
    },
    pointsCarte() {
      if (this.couche === 'lieux') return CODES.filter((c) => !this.eteints.includes(c)).flatMap((c) => PAYS[c].sites.map((s) => ({ id: `pays/${c}/sites/${s.id}`, x: s.x, y: s.y, nom: s.nom, couleur: '#A74916' })));
      if (this.couche === 'memoire') return LIEUX_MEMOIRE.map((m) => ({ id: `pays/${m.pays}/${m.site ? 'sites' : 'memoires'}/${m.court}`, x: m.x, y: m.y, nom: m.nom, couleur: '#2A251E' }));
      return [];
    },
    legende() {
      if (this.couche === 'visa') return ['L', 'A', 'T', 'E', 'R'].map((k) => REGIMES[k]).filter((r) => CODES.some((c) => this.regimes[c] === r));
      if (this.couche === 'meteo') return Object.values(METEOS).filter((m) => CODES.some((c) => meteoDe(c, this.mois) === m));
      if (this.couche === 'lieux') return [{ nom: 'Un lieu à voir', couleur: '#A74916' }];
      if (this.couche === 'memoire') return [{ nom: 'Un lieu de mémoire', couleur: '#2A251E' }];
      return [{ nom: 'Une fête en ' + MOIS[this.mois].toLowerCase(), couleur: '#FF8746' }];
    },
    filtresActifs() { return !!(this.envies.length || this.facile || this.region); },

    // --- La fiche d'un pays ---
    fiche() { return this.code ? this.ficheDe(this.code) : null; },
    regime() { return this.code ? this.regimes[this.code] : null; },
    vol() { return this.code ? this.volVers(this.code) : null; },
    beaux() { return this.code ? beauxMois(this.code) : ''; },
    heureLa() { return this.heureDe(this.fiche.fuseau); },
    decalage() {
      const minutes = (z) => { const p = new Intl.DateTimeFormat('en-GB', { timeZone: z, hour: '2-digit', minute: '2-digit', day: '2-digit', hourCycle: 'h23' }).formatToParts(this.heure), v = (t) => +p.find((x) => x.type === t).value; return v('day') * 1440 + v('hour') * 60 + v('minute'); };
      let e = minutes(this.fiche.fuseau) - minutes(PAYS[this.depart]?.fuseau);
      if (e > 1440) e -= Math.round(e / 1440) * 1440; if (e < -1440) e += Math.round(-e / 1440) * 1440;
      if (e > 840) e -= 1440; if (e < -840) e += 1440;
      return e ? `${e > 0 ? '+' : '−'}${Math.abs(e / 60).toLocaleString('fr-FR')} h` : 'même heure';
    },
    memoiresPays() { return LIEUX_MEMOIRE.filter((m) => m.pays === this.code); },
    fetesPays() { return this.agenda.filter((a) => a.pays === this.code); },
    avisPays() { return this.tousAvis.filter((a) => a.pays === this.code && (a.exemple || a.statut === 'publiee' || this.memoire.avis.includes(a))); },
    noteMoyenne() { const l = this.avisPays; return l.length ? l.reduce((s, a) => s + a.note, 0) / l.length : 0; },
    officiel() { return this.code ? OFFICIEL[this.code] : {}; },
    // Le site où demander ou vérifier son visa. Sans site sûr : l'ambassade, et chacun peut en proposer un.
    demarche() { const v = VISA_OFFICIEL[this.code], id = this.regime?.id; return v && { ...v, titre: ['evisa', 'eta'].includes(id) ? 'Faire la demande' : id === 'libre' ? 'Vérifier les règles' : 'Se renseigner' }; },
    // L'essentiel avant de partir : les 8 rubriques de la page initiale, plus les nôtres. sujet : ce que l'on corrige.
    essentiel() {
      const f = this.fiche, o = this.officiel, u = o.urgence, locales = f.langues.filter((l) => !f.officielles.includes(l));
      const vaccin = { tous: 'Exigé pour tous', risque: 'Exigé si vous venez d’un pays à risque', non: 'Non exigé' }[o.vaccin];
      return [
        { nom: 'Fièvre jaune', valeur: vaccin, plus: 'Demandez à un médecin', illus: 'sante', sujet: 'Vaccins et santé', fort: o.vaccin === 'tous' },
        { nom: 'Urgences', valeur: u ? (new Set(Object.values(u)).size === 1 ? u.police : 'Police ' + u.police) : '', plus: u && new Set(Object.values(u)).size > 1 ? 'Secours ' + u.secours + ' · Feu ' + u.feu : u ? 'Un seul numéro' : '', illus: 'mobile', sujet: 'Numéros d’urgence' },
        { nom: 'Sécurité', valeur: 'La situation sur place', lien: o.situation, plus: 'ONU, ReliefWeb (en anglais)', illus: 'securite', sujet: 'Sécurité' },
        { nom: 'Office de tourisme', valeur: o.office && 'Voir le site officiel', lien: o.office, plus: o.office?.replace(/^https:\/\/(www\.)?/, '').replace(/\/.*/, ''), illus: 'carte', sujet: 'Contacts officiels du tourisme' },
        { nom: 'Prises électriques', valeur: 'Type ' + f.prises.split(' · ')[0], plus: f.prises.split(' · ')[1], illus: 'prise', sujet: 'Prises électriques' },
        { nom: 'Monnaie', valeur: f.monnaie.replace(/ \(.*/, ''), plus: f.monnaie.match(/\((.*)\)/)?.[1], illus: 'budget', sujet: 'Monnaie et paiement' },
        { nom: 'Langue internationale', valeur: f.officielles.filter((l) => ['Français', 'Anglais', 'Portugais', 'Arabe', 'Espagnol', 'Swahili'].includes(l)).slice(0, 2).join(', ') || (['ml', 'bf', 'ne'].includes(this.code) ? 'Français' : f.officielles[0]), plus: ['ml', 'bf', 'ne'].includes(this.code) ? 'Langue de travail' : 'Pour se débrouiller', illus: 'monde', sujet: 'Langue internationale' },
        { nom: 'Langues locales', valeur: locales.slice(0, 2).join(', ').replace(/ \([^)]*\)/g, '') || f.langues[0], plus: 'Un mot fait plaisir', illus: 'avis', sujet: 'Langue locale la plus utilisée' },
        { nom: 'Téléphone', valeur: f.indicatif, plus: 'L’indicatif du pays', illus: 'mobile', sujet: 'Transports' },
        { nom: 'Sur la route', valeur: 'À ' + f.conduite, plus: 'Heure là-bas : ' + this.heureLa, illus: 'bus', sujet: 'Transports' },
      ];
    },
    // Les adresses : d'abord les vraies contributions, puis les exemples.
    adressesVues() { return this.fiche ? this.devant(this.fiche.adresses.filter((a) => !this.genreVu || a.genre === this.genreVu)) : []; },
    adressesFeuille() { const n = Math.max(1, Math.ceil(this.adressesVues.length / 3)), f = this.feuilleAdresses % n; return { n, f, liste: this.adressesVues.slice(f * 3, f * 3 + 3) }; },
    // Les listes complètes d'un pays. Une même page les montre toutes : pays/{code}/liste/{id}
    listes() {
      const c = this.code;
      if (!c) return [];
      const f = this.ficheDe(c), vers = (r, sous) => (x) => ({ ...x, sous: sous(x) || '', va: `pays/${c}/${r}/${x.id}` });
      const passe = (g) => g.genre === 'Histoire' || g.passe || /–/.test(g.annees || '');
      const lieux = LIEUX_MEMOIRE.filter((m) => m.pays === c), ajoutes = f.memoires.filter((m) => !lieux.some((l) => l.court === m.id));
      return [
        { id: 'sites', ajout: 'sites', nom: 'Lieux', illus: 'souvenirs', liste: f.sites.map(vers('sites', (x) => x.genre)) },
        { id: 'plats', ajout: 'plats', nom: 'Plats', illus: 'gastronomie', liste: f.plats.map(vers('plats', (x) => x.ou)) },
        { id: 'gens', ajout: 'gens', nom: 'Personnalités', illus: 'famille', liste: [...f.gens.filter((g) => !passe(g)), ...f.gens.filter(passe)].map(vers('gens', (x) => x.genre)) },
        { id: 'fetes', ajout: 'fetes', nom: 'Fêtes', illus: 'festival', liste: f.fetes.map(vers('fetes', (x) => x.quand || x.mois)) },
        { id: 'memoires', ajout: 'memoires', nom: 'Lieux de mémoire', court: 'Mémoire', illus: 'memoire', couleur: '#B5501B', liste: [...lieux.map((m) => ({ ...m, sous: m.geste, va: this.lienEtape(m) })), ...ajoutes.map(vers('memoires', (x) => x.ville))] },
        { id: 'savoirs', ajout: 'savoirs', nom: 'Savoir-faire ancestraux', court: 'Savoir-faire', illus: 'origines', couleur: '#187A18', liste: f.savoirs.map(vers('savoirs', (x) => x.genre)) },
        { id: 'figures', ajout: 'gens', nom: 'Figures historiques', court: 'Histoire', illus: 'racines', couleur: '#2B2D6E', liste: f.gens.filter(passe).map(vers('gens', (x) => x.annees || x.genre)) },
      ].map((l) => ({ ...l, liste: this.devant(l.liste) }));
    },
    listeVue() {
      const l = this.morceaux[2] === 'liste' && this.listes.find((x) => x.id === this.morceaux[3]);
      if (!l) return null;
      const n = Math.ceil((l.liste.length + 1) / 8), f = Math.min(this.feuilleListe, n - 1);
      return { ...l, n, f, vus: l.liste.slice(f * 8, f * 8 + 8) };
    },
    // Racines : trois portes.
    tresors() {
      const avec = (id, invite) => ({ invite, ...this.listes.find((l) => l.id === id) });
      return [avec('memoires', 'Quelle histoire ne doit pas se perdre ?'), avec('savoirs', 'Quel geste des anciens faut-il transmettre ?'), avec('figures', 'Quelle figure du passé nous inspire ?')];
    },
    secteursPays() {
      const eco = this.officiel.eco || {}, beaux = this.code ? MOIS.filter((_, m) => meteoDe(this.code, m).id === 'beau').length : 0;
      return SECTEURS.map((s) => { const v = s.cle ? eco[s.cle] : [beaux]; return { ...s, texte: v ? s.fait(v[0]) : 'Chiffre à compléter', an: s.cle && v ? v[1] : '', idee: this.fiche.secteurs.filter((x) => x.genre === s.nom) }; });
    },
    // Où investir : les opportunités chiffrées par l'ONU, les secteurs qui font vivre le pays, puis les idées des visiteurs
    investir() {
      const i = INVESTIR[this.code] || { ventes: [], piliers: [] }, secteur = (id) => this.secteursPays.find((s) => s.id === id || s.nom === id) || this.secteursPays[0];
      const vues = [
        { id: 'onu', nom: 'Rentables selon l’ONU', illus: 'budget', liste: (i.onu || []).map((o) => ({ ...o, type: 'onu', cle: o.id, secteur: secteur(o.s) })) },
        { id: 'piliers', nom: 'Secteurs porteurs', illus: 'nature', liste: i.piliers.map((p) => ({ ...p, type: 'pilier', cle: p.s, secteur: secteur(p.s), nom: secteur(p.s).nom })) },
        { id: 'vous', nom: 'Vos propositions', illus: 'contribuer', liste: this.devant(this.fiche.secteurs).map((x) => ({ ...x, type: 'vous', cle: x.id, secteur: secteur(x.genre) })) },
      ].filter((v) => v.liste.length);
      return { ventes: i.ventes, vues, vue: vues.find((v) => v.id === this.vueInvestir) || vues[0] };
    },
    circuitsFeuille() { const n = Math.max(1, Math.ceil(this.circuitsAgences.length / 4)), f = Math.min(this.feuilleCircuits, n - 1); return { n, f, liste: this.circuitsAgences.slice(f * 4, f * 4 + 4) }; },
    circuitsAgences() { return this.devant([...this.publications.filter((c) => c.rubrique === 'circuits' && c.statut === 'publiee' && !c.cible).map((c) => ({ ...c.valeurs, id: c.id, pays: [c.pays], profil: c.profil, verifie: c.verifie, etapes: (c.valeurs.etapes || '').split('\n').filter(Boolean) })), ...(this.mode === 'demo' ? CIRCUITS_EXEMPLES : [])]); },
    cleElement() { return this.element ? `${this.code}/${this.element.rubrique}/${this.element.id}` : ''; },
    seNote() { return ['adresses', 'plats', 'sites', 'fetes'].includes(this.element?.rubrique); }, // une personne ou un lieu de mémoire se commente, sans étoiles
    retours() { return this.appreciations.filter((c) => c.cle === this.cleElement); },

    // --- Racines ---
    etapes() { return LIEUX_MEMOIRE.filter((m) => !this.routeVue || m.route === this.routeVue); },
    etape() { return this.etapes[Math.min(this.arret, this.etapes.length - 1)]; },
    pointsMemoire() { return this.etapes.map((m) => ({ id: m.id, x: m.x, y: m.y, nom: m.nom, couleur: { atlantique: '#FFC24B', indien: '#FF8746', liberte: '#7FD07F' }[m.route], actif: m === this.etape })); },

    // --- Agenda ---
    // Les fêtes proposées par les visiteurs et relues, puis celles de l'équipe
    agenda() { return [...this.publications.filter((c) => c.rubrique === 'fetes' && c.statut === 'publiee' && !c.cible).map((c) => ({ ...c.valeurs, id: c.id, pays: c.pays, mois: Math.max(0, MOIS.indexOf(c.valeurs.mois)), quand: c.valeurs.quand || c.valeurs.mois, genre: 'festival' })), ...AGENDA]; },
    fetesMois() { return this.devant(this.agenda.filter((a) => a.mois === this.moisVu)); },
    beauxPays() { return CODES.filter((c) => meteoDe(c, this.moisVu).id === 'beau').map((c) => ({ c, regime: this.regimes[c], t: PAYS[c].climat[this.moisVu][0], s: (this.regimes[c]?.facile ? 2 : 0) + hasard(c + this.moisVu) })).sort((a, b) => b.s - a.s).slice(0, 6); },

    // --- Composer : un circuit tiré des vraies fiches ---
    circuit() { return this.composer(this.projet, this.mois); },
    circuitGarde() { return this.memoire.voyages.some((v) => v.id === this.circuit.id); },
    couleursCircuit() { const l = this.circuit.etapes.map((e) => e.c); return Object.fromEntries(CODES.map((c) => [c, l.includes(c) ? '#FF8746' : c === this.depart ? '#4A4238' : '#EADFCB'])); },

    // --- Jeu et passeport ---
    question() { return this.jeu.questions[this.jeu.rang]; },
    tampons() { return Object.fromEntries(CODES.map((c) => [c, { visite: this.memoire.visites.includes(c), obtenu: this.memoire.visites.includes(c) || this.memoire.tampons.includes(c) }])); },
    nbTampons() { return CODES.filter((c) => this.tampons[c].obtenu).length; },
    points() { return this.memoire.tampons.length * POINTS.devine + this.memoire.visites.length * POINTS.visite + this.memoire.contributions.filter((c) => c.statut === 'publiee' && !this.profilDe(c.profil).verifiable).reduce((s, c) => s + c.points, 0); },
    grade() { return [...GRADES].reverse().find((g) => this.points >= g.seuil); },
    gradeSuivant() { return GRADES.find((g) => g.seuil > this.points); },
    avancee() { const s = this.gradeSuivant; return s ? Math.round(((this.points - this.grade.seuil) / (s.seuil - this.grade.seuil)) * 100) : 100; },

    // --- Contribuer ---
    rubrique() { return RUBRIQUES.find((r) => r.id === this.envoi.rubrique); },
    champs() { return this.envoi.cible ? [{ id: 'nom', nom: 'Ce qu’il faut changer', type: 'texte', requis: true, aide: 'Une date, un nom, une position…' }, { id: 'source', nom: 'Votre source', type: 'texte', aide: 'https://…' }, { id: 'texte', nom: 'La bonne information', type: 'long', requis: true }, { id: 'photo', nom: 'Une meilleure photo', type: 'photo' }] : this.rubrique?.champs || []; },
    // Un hôte, un office ou une agence ne gagne pas de points : il peut acheter une mise en avant d'une semaine.
    pro() { return !!this.profilDe(this.memoire.profil).verifiable; },
    enAvant() { return Object.fromEntries(this.promotions.filter((p) => p.statut === 'active' && p.fin > this.heure).map((p) => [p.publication, p])); },
    demandes() { const rang = (p) => (p.statut === 'attente' ? 0 : p.fin > this.heure ? 1 : 2); return this.promotions.filter((p) => p.statut !== 'refusee').sort((a, b) => rang(a) - rang(b)); },
    aPayer() { return this.promotions.filter((p) => p.statut === 'attente').length; },
    pointsEnvoi() { if (this.pro) return 0; const plus = this.champs.filter((c) => !c.requis && this.envoi.valeurs[c.id]).length * 2; return (this.envoi.cible ? 5 : this.rubrique?.points || 0) + plus; },
    envoiPret() { return this.envoi.pays && this.champs.filter((c) => c.requis).every((c) => (this.envoi.valeurs[c.id] || '').trim()); },
    aRelire() { return [...this.publications, ...this.tousAvis.map((a) => ({ ...a, avis: true, rubrique: 'avis', valeurs: { nom: `Accueil : ${a.note.toLocaleString('fr-FR', { maximumFractionDigits: 1 })} sur 5`, texte: a.texte } }))].filter((c) => c.statut === 'attente'); },
  },

  watch: {
    memoire: { deep: true, handler(m) { if (this.pret && !this.services.garder(m)) this.dire('La mémoire du navigateur est pleine : retirez une photo.'); } },
    adresse: 'arriver',
    titrePage: { immediate: true, handler(t) { if (typeof document !== 'undefined') document.title = t; } },
    resultats() { this.feuille = 0; },
    routeVue() { this.arret = 0; },
    jeton: 'charger', // connexion faite ou fermée : on relit ce qui est à la personne
  },

  async mounted() {
    if (!this.base) { this.lireAdresse(); addEventListener('hashchange', this.lireAdresse); }
    this.horloge = setInterval(() => { this.heure = Date.now(); }, 20000);
    this.minuteur = setInterval(() => { if (this.page === 'accueil' && !this.survolAccueil && !this.tirage && !document.hidden) this.tour += 1; }, 4200);
    await this.charger();
    this.arriver();
  },
  beforeUnmount() { removeEventListener('hashchange', this.lireAdresse); clearInterval(this.horloge); clearInterval(this.minuteur); },

  methods: {
    accorder, nomPays, auPays, duPays, lePays, beauxMois, adressePhoto, ecrireDuree,
    async charger() {
      this.panne = '';
      try {
        const { communs, memoire } = await this.services.charger();
        Object.assign(this, { communs, memoire });
        this.vit = memoire.depart ? (PAYS[memoire.depart] ? 'afrique' : 'monde') : '';
        this.$nextTick(() => { this.pret = true; this.montrerChoisi(); });
      } catch (e) { this.panne = e.message; }
    },

    // --- Navigation ---
    lien(chemin) { return this.base ? this.base + (chemin && '/' + chemin.split('/').map(encodeURIComponent).join('/')) : '#/' + chemin; },
    lireAdresse() { this.cheminLocal = decodeURIComponent(location.hash.replace(/^#\/?/, '')); },
    aller(chemin) {
      this.fenetre = '';
      this.defilements[this.adresse] = scrollY;
      this.defilements[chemin] = 0;
      if (chemin === this.adresse) { scrollTo(0, 0); return; }
      this.pas += 1;
      if (this.base) this.$emit('naviguer', this.lien(chemin)); else location.hash = '#/' + chemin;
    },
    retour() { if (this.pas > 0) { this.pas -= 1; history.back(); } else if (this.page !== 'accueil') this.aller(this.element ? `pays/${this.code}/${this.onglet}` : this.page === 'pays' ? 'partir' : ''); else location.href = this.base ? '/' : '#/'; },
    arriver() {
      if (this.page === 'jeu' && !this.jeu.questions.length) this.jouer(this.jeu.mode);
      if (this.page === 'contribuer') this.ouvrirEnvoi(this.morceaux[1] || '', this.morceaux[2] || '');
      if (this.page === 'racines' && this.morceaux[1]) { const i = LIEUX_MEMOIRE.findIndex((m) => m.pays === this.morceaux[1]); if (i >= 0) { this.routeVue = ''; this.$nextTick(() => { this.arret = i; }); } }
      Object.assign(this, { retour5: 0, motRetour: '', secteurVu: null, panier: [], pasCuisine: 0, feuilleListe: 0 });
      if (this.page === 'moderation') { this.vueModeration = this.morceaux[1] === 'pub' ? 'pub' : 'relire'; this.prix = { ...this.memoire.tarifs }; }
      if (this.page === 'composer' && this.morceaux[1] === 'agences') this.vueCircuits = 'agences';
      this.$nextTick(() => { scrollTo(0, this.defilements[this.adresse] || 0); document.querySelector('.afripulse main h1')?.focus({ preventScroll: true }); this.montrerChoisi(); });
    },
    ouvrirModule(m) { if (m.adresse && this.mode === 'demo') window.open(m.adresse, '_blank', 'noopener'); else if (m.adresse) location.href = m.adresse; else this.dire(`${m.nom} s’ouvrira sur la plateforme.`); },
    dire(t) { this.message = t; clearTimeout(this.oubli); this.oubli = setTimeout(() => { this.message = ''; }, 3600); },
    ouvrir(f) { this.fenetre = f; this.erreur = ''; },
    siConnecte(action) { if (this.connecte) action(); else if (this.mode === 'demo') this.ouvrir('connexion'); else this.$emit('connexion'); },
    // L'envoi au serveur, puis la mise à jour de la page. En démonstration, la réponse est immédiate.
    async soumettre(methode, chemin, corps, suite) {
      this.occupe = true; this.erreur = '';
      try { suite(await this.services.envoyer(methode, chemin, corps)); } catch (e) { this.erreur = e.message; this.dire(e.message); } finally { this.occupe = false; }
    },
    basculer(liste, valeur) { const i = liste.indexOf(valeur); if (i < 0) liste.push(valeur); else liste.splice(i, 1); },
    // J'aime, visité, j'en rêve : un clic ajoute, un autre retire.
    marquer(nom, c, texte) { const l = this.memoire[nom], mis = l.includes(c); this.siConnecte(() => this.soumettre(mis ? 'DELETE' : 'PUT', `/moi/${nom}/${c}`, null, () => { this.basculer(l, c); if (!mis) this.dire(texte); })); },

    // --- Le voyageur ---
    choisirVie(v) { this.vit = v; const bon = v === 'afrique' ? PAYS[this.depart] : MONDE[this.depart]; if (!bon) Object.assign(this.memoire, { depart: '', passeport: '' }); },
    choisirDepart(c) { Object.assign(this.memoire, { depart: c, passeport: '' }); this.vit = PAYS[c] ? 'afrique' : 'monde'; this.autrePasseport = false; },
    volVers(c) {
      if (!this.lieuDepart || c === this.depart) return null;
      const km = distance(this.lieuDepart, PAYS[c]);
      return { km: Math.round(km / 10) * 10, heures: km / 780 + .6, duree: ecrireDuree(km / 780 + .6), voisin: !!PAYS[this.depart]?.voisins.includes(c) };
    },
    heureDe(fuseau) { return new Intl.DateTimeFormat('fr-FR', { timeZone: fuseau, hour: '2-digit', minute: '2-digit' }).format(this.heure); },
    meteo(c, m = this.mois) { return meteoDe(c, m); },
    degres(c, m = this.mois) { return PAYS[c].climat[m][0]; },
    enviesDe(c) { return [...new Set([...PAYS[c].sites.flatMap((s) => s.envies), ...(LIEUX_MEMOIRE.some((m) => m.pays === c) ? ['memoire'] : [])])]; },
    bulle(c) {
      const l = [];
      if (c === this.depart) l.push('Chez vous');
      else if (this.regimes[c]) { const v = this.volVers(c); l.push(this.regimes[c].nom, `${v.km.toLocaleString('fr-FR')} km, environ ${v.duree} de vol`); }
      l.push(`${MOIS[this.mois]} : ${meteoDe(c, this.mois).nom.toLowerCase()}, ${this.degres(c)} °C`);
      return { titre: PAYS[c].nom, lignes: l };
    },
    cocher(i) { this.panier = this.panier.includes(i) ? this.panier.filter((x) => x !== i) : [...this.panier, i]; },
    autrePlat() { const l = CODES.filter((c) => c !== this.code && PAYS[c].plats[0]), c = l[Math.floor(Math.random() * l.length)]; this.aller(`pays/${c}/plats/${PAYS[c].plats[0].id}`); },
    surprendre() { const l = CODES.filter((c) => c !== this.depart); let n = 0; const tour = () => { this.tirage = l[Math.floor(Math.random() * l.length)]; n += 1; if (n < 14) setTimeout(tour, 60 + n * 14); else setTimeout(() => { const c = this.tirage; this.tirage = ''; this.aller('pays/' + c); }, 900); }; tour(); },

    // --- Les fiches : le contenu du site, plus les contributions relues ---
    ficheDe(c) {
      const ajouts = this.publications.filter((x) => x.pays === c && x.statut === 'publiee' && !x.cible), p = PAYS[c];
      const avec = (r, base = []) => [...base, ...ajouts.filter((x) => x.rubrique === r).map((x) => ({ ...x.valeurs, id: x.id, ingredients: x.valeurs.ingredients?.split('\n').filter(Boolean), etapes: x.valeurs.etapes?.split('\n').filter(Boolean), envies: [], auteur: x.auteur, profil: x.profil, verifie: x.verifie, ...this.lirePosition(x.valeurs.position), lien: x.valeurs.lien || x.valeurs.site }))];
      const lieux = LIEUX_MEMOIRE.filter((m) => m.pays === c && !m.site).map((m) => ({ ...m, id: m.court }));
      return { ...p, sites: avec('sites', p.sites), plats: avec('plats', p.plats), gens: avec('gens', [...p.gens, ...(FIGURES[c] || [])]), adresses: [...avec('adresses'), ...ANNONCES_EXEMPLES.filter((a) => this.mode === 'demo' && (a.genre !== 'Plages privées' || !SANS_MER.includes(c))).map((a) => ({ ...a, ville: p.capitale }))], savoirs: avec('savoirs', [...(SAVOIRS[c] || []), ...(SAVOIRS_UNESCO[c] || [])]), circuits: avec('circuits'), fetes: avec('fetes', AGENDA.filter((a) => a.pays === c).map((a) => ({ ...a, genre: GENRES_AGENDA[a.genre] }))), memoires: avec('memoires', lieux), infos: avec('infos'), secteurs: avec('secteurs') };
    },
    avancement(c) { const f = this.ficheDe(c), but = { sites: 3, plats: 2, gens: 3, adresses: 1, fetes: 1, memoires: 1, savoirs: 1, infos: 1, secteurs: 1 }; const l = Object.entries(but).map(([r, n]) => Math.min(1, f[r].filter((x) => !x.exemple).length / n)); return Math.round((l.reduce((s, v) => s + v, 0) / l.length) * 100); },
    // Une fenêtre de partage qui marche partout. En démonstration, le lien mène à la vraie fiche du site.
    partager(titre) {
      const url = this.mode === 'demo' ? 'https://www.africans-world.org/opportunite-afrique' + (this.code ? '/' + PAYS[this.code].id : '') : location.href;
      const texte = `${titre} sur Afripulse : `, u = encodeURIComponent(url), t = encodeURIComponent(texte);
      this.partage = { titre, url, copie: false, vers: [
        { nom: 'WhatsApp', couleur: '#1FA855', adresse: `https://wa.me/?text=${t}${u}` },
        { nom: 'Facebook', couleur: '#1877F2', adresse: `https://www.facebook.com/sharer/sharer.php?u=${u}` },
        { nom: 'LinkedIn', couleur: '#0A66C2', adresse: `https://www.linkedin.com/sharing/share-offsite/?url=${u}` },
        { nom: 'X', couleur: '#111111', adresse: `https://twitter.com/intent/tweet?text=${t}&url=${u}` },
        { nom: 'Telegram', couleur: '#229ED9', adresse: `https://t.me/share/url?url=${u}&text=${t}` },
        { nom: 'Courriel', couleur: '#A74916', adresse: `mailto:?subject=${t}&body=${t}${u}` },
      ] };
      this.ouvrir('partage');
    },
    async copierLien() {
      try { await navigator.clipboard.writeText(this.partage.url); } catch { this.$refs.lienPartage.select(); document.execCommand('copy'); }
      this.partage.copie = true;
    },
    // --- Réactions : j'aime, je n'aime pas, retours notés sur 5 ---
    reagir(cle, avis) { const mis = this.memoire.reactions[cle] === avis; this.siConnecte(() => this.soumettre('PUT', '/reactions/' + cle, { avis: mis ? null : avis }, () => { if (mis) delete this.memoire.reactions[cle]; else this.memoire.reactions[cle] = avis; })); },
    laisserRetour() {
      if (!this.motRetour.trim() && !this.retour5) { this.dire(this.seNote ? 'Choisissez des étoiles ou écrivez un mot.' : 'Écrivez un mot.'); return; }
      this.siConnecte(() => { const c = { id: 'r' + Date.now(), cle: this.cleElement, note: this.retour5, texte: this.motRetour.trim(), auteur: this.compte.prenom, date: Date.now() }; this.soumettre('POST', '/retours', c, (recu) => { this.memoire.commentaires.unshift({ ...c, ...recu }); this.retour5 = 0; this.motRetour = ''; this.dire('Merci pour votre appréciation !'); }); });
    },
    noteDe(a) { const l = this.appreciations.filter((c) => c.note && c.cle === `${this.code}/${a.rubrique || 'adresses'}/${a.id}`), n = (a.retours || 0) + l.length; return { n, note: n ? ((a.note || 0) * (a.retours || 0) + l.reduce((s, c) => s + c.note, 0)) / n : 0 }; },
    genreDe(nom) { return GENRES_ADRESSE.find((g) => g.nom === nom) || GENRES_ADRESSE[0]; },
    profilDe(id) { return PROFILS.find((p) => p.id === id) || PROFILS[0]; },
    tirerAdresse() { const l = this.adressesVues; let n = 0; const tour = () => { this.hasard = l[Math.floor(Math.random() * l.length)].id; this.feuilleAdresses = Math.floor(l.findIndex((a) => a.id === this.hasard) / 3); n += 1; if (n < 9) setTimeout(tour, 90 + n * 20); }; if (l.length) tour(); },
    lirePosition(t) { const m = (t || '').match(/(-?\d+(?:\.\d+)?)\s*[,;]\s*(-?\d+(?:\.\d+)?)/); return m ? { lat: +m[1], lon: +m[2] } : {}; },
    meLocaliser(id) {
      if (!navigator.geolocation) { this.dire('Votre navigateur ne donne pas la position.'); return; }
      this.dire('Recherche de votre position…');
      navigator.geolocation.getCurrentPosition((p) => { this.envoi.valeurs[id] = `${p.coords.latitude.toFixed(5)}, ${p.coords.longitude.toFixed(5)}`; this.dire('Position ajoutée.'); }, () => this.dire('Position refusée. Vous pouvez l’écrire : latitude, longitude.'), { timeout: 10000 });
    },
    // Sur téléphone, l’onglet ou le mois choisi reste visible
    montrerChoisi() { document.querySelectorAll('.portails, .mois.grand').forEach((e) => { const s = e.querySelector('[aria-selected=true], [aria-pressed=true]'); if (s) e.scrollLeft += s.getBoundingClientRect().left - e.getBoundingClientRect().left - 16; }); },
    moisSuivant(n) { this.moisVu = (this.moisVu + n + 12) % 12; },
    fetesDe(m) { return this.agenda.filter((a) => a.mois === m).length; },
    choisirPorte(p) { this.porte = p; Object.assign(this.envoi, { rubrique: '', valeurs: {}, cible: null }); if (p === 'activite' && !this.profilDe(this.memoire.profil).verifiable) this.memoire.profil = 'hote'; },

    // --- Mises en avant : une semaine, payée par un hôte, un office ou une agence ---
    devant(l) { return Object.keys(this.enAvant).length ? [...l].sort((a, b) => !!this.enAvant[b.id] - !!this.enAvant[a.id]) : l; },
    choisirProfil(id) { this.memoire.profil = id; if (!this.rubrique) this.porte = this.pro ? 'activite' : 'pays'; },
    prixDe(f) { const t = this.memoire.tarifs; return t[f] === '' ? '' : this.ecrirePrix({ prix: t[f], devise: t.devise }); },
    ecrirePrix(p) { return p.prix ? `${p.prix.toLocaleString('fr-FR')} ${p.devise}` : 'Offert'; },
    promoDe(id) { return this.enAvant[id] || this.promotions.find((p) => p.publication === id && p.statut === 'attente'); },
    jourDe(t) { return new Date(t).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' }); },
    proposerPromo(c) { this.promo = c; this.formule = this.prixDe('avant') || !this.prixDe('pub') ? 'avant' : 'pub'; this.ouvrir('promo'); },
    demanderPromo() {
      const t = this.memoire.tarifs, c = this.promo;
      if (!this.prixDe(this.formule) || this.promoDe(c.id)) return;
      this.siConnecte(() => {
        const p = { id: 'p' + Date.now(), publication: c.id, nom: c.valeurs.nom, pays: c.pays, profil: c.profil, auteur: c.auteur, formule: this.formule, prix: t[this.formule], devise: t.devise, statut: 'attente', date: Date.now() };
        this.soumettre('POST', '/promotions', p, (recu) => { this.memoire.promotions.unshift({ ...p, ...recu }); });
      });
    },
    garderPrix() {
      const lire = (v) => { const s = String(v ?? '').replace(/[\s\u202f]/g, '').replace(',', '.'); return s === '' ? '' : Number(s); };
      const t = { avant: lire(this.prix.avant), pub: lire(this.prix.pub), devise: this.prix.devise, payer: this.prix.payer.trim() };
      if ([t.avant, t.pub].some((v) => v !== '' && !(v >= 0))) { this.dire('Écrivez un nombre, par exemple 5000.'); return; }
      this.soumettre('PUT', '/tarifs', t, () => { this.memoire.tarifs = t; this.prix = { ...t }; this.dire('Vos prix sont enregistrés.'); });
    },
    publiee(id) { return this.publications.some((c) => c.id === id && c.statut === 'publiee'); },
    reglerPromo(p, statut) {
      const debut = Date.now(), plus = statut === 'active' ? { statut, debut, fin: debut + SEMAINE } : { statut };
      this.soumettre('PUT', `/promotions/${p.id}/statut`, { statut }, (recu) => {
        Object.assign(this.promotions.find((x) => x.id === p.id), plus, recu); this.heure = Date.now();
        this.dire(statut === 'active' ? `« ${p.nom} » est en avant jusqu’au ${this.jourDe(plus.fin)}.` : 'C’est arrêté.');
      });
    },
    voirTous(titre, liste) { this.tousVus = { titre, liste }; this.ouvrir('tous'); },

    // --- Racines ---
    avancer(n) { const l = this.etapes.length; this.arret = (this.arret + n + l) % l; },
    allerEtape(id) { this.arret = this.etapes.findIndex((m) => m.id === id); },
    lienEtape(m) { return `pays/${m.pays}/${m.site ? 'sites' : 'memoires'}/${m.court}`; },

    // --- Comparer ---
    remplacer(i, c) { const j = this.compares.indexOf(c); if (j >= 0) this.compares[j] = this.compares[i]; this.compares[i] = c; },
    comparerAvec(c) { if (!this.compares.includes(c)) this.compares = [c, ...this.compares].slice(0, 3); this.aller('comparer'); },

    // --- Composer ---
    composer({ jours, etendue, envies, graine }, mois) {
      const nb = etendue === 'un' ? 1 : jours < 7 ? 2 : jours < 13 ? 3 : 4, pris = [];
      const note = (c, k) => (meteoDe(c, mois).id === 'beau' ? 3 : meteoDe(c, mois).id === 'averses' ? 1.5 : 0) + envies.filter((e) => this.enviesDe(c).includes(e)).length * 2.2 + (this.regimes[c]?.facile ? 2 : 0) - (this.volVers(c)?.heures || 0) * .12 + hasard(c + graine + k) * 4;
      const choisir = (l, k) => [...l].sort((a, b) => note(b, k) - note(a, k))[0];
      const libres = CODES.filter((c) => c !== this.depart && (etendue === 'un' || PAYS[c].voisins.filter((v) => v !== this.depart).length));
      pris.push(choisir(libres, 0));
      while (pris.length < nb) {
        const suite = choisir(PAYS[pris[pris.length - 1]].voisins.filter((v) => !pris.includes(v) && v !== this.depart), pris.length);
        if (!suite) break;
        pris.push(suite);
      }
      const part = Math.floor(jours / pris.length), reste = jours - part * pris.length;
      let jour = 1;
      const etapes = pris.map((c, i) => {
        const j = part + (i < reste ? 1 : 0), debut = jour, f = this.ficheDe(c); jour += j;
        const lieux = [...f.sites.map((s) => ({ ...s, r: 'sites' })), ...f.memoires.map((s) => ({ ...s, r: 'memoires' }))].slice(0, j < 3 ? 1 : j < 6 ? 2 : 3);
        return { c, jours: j, debut, fin: jour - 1, lieux, plat: f.plats[0], x: PAYS[c].cx, y: PAYS[c].cy, n: i + 1, saut: i ? Math.round(distance(PAYS[pris[i - 1]], PAYS[c]) / 10) * 10 : 0 };
      });
      return { id: `${jours}-${mois}-${pris.join('-')}`, jours, mois, etapes };
    },
    garderCircuit() { const { id, jours, mois, etapes } = this.circuit; this.siConnecte(() => { const v = { id, jours, mois, pays: etapes.map((e) => e.c) }; this.soumettre('POST', '/moi/voyages', v, () => { this.memoire.voyages.unshift(v); this.dire('Voyage gardé dans votre passeport.'); }); }); },
    oublierVoyage(v) { this.soumettre('DELETE', '/moi/voyages/' + v.id, null, () => { this.memoire.voyages = this.memoire.voyages.filter((x) => x.id !== v.id); }); },
    imprimer() { print(); },

    // --- Le jeu ---
    jouer(mode) {
      const cartes = {
        lieux: CODES.flatMap((c) => PAYS[c].sites.filter((s) => s.photo).map((s) => ({ c, ...s, r: 'sites' }))),
        plats: CODES.flatMap((c) => PAYS[c].plats.filter((s) => s.photo).map((s) => ({ c, ...s, r: 'plats' }))),
        visages: CODES.flatMap((c) => PAYS[c].gens.filter((s) => s.photo).map((s) => ({ c, ...s, r: 'gens' }))),
        formes: CODES.filter((c) => !ILES.includes(c)).map((c) => ({ c, nom: PAYS[c].nom, texte: `Capitale : ${PAYS[c].capitale}. ${PAYS[c].population}.` })),
      }[mode];
      const vus = [];
      for (const x of melanger(cartes)) if (vus.length < 8 && !vus.some((v) => v.c === x.c)) vus.push(x);
      this.jeu = { mode, rang: 0, reponse: '', justes: 0, questions: vus.map((x) => {
        const proches = melanger(CODES.filter((c) => c !== x.c && PAYS[c].region === PAYS[x.c].region)).slice(0, 2);
        const loin = melanger(CODES.filter((c) => c !== x.c && !proches.includes(c))).slice(0, 3 - proches.length);
        return { ...x, choix: melanger([x.c, ...proches, ...loin]) };
      }) };
    },
    repondre(c) {
      if (this.jeu.reponse) return;
      this.jeu.reponse = c;
      if (c !== this.question.c) return;
      this.jeu.justes += 1;
      if (this.connecte && !this.memoire.tampons.includes(c)) this.soumettre('PUT', '/moi/tampons/' + c, null, () => { this.memoire.tampons.push(c); });
    },
    suivante() { this.jeu.rang += 1; this.jeu.reponse = ''; },

    // --- Contribuer ---
    ouvrirEnvoi(pays, rubrique) {
      const [genre, id] = this.morceaux.slice(3), fiche = PAYS[pays] && this.ficheDe(pays);
      const cible = genre === 'corriger' && id ? fiche?.[rubrique]?.find((x) => x.id === id) : null;
      this.envoi = { pays: PAYS[pays] ? pays : PAYS[this.depart] ? this.depart : this.memoire.origine, rubrique: RUBRIQUES.some((r) => r.id === rubrique) ? rubrique : '', valeurs: genre === 'type' && id ? { [rubrique === 'infos' ? 'nom' : 'genre']: id } : {}, cible: cible ? { id, nom: cible.nom } : null, fini: null };
      this.memoire.invite = true;
      this.porte = ['adresses', 'circuits'].includes(this.envoi.rubrique) || pays === 'activite' || (this.pro && !this.envoi.rubrique) ? 'activite' : 'pays';
    },
    async lirePhoto(e, id) {
      const f = e.target.files[0];
      if (!f) return;
      try {
        const im = await createImageBitmap(f), k = Math.min(1, 900 / Math.max(im.width, im.height)), c = document.createElement('canvas');
        c.width = im.width * k; c.height = im.height * k; c.getContext('2d').drawImage(im, 0, 0, c.width, c.height);
        this.envoi.valeurs[id] = c.toDataURL('image/webp', .7);
      } catch { this.dire('Cette image ne s’ouvre pas. Choisissez un JPG ou un PNG.'); }
    },
    envoyer() {
      this.siConnecte(() => {
        const c = { id: 'c' + Date.now(), pays: this.envoi.pays, rubrique: this.envoi.rubrique, cible: this.envoi.cible, valeurs: { ...this.envoi.valeurs }, points: this.pointsEnvoi, statut: 'attente', date: Date.now(), auteur: this.compte.prenom, profil: this.memoire.profil };
        this.soumettre('POST', '/contributions', c, (recu) => { Object.assign(c, recu); this.memoire.contributions.unshift(c); this.envoi.fini = c; });
      });
    },
    donnerAvis() {
      const notes = Object.values(this.note.criteres);
      if (!notes.length) { this.dire('Notez au moins un point.'); return; }
      this.siConnecte(() => {
        const propositions = Object.fromEntries(Object.entries(this.note.propositions).filter(([, v]) => v.trim()));
        const a = { id: 'a' + Date.now(), pays: this.code, auteur: this.compte.prenom, vit: nomPays(this.depart), note: notes.reduce((s, n) => s + n, 0) / notes.length, criteres: { ...this.note.criteres }, propositions, texte: Object.values(propositions).join(' '), statut: 'attente', date: Date.now() };
        this.soumettre('POST', '/avis', a, (recu) => { this.memoire.avis.unshift({ ...a, ...recu }); this.note = { criteres: {}, propositions: {}, ouvert: 'arrivee' }; this.fenetre = ''; this.dire('Merci ! Vos idées partent en relecture.'); });
      });
    },
    decider(c, statut, verifie = false) {
      this.soumettre('PUT', `/${c.avis ? 'avis' : 'contributions'}/${c.id}/statut`, { statut, verifie }, () => {
        Object.assign((c.avis ? this.tousAvis : this.publications).find((x) => x.id === c.id), { statut, verifie });
        this.dire(statut === 'publiee' ? (c.avis || !c.points ? 'C’est publié.' : `Publié : ${c.points} points pour ${c.auteur}.`) : 'Refusé.');
      });
    },
    nomRubrique(id) { return RUBRIQUES.find((r) => r.id === id)?.nom || 'Un avis'; },
    recommencer() { this.pret = false; this.services.effacer(); location.hash = '#/'; location.reload(); },
  },
};
</script>

<style src="./style.css"></style>
