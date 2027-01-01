<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="Rootstree"
    :sous-titre="t('arbre.decouverte.sous_titre')"
    icone="fa-solid fa-sitemap"
    :nombre-etapes="ETAPES.length"
    :mascotte="false"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <div v-if="ETAPES[etape]" class="flex flex-col gap-4">
        <!-- L'essentiel, sur le premier écran seulement -->
        <div v-if="etape === 0" class="text-center">
          <h3 v-if="neuf('accroche')" class="font-(family-name:--font-af-titre) text-[26px]/[1.15] font-normal text-af-encre">
            {{ t('arbre.decouverte.neuf.accroche') }}
            <span class="block text-af-chocolat">{{ t('arbre.decouverte.neuf.accroche_suite') }}</span>
          </h3>
          <p class="mt-2 text-[15px]/[1.5] text-af-corps">
            <template v-if="neuf('phrase')">{{ t('arbre.decouverte.neuf.phrase') }}</template>
            <i18n-t v-else scope="global" keypath="arbre.decouverte.intro" tag="span">
              <template #marque><strong class="font-bold text-af-encre">Rootstree</strong></template>
              <template #memoire><strong class="font-bold text-af-encre">{{ t('arbre.decouverte.intro_memoire') }}</strong></template>
            </i18n-t>
          </p>
        </div>

        <img
          :src="ETAPES[etape]!.image"
          alt=""
          width="640"
          height="440"
          class="aspect-[640/440] w-full rounded-2xl object-cover"
        />

        <div aria-live="polite">
          <h3 class="font-(family-name:--font-af-titre) text-[22px]/[1.2] font-normal text-af-chocolat">{{ ETAPES[etape]!.titre }}</h3>
          <p class="mt-1 text-[15px]/[1.5] text-af-corps">{{ ETAPES[etape]!.texte }}</p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/**
 * « C'est quoi Rootstree ? » : une accroche, puis quatre temps en images, il se
 * plante, il remonte, il rapproche, il se transmet.
 *
 * Les textes neufs (`arbre.decouverte.neuf.*`) existent en fr, en, es, pt et ar.
 * Ailleurs, on garde les textes d'origine, déjà traduits, plutôt que de retomber
 * sur le français. Les dessins ne portent aucun mot : ils servent partout.
 */
import planter from '~/assets/arbre/decouverte-1.svg?url'
import remonter from '~/assets/arbre/decouverte-2.svg?url'
import rapprocher from '~/assets/arbre/decouverte-3.svg?url'
import transmettre from '~/assets/arbre/decouverte-4.svg?url'

defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

const { t, te, locale } = useI18n()

/** Ce texte neuf existe-t-il dans la langue du membre, sans passer par le repli ? */
const neuf = (cle: string) => te(`arbre.decouverte.neuf.${cle}`, locale.value)
const dire = (cle: string, origine: string) => t(neuf(cle) ? `arbre.decouverte.neuf.${cle}` : `arbre.decouverte.${origine}`)

const ETAPES = computed(() => [
  { image: planter, titre: dire('planter', 'fonctions.construire_titre'), texte: dire('planter_texte', 'fonctions.construire_texte') },
  { image: remonter, titre: dire('remonter', 'fonctions.photos_titre'), texte: dire('remonter_texte', 'fonctions.photos_texte') },
  { image: rapprocher, titre: dire('rapprocher', 'fonctions.correspondances_titre'), texte: dire('rapprocher_texte', 'fonctions.correspondances_texte') },
  { image: transmettre, titre: dire('transmettre', 'objectif_titre'), texte: dire('transmettre_texte', 'objectif') },
])
</script>
