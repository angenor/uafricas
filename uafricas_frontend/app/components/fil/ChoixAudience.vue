<template>
  <!-- Qui verra : une pastille discrète, qui se déplie sur place. Le dernier
       choix est gardé sur l'appareil (par la fenêtre, après publication). -->
  <div class="flex flex-col gap-3" @keydown.esc="echap">
    <button
      ref="pastille"
      type="button"
      class="inline-flex items-center gap-2 self-start rounded-full border border-af-bordure px-3 py-1 text-[14px]/[1.4] text-af-encre transition-colors duration-150 hover:border-af-encre"
      :aria-expanded="ouvert"
      :aria-label="t('accueil.audience.qui', { qui: libelle })"
      @click="basculerPanneau"
    >
      <font-awesome-icon :icon="icone" class="text-af-chocolat" />
      <span class="max-w-[220px] truncate">{{ libelle }}</span>
      <font-awesome-icon icon="fa-solid fa-chevron-down" class="text-[11px] text-af-atone transition-transform duration-150" :class="ouvert ? 'rotate-180' : ''" />
    </button>

    <div v-if="ouvert" class="flex flex-col gap-4 rounded border border-af-bordure bg-af-fond p-4">
      <div class="grid grid-cols-3 gap-2">
        <button
          v-for="g in SIMPLES"
          :key="g.genre"
          type="button"
          :aria-pressed="modelValue.genre === g.genre"
          class="flex flex-col items-center gap-1 rounded border px-2 py-2.5 text-[14px]/[1.3] transition-colors duration-150"
          :class="modelValue.genre === g.genre ? 'border-af-chocolat bg-af-surface font-semibold text-af-encre' : 'border-af-bordure text-af-corps hover:border-af-encre'"
          @click="choisirGenre(g.genre)"
        >
          <font-awesome-icon :icon="g.icone" class="text-af-chocolat" />
          {{ t(g.cle) }}
        </button>
      </div>

      <FilEditeurCercle
        v-if="edition !== undefined"
        :amis="amis"
        :cercle="edition"
        @fini="apresCercle"
        @supprime="apresSuppression"
      />
      <template v-else>
        <p v-if="chargement" class="text-[13px]/[1.4] text-af-atone">{{ t('commun.etats.chargement') }}</p>
        <p v-else-if="!amis.length" class="text-[13px]/[1.4] text-af-atone">{{ t('accueil.audience.aucun_ami') }}</p>
        <template v-else>
          <div>
            <p class="mb-2 text-[12px]/[1.4] font-bold tracking-wide text-af-atone uppercase">{{ t('accueil.audience.cercles') }}</p>
            <div class="flex flex-wrap gap-2">
              <span v-for="c in cercles" :key="c.id" class="inline-flex items-center rounded-full border" :class="modelValue.cercles.includes(c.id) ? 'border-af-chocolat bg-af-surface' : 'border-af-bordure'">
                <button
                  type="button"
                  :aria-pressed="modelValue.cercles.includes(c.id)"
                  class="flex items-center gap-1.5 py-1 ps-3 pe-2 text-[14px]/[1.3] text-af-encre"
                  @click="basculer('cercles', c.id)"
                >
                  {{ c.nom }}
                  <span class="text-[12px] text-af-atone tabular-nums">{{ c.membres.length }}</span>
                </button>
                <button
                  type="button"
                  class="grid size-7 place-items-center rounded-full text-[12px] text-af-atone hover:text-af-chocolat"
                  :aria-label="t('accueil.audience.cercle.modifier', { nom: c.nom })"
                  @click="edition = c"
                >
                  <font-awesome-icon icon="fa-solid fa-pen" />
                </button>
              </span>
              <button
                type="button"
                class="inline-flex items-center gap-1.5 rounded-full border border-dashed border-af-encre px-3 py-1 text-[14px]/[1.3] text-af-encre"
                @click="edition = null"
              >
                <font-awesome-icon icon="fa-solid fa-plus" class="text-[12px]" />
                {{ t('accueil.audience.nouveau') }}
              </button>
            </div>
          </div>
          <div>
            <p class="mb-2 text-[12px]/[1.4] font-bold tracking-wide text-af-atone uppercase">{{ t('accueil.audience.personnes') }}</p>
            <div class="flex max-h-44 flex-wrap gap-2 overflow-y-auto">
              <button
                v-for="a in amis"
                :key="a.id"
                type="button"
                :aria-pressed="modelValue.personnes.includes(a.id)"
                class="flex items-center gap-2 rounded-full border py-1 ps-1 pe-3 text-[14px]/[1.3] transition-colors duration-150"
                :class="modelValue.personnes.includes(a.id) ? 'border-af-chocolat bg-af-surface text-af-encre' : 'border-af-bordure text-af-corps'"
                @click="basculer('personnes', a.id)"
              >
                <AfricansAvatar :nom="nomDe(a)" :src="a.photo_url" :taille="24" />
                {{ nomDe(a) }}
              </button>
            </div>
          </div>
        </template>
        <button
          v-if="modelValue.genre === 'choix'"
          type="button"
          class="self-start rounded border border-af-encre px-4 py-1.5 text-[14px]/[1.4] font-semibold text-af-encre"
          @click="replier"
        >
          {{ t('accueil.audience.c_est_bon') }}
        </button>
      </template>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { Ami, Audience, ChoixAudience, Cercle } from '~/composables/usePublications'

const props = defineProps<{ modelValue: ChoixAudience }>()
const emit = defineEmits<{ 'update:modelValue': [a: ChoixAudience] }>()

const SIMPLES: { genre: Audience, cle: string, icone: string }[] = [
  { genre: 'public', cle: 'accueil.audience.public', icone: 'fa-solid fa-earth-africa' },
  { genre: 'amis', cle: 'accueil.audience.amis', icone: 'fa-solid fa-user-group' },
  { genre: 'moi', cle: 'accueil.audience.moi', icone: 'fa-solid fa-lock' },
]

const { t } = useI18n()
const { amis: chargerAmis, cercles: chargerCercles } = usePublications()

const pastille = ref<HTMLButtonElement | null>(null)
const ouvert = ref(false)
const chargement = ref(false)
const amis = ref<Ami[]>([])
const cercles = ref<Cercle[]>([])
/** `undefined` : pas d'édition ; `null` : nouveau cercle ; sinon le cercle modifié. */
const edition = ref<Cercle | null | undefined>(undefined)

const nomDe = (a: Ami) => [a.prenom, a.nom].filter(Boolean).join(' ')

const libelle = computed(() => {
  const a = props.modelValue
  if (a.genre !== 'choix') return t(`accueil.audience.${a.genre}`)
  const noms = [
    ...a.cercles.map((id) => cercles.value.find((c) => c.id === id)?.nom),
    ...a.personnes.map((id) => { const x = amis.value.find((y) => y.id === id); return x ? nomDe(x) : undefined }),
  ].filter(Boolean)
  return noms.join(', ') || t('accueil.audience.choisir')
})
const icone = computed(() =>
  props.modelValue.genre === 'public' ? 'fa-solid fa-earth-africa' : props.modelValue.genre === 'moi' ? 'fa-solid fa-lock' : 'fa-solid fa-user-group')

async function charger() {
  chargement.value = true
  try {
    const [a, c] = await Promise.all([chargerAmis(''), chargerCercles()])
    amis.value = a
    cercles.value = c
    // Un cercle supprimé ou un ami parti depuis le dernier choix : on l'oublie.
    const m = props.modelValue
    if (m.genre === 'choix') {
      const garde = { ...m, cercles: m.cercles.filter((id) => c.some((x) => x.id === id)), personnes: m.personnes.filter((id) => a.some((x) => x.id === id)) }
      emit('update:modelValue', garde.cercles.length + garde.personnes.length ? garde : { genre: 'public', cercles: [], personnes: [] })
    }
  }
  catch { /* la pastille reste utilisable pour Public, Mes amis, Moi seul */ }
  finally {
    chargement.value = false
  }
}

// Les noms du dernier choix « personnes choisies » s'affichent dès l'ouverture.
onMounted(() => { if (props.modelValue.genre === 'choix') charger() })

function basculerPanneau() {
  ouvert.value = !ouvert.value
  if (ouvert.value && !amis.value.length) charger()
}

function replier() {
  ouvert.value = false
  edition.value = undefined
  nextTick(() => pastille.value?.focus())
}

function echap(e: KeyboardEvent) {
  if (!ouvert.value) return
  // Échap replie le panneau sans fermer la fenêtre.
  e.preventDefault()
  e.stopPropagation()
  replier()
}

function choisirGenre(genre: Audience) {
  emit('update:modelValue', { genre, cercles: [], personnes: [] })
  replier()
}

function basculer(liste: 'cercles' | 'personnes', id: string) {
  const a = { ...props.modelValue, cercles: [...props.modelValue.cercles], personnes: [...props.modelValue.personnes] }
  if (a.genre !== 'choix') { a.cercles = []; a.personnes = [] }
  const l = a[liste]
  const i = l.indexOf(id)
  if (i >= 0) l.splice(i, 1)
  else l.push(id)
  a.genre = a.cercles.length + a.personnes.length ? 'choix' : 'public'
  emit('update:modelValue', a)
}

async function apresCercle(id: string | null) {
  edition.value = undefined
  if (!id) return
  cercles.value = await chargerCercles().catch(() => cercles.value)
  if (!props.modelValue.cercles.includes(id)) basculer('cercles', id)
}

function apresSuppression(id: string) {
  edition.value = undefined
  cercles.value = cercles.value.filter((c) => c.id !== id)
  if (props.modelValue.cercles.includes(id)) basculer('cercles', id)
}
</script>
