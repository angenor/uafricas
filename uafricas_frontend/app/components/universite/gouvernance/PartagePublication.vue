<script setup lang="ts">
import { usePartageExterne, type OptionReseau } from '~/composables/usePartageExterne'

const props = defineProps<{
  /** Chemin de la page section (ex: /universite/gouvernance/ideaforces) */
  path: string
  /** Identifiant de la publication, ajouté en ?pub= */
  id: string
  /** Titre de la publication, utilisé comme texte de partage */
  titre: string
  /**
   * Famille de la publication (`idea_force`, `factcheck`, `bad_habit`), nécessaire
   * au traçage des partages externes. Optionnel : sans elle le partage fonctionne,
   * il n'est simplement pas compté.
   */
  typeObjet?: 'idea_force' | 'factcheck' | 'bad_habit'
}>()

// Domaine de production : on ne partage jamais une URL localhost.
const BASE_URL = 'https://www.africans-world.org'

const ouvert = ref(false)
const copieOk = ref(false)

const urlPartage = computed(() => `${BASE_URL}${props.path}?pub=${props.id}`)
const textePartage = computed(() => props.titre)

const reseaux = computed<OptionReseau[]>(() => [
  {
    nom: 'WhatsApp',
    url: `https://wa.me/?text=${encodeURIComponent(`${textePartage.value} ${urlPartage.value}`)}`,
    icon: ['fab', 'whatsapp'],
    couleur: 'text-[#25D366]',
  },
  {
    nom: 'Facebook',
    url: `https://www.facebook.com/sharer/sharer.php?u=${encodeURIComponent(urlPartage.value)}`,
    icon: ['fab', 'facebook'],
    couleur: 'text-[#1877F2]',
  },
  {
    nom: 'X / Twitter',
    url: `https://twitter.com/intent/tweet?url=${encodeURIComponent(urlPartage.value)}&text=${encodeURIComponent(textePartage.value)}`,
    icon: ['fab', 'twitter'],
    couleur: 'text-af-encre',
  },
  {
    nom: 'LinkedIn',
    url: `https://www.linkedin.com/sharing/share-offsite/?url=${encodeURIComponent(urlPartage.value)}`,
    icon: ['fab', 'linkedin'],
    couleur: 'text-[#0A66C2]',
    reseau: 'linkedin',
  },
  // Telegram et e-mail complètent le catalogue de partage. Ils avaient été
  // ajoutés pour rendre atteignable le seuil de 5 réseaux distincts ; ce seuil
  // n'existe plus (le partage crédite désormais l'auteur, une fois par
  // partageur et par contenu), mais les deux réseaux restent utiles.
  {
    nom: 'Telegram',
    url: `https://t.me/share/url?url=${encodeURIComponent(urlPartage.value)}&text=${encodeURIComponent(textePartage.value)}`,
    icon: ['fab', 'telegram'],
    couleur: 'text-[#229ED9]',
    reseau: 'telegram',
  },
  {
    nom: t('universite.gouvernance.partage.email'),
    url: `mailto:?subject=${encodeURIComponent(textePartage.value)}&body=${encodeURIComponent(`${textePartage.value} ${urlPartage.value}`)}`,
    icon: ['fas', 'envelope'],
    couleur: 'text-af-corps',
    reseau: 'email',
  },
])

const { t } = useI18n()
const { tracerPartage } = usePartageExterne()

function partager(r: OptionReseau) {
  // `mailto:` ouvre le client de messagerie : `window.open` laisserait un onglet vide.
  if (r.url.startsWith('mailto:')) window.location.href = r.url
  else window.open(r.url, '_blank', 'noopener,noreferrer,width=600,height=500')
  ouvert.value = false

  // Traçage APRÈS l'ouverture, best-effort.
  if (r.reseau && props.typeObjet) tracerPartage(props.typeObjet, props.id, r.reseau)
}

async function copierLien() {
  try {
    await navigator.clipboard.writeText(urlPartage.value)
    copieOk.value = true
    setTimeout(() => { copieOk.value = false }, 2000)
  }
  catch {
    // Clipboard indisponible : on laisse le menu ouvert
  }
}
</script>

<template>
  <div class="relative">
    <button
      type="button"
      class="flex items-center gap-1.5 hover:text-af-corps transition"
      :title="t('commun.actions.partager')"
      @click.stop="ouvert = !ouvert"
    >
      <font-awesome-icon :icon="['fas', 'share-nodes']" />
      <span class="hidden sm:inline">{{ t('commun.actions.partager') }}</span>
    </button>

    <!-- Backdrop pour fermer au clic extérieur -->
    <div v-if="ouvert" class="fixed inset-0 z-30" @click.stop="ouvert = false"></div>

    <!-- Menu -->
    <div
      v-if="ouvert"
      class="absolute right-0 bottom-full mb-2 z-40 w-52 rounded-lg bg-af-surface shadow-md ring-1 ring-af-bordure p-2"
      @click.stop
    >
      <button
        v-for="reseau in reseaux"
        :key="reseau.nom"
        type="button"
        class="flex w-full items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium text-af-corps hover:bg-af-fond transition"
        @click="partager(reseau)"
      >
        <font-awesome-icon :icon="reseau.icon" :class="reseau.couleur" class="w-4" />
        {{ reseau.nom }}
      </button>

      <div class="my-1 border-t border-af-bordure"></div>

      <button
        type="button"
        class="flex w-full items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium transition"
        :class="copieOk ? 'text-af-vert bg-af-vert/10' : 'text-af-corps hover:bg-af-fond'"
        @click="copierLien"
      >
        <font-awesome-icon :icon="copieOk ? ['fas', 'check'] : ['fas', 'link']" class="w-4" />
        {{ copieOk ? t('commun.etats.lien_copie') : t('commun.actions.copier_lien') }}
      </button>
    </div>
  </div>
</template>
