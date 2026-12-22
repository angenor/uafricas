<script setup lang="ts">
import type { MembreLightAPI } from '~/composables/useAmis'
import { useUserStore } from '~/stores/user'

const props = defineProps<{
  ami: MembreLightAPI
  verrouillee?: boolean
}>()

defineEmits<{ (e: 'retour'): void }>()

const userStore = useUserStore()
const { t } = useI18n()
const { formaterHeure } = useFormatLocale()
const { conversations, messages, chargementMessages, ouvrirConversation, fermerConversation, envoyerMessage, supprimerMessage } = useMessagerie()

// Contexte annonce : conversation née d'un contact du Marché Africain
const conversationCourante = computed(() =>
  conversations.value.find(c => c.ami.id === props.ami.id),
)

const CONTENU_MAX = 2000
const brouillon = ref('')
const envoiEnCours = ref(false)
const filRef = ref<HTMLElement | null>(null)

const moi = computed(() => userStore.user?.id)
const peutEnvoyer = computed(() =>
  !props.verrouillee && brouillon.value.trim().length > 0 && brouillon.value.length <= CONTENU_MAX,
)

const defilerEnBas = async () => {
  await nextTick()
  if (filRef.value) filRef.value.scrollTop = filRef.value.scrollHeight
}

const envoyer = async () => {
  if (!peutEnvoyer.value || envoiEnCours.value) return
  const contenu = brouillon.value
  brouillon.value = ''
  envoiEnCours.value = true
  await envoyerMessage(props.ami.id, contenu)
  envoiEnCours.value = false
  defilerEnBas()
}

const heure = (iso: string): string =>
  formaterHeure(iso)

// Charger la conversation à l'ouverture et défiler en bas dès l'arrivée de messages
onMounted(async () => {
  await ouvrirConversation(props.ami.id)
  defilerEnBas()
})

onBeforeUnmount(() => fermerConversation())

watch(() => messages.value.length, defilerEnBas)
</script>

<template>
  <div class="flex flex-col h-full">
    <!-- En-tête -->
    <header class="flex items-center gap-2 px-3 py-2.5 border-b border-af-bordure shrink-0">
      <button
        type="button"
        class="p-1.5 text-af-atone hover:text-custom-chocolat rounded-lg hover:bg-af-fond transition"
        :aria-label="t('commun.actions.retour')"
        @click="$emit('retour')"
      >
        <font-awesome-icon icon="fa-solid fa-chevron-left" />
      </button>
      <NuxtLink :to="`/profil/${ami.id}`" class="font-semibold text-af-encre text-sm truncate hover:text-custom-chocolat">
        {{ ami.prenom }} {{ ami.nom }}
      </NuxtLink>
      <AfricansPointIdentification :membre="ami.id" />
    </header>

    <!-- Contexte annonce (Marché Africain) -->
    <NuxtLink
      v-if="conversationCourante?.annonce"
      :to="`/marche-africain/${conversationCourante.annonce.id}`"
      class="flex items-center gap-2 px-3 py-1.5 bg-custom-chocolat/5 border-b border-custom-chocolat/10 text-xs text-custom-chocolat hover:bg-custom-chocolat/10 transition shrink-0"
    >
      <font-awesome-icon icon="fa-solid fa-tag" class="w-3 h-3" />
      <span class="truncate">{{ t('social.messagerie.a_propos_de', { titre: conversationCourante.annonce.titre }) }}</span>
    </NuxtLink>

    <!-- Fil de messages -->
    <div ref="filRef" class="flex-1 overflow-y-auto px-3 py-3 space-y-2 bg-af-fond">
      <div v-if="chargementMessages" class="flex justify-center py-8">
        <font-awesome-icon icon="fa-solid fa-spinner" class="text-xl text-custom-chocolat animate-spin" />
      </div>

      <template v-else>
        <p v-if="messages.length === 0" class="text-center text-xs text-af-atone py-8">
          {{ t('social.messagerie.aucun_message_bonjour', { prenom: ami.prenom }) }}
        </p>

        <div
          v-for="m in messages"
          :key="m.id"
          class="flex group"
          :class="m.expediteur_id === moi ? 'justify-end' : 'justify-start'"
        >
          <div class="flex items-end gap-1 max-w-[78%]">
            <!-- Bouton supprimer (ses propres messages, non supprimés) -->
            <button
              v-if="m.expediteur_id === moi && !m.supprime"
              type="button"
              class="opacity-0 group-hover:opacity-100 p-1 text-af-atone-2 hover:text-af-faux transition shrink-0"
              :aria-label="t('social.messagerie.supprimer_message')"
              @click="supprimerMessage(m.id)"
            >
              <font-awesome-icon icon="fa-solid fa-trash" class="text-[11px]" />
            </button>

            <div
              class="rounded-lg px-3.5 py-2 text-sm break-words"
              :class="m.expediteur_id === moi
                ? 'bg-custom-chocolat text-white rounded-ee-sm'
                : 'bg-af-surface text-af-encre border border-af-bordure rounded-es-sm'"
            >
              <span v-if="m.supprime" class="italic opacity-70">
                <font-awesome-icon icon="fa-solid fa-ban" class="me-1 text-[11px]" />{{ t('social.messagerie.message_supprime') }}
              </span>
              <template v-else>
                <span v-if="m.africanite" class="mb-1 block border-s-2 border-current ps-2 text-[12px] opacity-80">
                  {{ m.africanite.defi ? t('social.messagerie.reponse_statut_defi', { defi: t(`accueil.africanite.defis.${m.africanite.defi}.titre`) }) : t('social.messagerie.reponse_statut') }}
                </span>
                <span>{{ m.contenu }}</span>
              </template>
              <span
                class="block text-[10px] mt-0.5 text-end"
                :class="m.expediteur_id === moi ? 'text-white/70' : 'text-af-atone'"
              >{{ heure(m.created_at) }}</span>
            </div>
          </div>
        </div>
      </template>
    </div>

    <!-- Saisie -->
    <footer class="border-t border-af-bordure p-2.5 shrink-0">
      <div v-if="verrouillee" class="text-center text-xs text-af-atone italic py-2">
        <font-awesome-icon icon="fa-solid fa-ban" class="me-1" />
        {{ t('social.messagerie.verrouillee_explication') }}
      </div>
      <form v-else class="flex items-end gap-2" @submit.prevent="envoyer">
        <div class="flex-1">
          <textarea
            v-model="brouillon"
            rows="1"
            :maxlength="CONTENU_MAX"
            :placeholder="t('social.messagerie.ecrire_placeholder')"
            class="w-full resize-none rounded-lg border border-af-bordure px-3 py-2 text-sm bg-af-fond focus:bg-af-surface focus:ring-2 focus:ring-custom-green focus:border-transparent transition max-h-28"
            @keydown.enter.exact.prevent="envoyer"
          />
          <p v-if="brouillon.length > CONTENU_MAX * 0.9" class="text-[10px] text-af-atone text-end mt-0.5">
            {{ brouillon.length }}/{{ CONTENU_MAX }}
          </p>
        </div>
        <button
          type="submit"
          :disabled="!peutEnvoyer || envoiEnCours"
          class="shrink-0 w-9 h-9 flex items-center justify-center rounded-full bg-custom-chocolat text-white hover:shadow-md transition disabled:opacity-40 disabled:cursor-not-allowed"
          :aria-label="t('commun.actions.envoyer')"
        >
          <font-awesome-icon :icon="envoiEnCours ? 'fa-solid fa-spinner' : 'fa-solid fa-paper-plane'" :class="{ 'animate-spin': envoiEnCours }" />
        </button>
      </form>
    </footer>
  </div>
</template>
