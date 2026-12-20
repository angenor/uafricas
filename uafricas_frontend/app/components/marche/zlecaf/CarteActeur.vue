<script setup lang="ts">
/**
 * Fiche d'un acteur de l'annuaire AfroZmarket : type, nom, pays ou portée
 * continentale, filières, contacts cliquables. L'état n'est montré qu'à son
 * auteur (page « Mes fiches »).
 *
 * Toute fiche publiée dit d'où elle vient : « Vérifiée le … » quand
 * l'organisation l'a inscrite, « Fiche publique » avec sa source quand
 * l'équipe l'a rédigée d'après un site officiel (migration 62).
 */
import { typeActeur, LIBELLES_ETAT, type ActeurAPI } from '~/composables/useZlecaf'

const props = defineProps<{
  acteur: ActeurAPI
  /** Montre l'état et le motif de refus (page de l'auteur). */
  avecEtat?: boolean
  /** Masque le pays (page d'un pays : il est déjà dans le titre). */
  sansPays?: boolean
}>()

const type = computed(() => typeActeur(props.acteur.type_acteur))
const lieu = computed(() => {
  if (props.acteur.portee === 'continental') return 'Toute l’Afrique'
  return [props.acteur.ville, props.sansPays ? null : props.acteur.pays?.nom].filter(Boolean).join(', ')
})
const siteAffiche = computed(() => props.acteur.site_web?.replace(/^https?:\/\//, '').replace(/\/$/, ''))
const telLien = computed(() => props.acteur.telephone?.replace(/[^\d+]/g, ''))

const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const estPublique = computed(() => props.acteur.origine === 'publique')
</script>

<template>
  <article class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-5">
    <div class="flex items-start justify-between gap-3">
      <p class="flex items-center gap-2 text-[12px]/[1.4] font-semibold text-af-atone uppercase">
        <font-awesome-icon :icon="type?.icone ?? 'fa-solid fa-building'" class="size-3.5 text-af-chocolat" />
        {{ type?.libelle }}
      </p>
      <span
        v-if="avecEtat && acteur.etat"
        class="shrink-0 rounded-full border px-2.5 py-0.5 text-[12px]/[1.4] font-semibold"
        :class="acteur.etat === 'publie'
          ? 'border-af-vert text-af-vert'
          : acteur.etat === 'en_attente' ? 'border-af-bordure text-af-atone' : 'border-af-faux text-af-faux'"
      >
        {{ LIBELLES_ETAT[acteur.etat] }}
      </span>
    </div>

    <div>
      <h3 class="text-[18px]/[1.3] text-af-encre">{{ acteur.nom }}</h3>
      <p v-if="lieu" class="mt-1 flex items-center gap-1.5 text-[14px]/[1.4] text-af-atone">
        <font-awesome-icon
          :icon="acteur.portee === 'continental' ? 'fa-solid fa-earth-africa' : 'fa-solid fa-location-dot'"
          class="size-3.5"
        />
        {{ lieu }}
      </p>
    </div>

    <p class="line-clamp-3 text-[14px]/[1.5] text-af-corps">{{ acteur.description }}</p>

    <p v-if="!avecEtat && estPublique" class="flex flex-wrap items-center gap-x-1.5 text-[12px]/[1.4] text-af-atone">
      <font-awesome-icon icon="fa-solid fa-landmark" class="size-3" />
      {{ t('marche.zlecaf.fiche_publique') }}
      <template v-if="acteur.source_url">
        ·
        <a :href="acteur.source_url" target="_blank" rel="noopener noreferrer nofollow" class="underline underline-offset-2 hover:text-af-chocolat">{{ t('marche.zlecaf.source') }}</a>
      </template>
    </p>
    <p v-else-if="!avecEtat && acteur.valide_at" class="flex items-center gap-1.5 text-[12px]/[1.4] font-semibold text-af-vert">
      <font-awesome-icon icon="fa-solid fa-circle-check" class="size-3" />
      {{ t('marche.zlecaf.verifiee_le', { date: formaterDate(acteur.valide_at) }) }}
    </p>

    <ul v-if="acteur.filieres.length" class="flex flex-wrap gap-1.5" aria-label="Filières">
      <li
        v-for="f in acteur.filieres"
        :key="f.id"
        class="rounded-sm bg-af-fond px-2 py-0.5 text-[12px]/[1.4] text-af-corps"
      >
        {{ f.nom }}
      </li>
    </ul>

    <p
      v-if="avecEtat && acteur.etat === 'refuse' && acteur.motif_refus"
      class="rounded border border-af-faux/40 bg-af-fond px-3 py-2 text-[14px]/[1.4] text-af-corps"
    >
      <span class="font-semibold text-af-faux">Motif du refus :</span> {{ acteur.motif_refus }}
    </p>

    <div class="mt-auto flex flex-wrap gap-x-4 gap-y-2 border-t border-af-bordure pt-3 text-[14px]/[1.4]">
      <a v-if="acteur.telephone" :href="`tel:${telLien}`" class="flex items-center gap-1.5 text-af-chocolat hover:underline">
        <font-awesome-icon icon="fa-solid fa-phone" class="size-3.5" />{{ acteur.telephone }}
      </a>
      <a v-if="acteur.email" :href="`mailto:${acteur.email}`" class="flex items-center gap-1.5 text-af-chocolat hover:underline">
        <font-awesome-icon icon="fa-solid fa-envelope" class="size-3.5" />{{ acteur.email }}
      </a>
      <a
        v-if="acteur.site_web"
        :href="acteur.site_web"
        target="_blank"
        rel="noopener noreferrer nofollow"
        class="flex min-w-0 items-center gap-1.5 text-af-chocolat hover:underline"
      >
        <font-awesome-icon icon="fa-solid fa-globe" class="size-3.5 shrink-0" /><span class="truncate">{{ siteAffiche }}</span>
      </a>
    </div>

    <MarcheZlecafRevendiquer v-if="!avecEtat && estPublique && acteur.etat !== 'refuse'" :acteur="acteur" />

    <slot name="actions" />
  </article>
</template>
