<template>
  <!-- Pied de la colonne de gauche (maquette du fil v2, § 1.3 d) : deux cases,
       « À propos d'AfricanS » et « Nos partenaires ». Elles ouvrent la même
       fenêtre ; la seconde y descend tout droit à la vitrine des partenaires. -->
  <nav class="grid grid-cols-2 gap-2 border-t border-af-bordure px-1 pt-3.5" aria-label="AfricanS">
    <button type="button" :class="CASE" @click="ouvrirAPropos('haut')">
      <span :class="ICONE"><img src="/icons/app/favicon-96x96.png" alt="" class="size-8"></span>
      <span class="grid text-[13px]/[1.2] font-bold text-af-encre">{{ t('coquille.pied_colonne.a_propos') }}<small class="text-[12px] font-semibold text-af-atone">{{ t('coquille.pied_colonne.d_africans') }}</small></span>
    </button>
    <button type="button" :class="CASE" @click="ouvrirAPropos('partenaires')">
      <span :class="ICONE">
        <svg viewBox="0 0 32 32" class="size-[26px]" aria-hidden="true"><circle cx="12.5" cy="16" r="7.5" fill="none" stroke="#A74916" stroke-width="2.4" /><circle cx="19.5" cy="16" r="7.5" fill="none" stroke="#FF8746" stroke-width="2.4" /><path d="M12.5 8.5a7.5 7.5 0 0 1 0 15" fill="none" stroke="#A74916" stroke-width="2.4" stroke-dasharray="0 11.8 12" /></svg>
      </span>
      <span class="grid text-[13px]/[1.2] font-bold text-af-encre">{{ t('coquille.pied_colonne.nos') }}<small class="text-[12px] font-semibold text-af-atone">{{ t('coquille.pied_colonne.partenaires') }}</small></span>
    </button>
    <AfricansFenetreAPropos />
  </nav>
</template>

<script setup lang="ts">
const { t } = useI18n()
const { ouvrirAPropos } = useAPropos()

const CASE = 'flex min-w-0 items-center gap-2.5 rounded-lg py-1.5 ps-1.5 pe-2 text-start transition-colors duration-150 ease-out hover:bg-af-surface focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat'
const ICONE = 'grid size-[38px] shrink-0 place-items-center overflow-hidden rounded-full border border-af-bordure bg-af-surface'
</script>
