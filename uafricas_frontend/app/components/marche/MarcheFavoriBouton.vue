<template>
  <button
    type="button"
    class="flex items-center justify-center transition-all"
    :class="classeBouton"
    :title="actif ? $t('marche.favori.retirer') : $t('marche.favori.ajouter')"
    :disabled="enCours"
    @click.prevent.stop="basculer"
  >
    <font-awesome-icon
      :icon="[actif ? 'fas' : 'far', 'heart']"
      :class="actif ? 'text-af-live' : 'text-af-atone-2'"
    />
    <span v-if="avecLibelle" class="ms-2 text-sm font-medium">
      {{ actif ? $t('marche.favori.en_favori') : $t('marche.favori.ajouter') }}
    </span>
  </button>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { useMarcheAfricain } from '~/composables/useMarcheAfricain'
import { useUserStore } from '~/stores/user'

const props = withDefaults(
  defineProps<{
    annonceId: string
    favoriInitial?: boolean
    avecLibelle?: boolean
    variante?: 'carte' | 'detail'
  }>(),
  { favoriInitial: false, avecLibelle: false, variante: 'carte' },
)

const emit = defineEmits<{
  (e: 'change', actif: boolean): void
}>()

const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { ajouterFavori, retirerFavori } = useMarcheAfricain()

const actif = ref(props.favoriInitial)
const enCours = ref(false)

const classeBouton = computed(() => {
  if (props.variante === 'detail') {
    return 'px-4 py-2.5 rounded-lg border border-af-bordure bg-af-surface hover:bg-af-fond'
  }
  return 'w-9 h-9 rounded-full bg-white/90 shadow-sm hover:bg-af-surface'
})

const basculer = async () => {
  if (!userStore.isAuthenticated) {
    redirigerVersConnexion()
    return
  }
  enCours.value = true
  try {
    const ok = actif.value ? await retirerFavori(props.annonceId) : await ajouterFavori(props.annonceId)
    if (ok) {
      actif.value = !actif.value
      emit('change', actif.value)
    }
  } finally {
    enCours.value = false
  }
}
</script>
