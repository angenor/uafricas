<template>
  <nav class="flex" :aria-label="t('coquille.fil_ariane.aria')">
    <ol role="list" class="flex items-center space-x-2">
      <!-- Home -->
      <li>
        <div>
          <NuxtLink
            to="/"
            class="text-af-atone hover:text-af-atone transition-colors duration-200"
          >
            <svg
              class="h-5 w-5 flex-shrink-0"
              fill="currentColor"
              viewBox="0 0 20 20"
              aria-hidden="true"
            >
              <path
                fill-rule="evenodd"
                d="M9.293 2.293a1 1 0 011.414 0l7 7A1 1 0 0117 11h-1v6a1 1 0 01-1 1h-2a1 1 0 01-1-1v-3a1 1 0 00-1-1H9a1 1 0 00-1 1v3a1 1 0 01-1 1H5a1 1 0 01-1-1v-6H3a1 1 0 01-.707-1.707l7-7z"
                clip-rule="evenodd"
              />
            </svg>
            <span class="sr-only">{{ t('commun.general.accueil') }}</span>
          </NuxtLink>
        </div>
      </li>

      <!-- Breadcrumb items -->
      <li v-for="(item, index) in breadcrumbItems" :key="index">
        <div class="flex items-center">
          <!-- Separator -->
          <svg
            class="h-5 w-5 flex-shrink-0 text-af-atone-2"
            fill="currentColor"
            viewBox="0 0 20 20"
            aria-hidden="true"
          >
            <path d="M5.555 17.776l8-16 .894.448-8 16-.894-.448z" />
          </svg>

          <!-- Breadcrumb link or text -->
          <NuxtLink
            v-if="item.to && index < breadcrumbItems.length - 1"
            :to="item.to"
            class="ms-2 text-sm font-medium text-af-atone hover:text-af-corps transition-colors duration-200"
          >
            {{ item.label }}
          </NuxtLink>
          <span
            v-else
            class="ms-2 text-sm font-medium text-af-encre"
            :class="{ 'text-custom-green': index === breadcrumbItems.length - 1 }"
          >
            {{ item.label }}
          </span>
        </div>
      </li>
    </ol>
  </nav>
</template>

<script setup lang="ts">
interface BreadcrumbItem {
  label: string
  to?: string
}

interface Props {
  customBreadcrumbs?: BreadcrumbItem[] | null
  hideHome?: boolean
}

const props = withDefaults(defineProps<Props>(), {
  customBreadcrumbs: null,
  hideHome: false
})

const route = useRoute()
const { t } = useI18n()

// Configuration des labels de routes
// Valeurs = CLÉS de traduction, traduites dans `breadcrumbItems`.
const routeLabels: Record<string, string> = {
  'home': 'coquille.fil_ariane.home',
  'about': 'coquille.fil_ariane.about',
  'login': 'coquille.fil_ariane.login',
  'register': 'coquille.fil_ariane.register',
  'dashboard': 'coquille.fil_ariane.dashboard',
  'projets': 'coquille.fil_ariane.projets',
  'universite': 'coquille.fil_ariane.universite',
  'inuda': 'coquille.fil_ariane.inuda',
  'facultes': 'coquille.fil_ariane.facultes',
  'formations': 'coquille.fil_ariane.formations',
  'mon-espace': 'coquille.fil_ariane.mon_espace',
  'gouvernance': 'coquille.fil_ariane.gouvernance',
  'factcheck': 'coquille.fil_ariane.factcheck',
  'badhabits': 'coquille.fil_ariane.badhabits',
  'bad-good-habits': 'coquille.fil_ariane.bad_good_habits',
  'ideaforces': 'coquille.fil_ariane.ideaforces',
  'bibliotheques': 'coquille.fil_ariane.bibliotheques',
  'actions': 'coquille.fil_ariane.actions',
  'medias': 'coquille.fil_ariane.medias',
  'radios': 'coquille.fil_ariane.radios',
  'radio': 'coquille.fil_ariane.radio',
  'africans': 'coquille.fil_ariane.africans',
  'nationales': 'coquille.fil_ariane.nationales',
  'tele': 'coquille.fil_ariane.tele',
  'africa-culture': 'coquille.fil_ariane.africa_culture',
  'echanges-sabbatiques': 'coquille.fil_ariane.echanges_sabbatiques',
  'opportunite-afrique': 'coquille.fil_ariane.opportunite_afrique',
  'africain-afro-americain': 'coquille.fil_ariane.africain_afro_americain',
  'site': 'coquille.fil_ariane.site',
  'programmation': 'coquille.fil_ariane.programmation',
  'centres': 'coquille.fil_ariane.centres',
  'programmations': 'coquille.fil_ariane.programmations',
  'experts': 'coquille.fil_ariane.experts',
  'marche-africain': 'coquille.fil_ariane.marche_africain',
  'financer-projet': 'coquille.fil_ariane.financer_projet',
  'soumettre-projet': 'coquille.fil_ariane.soumettre_projet',
  'evenements': 'coquille.fil_ariane.evenements',
  'forums': 'coquille.fil_ariane.forums',
  'codi-moi': 'coquille.fil_ariane.codi_moi',
  'liste': 'coquille.fil_ariane.liste',
  'promotion-valeur': 'coquille.fil_ariane.promotion_valeur',
  'devenir-partenaire': 'coquille.fil_ariane.devenir_partenaire',
  'a-propos': 'coquille.fil_ariane.a_propos',
  'mission': 'coquille.fil_ariane.mission',
  'partenaires': 'coquille.fil_ariane.partenaires',
  'faq': 'coquille.fil_ariane.faq',
  'contact': 'coquille.fil_ariane.contact'
}

const breadcrumbItems = computed<BreadcrumbItem[]>(() => {
  // Si des breadcrumbs personnalisés sont fournis, les utiliser
  if (props.customBreadcrumbs) {
    return props.customBreadcrumbs
  }

  // Sinon, générer automatiquement à partir de la route
  const pathArray = route.path.split('/').filter(path => path)
  const breadcrumbs: BreadcrumbItem[] = []

  // Construire le chemin progressivement
  let currentPath = ''

  pathArray.forEach((segment, index) => {
    currentPath += `/${segment}`

    // Déterminer le label
    let label = routeLabels[segment] ? t(routeLabels[segment]) : segment

    // Cas spéciaux pour les paramètres dynamiques
    if (route.params.id && index === pathArray.length - 1) {
      // Pour les pages de détail, utiliser le nom si disponible
      if (route.meta && route.meta.title) {
        label = route.meta.title as string
      } else {
        label = `${label} #${route.params.id}`
      }
    }

    // Capitaliser la première lettre si ce n'est pas déjà fait
    if (!routeLabels[segment]) {
      label = segment.charAt(0).toUpperCase() + segment.slice(1)
    }

    breadcrumbs.push({
      label: label,
      to: index < pathArray.length - 1 ? currentPath : undefined
    })
  })

  return breadcrumbs
})
</script>

<style scoped>
/* Styles personnalisés pour le fil d'Ariane */
.sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  border: 0;
}

/* Animation hover pour les liens */
a {
  position: relative;
}

a::after {
  content: '';
  position: absolute;
  width: 0;
  height: 1px;
  bottom: -2px;
  left: 0;
  background-color: currentColor;
  transition: width 0.2s ease-in-out;
}

a:hover::after {
  width: 100%;
}
</style>
