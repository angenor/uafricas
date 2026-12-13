<script setup lang="ts">
/**
 * Les idées de contenu et demandes d'animation reçues par un support, arbitrées
 * par ses co-détenteurs (US6 : FR-045, FR-047).
 *
 * L'API et le composable existaient déjà ; il manquait ce point de montage, si
 * bien qu'une demande d'animation ne pouvait être acceptée depuis nulle part et
 * que FR-045 restait inatteignable.
 *
 * Deux natures de demande, deux conséquences :
 *   • une IDÉE acceptée ne crée aucun objet : elle vaut accusé de réception ;
 *   • une DEMANDE D'ANIMATION acceptée ajoute son auteur aux co-détenteurs du
 *     support, et lui ouvre donc la grille. C'est une décision d'équipe, pas un
 *     simple accusé de réception : le libellé du bouton le dit.
 */
import { useMediaDetention, type TypeSupportMedia } from '~/composables/useMediaDetention'
import type { PropositionMediaAPI } from '~/composables/useMediaProposition'

const props = defineProps<{
  typeSupport: TypeSupportMedia
  supportId: string
  /** Seul le propriétaire arbitre : un co-détenteur consulte sans décider. */
  monRole: string
}>()

const { listerPropositionsSupport, deciderProposition, erreur } = useMediaDetention()
const { t } = useI18n()
const { formaterDate } = useFormatLocale()

const demandes = ref<PropositionMediaAPI[]>([])
const chargement = ref(false)
const traitement = ref<string | null>(null)

/** Motif de refus, saisi par demande. Un refus sans motif n'apprend rien. */
const motifs = ref<Record<string, string>>({})
const refusOuvert = ref<string | null>(null)

const peutDecider = computed(() => props.monRole === 'proprietaire')

const charger = async () => {
  chargement.value = true
  demandes.value = await listerPropositionsSupport(
    props.typeSupport,
    props.supportId,
    'en_attente',
  )
  chargement.value = false
}

onMounted(charger)

const auteur = (d: PropositionMediaAPI) =>
  `${d.auteur_prenom ?? ''} ${d.auteur_nom ?? ''}`.trim() || t('media.commentaires.membre')

const titre = (d: PropositionMediaAPI) => {
  const donnees = d.donnees as Record<string, unknown>
  return (donnees.titre as string)
    || (donnees.motivation as string)
    || t('media.demandes_engagement.sans_titre')
}

const dateFormatee = (iso: string) =>
  formaterDate(iso, { day: 'numeric', month: 'long', year: 'numeric' })

const accepter = async (d: PropositionMediaAPI) => {
  if (traitement.value) return
  traitement.value = d.id
  const ok = await deciderProposition(d.id, 'accepter')
  traitement.value = null
  if (ok) await charger()
}

const refuser = async (d: PropositionMediaAPI) => {
  const motif = (motifs.value[d.id] ?? '').trim()
  if (motif.length < 10) return
  traitement.value = d.id
  const ok = await deciderProposition(d.id, 'refuser', motif)
  traitement.value = null
  if (ok) {
    refusOuvert.value = null
    motifs.value[d.id] = ''
    await charger()
  }
}
</script>

<template>
  <div>
    <p v-if="erreur" class="mb-3 rounded-lg bg-af-live/5 px-4 py-2 text-sm text-af-live">
      {{ erreur }}
    </p>

    <p v-if="chargement" class="py-6 text-center text-sm text-af-atone">
      {{ t('media.demandes_engagement.chargement') }}
    </p>

    <p v-else-if="demandes.length === 0" class="py-6 text-center text-sm text-af-atone">
      {{ t('media.demandes_engagement.vide') }}
    </p>

    <ul v-else class="space-y-4">
      <li
        v-for="demande in demandes"
        :key="demande.id"
        class="rounded-lg border border-af-bordure bg-af-surface p-4"
      >
        <div class="flex flex-wrap items-start justify-between gap-2">
          <span
            class="inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-xs font-semibold"
            :class="demande.type_objet === 'animation_programme'
              ? 'bg-af-chocolat/10 text-af-chocolat'
              : 'bg-af-vert/10 text-af-vert'"
          >
            <font-awesome-icon
              :icon="['fas', demande.type_objet === 'animation_programme' ? 'microphone' : 'lightbulb']"
              class="w-3 h-3"
            />
            {{ demande.type_objet === 'animation_programme' ? t('media.type_objet.animation_programme') : t('media.type_objet.idee_contenu') }}
          </span>
          <span class="text-xs text-af-atone">{{ dateFormatee(demande.created_at) }}</span>
        </div>

        <h4 class="mt-3 font-semibold text-af-encre">{{ titre(demande) }}</h4>
        <p class="mt-1 text-sm text-af-corps">{{ demande.justification }}</p>
        <p class="mt-2 text-xs text-af-atone">{{ t('media.demandes_engagement.proposee_par', { nom: auteur(demande) }) }}</p>

        <!-- Dire ce que l'acceptation engage : ajouter un co-détenteur n'est pas
             un simple accusé de réception, il ouvre la grille à un tiers. -->
        <p
          v-if="demande.type_objet === 'animation_programme' && peutDecider"
          class="mt-3 rounded-lg bg-af-chocolat/5 px-3 py-2 text-xs text-af-chocolat"
        >
          {{ t('media.demandes_engagement.accepter_info', { nom: auteur(demande) }) }}
        </p>

        <div v-if="peutDecider" class="mt-4 flex flex-wrap gap-2">
          <button
            type="button"
            :disabled="traitement === demande.id"
            class="inline-flex cursor-pointer items-center gap-2 rounded-full bg-af-vert px-4 py-1.5 text-sm font-semibold text-af-encre transition-colors hover:bg-af-vert/90 disabled:opacity-60"
            @click="accepter(demande)"
          >
            <font-awesome-icon :icon="['fas', 'check']" class="w-3.5 h-3.5" />
            {{ t('media.demandes_engagement.accepter') }}
          </button>
          <button
            type="button"
            :disabled="traitement === demande.id"
            class="inline-flex cursor-pointer items-center gap-2 rounded-full border border-af-bordure px-4 py-1.5 text-sm font-semibold text-af-corps transition-colors hover:bg-af-fond disabled:opacity-60"
            @click="refusOuvert = refusOuvert === demande.id ? null : demande.id"
          >
            <font-awesome-icon :icon="['fas', 'xmark']" class="w-3.5 h-3.5" />
            {{ t('media.demandes_engagement.refuser') }}
          </button>
        </div>

        <p v-else class="mt-4 text-xs text-af-atone">
          {{ t('media.demandes_engagement.proprietaire_seul') }}
        </p>

        <div v-if="refusOuvert === demande.id" class="mt-3">
          <label class="mb-1 block text-sm font-medium text-af-corps">
            {{ t('media.demandes_engagement.motif_refus') }}
            <span class="font-normal text-af-corps">{{ t('media.demandes_engagement.minimum', { n: 10 }) }}</span>
          </label>
          <textarea
            v-model="motifs[demande.id]"
            rows="2"
            :placeholder="t('media.demandes_engagement.motif_placeholder')"
            class="w-full resize-none rounded-lg border border-af-bordure px-3 py-2 text-sm focus:border-transparent focus:ring-2 focus:ring-af-chocolat"
          ></textarea>
          <button
            type="button"
            :disabled="(motifs[demande.id] ?? '').trim().length < 10 || traitement === demande.id"
            class="mt-2 cursor-pointer rounded-full bg-af-encre px-4 py-1.5 text-sm font-semibold text-af-encre transition-colors hover:bg-af-encre disabled:cursor-default disabled:opacity-50"
            @click="refuser(demande)"
          >
            {{ t('media.demandes_engagement.confirmer_refus') }}

          </button>
        </div>
      </li>
    </ul>
  </div>
</template>
