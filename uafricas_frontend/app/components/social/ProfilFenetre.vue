<script setup lang="ts">
import type { MembreLightAPI } from '~/composables/useAmis'
import type { MembreAPI } from '~/composables/useMembres'
import { libelleLienAfrique } from '~/utils/lienAfrique'
import { useUserStore } from '~/stores/user'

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

const config = useRuntimeConfig()
const userStore = useUserStore()
const { voirProfil } = useProfilFenetre()
const { listerAfricanites, resoudreMedia } = useAfricanite()

/** Chiffres, amis en commun et liste des amis (servie aux amis seulement). */
interface ApercuMembre {
  nb_amis: number
  nb_publications: number
  nb_defis: number
  nb_amis_communs: number
  amis_communs: MembreLightAPI[]
  amis?: MembreLightAPI[]
  est_ami: boolean
  pays_origine?: string
}
const apercu = ref<ApercuMembre | null>(null)
const statuts = ref<{ id: string, url: string, legende: string | null }[]>([])
const listeOuverte = ref(false)
const chercheAmi = ref('')
const racine = ref<HTMLElement | null>(null)
// La liste se pose sur la fiche : on la montre depuis le haut.
watch(listeOuverte, (v) => { if (v && racine.value) racine.value.scrollTop = 0 })

const membre = ref<MembreAPI | null>(null)
const charge = ref(false)
const signale = ref(false)

onMounted(async () => {
  const entetes: Record<string, string> = userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {}
  const [m, a] = await Promise.all([
    obtenirMembre(props.ami.id),
    $fetch<{ data: ApercuMembre }>(`${config.public.apiBaseUrl}/api/utilisateurs/${props.ami.id}/apercu`, { headers: entetes })
      .then(r => r.data).catch(() => null),
  ])
  membre.value = m
  apercu.value = a
  charge.value = true
  // « Son Africanité » : les statuts de 24 h que le lecteur peut voir (amis seulement).
  if (a?.est_ami) {
    try {
      const groupe = (await listerAfricanites()).find(g => g.auteur_id === props.ami.id)
      statuts.value = (groupe?.africanites ?? [])
        .filter(x => x.forme === 'image' && x.media_url)
        .slice(0, 3)
        .map(x => ({ id: x.id, url: resoudreMedia(x.media_url) ?? '', legende: x.legende }))
    }
    catch { /* sans statut, la section ne paraît pas */ }
  }
})

const chiffres = computed(() => {
  const a = apercu.value
  if (!a) return []
  return [
    { cle: 'amis', n: a.nb_amis, texte: t('social.profil_fenetre.chiffre_amis', a.nb_amis), ouvre: !!a.amis },
    { cle: 'publications', n: a.nb_publications, texte: t('social.profil_fenetre.chiffre_publications', a.nb_publications), ouvre: false },
    { cle: 'defis', n: a.nb_defis, texte: t('social.profil_fenetre.chiffre_defis', a.nb_defis), ouvre: false },
  ]
})

const amisFiltres = computed(() => {
  const q = chercheAmi.value.trim().toLowerCase()
  const l = apercu.value?.amis ?? []
  return q ? l.filter(x => `${x.prenom} ${x.nom}`.toLowerCase().includes(q)) : l
})

function voirAmi(m: MembreLightAPI) {
  listeOuverte.value = false
  voirProfil(m)
}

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
  if (apercu.value?.pays_origine) l.push({ dessin: 'world', texte: t('social.profil_fenetre.originaire', { pays: apercu.value.pays_origine }) })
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
  <section ref="racine" class="flex flex-col bg-af-surface" :class="[seule ? 'relative max-h-[inherit]' : 'absolute inset-0 z-20', listeOuverte ? 'overflow-hidden' : 'overflow-y-auto']" :aria-label="nom">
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

      <ul v-if="chiffres.length" class="mt-3 flex justify-center gap-6">
        <li v-for="c in chiffres" :key="c.cle">
          <component
            :is="c.ouvre ? 'button' : 'span'"
            :type="c.ouvre ? 'button' : undefined"
            class="flex flex-col items-center text-[13px]/[1.3] text-af-atone"
            :class="c.ouvre ? 'rounded px-1.5 hover:bg-af-fond hover:text-af-encre' : 'px-1.5'"
            :aria-label="c.ouvre ? t('social.profil_fenetre.voir_amis', { prenom: ami.prenom }) : undefined"
            @click="c.ouvre && (listeOuverte = true)"
          >
            <b class="text-[19px]/[1.2] font-bold text-af-encre tabular-nums">{{ c.n }}</b>{{ c.texte }}
          </component>
        </li>
      </ul>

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

    <section v-if="apercu?.nb_amis_communs" class="mx-4 mt-4 border-t border-af-bordure pt-3">
      <h3 class="text-[12px] font-bold tracking-[.08em] text-af-atone uppercase">{{ t('social.profil_fenetre.en_commun') }}</h3>
      <p class="mt-2 flex items-center gap-3 text-[14px]/[1.4] text-af-corps">
        <span class="flex shrink-0 -space-x-2 rtl:space-x-reverse">
          <button
            v-for="c in apercu.amis_communs.slice(0, 4)"
            :key="c.id"
            type="button"
            class="rounded-full ring-2 ring-af-surface"
            :title="`${c.prenom} ${c.nom}`"
            :aria-label="`${c.prenom} ${c.nom}`"
            @click="voirAmi(c)"
          >
            <AfricansAvatar :nom="`${c.prenom} ${c.nom}`" :src="urlMedia(c.photoUrl)" :taille="30" />
          </button>
        </span>
        <span>{{ t('social.profil_fenetre.communs', { n: apercu.nb_amis_communs, nom: apercu.amis_communs[0]?.prenom ?? '' }, apercu.nb_amis_communs) }}</span>
      </p>
    </section>

    <section v-if="statuts.length" class="mx-4 mt-4 border-t border-af-bordure pt-3">
      <h3 class="text-[12px] font-bold tracking-[.08em] text-af-atone uppercase">{{ t('social.profil_fenetre.africanite') }}</h3>
      <div class="mt-2 grid grid-cols-3 gap-2">
        <img v-for="x in statuts" :key="x.id" :src="x.url" :alt="x.legende || ''" class="aspect-[3/4] w-full rounded-sm object-cover">
      </div>
    </section>

    <p class="mx-4 mt-auto flex items-center justify-between gap-3 border-t border-af-bordure py-3 text-[13.5px]">
      <NuxtLink :to="`/profil/${ami.id}`" class="font-semibold text-af-chocolat hover:underline">{{ t('social.profil_fenetre.complet') }}</NuxtLink>
      <span v-if="signale" class="text-af-atone" role="status">{{ t('social.profil_fenetre.merci') }}</span>
      <button v-else type="button" class="text-af-atone hover:text-af-faux hover:underline" @click="signaler">{{ t('social.profil_fenetre.signaler') }}</button>
    </p>

    <!-- La liste de ses amis, dans la même fenêtre (servie à ses amis seulement). -->
    <div v-if="listeOuverte && apercu?.amis" class="absolute inset-0 z-30 flex flex-col bg-af-surface" role="region" :aria-label="t('social.profil_fenetre.amis_de', { prenom: ami.prenom })">
      <header class="flex min-h-12 shrink-0 items-center gap-1 border-b border-af-bordure ps-1.5 pe-3">
        <button type="button" class="inline-flex min-h-9 items-center gap-1.5 rounded px-2 text-[14px] font-semibold text-af-chocolat hover:bg-af-fond" @click="listeOuverte = false">
          <AfricansIconeMenu nom="chevron-right" class="size-4 -scale-x-100 rtl:scale-x-100" />{{ t('social.profil_fenetre.profil') }}
        </button>
        <p role="heading" aria-level="3" class="ms-auto text-[14px] font-bold text-af-encre">
          {{ t('social.profil_fenetre.amis_de', { prenom: ami.prenom }) }} <span class="font-normal text-af-atone tabular-nums">{{ apercu.amis.length }}</span>
        </p>
      </header>
      <label class="mx-3 mt-3 flex min-h-10 items-center gap-2 rounded border border-af-bordure bg-af-fond px-3">
        <AfricansIconeMenu nom="user-search" class="size-4 text-af-atone" />
        <input v-model="chercheAmi" type="search" class="min-w-0 flex-1 bg-transparent text-[14px] text-af-encre outline-none" :placeholder="t('social.profil_fenetre.chercher_ami')" :aria-label="t('social.profil_fenetre.chercher_ami')">
      </label>
      <ul class="mt-2 min-h-0 flex-1 overflow-y-auto px-1.5 pb-3">
        <li v-for="m in amisFiltres" :key="m.id">
          <button type="button" class="flex w-full items-center gap-3 rounded px-2 py-2 text-start hover:bg-af-fond" @click="voirAmi(m)">
            <AfricansAvatar :nom="`${m.prenom} ${m.nom}`" :src="urlMedia(m.photoUrl)" :taille="40" />
            <span class="min-w-0 flex-1">
              <b class="block truncate text-[14.5px] font-semibold text-af-encre">{{ m.prenom }} {{ m.nom }}</b>
              <small v-if="m.pays || m.fonction" class="block truncate text-[12.5px] text-af-atone">{{ [m.fonction, m.pays].filter(Boolean).join(' · ') }}</small>
            </span>
          </button>
        </li>
        <li v-if="!amisFiltres.length" class="px-3 py-6 text-center text-[14px] text-af-atone">{{ t('social.profil_fenetre.aucun_ami') }}</li>
      </ul>
    </div>
  </section>
</template>
