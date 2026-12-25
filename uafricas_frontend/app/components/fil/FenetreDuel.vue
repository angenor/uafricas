<template>
  <AfricansModale :model-value="modelValue" :titre="t('accueil.duel.titre')" :sous-titre="t('accueil.duel.sous_titre')" @update:model-value="$emit('update:modelValue', $event)">
    <form id="form-duel" class="flex flex-col gap-6" @submit.prevent="lancer">
      <fieldset>
        <legend class="mb-3 flex items-center gap-2 text-[15px] font-semibold text-af-encre">
          <span class="grid size-6 place-items-center rounded-full bg-af-encre text-[13px] text-af-surface">1</span>{{ t('accueil.duel.quel_defi') }}
        </legend>
        <div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
          <label
            v-for="d in DEFIS_AFRICANITE"
            :key="d.id"
            class="flex cursor-pointer flex-col items-center gap-1 rounded border px-2 py-3 text-center text-[14px] font-semibold text-af-encre transition-colors duration-150 has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-af-chocolat"
            :class="defi === d.id ? 'border-af-chocolat bg-af-fond' : 'border-af-bordure hover:border-af-chocolat'"
          >
            <input v-model="defi" type="radio" name="defi" :value="d.id" class="sr-only" />
            <FilAnimal :nom="d.animal" :taille="40" />
            {{ t(`accueil.africanite.defis.${d.id}.titre`) }}
          </label>
        </div>
        <p class="mt-2 text-[14px] text-af-atone">{{ t(`accueil.africanite.defis.${defi}.sens`) }}</p>
      </fieldset>

      <fieldset>
        <legend class="mb-3 flex items-center gap-2 text-[15px] font-semibold text-af-encre">
          <span class="grid size-6 place-items-center rounded-full bg-af-encre text-[13px] text-af-surface">2</span>{{ t('accueil.duel.avec_qui') }}
        </legend>
        <div class="flex max-h-44 flex-wrap gap-2 overflow-y-auto">
          <label class="flex cursor-pointer items-center gap-2 rounded-full border py-1 ps-1 pe-3 text-[14px] has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-af-chocolat" :class="ami === 'tous' ? 'border-af-chocolat bg-af-fond font-semibold' : 'border-af-bordure'">
            <input v-model="ami" type="radio" name="ami" value="tous" class="sr-only" />
            <span class="grid size-8 place-items-center rounded-full bg-af-encre text-af-surface"><font-awesome-icon icon="fa-solid fa-users" class="size-3.5" /></span>
            {{ t('accueil.duel.tous') }}
          </label>
          <label
            v-for="a in amis"
            :key="a.id"
            class="flex cursor-pointer items-center gap-2 rounded-full border py-1 ps-1 pe-3 text-[14px] has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-af-chocolat"
            :class="ami === a.id ? 'border-af-chocolat bg-af-fond font-semibold' : 'border-af-bordure'"
          >
            <input v-model="ami" type="radio" name="ami" :value="a.id" class="sr-only" />
            <AfricansAvatar :nom="nomDe(a)" :src="resoudreMedia(a.photo_url)" :taille="32" />
            {{ nomDe(a) }}
          </label>
          <p v-if="!amis.length" class="text-[14px] text-af-atone">{{ t('accueil.duel.aucun_ami') }}</p>
        </div>
      </fieldset>

      <fieldset>
        <legend class="mb-3 flex items-center gap-2 text-[15px] font-semibold text-af-encre">
          <span class="grid size-6 place-items-center rounded-full bg-af-encre text-[13px] text-af-surface">3</span>{{ t('accueil.duel.quel_jour') }}
        </legend>
        <div class="grid gap-2 sm:grid-cols-2">
          <label class="cursor-pointer rounded border p-3 has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-af-chocolat" :class="quandMode === 'accepte' ? 'border-af-chocolat bg-af-fond' : 'border-af-bordure'">
            <input v-model="quandMode" type="radio" name="quand" value="accepte" class="sr-only" />
            <span class="block font-semibold text-af-encre">{{ t('accueil.duel.des_accepte') }}</span>
            <span class="text-[13px] text-af-atone">{{ t('accueil.duel.des_accepte_aide') }}</span>
          </label>
          <label class="cursor-pointer rounded border p-3 has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-af-chocolat" :class="quandMode === 'jour' ? 'border-af-chocolat bg-af-fond' : 'border-af-bordure'">
            <input v-model="quandMode" type="radio" name="quand" value="jour" class="sr-only" />
            <span class="block font-semibold text-af-encre">{{ t('accueil.duel.jour_precis') }}</span>
            <span class="text-[13px] text-af-atone">{{ t('accueil.duel.jour_precis_aide') }}</span>
          </label>
        </div>
        <div v-if="quandMode === 'jour'" class="mt-3 flex flex-wrap gap-3">
          <label class="flex flex-col gap-1 text-[14px] text-af-corps">{{ t('accueil.duel.date') }}
            <input v-model="date" type="date" :min="demain" :max="dansTrenteJours" class="min-h-10 rounded border border-af-bordure bg-af-surface px-2 text-af-encre" />
          </label>
          <label class="flex flex-col gap-1 text-[14px] text-af-corps">{{ t('accueil.duel.heure') }}
            <select v-model="heure" class="min-h-10 rounded border border-af-bordure bg-af-surface px-2 text-af-encre">
              <option v-for="h in HEURES" :key="h" :value="h">{{ formaterHeure(h) }}</option>
            </select>
          </label>
        </div>
        <p class="mt-2 text-[13px] text-af-atone">{{ ami === 'tous' ? t('accueil.duel.note_tous') : t('accueil.duel.note_ami') }}</p>
      </fieldset>

      <label class="flex flex-col gap-1 text-[14px] text-af-corps">{{ t('accueil.duel.mot') }}
        <input v-model="mot" type="text" maxlength="120" :placeholder="t('accueil.duel.mot_placeholder')" class="min-h-11 rounded border border-af-bordure bg-af-surface px-3 text-af-encre" />
      </label>
      <p v-if="erreur" role="alert" class="text-[14px] text-af-faux">{{ erreur }}</p>
    </form>

    <template #actions>
      <p class="me-auto grid gap-0.5 text-[14px] font-semibold text-af-encre">
        {{ resume }}
        <small class="font-normal text-af-atone">{{ t('accueil.duel.regle') }}</small>
      </p>
      <button type="submit" form="form-duel" class="inline-flex min-h-11 shrink-0 items-center rounded bg-af-chocolat px-5 font-semibold text-af-surface transition-colors duration-150 hover:bg-af-encre disabled:cursor-not-allowed disabled:opacity-50" :disabled="!ami || enCours">
        {{ t('accueil.duel.lancer') }}
      </button>
    </template>
  </AfricansModale>
</template>

<script setup lang="ts">
import type { Ami } from '~/composables/usePublications'
import { DEFIS_AFRICANITE, type DefiAfricanite } from '~/utils/defisAfricanite'

/** « Lancer un duel » (maquette v2, partie 6.3) : défi, ami ou tous, jour, mot. */
const props = defineProps<{ modelValue: boolean, defi: DefiAfricanite | null }>()
const emit = defineEmits<{ 'update:modelValue': [boolean], lance: [message: string] }>()

const { t } = useI18n()
const { localeIntl } = useFormatLocale()
const { lancerDuel, resoudreMedia, messageDe } = useAfricanite()
const { amis: chercherAmis } = usePublications()

const HEURES = [8, 10, 12, 14, 16, 18, 20, 21]
const defi = ref<DefiAfricanite>('mode')
const amis = ref<Ami[]>([])
const ami = ref<string>('')
const quandMode = ref<'accepte' | 'jour'>('accepte')
const jourIso = (d: number) => new Date(Date.now() + d * 86_400_000).toISOString().slice(0, 10)
const demain = jourIso(1)
const dansTrenteJours = jourIso(30)
const date = ref(demain)
const heure = ref(18)
const mot = ref('')
const enCours = ref(false)
const erreur = ref('')

const nomDe = (a: Ami) => `${a.prenom ?? ''} ${a.nom ?? ''}`.trim()
const formaterHeure = (h: number) => new Intl.DateTimeFormat(localeIntl.value, { hour: 'numeric' }).format(new Date(2000, 0, 1, h))
const quand = computed<Date | null>(() => {
  if (quandMode.value !== 'jour' || !date.value) return null
  const [a, m, j] = date.value.split('-').map(Number)
  return new Date(a!, m! - 1, j!, heure.value)
})
const nomAmi = computed(() => amis.value.find(a => a.id === ami.value) ? nomDe(amis.value.find(a => a.id === ami.value)!) : '')
const resume = computed(() => {
  if (!ami.value) return t('accueil.duel.choisir_ami')
  const titre = t(`accueil.africanite.defis.${defi.value}.titre`)
  const jour = quand.value
    ? new Intl.DateTimeFormat(localeIntl.value, { weekday: 'long', day: 'numeric', month: 'long', hour: 'numeric' }).format(quand.value)
    : t('accueil.duel.des_accepte').toLowerCase()
  return ami.value === 'tous'
    ? t('accueil.duel.resume_tous', { defi: titre, quand: jour })
    : t('accueil.duel.resume_ami', { nom: nomAmi.value, defi: titre, quand: jour })
})

async function lancer() {
  if (!ami.value || enCours.value) return
  enCours.value = true
  erreur.value = ''
  try {
    await lancerDuel({
      defi: defi.value,
      ami_id: ami.value === 'tous' ? null : ami.value,
      quand: quand.value ? quand.value.toISOString() : null,
      mot: mot.value.trim() || null,
    })
    emit('lance', ami.value === 'tous' ? t('accueil.duel.envoye_tous') : t('accueil.duel.envoye_ami', { nom: nomAmi.value }))
    emit('update:modelValue', false)
  }
  catch (e) {
    erreur.value = messageDe(e, t('accueil.duel.erreur'))
  }
  finally {
    enCours.value = false
  }
}

watch(() => props.modelValue, async (ouvert) => {
  if (!ouvert) return
  defi.value = props.defi ?? 'mode'
  ami.value = ''
  quandMode.value = 'accepte'
  mot.value = ''
  erreur.value = ''
  try { amis.value = await chercherAmis('') }
  catch { amis.value = [] }
})
</script>
