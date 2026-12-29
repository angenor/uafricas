<template>
  <!-- Une carte du fil composé par le serveur : `genre` dit quel composant la
       monte. Les cartes des modules sont reprises telles quelles. -->
  <div class="flex flex-col gap-2">
    <FilRaisonCarte v-if="carte.raison" :raison="carte.raison" />

    <!-- Publication libre d'un membre (étape 3). -->
    <FilCartePublicationLibre v-if="carte.genre === 'publication'" :p="d" @retiree="emit('retiree', carte.cle)" @message="emit('message', $event)" />
    <PublicationsCarteDecouvrir v-else-if="carte.genre === 'decouvrir'" :contenu="d" />
    <PartenairesCartePublicite v-else-if="carte.genre === 'partenaire'" :publicite="d" />
    <FilCarteApplication v-else-if="carte.genre === 'application' && carte.application" :application="carte.application" />
    <FilCarteBienvenue v-else-if="carte.genre === 'bienvenue'" />
    <FilCarteQuestion v-else-if="carte.genre === 'question'" :q="d" @ecrire="emit('ecrire', $event)" />

    <!-- Cartes de jeu (feature 016) ; l'ancre sert au retour de connexion. -->
    <div v-else-if="carte.genre === 'jeu'" :id="`carte-jeu-${d.id}`">
      <FilCarteJeuPartie v-if="d.type === 'partie'" :carte="d" />
      <JeuFilCarteBatailleFil v-else-if="d.type === 'bataille'" :carte="d" />
      <JeuFilCarteVraiOuFakeFil v-else-if="d.type === 'vrai_ou_fake'" :carte="d" />
      <JeuFilCarteMatchTournoiFil v-else-if="d.type === 'match_tournoi'" :carte="d" />
      <JeuFilCarteJouteFil v-else-if="d.type === 'joute'" :carte="d" />
      <JeuFilCarteDirectFil v-else-if="d.type === 'direct'" :carte="d" />
      <JeuFilCarteGrandQuizFil v-else-if="d.type === 'grand_quiz'" :carte="d" />
      <JeuFilCarteJourneeFil v-else-if="d.type === 'journee_pays'" :carte="d" />
      <JeuFilCarteFresqueFil v-else-if="d.type === 'fresque'" :carte="d" />
      <JeuFilCarteResultatJeuFil v-else :carte="d" />
    </div>

    <CodiMoiCartePost
      v-else-if="carte.genre === 'codimoi'"
      :post="d"
      @jaime="emit('codimoi', 'like', d)"
      @jaime-pas="emit('codimoi', 'dislike', d)"
      @commenter="emit('codimoi', 'ouvrir', d)"
      @partager="emit('codimoi', 'partager', d)"
    />
    <PublicationsCarteDirect v-else-if="carte.genre === 'afrolang_direct'" :salle="d" />
    <PublicationsCarteContribution v-else-if="carte.genre === 'gouvernance'" :contribution="d" />
    <RetrouveAmisCarteAvisFil v-else-if="carte.genre === 'avis_recherche'" :avis="d" dans-le-fil @partager="emit('avis', d)" />
    <MarcheCarteAnnonceFil v-else-if="carte.genre === 'annonce'" :annonce="d" @partager="emit('copier', `/marche-africain/${d.id}`)" />
    <SabbatiqueCarteProgrammeFil v-else-if="carte.genre === 'sabbatique'" :programme="d" @partager="emit('copier', `/afrodiapertise/besoin/${d.id}`)" />
    <ExpertsCarteExpertFil v-else-if="carte.genre === 'expert'" :expert="d" @partager="emit('copier', `/profil/${d.id}`)" />
    <FilCarteEvenement v-else-if="carte.genre === 'evenement'" :evenement="d" />
    <FilCarteMot v-else-if="carte.genre === 'mot'" :mot="d" />

    <!-- Les six sources de partage : une seule et même carte. -->
    <PublicationsCartePartage v-else-if="partage" v-bind="partage" />
  </div>
</template>

<script setup lang="ts">
import { formaterDuree } from '~/mocks/vidafrica'
import type { CarteFil } from '~/composables/useFil'
import { CLE_REACTIONS_FIL, RESUME_VIDE } from '~/utils/reactionsFil'
import { CLE_TETE_FIL, type TeteFil, type SorteFil } from '~/utils/teteFil'

const props = defineProps<{ carte: CarteFil }>()
const emit = defineEmits<{
  codimoi: [action: 'like' | 'dislike' | 'ouvrir' | 'partager', post: any]
  avis: [avis: any]
  copier: [chemin: string]
  retiree: [cle: string]
  message: [texte: string]
  /** Ouvrir la fenêtre de publication avec ce texte (« Donner un mot »). */
  ecrire: [texte: string]
}>()

const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const config = useRuntimeConfig()
const apiBase = config.public.apiBaseUrl as string

const d = computed(() => props.carte.donnee)

// Les douze animaux (étape 2) : chaque carte qui montre un contenu donne à
// ses réactions la cible et le résumé, que la carte du module affiche par
// `FilReactionsCarte`. Hors du fil, rien n'est fourni et les cartes des
// modules gardent leurs gestes d'origine.
if (props.carte.cible) {
  const resume = ref(props.carte.reactions ?? RESUME_VIDE)
  watch(() => props.carte.reactions, (r) => { if (r) resume.value = r })
  provide(CLE_REACTIONS_FIL, { cible: props.carte.cible, sobre: props.carte.sobre ?? null, resume })
}

// La tête de la carte, à la manière de la maquette : ce que c'est et d'où
// cela vient. Les cartes qui ont déjà la leur (mot, événement…) l'ignorent.
const SORTE_CODIMOI: Record<string, SorteFil> = { proverbe_adage: 'proverbe', citation: 'citation', ressource_historique: 'document', bonne_pratique: 'pratique', souvenir: 'souvenir' }
const SORTE_CONTRIBUTION: Record<string, [SorteFil, string]> = { factcheck: ['verite', 'Afrofactcheck'], ideaforces: ['idee', 'IdeaForces'], goodhabits: ['pratique', 'Goodways'] }
const SORTE_ELEMENT: Record<string, SorteFil> = { recette_culinaire: 'plat', site_touristique: 'lieu', personnalite_connue: 'personnalite', secteur_developpement: 'opportunite' }
provide(CLE_TETE_FIL, computed<TeteFil | null>(() => {
  const x = d.value
  switch (props.carte.genre) {
    case 'publication': return { sorte: 'message' }
    case 'codimoi': return { sorte: SORTE_CODIMOI[x?.type] ?? 'message', application: 'Codimoi' }
    case 'gouvernance': {
      const [sorte, application] = SORTE_CONTRIBUTION[x?.type] ?? ['idee', undefined]
      return { sorte, application }
    }
    case 'avis_recherche': return { sorte: 'avis', application: 'Africonnect' }
    case 'annonce': return { sorte: 'annonce', application: 'AfroZmarket' }
    case 'sabbatique': return { sorte: 'sejour', application: 'Sabbafrica' }
    case 'expert': return { sorte: 'expert', application: 'Diapertise' }
    case 'afrolang_direct': return { sorte: 'salle', application: 'AfroLang', etat: 'direct' }
    case 'territoire_partage': return { sorte: 'pays', application: 'Afripulse', relaye: true }
    case 'element_partage': return { sorte: SORTE_ELEMENT[x?.element?.type_objet] ?? 'lieu', application: 'Afripulse', relaye: true }
    case 'profil_partage': return { sorte: 'profil', relaye: true }
    case 'contribution_partage': {
      const [sorte, application] = SORTE_CONTRIBUTION[x?.contribution?.type_contribution] ?? ['idee', undefined]
      return { sorte, application, relaye: true }
    }
    case 'video_partage': return { sorte: 'video', application: 'Vidafrica', relaye: true }
    case 'media_partage': return { sorte: /radio/.test(x?.media?.type_media ?? '') ? 'radio' : 'video', relaye: true }
    default: return null
  }
}))

const resoudreUrl = (url: string | null | undefined): string | null =>
  !url ? null : url.startsWith('http') ? url : `${apiBase}${url}`

// ── Mise en forme des partages (reprise de l'ancienne page d'accueil) ─────
// Les six sources de partage rendent la MÊME carte : seuls le verbe, le badge
// et l'aperçu changent.

const METAS_ELEMENT: Record<string, { cle: string, segment: string, icone: string }> = {
  secteur_developpement: { cle: 'accueil.fil.partage.elements.secteur', segment: 'secteurs', icone: 'fa-solid fa-briefcase' },
  recette_culinaire: { cle: 'accueil.fil.partage.elements.recette', segment: 'recettes', icone: 'fa-solid fa-utensils' },
  site_touristique: { cle: 'accueil.fil.partage.elements.site', segment: 'sites', icone: 'fa-solid fa-location-dot' },
  personnalite_connue: { cle: 'accueil.fil.partage.elements.personnalite', segment: 'personnalites', icone: 'fa-solid fa-user' },
}

const METAS_MEDIA: Record<string, { cle: string, icone: string }> = {
  chaine_tv: { cle: 'accueil.fil.partage.medias.chaine_tv', icone: 'fa-solid fa-tv' },
  station_radio: { cle: 'accueil.fil.partage.medias.station_radio', icone: 'fa-solid fa-radio' },
  emission_tele: { cle: 'accueil.fil.partage.medias.emission_tele', icone: 'fa-solid fa-layer-group' },
  emission_radio: { cle: 'accueil.fil.partage.medias.emission_radio', icone: 'fa-solid fa-layer-group' },
  episode_tele: { cle: 'accueil.fil.partage.medias.episode_tele', icone: 'fa-solid fa-tv' },
  episode_radio: { cle: 'accueil.fil.partage.medias.episode_radio', icone: 'fa-solid fa-microphone' },
}

const LABELS_CONTRIBUTION: Record<string, { label: string, path: string }> = {
  factcheck: { label: 'Afrofactcheck', path: '/universite/gouvernance/factcheck' },
  ideaforces: { label: 'IdeaForces', path: '/universite/gouvernance/ideaforces' },
  goodhabits: { label: 'Goodways', path: '/universite/gouvernance/goodways' },
}

const partage = computed(() => {
  const p = d.value
  if (!p?.auteur) return null
  const nom = `${p.auteur.prenom ?? ''} ${p.auteur.nom ?? ''}`.trim() || t('accueil.fil.anonyme')
  const auteurBase = { nom, photo: resoudreUrl(p.auteur.photo_url), id: p.auteur.id as string | undefined }
  const quand = formaterDate(p.created_at, { day: 'numeric', month: 'short', year: 'numeric' })
  const commun = { legende: p.legende, quand }

  switch (props.carte.genre) {
    case 'territoire_partage': {
      const f = p.fiche
      return {
        ...commun,
        auteur: { ...auteurBase, action: t('accueil.fil.partage.territoire.action') },
        categorie: t('commun.general.territoire'),
        apercu: {
          titre: f.nom,
          sousTitre: f.slogan ?? undefined,
          meta: [f.region, f.capitale ? `${t('coquille.recherche.capitale')} ${f.capitale}` : null].filter(Boolean) as string[],
          image: resoudreUrl(f.image_couverture),
          icone: 'fa-solid fa-earth-africa',
          vers: `/opportunite-afrique/${f.id}`,
        },
      }
    }
    case 'element_partage': {
      const e = p.element
      const meta = METAS_ELEMENT[e.type_objet] ?? { cle: 'accueil.fil.partage.elements.decouverte', segment: 'secteurs', icone: 'fa-solid fa-share-nodes' }
      return {
        ...commun,
        auteur: { ...auteurBase, action: t(`${meta.cle}.action`) },
        categorie: t(`${meta.cle}.badge`),
        apercu: {
          titre: e.titre,
          meta: [e.territoire_nom].filter(Boolean) as string[],
          image: resoudreUrl(e.image_url),
          icone: meta.icone,
          vers: `/opportunite-afrique/${e.fiche_pays_id}/${meta.segment}/${e.objet_id}`,
        },
      }
    }
    case 'profil_partage': {
      const pr = p.profil
      return {
        ...commun,
        auteur: { ...auteurBase, action: t('accueil.fil.partage.profil.action') },
        categorie: t('accueil.fil.partage.profil.badge'),
        apercu: {
          titre: `${pr.prenom} ${pr.nom}`.trim(),
          sousTitre: pr.fonction ?? undefined,
          meta: [pr.ville, pr.pays].filter(Boolean) as string[],
          image: resoudreUrl(pr.photo_url),
          icone: 'fa-solid fa-user',
          vers: `/profil/${pr.id}`,
        },
      }
    }
    case 'contribution_partage': {
      const c = p.contribution
      const meta = LABELS_CONTRIBUTION[c.type_contribution] ?? { label: t('accueil.fil.partage.contribution.badge'), path: '/universite/gouvernance' }
      return {
        ...commun,
        auteur: { ...auteurBase, action: t('accueil.fil.partage.contribution.action') },
        categorie: meta.label,
        apercu: {
          titre: c.titre,
          sousTitre: c.description ?? undefined,
          meta: [c.categorie].filter(Boolean) as string[],
          image: resoudreUrl(c.image_couverture_url),
          icone: 'fa-solid fa-scale-balanced',
          vers: c.type_contribution === 'ideaforces' ? `${meta.path}/idee/${c.id}` : `${meta.path}?pub=${c.id}`,
        },
      }
    }
    case 'video_partage': {
      const v = p.video
      return {
        ...commun,
        auteur: { ...auteurBase, action: t('accueil.fil.partage.video.action') },
        categorie: t('commun.general.video'),
        apercu: {
          titre: v.titre,
          image: resoudreUrl(v.vignette_url),
          surImage: v.duree_secondes ? formaterDuree(v.duree_secondes) : undefined,
          icone: 'fa-solid fa-video',
          vers: `/vidafrica/${v.slug}`,
        },
      }
    }
    case 'media_partage': {
      const m = p.media
      const meta = METAS_MEDIA[m.type_media] ?? { cle: 'accueil.fil.partage.medias.media', icone: 'fa-solid fa-tv' }
      return {
        ...commun,
        auteur: { ...auteurBase, action: t(`${meta.cle}.action`) },
        categorie: t(`${meta.cle}.badge`),
        // `url` est calculée par le serveur et peut manquer : la vitrine plutôt qu'un lien mort.
        apercu: { titre: m.titre, image: resoudreUrl(m.image_url), icone: meta.icone, vers: m.url ?? '/medias' },
      }
    }
    default:
      return null
  }
})
</script>
