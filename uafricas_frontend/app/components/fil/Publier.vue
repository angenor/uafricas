<template>
  <!-- « Qu'avez-vous à partager ? » puis une rangée d'actions. Une publication
       libre s'écrit ici ; les autres envois ouvrent le formulaire qui existe
       déjà dans leur application (étape 3). -->
  <section class="rounded-lg border border-af-bordure bg-af-surface p-4">
    <div class="flex items-center gap-3">
      <AfricansAvatar :nom="nom" :src="photo" :taille="44" />
      <button
        type="button"
        class="min-h-11 flex-1 rounded-full border border-af-bordure px-4 text-start text-[16px]/[1.4] text-af-atone transition-colors duration-150 hover:border-af-encre"
        @click="emit('ecrire', [])"
      >
        {{ t('accueil.publier.case') }}
      </button>
    </div>

    <div role="group" :aria-label="t('accueil.publier.actions_label')" class="mt-3 grid grid-cols-4 gap-1 border-t border-af-bordure pt-3 lg:flex lg:flex-wrap">
      <label class="flex cursor-pointer flex-col items-center gap-1 rounded px-1 py-2 text-center text-[13px]/[1.2] text-af-encre hover:bg-af-fond focus-within:outline-2 focus-within:outline-af-chocolat lg:flex-row lg:gap-2 lg:px-3 lg:text-[14px]">
        <font-awesome-icon icon="fa-solid fa-photo-film" class="text-lg text-af-chocolat lg:text-base" />
        <span>{{ t('accueil.publier.photo') }}<span class="ms-1 hidden lg:inline">{{ t('accueil.publier.photo_detail') }}</span></span>
        <input type="file" accept="image/jpeg,image/png,image/webp,video/*" multiple class="sr-only" @change="choisir">
      </label>
      <template v-for="(a, i) in VISIBLES" :key="a.cle">
        <button
          v-if="a.evenement"
          type="button"
          class="flex-col items-center gap-1 rounded px-1 py-2 text-center text-[13px]/[1.2] text-af-encre hover:bg-af-fond lg:flex-row lg:gap-2 lg:px-3 lg:text-[14px]"
          :class="i < 2 ? 'flex' : 'hidden lg:flex'"
          @click="emit(a.evenement)"
        >
          <font-awesome-icon :icon="a.icone" class="text-lg text-af-chocolat lg:text-base" />
          <span>{{ t(`accueil.publier.envois.${a.cle}`) }}</span>
        </button>
        <NuxtLink
          v-else
          :to="a.vers"
          class="flex-col items-center gap-1 rounded px-1 py-2 text-center text-[13px]/[1.2] text-af-encre hover:bg-af-fond lg:flex-row lg:gap-2 lg:px-3 lg:text-[14px]"
          :class="i < 2 ? 'flex' : 'hidden lg:flex'"
        >
          <font-awesome-icon :icon="a.icone" class="text-lg text-af-chocolat lg:text-base" />
          <span>{{ t(`accueil.publier.envois.${a.cle}`) }}</span>
        </NuxtLink>
      </template>
      <button
        type="button"
        :aria-expanded="tout"
        :aria-controls="idSuite"
        class="flex flex-col items-center gap-1 rounded px-1 py-2 text-center text-[13px]/[1.2] text-af-encre hover:bg-af-fond lg:ms-auto lg:flex-row lg:gap-2 lg:px-3 lg:text-[14px]"
        @click="tout = !tout"
      >
        <font-awesome-icon :icon="tout ? 'fa-solid fa-minus' : 'fa-solid fa-plus'" class="text-lg text-af-chocolat lg:text-base" />
        <span>{{ tout ? t('accueil.publier.moins') : t('accueil.publier.plus') }}</span>
      </button>
    </div>

    <ul v-if="tout" :id="idSuite" class="mt-2 grid grid-cols-1 gap-1 sm:grid-cols-2">
      <!-- Proverbe est déjà dans la rangée sur ordinateur : rien ne paraît deux fois. -->
      <li v-for="(a, i) in suite" :key="a.cle" :class="i === 0 ? 'lg:hidden' : ''">
        <component
          :is="a.evenement ? 'button' : NuxtLink"
          v-bind="a.evenement ? { type: 'button' } : { to: a.vers }"
          class="flex w-full items-center gap-3 rounded px-3 py-2 text-start hover:bg-af-fond"
          @click="a.evenement && emit(a.evenement)"
        >
          <font-awesome-icon :icon="a.icone" class="w-5 text-af-chocolat" />
          <span class="min-w-0">
            <span class="block text-[14px]/[1.3] font-semibold text-af-encre">{{ t(`accueil.publier.envois.${a.cle}`) }}</span>
            <span class="block text-[12px]/[1.3] text-af-atone">{{ nomApplication(a.application) }}</span>
          </span>
        </component>
      </li>
    </ul>
  </section>
</template>

<script setup lang="ts">
import { NuxtLink } from '#components'
import { MODULES_AFRICANS } from '~/utils/navigation-modules'

interface Envoi {
  cle: string
  icone: string
  application: string
  vers?: string
  evenement?: 'proverbe'
}

/**
 * Les envois vers une application : leur formulaire existe déjà, on y mène.
 * Les questionnaires question par question de la maquette (et le conte, la
 * question à un aîné, qui n'ont pas de formulaire membre) viendront plus tard.
 */
const ENVOIS: Envoi[] = [
  { cle: 'lieu', icone: 'fa-solid fa-location-dot', application: 'afripulse', vers: '/afripulse/contribuer' },
  { cle: 'annonce', icone: 'fa-solid fa-store', application: 'afrozmarket', vers: '/marche-africain/annonces?publier=1' },
  { cle: 'proverbe', icone: 'fa-solid fa-quote-left', application: 'codimoi', evenement: 'proverbe' },
  { cle: 'evenement', icone: 'fa-solid fa-calendar-days', application: 'africalive', vers: '/evenements/liste?proposer=1' },
  { cle: 'recette', icone: 'fa-solid fa-utensils', application: 'afripulse', vers: '/afripulse/contribuer' },
  { cle: 'mot', icone: 'fa-solid fa-language', application: 'afrolang', vers: '/afrolang/lexique?proposer=1' },
  { cle: 'idee', icone: 'fa-solid fa-lightbulb', application: 'ideaforces', vers: '/universite/gouvernance/ideaforces?proposer=1' },
  { cle: 'verite', icone: 'fa-solid fa-scale-balanced', application: 'factcheck', vers: '/universite/gouvernance/factcheck?proposer=1' },
  { cle: 'pratique', icone: 'fa-solid fa-thumbs-up', application: 'goodways', vers: '/universite/gouvernance/goodways?proposer=1' },
  { cle: 'initiative', icone: 'fa-solid fa-globe', application: 'africans_international', vers: '/africantives?publier=1' },
  { cle: 'video', icone: 'fa-solid fa-video', application: 'africalive', vers: '/evenements/videos?publier=1' },
]
/** Dans la rangée : Lieu et Vendre ou acheter partout, Proverbe en plus sur ordinateur (une ligne). */
const VISIBLES = ENVOIS.slice(0, 3)

const emit = defineEmits<{ ecrire: [fichiers: File[]], proverbe: [] }>()

const { t, te } = useI18n()
const userStore = useUserStore()
const idSuite = useId()
const tout = ref(false)

const nom = computed(() => userStore.fullName || userStore.displayName || t('accueil.publier.vous'))
const photo = computed(() => userStore.user?.photo_url ?? null)
// « Plus » montre ce qui n'est pas dans la rangée (Proverbe de moins sur ordinateur).
const suite = computed(() => ENVOIS.slice(2))

const nomApplication = (id: string) => {
  const a = MODULES_AFRICANS.flatMap((m) => m.items).find((x) => x.id === id)
  return a ? (te(`${a.cle}.label`) ? t(`${a.cle}.label`) : a.label) : ''
}

function choisir(e: Event) {
  const champ = e.target as HTMLInputElement
  const fichiers = [...(champ.files ?? [])]
  champ.value = ''
  if (fichiers.length) emit('ecrire', fichiers)
}
</script>
