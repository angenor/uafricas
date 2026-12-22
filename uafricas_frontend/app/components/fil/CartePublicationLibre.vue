<template>
  <AfricansCartePublication :auteur="auteur" :actions="[]" :quand="quand">
    <template #texte>
      <p v-if="p.texte" class="px-4 pb-3 text-[15px]/[1.5] break-words whitespace-pre-line text-af-corps">
        <template v-for="(m, i) in morceaux" :key="i">
          <NuxtLink
            v-if="m.vers"
            :to="m.vers"
            class="rounded-sm font-semibold text-af-chocolat hover:underline"
          >{{ m.texte }}</NuxtLink>
          <template v-else>{{ m.texte }}</template>
        </template>
      </p>
    </template>

    <template #media>
      <AfricansMosaiqueMedia v-if="photos.length" :images="photos.map((x) => x.url)" :alts="photos.map((x) => x.alt)" />
      <template v-else-if="video">
        <video
          v-if="video.prete && video.url"
          :src="video.url"
          :poster="video.affiche ?? undefined"
          controls
          playsinline
          preload="none"
          class="max-h-[560px] w-full bg-af-encre"
          :aria-label="t('accueil.carte_publication.video')"
        />
        <p v-else class="flex items-center gap-3 bg-af-fond px-4 py-6 text-[14px]/[1.4] text-af-corps">
          <font-awesome-icon icon="fa-solid fa-hourglass-half" class="text-af-chocolat" />
          {{ t('accueil.carte_publication.video_preparation') }}
        </p>
      </template>
      <FilLecteurLienVideo v-else-if="lien" :lien="lien" />
    </template>

    <template v-if="etatVisible || p.audience !== 'public'" #sous-media>
      <p class="flex flex-wrap items-center gap-2 px-4 pt-3 text-[12px]/[1.4]">
        <span v-if="etatVisible" class="rounded-full border border-af-chocolat px-2 py-0.5 font-semibold text-af-chocolat">
          {{ t(`accueil.carte_publication.etats.${p.etat}`) }}
        </span>
        <span v-if="p.audience !== 'public'" class="inline-flex items-center gap-1.5 text-af-atone">
          <font-awesome-icon :icon="p.audience === 'moi' ? 'fa-solid fa-lock' : 'fa-solid fa-user-group'" />
          {{ t(`accueil.carte_publication.pour.${p.audience}`) }}
        </span>
      </p>
    </template>

    <template v-if="userStore.isAuthenticated" #actions>
      <div class="relative">
        <button
          type="button"
          class="grid size-9 place-items-center rounded-full text-af-atone hover:bg-af-fond hover:text-af-encre"
          :aria-label="t('accueil.carte_publication.options')"
          :aria-expanded="menu"
          @click="menu = !menu"
        >
          <font-awesome-icon icon="fa-solid fa-ellipsis" />
        </button>
        <div
          v-if="menu"
          class="absolute end-0 bottom-full z-10 mb-1 w-56 rounded border border-af-bordure bg-af-surface p-1 shadow-md"
          @keydown.esc.stop="menu = false"
        >
          <template v-if="p.mienne">
            <button v-if="!confirmer" type="button" class="w-full rounded-sm px-3 py-2 text-start text-[14px]/[1.4] text-af-encre hover:bg-af-fond" @click="confirmer = true">
              {{ t('accueil.carte_publication.retirer') }}
            </button>
            <div v-else class="flex flex-col gap-2 p-2">
              <p class="text-[13px]/[1.4] text-af-corps">{{ t('accueil.carte_publication.retirer_confirmer') }}</p>
              <div class="flex gap-3">
                <button type="button" class="rounded bg-af-faux px-3 py-1.5 text-[13px]/[1.4] font-semibold text-af-surface" @click="retirer">
                  {{ t('accueil.carte_publication.retirer') }}
                </button>
                <button type="button" class="text-[13px]/[1.4] font-semibold text-af-chocolat hover:underline" @click="confirmer = false; menu = false">
                  {{ t('commun.actions.annuler') }}
                </button>
              </div>
            </div>
          </template>
          <button v-else type="button" class="w-full rounded-sm px-3 py-2 text-start text-[14px]/[1.4] text-af-encre hover:bg-af-fond" @click="menu = false; signalement = true">
            {{ t('accueil.carte_publication.signaler') }}
          </button>
        </div>
      </div>
    </template>
  </AfricansCartePublication>

  <AfricansModaleSignalement
    ref="coquille"
    :is-open="signalement"
    :titre="t('accueil.carte_publication.signalement_titre')"
    :motifs="motifs"
    @close="signalement = false"
    @submit="signaler"
  />
</template>

<script setup lang="ts">
import { MODULES_AFRICANS } from '~/utils/navigation-modules'
import { NOMS_PAYS_FR, nomTerritoireLocalise } from '~/utils/carteAfrique'
import { sansAccents } from '~/utils/motsClesFil'
import type { LienVideo } from '~/utils/liensVideo'
import type { MediaPublication, Publication } from '~/composables/usePublications'

const props = defineProps<{ p: Publication }>()
const emit = defineEmits<{ retiree: [id: string], message: [texte: string] }>()

const { t } = useI18n()
const { localeIntl, formaterRelatifLong } = useFormatLocale()
const userStore = useUserStore()
const { retirer: retirerPublication, signaler: signalerPublication } = usePublications()

const menu = ref(false)
const confirmer = ref(false)
const signalement = ref(false)
const coquille = ref<{ setLoading: (v: boolean) => void, setError: (m: string) => void, setSuccess: (m: string) => void } | null>(null)

const nomAuteur = computed(() => [props.p.auteur.prenom, props.p.auteur.nom].filter(Boolean).join(' '))
const auteur = computed(() => ({
  nom: nomAuteur.value,
  photo: props.p.auteur.photo_url,
  id: props.p.auteur.id,
  vers: `/profil/${props.p.auteur.id}`,
  action: props.p.humeur ? t('accueil.carte_publication.humeur', { humeur: t(`accueil.animaux.noms.${props.p.humeur}`) }) : undefined,
  lieu: props.p.pays ? nomTerritoireLocalise(props.p.pays.iso2.toLowerCase(), localeIntl.value, NOMS_PAYS_FR[props.p.pays.iso2.toLowerCase()] ?? props.p.pays.nom) : undefined,
}))
const quand = computed(() => formaterRelatifLong(props.p.created_at))
const etatVisible = computed(() => props.p.mienne && props.p.etat !== 'publiee')

const photos = computed(() => props.p.medias.filter((m): m is Extract<MediaPublication, { sorte: 'photo' }> => m.sorte === 'photo'))
const video = computed(() => props.p.medias.find((m): m is Extract<MediaPublication, { sorte: 'video' }> => m.sorte === 'video'))
const lien = computed<LienVideo | null>(() => {
  const m = props.p.medias.find((x): x is Extract<MediaPublication, { sorte: 'lien' }> => x.sorte === 'lien')
  return m ? { reseau: m.reseau, url: m.url, id: m.id, vertical: m.vertical } : null
})

const applications = MODULES_AFRICANS.flatMap((m) => m.items)

/** Le texte coupé en morceaux : les @ et # reconnus par le serveur deviennent des liens. */
const morceaux = computed(() => {
  const sortie: { texte: string, vers?: string }[] = []
  const texte = props.p.texte
  let dernier = 0
  for (const m of texte.matchAll(/(^|[^\p{L}\p{N}_/#@])([@#])([\p{L}\p{N}_]+)/gu)) {
    const debut = (m.index ?? 0) + m[1]!.length
    const mot = m[3]!
    let vers: string | undefined
    if (m[2] === '@') {
      const mention = props.p.mentions.find((x) => x.jeton === mot)
      if (mention?.membre) vers = `/profil/${mention.membre}`
      else if (mention?.application) vers = applications.find((a) => a.id === mention.application)?.to
    }
    else if (props.p.tags.some((x) => x.tag === sansAccents(mot))) {
      vers = `/?q=${encodeURIComponent(mot)}`
    }
    if (!vers) continue
    if (debut > dernier) sortie.push({ texte: texte.slice(dernier, debut) })
    sortie.push({ texte: `${m[2]}${mot}`, vers })
    dernier = debut + 1 + mot.length
  }
  if (dernier < texte.length) sortie.push({ texte: texte.slice(dernier) })
  return sortie
})

const MOTIFS_CLES = ['haine', 'faux', 'spam', 'choquant', 'prive', 'autre'] as const
const motifs = computed(() => MOTIFS_CLES.map((value) => ({ value, label: t(`accueil.carte_publication.motifs.${value}`) })))

async function retirer() {
  menu.value = false
  confirmer.value = false
  try {
    await retirerPublication(props.p.id)
    emit('retiree', props.p.id)
    emit('message', t('accueil.carte_publication.retiree'))
  }
  catch (e) {
    emit('message', (e as Error).message)
  }
}

async function signaler({ motif, description }: { motif: string, description: string }) {
  coquille.value?.setLoading(true)
  try {
    const libelle = motifs.value.find((m) => m.value === motif)?.label ?? motif
    await signalerPublication(props.p.id, description ? `${libelle} : ${description}` : libelle)
    coquille.value?.setSuccess(t('accueil.carte_publication.signalee'))
  }
  catch (e) {
    coquille.value?.setError((e as Error).message)
  }
}
</script>
