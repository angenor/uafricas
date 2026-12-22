<template>
  <!-- Un cercle : des amis réunis sous un nom que seul son créateur voit. -->
  <form class="flex flex-col gap-3" @submit.prevent="garder">
    <input
      ref="champNom"
      v-model="nom"
      maxlength="30"
      :aria-label="t('accueil.audience.cercle.nom')"
      :placeholder="t('accueil.audience.cercle.exemple')"
      class="w-full rounded border border-af-bordure bg-af-surface px-3 py-2 text-[15px]/[1.4] text-af-encre placeholder:text-af-atone focus:border-af-chocolat focus:outline-none"
    >
    <p class="text-[12px]/[1.4] text-af-atone">{{ t('accueil.audience.cercle.prive') }}</p>
    <div role="group" :aria-label="t('accueil.audience.cercle.qui')" class="flex max-h-52 flex-wrap gap-2 overflow-y-auto">
      <button
        v-for="a in amis"
        :key="a.id"
        type="button"
        :aria-pressed="membres.includes(a.id)"
        class="flex items-center gap-2 rounded-full border py-1 ps-1 pe-3 text-[14px]/[1.3] transition-colors duration-150"
        :class="membres.includes(a.id) ? 'border-af-chocolat bg-af-fond text-af-encre' : 'border-af-bordure text-af-corps'"
        @click="basculer(a.id)"
      >
        <AfricansAvatar :nom="nomDe(a)" :src="a.photo_url" :taille="24" />
        {{ nomDe(a) }}
        <font-awesome-icon v-if="membres.includes(a.id)" icon="fa-solid fa-check" class="text-af-chocolat" />
      </button>
    </div>
    <p v-if="souci" class="text-[13px]/[1.4] text-af-faux" role="alert">{{ souci }}</p>
    <div class="flex flex-wrap items-center gap-4">
      <button type="submit" class="rounded bg-af-chocolat px-4 py-2 text-[14px]/[1.4] font-semibold text-af-surface disabled:opacity-50" :disabled="envoi">
        {{ cercle ? t('accueil.audience.cercle.enregistrer') : t('accueil.audience.cercle.creer') }}
      </button>
      <button type="button" class="text-[14px]/[1.4] font-semibold text-af-chocolat hover:underline" @click="emit('fini', null)">
        {{ t('accueil.audience.cercle.annuler') }}
      </button>
      <button v-if="cercle" type="button" class="ms-auto text-[14px]/[1.4] font-semibold text-af-faux hover:underline" @click="supprimer">
        {{ t('accueil.audience.cercle.supprimer') }}
      </button>
    </div>
  </form>
</template>

<script setup lang="ts">
import type { Ami, Cercle } from '~/composables/usePublications'

const props = defineProps<{ amis: Ami[], cercle?: Cercle | null }>()
/** `fini` : l'identifiant du cercle créé ou enregistré ; `null` si rien n'a changé. */
const emit = defineEmits<{ fini: [id: string | null], supprime: [id: string] }>()

const { t } = useI18n()
const { creerCercle, modifierCercle, supprimerCercle } = usePublications()

const champNom = ref<HTMLInputElement | null>(null)
const nom = ref(props.cercle?.nom ?? '')
const membres = ref<string[]>(props.cercle?.membres.map((m) => m.id) ?? [])
const souci = ref('')
const envoi = ref(false)

const nomDe = (a: Ami) => [a.prenom, a.nom].filter(Boolean).join(' ')

watch([nom, membres], () => { souci.value = '' }, { deep: true })
onMounted(() => champNom.value?.focus({ preventScroll: true }))

function basculer(id: string) {
  const i = membres.value.indexOf(id)
  if (i >= 0) membres.value.splice(i, 1)
  else membres.value.push(id)
}

async function garder() {
  if (!nom.value.trim()) {
    souci.value = t('accueil.audience.cercle.nom_requis')
    champNom.value?.focus()
    return
  }
  if (!membres.value.length) {
    souci.value = t('accueil.audience.cercle.personne_requise')
    return
  }
  envoi.value = true
  try {
    const r = props.cercle
      ? await modifierCercle(props.cercle.id, nom.value.trim(), membres.value)
      : await creerCercle(nom.value.trim(), membres.value)
    emit('fini', r.id)
  }
  catch (e) {
    souci.value = (e as Error).message
  }
  finally {
    envoi.value = false
  }
}

async function supprimer() {
  if (!props.cercle) return
  try {
    await supprimerCercle(props.cercle.id)
    emit('supprime', props.cercle.id)
  }
  catch (e) {
    souci.value = (e as Error).message
  }
}
</script>
