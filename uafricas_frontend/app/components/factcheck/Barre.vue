<script setup lang="ts">
/** Barre de l'application, sous celle du site : le nom, sa présentation et quatre portes. */
const { vue, aller } = useEcranFactcheck()
defineEmits<{ lancer: [] }>()
const presentation = ref(false)

const versChoisir = () => aller({ vue: 'pays', jeu: null })
const versJouer = () => aller({ vue: 'jeu', jeu: 'pagne' })
const versListe = () => aller({ vue: 'liste', jeu: null })
const lien = (actif: boolean) => ['min-h-11 shrink-0 rounded-lg px-3 text-[16px] font-bold transition-colors duration-150 md:px-4 md:text-[17px]', actif ? 'bg-af-sable-fonce text-af-encre' : 'text-af-encre hover:bg-af-fond']
</script>

<template>
  <div class="border-b border-af-bordure bg-af-surface">
    <div class="mx-auto flex w-full max-w-[1240px] flex-wrap items-center gap-x-6 gap-y-1 px-4 py-2">
      <NuxtLink :to="URL_FACTCHECK" class="inline-flex min-h-11 items-center font-(family-name:--font-af-titre) text-[24px]/[1.2] md:text-[28px]/[1.2]" dir="ltr">
        <span class="text-af-vert">Afro</span><span class="text-af-chocolat">factcheck</span>
      </NuxtLink>
      <button type="button" class="inline-flex min-h-11 items-center gap-2 text-[16px] text-af-chocolat underline underline-offset-4 hover:text-af-encre" @click="presentation = true">
        <font-awesome-icon icon="fa-solid fa-circle-question" />
        {{ $t('universite.gouvernance.factcheck.aide') }}
      </button>
      <nav :aria-label="$t('factcheck.nav.nom')" class="-mx-1 flex max-w-full items-center gap-1 overflow-x-auto px-1 py-1 md:ms-auto">
        <button type="button" :class="lien(vue === 'pays')" @click="versChoisir">{{ $t('factcheck.nav.choisir') }}</button>
        <button type="button" :class="lien(vue === 'jeu')" @click="versJouer">{{ $t('factcheck.nav.jouer') }}</button>
        <button type="button" :class="lien(vue === 'liste')" @click="versListe">{{ $t('factcheck.nav.sujets') }}</button>
        <button type="button" class="ms-1 min-h-11 shrink-0 rounded-lg bg-af-or px-3 text-[16px] font-bold text-af-encre transition-colors duration-150 hover:bg-af-orange md:px-4 md:text-[17px]" @click="$emit('lancer')">
          {{ $t('factcheck.nav.lancer') }}
        </button>
      </nav>
    </div>
    <FactcheckDecouverte v-model="presentation" />
  </div>
</template>
