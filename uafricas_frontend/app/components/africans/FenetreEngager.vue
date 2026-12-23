<script setup lang="ts">
/**
 * « S'engager » (note, partie 4), dessinée comme la fenêtre de la maquette du
 * fil v2 : « Le cœur d'AfricanS », huit façons en tuiles à disque teinté et
 * pictogramme dessiné, pied « Vous représentez une organisation ? ». Chaque
 * façon mène à un formulaire ou à une page qui existe ; les noms des
 * applications viennent du menu (décision n° 14).
 */
import { MODULES_AFRICANS, type SousModuleAfricans } from '~/utils/navigation-modules'
import { useFormulaireFil } from '~/utils/formulairesFil'
import { useUserStore } from '~/stores/user'

const { t } = useI18n()
const { engagerOuvert } = useEngager()

const APPLICATIONS = new Map<string, SousModuleAfricans>(
  MODULES_AFRICANS.flatMap(m => m.items).map(a => [a.id, a]),
)

/** Façons de la maquette (ENGAGEMENTS), avec leur dessin. */
const FACONS: Array<{ id: string, app: string, vers: string, icone: string }> = [
  { id: 'expertise', app: 'diapertise', vers: '/afrodiapertise/offrir', icone: 'mentor' },
  { id: 'financer', app: 'africans_international', vers: '/financer-projet', icone: 'nid' },
  { id: 'innovation', app: 'dix_projets', vers: '/africanphonie', icone: 'decouvrir' },
  { id: 'idee', app: 'ideaforces', vers: '/universite/gouvernance/ideaforces?proposer=1', icone: 'apprendre' },
  { id: 'initiative', app: 'africans_international', vers: '/initiatives', icone: 'atelier' },
  { id: 'langue', app: 'afrolang', vers: '/afrolang', icone: 'langues' },
  { id: 'mission', app: 'sabbafrica', vers: '/afrodiapertise/conges', icone: 'cercle' },
  { id: 'pratique', app: 'goodways', vers: '/universite/gouvernance/goodways?proposer=1', icone: 'alliances' },
]
const TEINTES = ['#F3E1D3', '#F8EBCB', '#DDEBDA', '#DFE0EE', '#FBE3D5', '#EAD3BF']

const fenetre = ref<HTMLDialogElement | null>(null)
const idTitre = useId()
const TRAIT = 'fill-none stroke-current [stroke-linecap:round] [stroke-linejoin:round] [stroke-width:1.7]'

const fermer = () => fenetre.value?.close()
const { ouvrirFormulaire } = useFormulaireFil()
const userStore = useUserStore()
/** L'idée et le bon geste s'écrivent dans le formulaire du fil ; le reste mène à sa page. */
const aller = async (vers: string, id?: string) => {
  fermer()
  if ((id === 'idee' || id === 'pratique') && userStore.isAuthenticated) return ouvrirFormulaire(id)
  await navigateTo(vers)
}

watch(engagerOuvert, (ouvert) => {
  const d = fenetre.value
  if (!d) return
  if (!ouvert) { if (d.open) d.close(); return }
  if (!d.open) d.showModal()
  d.scrollTop = 0
})
onMounted(() => { if (engagerOuvert.value) fenetre.value?.showModal() })
</script>

<template>
  <Teleport to="body">
    <dialog
      ref="fenetre"
      class="m-auto max-h-[calc(100dvh-32px)] w-[min(720px,calc(100vw-24px))] max-w-none overflow-y-auto overscroll-contain rounded-lg bg-af-surface p-0 text-af-corps shadow-md backdrop:bg-af-encre/45 focus:outline-none"
      :aria-labelledby="idTitre"
      @click.self="fermer"
      @close="engagerOuvert = false"
    >
      <header class="flex items-start justify-between gap-4 border-b border-af-bordure px-[18px] pb-[18px] pt-[26px] md:px-7">
        <div class="min-w-0">
          <p class="mb-1 text-[12px] font-bold uppercase tracking-[.08em] text-af-chocolat">{{ t('menu.engager.sur') }}</p>
          <h2 :id="idTitre" class="mb-2 text-[26px]/[1.1] text-af-encre md:text-[32px]/[1.1]">{{ t('menu.engager.titre') }}</h2>
          <p class="max-w-[50ch] text-[16px]/[1.5] text-af-corps">{{ t('menu.engager.chapeau') }}</p>
        </div>
        <button type="button" class="grid size-10 shrink-0 place-items-center rounded-full border border-af-bordure text-af-encre transition-colors duration-150 ease-out hover:border-af-chocolat hover:text-af-chocolat" :aria-label="t('commun.actions.fermer')" @click="fermer">
          <svg viewBox="0 0 24 24" :class="TRAIT" class="size-5" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
        </button>
      </header>

      <ul class="grid gap-3 p-4 sm:grid-cols-2 md:px-7 md:py-5">
        <li v-for="(f, i) in FACONS" :key="f.id">
          <button
            type="button"
            class="group flex h-full w-full items-start gap-3.5 rounded-lg border border-af-bordure bg-af-surface p-4 text-start transition-colors duration-150 ease-out hover:border-af-chocolat"
            @click="aller(f.vers, f.id)"
          >
            <span class="grid size-12 shrink-0 place-items-center rounded-full" :style="{ background: TEINTES[i % TEINTES.length] }">
              <FilIcone :nom="f.icone" class="size-[30px]" />
            </span>
            <span class="grid min-w-0 gap-[3px]">
              <small class="text-[12px] font-semibold text-af-atone">{{ t(`${APPLICATIONS.get(f.app)?.cle}.label`) }}</small>
              <b class="text-[17px]/[1.25] font-bold text-af-encre">{{ t(`menu.engager.facons.${f.id}.titre`) }}</b>
              <span class="text-[14px]/[1.45] text-af-corps">{{ t(`menu.engager.facons.${f.id}.texte`) }}</span>
              <em class="mt-1.5 text-[14px] font-bold not-italic text-af-chocolat group-hover:underline">
                {{ t(`menu.engager.facons.${f.id}.geste`) }}
                <span aria-hidden="true" class="inline-block rtl:-scale-x-100">→</span>
              </em>
            </span>
          </button>
        </li>
      </ul>

      <footer class="flex flex-wrap items-center justify-between gap-3 border-t border-af-bordure bg-af-fond px-[18px] pb-[22px] pt-4 md:px-7">
        <p class="font-semibold text-af-encre">
          {{ t('menu.engager.organisation') }}
          <small class="block text-[13px] font-normal text-af-atone">{{ t('menu.engager.organisation_aide') }}</small>
        </p>
        <button type="button" class="min-h-[42px] rounded-lg bg-af-chocolat px-[18px] font-bold text-af-surface transition-colors duration-150 ease-out hover:bg-af-chocolat-fonce" @click="aller('/devenir-partenaire')">
          {{ t('menu.engager.partenaire') }}
        </button>
      </footer>
    </dialog>
  </Teleport>
</template>
