<template>
  <AfricansModale
    :model-value="modelValue"
    :titre="t('jeu.proposer_duel.titre')"
    icone="fa-solid fa-hand-fist"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <!-- Trois gestes : toucher un ami, toucher un thème, défier. Le mode
         direct n'est qu'un interrupteur, éteint par défaut : le différé
         convient presque toujours. -->
    <form id="form-proposer-duel" class="flex flex-col gap-5" @submit.prevent="envoyer">
      <p class="text-[14px]/[1.5] text-af-corps">{{ t('jeu.proposer_duel.intro') }}</p>

      <div>
        <p class="mb-2.5 text-[14px]/[1.4] font-bold text-af-encre">{{ t('jeu.proposer_duel.qui') }}</p>
        <div v-if="chargement" class="grid grid-cols-4 gap-3">
          <span v-for="n in 4" :key="n" class="mx-auto size-16 animate-pulse rounded-full bg-af-bordure" />
        </div>
        <p v-else-if="amis.length === 0" class="text-[14px]/[1.5] text-af-corps">
          {{ t('jeu.proposer_duel.aucun_ami') }}
          <NuxtLink to="/profil" class="font-bold text-af-chocolat underline-offset-2 hover:underline">
            {{ t('jeu.proposer_duel.trouver_membres') }}
          </NuxtLink>
        </p>
        <ul v-else class="grid max-h-64 grid-cols-3 gap-x-2 gap-y-3 overflow-y-auto p-1 sm:grid-cols-4" role="radiogroup" :aria-label="t('jeu.proposer_duel.ami_a_defier')">
          <li v-for="ami in amis" :key="ami.utilisateur.id">
            <button
              type="button"
              role="radio"
              :aria-checked="adversaireId === ami.utilisateur.id"
              class="group flex w-full flex-col items-center gap-1.5 rounded-lg p-1.5 text-center focus-visible:outline-2 focus-visible:outline-af-chocolat"
              @click="adversaireId = ami.utilisateur.id"
            >
              <span
                class="relative rounded-full transition"
                :class="adversaireId === ami.utilisateur.id ? 'scale-105 ring-2 ring-af-orange ring-offset-1' : 'opacity-80 group-hover:opacity-100'"
              >
                <AfricansAvatar
                  :nom="`${ami.utilisateur.prenom} ${ami.utilisateur.nom}`"
                  :src="urlMedia(ami.utilisateur.photoUrl) ?? undefined"
                  :taille="60"
                />
                <span
                  v-if="adversaireId === ami.utilisateur.id"
                  class="absolute -right-1 -bottom-1 grid size-6 place-items-center rounded-full bg-af-orange text-[11px] text-af-encre ring-2 ring-af-surface"
                  aria-hidden="true"
                >
                  <font-awesome-icon icon="fa-solid fa-check" />
                </span>
              </span>
              <span class="w-full truncate text-[13px] font-bold" :class="adversaireId === ami.utilisateur.id ? 'text-af-chocolat' : 'text-af-encre'">
                {{ ami.utilisateur.prenom }}
              </span>
            </button>
          </li>
        </ul>
      </div>

      <div v-if="modulesJouables.length > 1">
        <p class="mb-2.5 text-[14px]/[1.4] font-bold text-af-encre">{{ t('jeu.proposer_duel.module') }}</p>
        <div class="flex flex-wrap gap-2" role="radiogroup" aria-label="Thème du duel">
          <button
            v-for="m in modulesJouables"
            :key="m.code"
            type="button"
            role="radio"
            :aria-checked="module === m.code"
            class="inline-flex items-center gap-2 rounded-full border-2 px-3.5 py-1.5 text-[13.5px] font-bold transition"
            :class="module === m.code ? 'border-af-orange bg-af-orange/15 text-af-chocolat' : 'border-af-bordure text-af-corps hover:border-af-orange/60'"
            @click="module = m.code"
          >
            <font-awesome-icon :icon="`fa-solid fa-${m.icone || 'gamepad'}`" />
            {{ m.libelle }}
          </button>
        </div>
      </div>

      <label class="flex cursor-pointer items-center gap-3 rounded-lg bg-af-fond px-3.5 py-2.5">
        <input v-model="enDirect" type="checkbox" class="peer sr-only">
        <span class="relative h-6 w-11 shrink-0 rounded-full bg-af-bordure transition peer-checked:bg-af-orange peer-focus-visible:outline-2 peer-focus-visible:outline-af-chocolat after:absolute after:top-0.5 after:left-0.5 after:size-5 after:rounded-full after:bg-af-surface after:shadow after:transition peer-checked:after:translate-x-5" aria-hidden="true" />
        <span class="flex flex-col">
          <span class="text-[14px] font-bold text-af-encre"><font-awesome-icon icon="fa-solid fa-bolt" class="text-af-chocolat" /> Jouer en direct</span>
          <span class="text-[12.5px] text-af-atone">{{ enDirect ? 'Au même moment : votre ami a quelques minutes pour accepter.' : 'Sinon, chacun joue quand il veut, dans les 48 h.' }}</span>
        </span>
      </label>

      <p v-if="erreur" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>
    </form>

    <template #actions>
      <button
        type="button"
        class="text-base font-bold text-af-chocolat transition hover:opacity-70"
        @click="$emit('update:modelValue', false)"
      >
        {{ t('commun.actions.annuler') }}
      </button>
      <JeuBoutonJeu
        icone="fa-solid fa-hand-fist"
        :desactive="!adversaireId || !module || envoi"
        @click="envoyer"
      >
        {{ adversaire ? `Défier ${adversaire.utilisateur.prenom}` : 'Choisissez un ami' }}
      </JeuBoutonJeu>
    </template>
  </AfricansModale>
</template>

<script setup lang="ts">
import type { AmiAPI } from '~/composables/useAmis'
import { messageErreurJeu, type ModuleJeuAPI } from '~/composables/useJeu'
import type { DuelAPI } from '~/composables/useDuels'

const props = defineProps<{
  modelValue: boolean
  /** Module présélectionné (depuis la page d'un module). */
  moduleInitial?: string
  /** Ami présélectionné. */
  adversaireInitial?: string
}>()

const emit = defineEmits<{
  'update:modelValue': [boolean]
  propose: [duel: DuelAPI & { sera_compte: boolean }]
}>()

const { t } = useI18n()
const { listerAmis } = useAmis()
const { listerModules } = useJeu()
const { proposerDuel } = useDuels()

const amis = ref<AmiAPI[]>([])
const modules = ref<ModuleJeuAPI[]>([])
const adversaireId = ref('')
const module = ref('')
const chargement = ref(false)
const envoi = ref(false)
const erreur = ref('')
const enDirect = ref(false)
const adversaire = computed(() => amis.value.find(a => a.utilisateur.id === adversaireId.value) ?? null)

const modulesJouables = computed(() => modules.value.filter(m => m.disponible))

watch(() => props.modelValue, async (ouverte) => {
  if (!ouverte) return
  erreur.value = ''
  adversaireId.value = props.adversaireInitial ?? ''
  enDirect.value = false
  chargement.value = true
  try {
    const [a, m] = await Promise.all([listerAmis(), listerModules()])
    amis.value = a
    // Un seul ami : il est déjà choisi.
    if (!adversaireId.value && a.length === 1) adversaireId.value = a[0]!.utilisateur.id
    modules.value = m
    module.value = props.moduleInitial && modulesJouables.value.some(x => x.code === props.moduleInitial)
      ? props.moduleInitial
      : (modulesJouables.value[0]?.code ?? '')
  }
  finally {
    chargement.value = false
  }
}, { immediate: true })

const envoyer = async () => {
  if (!adversaireId.value || !module.value || envoi.value) return
  erreur.value = ''
  envoi.value = true
  try {
    const duel = await proposerDuel(adversaireId.value, module.value, enDirect.value ? 'direct' : 'differe')
    if (duel) {
      emit('propose', duel)
      emit('update:modelValue', false)
    }
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, t('jeu.proposer_duel.echec'))
  }
  finally {
    envoi.value = false
  }
}
</script>
