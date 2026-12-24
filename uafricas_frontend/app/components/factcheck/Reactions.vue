<script setup lang="ts">
/** « Votre réaction ? » : six des douze animaux, les mêmes que dans le fil. */
import type { Animal } from '~/utils/reactionsFil'

const props = defineProps<{ sujet: string, sansTitre?: boolean }>()
const CHOIX: Animal[] = ['bravo', 'fierte', 'jadore', 'emerveille', 'rire', 'bizarre']
const { poser, retirer } = useReactions()
const { exigerCompte } = useContexteFactcheck()
const mien = ref<Animal | null>(null)
const echec = ref(false)

async function reagir(a: Animal) {
  if (!exigerCompte()) return
  const avant = mien.value
  mien.value = avant === a ? null : a
  echec.value = false
  const cible = { type: 'factcheck', id: props.sujet }
  try { mien.value = (await (avant === a ? retirer(cible) : poser(cible, a))).mien }
  catch { mien.value = avant; echec.value = true }
}
</script>

<template>
  <div>
    <div class="mx-auto flex w-full max-w-[1240px] flex-wrap items-center gap-x-4 gap-y-2" :class="sansTitre ? '' : 'px-4'">
      <strong v-if="!sansTitre" class="font-(family-name:--font-af-titre) text-[21px] font-normal">{{ $t('factcheck.reaction.titre') }}</strong>
      <div class="flex flex-wrap gap-1" role="group" :aria-label="$t('factcheck.reaction.titre')">
        <button
          v-for="a in CHOIX" :key="a" type="button" :aria-pressed="mien === a" class="flex w-[88px] flex-col items-center gap-0.5 rounded-lg border-2 px-1 py-1.5 text-center text-[14px]/[1.2] font-bold transition-colors duration-150"
          :class="mien === a ? 'border-af-chocolat bg-af-sable-fonce' : 'border-transparent hover:bg-af-fond'" @click="reagir(a)"
        ><FilAnimal :nom="a" :taille="40" />{{ $t(`factcheck.reaction.${a}`) }}</button>
      </div>
      <p v-if="echec" class="text-[15px] font-semibold text-af-faux" role="alert">{{ $t('factcheck.commun.erreur') }}</p>
    </div>
  </div>
</template>
