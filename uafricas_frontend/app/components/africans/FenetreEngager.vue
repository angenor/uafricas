<script setup lang="ts">
/**
 * « S'engager » (note, partie 4) : comment donner de son temps, de son savoir,
 * de son réseau. Chaque façon mène à un formulaire ou à une page qui existe ;
 * les noms et icônes des applications viennent du menu (décision n° 14).
 */
import { MODULES_AFRICANS, type SousModuleAfricans } from '~/utils/navigation-modules'

const { t } = useI18n()
const { engagerOuvert } = useEngager()

const APPLICATIONS = new Map<string, SousModuleAfricans>(
  MODULES_AFRICANS.flatMap(m => m.items).map(a => [a.id, a]),
)

const FACONS: Array<{ id: string, app: string, vers: string }> = [
  { id: 'expertise', app: 'diapertise', vers: '/devenir-expert' },
  { id: 'financer', app: 'africans_international', vers: '/financer-projet' },
  { id: 'innovation', app: 'dix_projets', vers: '/africanphonie' },
  { id: 'idee', app: 'ideaforces', vers: '/universite/gouvernance/ideaforces?proposer=1' },
  { id: 'initiative', app: 'africans_international', vers: '/initiatives' },
  { id: 'langue', app: 'afrolang', vers: '/afrolang' },
  { id: 'mission', app: 'sabbafrica', vers: '/echanges-sabbatiques' },
  { id: 'pratique', app: 'goodways', vers: '/universite/gouvernance/goodways?proposer=1' },
]

const aller = async (vers: string) => {
  engagerOuvert.value = false
  await navigateTo(vers)
}
</script>

<template>
  <AfricansModale v-model="engagerOuvert" :titre="t('menu.engager.titre')" :sous-titre="t('menu.engager.chapeau')" taille="large">
    <ul class="grid gap-2 sm:grid-cols-2">
      <li v-for="f in FACONS" :key="f.id">
        <button
          type="button"
          class="group flex h-full w-full items-start gap-3 rounded border border-af-bordure bg-af-surface p-3 text-start transition-colors duration-150 hover:border-af-chocolat"
          @click="aller(f.vers)"
        >
          <span class="grid size-11 shrink-0 place-items-center rounded-full bg-af-fond text-af-chocolat transition-colors duration-150 group-hover:bg-af-chocolat group-hover:text-af-surface">
            <AfricansIconeMenu :nom="APPLICATIONS.get(f.app)?.icone ?? 'heart'" class="size-5" />
          </span>
          <span class="min-w-0 flex-1">
            <small class="block text-[12px] text-af-atone">{{ t(`${APPLICATIONS.get(f.app)?.cle}.label`) }}</small>
            <b class="block text-[15px]/[1.3] font-semibold text-af-encre">{{ t(`menu.engager.facons.${f.id}.titre`) }}</b>
            <span class="mt-0.5 block text-[13px]/[1.4] text-af-corps">{{ t(`menu.engager.facons.${f.id}.texte`) }}</span>
            <em class="mt-1 block text-[13px] font-semibold not-italic text-af-chocolat group-hover:underline">
              {{ t(`menu.engager.facons.${f.id}.geste`) }}
              <span aria-hidden="true" class="inline-block rtl:-scale-x-100">→</span>
            </em>
          </span>
        </button>
      </li>
    </ul>
    <div class="mt-5 flex flex-wrap items-center justify-between gap-3 border-t border-af-bordure pt-4">
      <p class="text-[14px]/[1.4] font-semibold text-af-encre">
        {{ t('menu.engager.organisation') }}
        <small class="block font-normal text-af-atone">{{ t('menu.engager.organisation_aide') }}</small>
      </p>
      <button type="button" class="rounded bg-af-chocolat px-4 py-2 text-[14px] font-semibold text-af-surface hover:bg-af-encre" @click="aller('/devenir-partenaire')">
        {{ t('menu.engager.partenaire') }}
      </button>
    </div>
  </AfricansModale>
</template>
