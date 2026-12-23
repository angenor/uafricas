<script setup lang="ts">
import type { MembreLightAPI } from '~/composables/useAmis'
import type { MembreAPI } from '~/composables/useMembres'
import { libelleLienAfrique } from '~/utils/lienAfrique'

/**
 * La fiche d'un ami, ouverte DANS la fenêtre de discussion (maquette du fil
 * v2, ProfilVue en mode fenêtre) : « ← Discussion » revient au fil sans
 * quitter la messagerie. Rien n'y est montré que la fiche publique ne montre
 * déjà (`GET /api/utilisateurs/{id}`).
 */
/**
 * `seule` : la fiche est ouverte en fenêtre (un nom cliqué dans le fil) et non
 * dans la messagerie ; l'en-tête dit « Profil », « Écrire » ouvre la
 * discussion. `peutEcrire` : seulement entre amis (la messagerie l'exige).
 */
const props = withDefaults(defineProps<{ ami: MembreLightAPI, enLigne?: boolean, seule?: boolean, peutEcrire?: boolean }>(), { peutEcrire: true })
const emit = defineEmits<{ (e: 'fermer'): void, (e: 'ecrire'): void, (e: 'appeler', video: boolean): void }>()

const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const { obtenirMembre, signalerProfil } = useMembres()

const membre = ref<MembreAPI | null>(null)
const charge = ref(false)
const signale = ref(false)

onMounted(async () => {
  membre.value = await obtenirMembre(props.ami.id)
  charge.value = true
})

const nom = computed(() => `${props.ami.prenom} ${props.ami.nom}`.trim())
const lieu = computed(() => [membre.value?.ville, membre.value?.pays].filter(Boolean).join(', '))

/** « À propos » : une ligne par information connue, avec son dessin. */
const infos = computed(() => {
  const m = membre.value
  if (!m) return []
  const l: { dessin: string, texte: string }[] = []
  if (m.fonction) l.push({ dessin: 'briefcase', texte: m.fonction })
  if (lieu.value) l.push({ dessin: 'home', texte: t('social.profil_fenetre.vit_a', { lieu: lieu.value }) })
  const lien = libelleLienAfrique(m.lienAfrique)
  if (lien) l.push({ dessin: 'heart', texte: m.paysNaissance ? `${lien} (${m.paysNaissance})` : lien })
  if (m.dateInscription) l.push({ dessin: 'calendar', texte: t('social.profil_fenetre.membre_depuis', { date: formaterDate(m.dateInscription, { month: 'long', year: 'numeric' }) }) })
  return l
})

async function signaler() {
  await signalerProfil(props.ami.id)
  signale.value = true
}
</script>

<template>
  <section class="flex flex-col overflow-y-auto bg-af-surface" :class="seule ? 'max-h-[inherit]' : 'absolute inset-0 z-20'" :aria-label="nom">
    <header class="sticky top-0 z-10 flex min-h-12 shrink-0 items-center justify-between border-b border-af-bordure bg-af-surface ps-1.5 pe-1.5">
      <span v-if="seule" class="px-2 font-af-titre text-[17px] text-af-encre">{{ t('social.profil_fenetre.profil') }}</span>
      <button v-else type="button" class="inline-flex min-h-9 items-center gap-1.5 rounded px-2 text-[14px] font-semibold text-af-chocolat hover:bg-af-fond" @click="emit('fermer')">
        <AfricansIconeMenu nom="chevron-right" class="size-4 -scale-x-100 rtl:scale-x-100" />{{ t('social.profil_fenetre.discussion') }}
      </button>
      <button type="button" class="grid size-9 place-items-center rounded-full text-af-corps hover:bg-af-fond" :aria-label="t('social.profil_fenetre.fermer')" @click="emit('fermer')">
        <AfricansIconeMenu nom="x" class="size-5" />
      </button>
    </header>

    <!-- Couverture, ou à défaut un aplat de sable. -->
    <div class="h-24 shrink-0 bg-af-sable">
      <img v-if="membre?.couvertureUrl" :src="urlMedia(membre.couvertureUrl)" alt="" class="size-full object-cover">
    </div>

    <div class="-mt-10 px-4 text-center">
      <span class="relative inline-block rounded-full border-4 border-af-surface">
        <AfricansAvatar :nom="nom" :src="urlMedia(ami.photoUrl)" :taille="76" />
        <i v-if="enLigne" class="absolute end-1 bottom-1 size-3.5 rounded-full bg-af-vert ring-2 ring-af-surface" aria-hidden="true" />
      </span>
      <h2 class="mt-1 flex items-center justify-center gap-1.5 text-[21px]/[1.2] text-af-encre">
        {{ nom }}<AfricansPointIdentification :membre="ami.id" />
      </h2>
      <p v-if="membre?.fonction" class="mt-0.5 text-[14px]/[1.4] font-semibold text-af-chocolat">{{ membre.fonction }}</p>
      <p v-if="lieu" class="mt-0.5 flex items-center justify-center gap-1 text-[13px]/[1.4] text-af-atone">
        <AfricansIconeMenu nom="map-pin" class="size-4" />{{ lieu }}
      </p>
      <p v-if="membre?.biographie" class="mx-auto mt-2 max-w-sm font-af-titre text-[14.5px]/[1.45] text-af-corps">« {{ membre.biographie }} »</p>

      <p v-if="peutEcrire" class="mt-3 flex items-center justify-center gap-2">
        <button type="button" class="inline-flex min-h-10 items-center gap-2 rounded bg-af-chocolat px-4 text-[14px] font-bold text-af-surface hover:bg-af-chocolat-fonce" @click="seule ? emit('ecrire') : emit('fermer')">
          <AfricansIconeMenu nom="message-bolt" class="size-5" />{{ t('social.profil_fenetre.ecrire') }}
        </button>
        <button type="button" class="grid size-10 place-items-center rounded-full border border-af-bordure text-af-encre hover:bg-af-fond" :aria-label="t('social.messagerie.appel_vocal', { prenom: ami.prenom })" :title="t('social.messagerie.appel_vocal', { prenom: ami.prenom })" @click="emit('appeler', false)">
          <svg viewBox="0 0 24 24" class="size-5 fill-none stroke-current" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6.5 4h3l1.5 4-2 1.5a10 10 0 0 0 5.5 5.5l1.5-2 4 1.5v3a2 2 0 0 1-2 2A15 15 0 0 1 4.5 6a2 2 0 0 1 2-2z" /></svg>
        </button>
        <button type="button" class="grid size-10 place-items-center rounded-full border border-af-bordure text-af-encre hover:bg-af-fond" :aria-label="t('social.messagerie.appel_video', { prenom: ami.prenom })" :title="t('social.messagerie.appel_video', { prenom: ami.prenom })" @click="emit('appeler', true)">
          <svg viewBox="0 0 24 24" class="size-5 fill-none stroke-current" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3.5" y="6.5" width="12" height="11" rx="2" /><path d="M15.5 10.5l5-3v9l-5-3" /></svg>
        </button>
      </p>
    </div>

    <section v-if="infos.length" class="mx-4 mt-4 border-t border-af-bordure pt-3">
      <h3 class="text-[12px] font-bold tracking-[.08em] text-af-atone uppercase">{{ t('social.profil_fenetre.a_propos') }}</h3>
      <ul class="mt-2 grid gap-2">
        <li v-for="x in infos" :key="x.texte" class="flex items-start gap-2.5 text-[14px]/[1.4] text-af-corps">
          <AfricansIconeMenu :nom="x.dessin" class="mt-0.5 size-[18px] shrink-0 text-af-chocolat" />
          <span>{{ x.texte }}</span>
        </li>
      </ul>
    </section>
    <p v-else-if="!charge" class="mx-4 mt-4 h-16 animate-pulse rounded bg-af-fond" aria-hidden="true" />

    <p class="mx-4 mt-auto flex items-center justify-between gap-3 border-t border-af-bordure py-3 text-[13.5px]">
      <NuxtLink :to="`/profil/${ami.id}`" class="font-semibold text-af-chocolat hover:underline">{{ t('social.profil_fenetre.complet') }}</NuxtLink>
      <span v-if="signale" class="text-af-atone" role="status">{{ t('social.profil_fenetre.merci') }}</span>
      <button v-else type="button" class="text-af-atone hover:text-af-faux hover:underline" @click="signaler">{{ t('social.profil_fenetre.signaler') }}</button>
    </p>
  </section>
</template>
