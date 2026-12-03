<template>
  <!--
    Une carte de la rangée « En ce moment » de la page Activités. Les cartes du
    fil (bataille, joute…) sont faites pour y être JOUÉES et n'ont pas la même
    hauteur d'un type à l'autre : posées côte à côte, la plus haute étirait la
    rangée. Ici, chaque événement est ramené à la même forme — un visuel, le
    type, le titre, le temps qui reste, un appel — et la carte mène à la page où
    il se joue.
  -->
  <NuxtLink
    :to="vue.vers"
    class="group flex h-full flex-col overflow-hidden rounded-[16px] border-2 border-af-encre/10 bg-af-surface shadow-[0_5px_0_rgb(0_0_0/0.07)] transition hover:-translate-y-0.5 hover:border-af-chocolat/40 active:translate-y-0.5 active:shadow-[0_2px_0_rgb(0_0_0/0.07)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat motion-reduce:transition-none"
  >
    <div class="relative h-32 shrink-0 overflow-hidden" :class="vue.fond">
      <!-- Deux images face à face pour un affrontement, une seule sinon. -->
      <div v-if="vue.images.length" class="absolute inset-0 grid gap-0.5" :class="vue.images.length > 1 ? 'grid-cols-2' : ''">
        <img v-for="src in vue.images" :key="src" :src="src" alt="" class="size-full object-cover" loading="lazy">
      </div>
      <div v-else class="absolute inset-0 grid place-items-center text-[44px] text-white/90" aria-hidden="true">
        <font-awesome-icon :icon="vue.icone" />
      </div>
      <div class="absolute inset-0 bg-linear-to-t from-black/60 to-transparent" aria-hidden="true" />
      <span
        v-if="vue.images.length > 1"
        class="absolute top-1/2 left-1/2 grid size-9 -translate-1/2 place-items-center rounded-full bg-af-orange text-[11px] font-black text-af-encre ring-4 ring-af-surface"
        aria-hidden="true"
      >VS</span>
      <span class="absolute top-2.5 left-2.5 inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-[11px] font-extrabold tracking-[0.04em] uppercase" :class="vue.enDirect ? 'bg-af-live text-white' : 'bg-white/90 text-af-encre'">
        <span v-if="vue.enDirect" class="size-1.5 animate-pulse rounded-full bg-white" aria-hidden="true" />
        <font-awesome-icon v-else :icon="vue.icone" class="text-af-chocolat" />
        {{ vue.type }}
      </span>
    </div>
    <div class="flex flex-1 flex-col gap-1 p-4">
      <span class="line-clamp-2 text-[15.5px]/[1.3] font-extrabold text-af-encre">{{ vue.titre }}</span>
      <span class="line-clamp-1 text-[13px] text-af-corps">{{ vue.sousTitre }}</span>
      <span class="mt-auto flex items-center justify-between gap-2 pt-3">
        <span class="inline-flex items-center gap-1.5 text-[12.5px] font-bold" :class="vue.enDirect ? 'text-af-live' : 'text-af-atone'">
          <font-awesome-icon icon="fa-solid fa-hourglass-half" />
          {{ vue.temps }}
        </span>
        <span class="inline-flex items-center gap-1.5 rounded-full bg-af-chocolat px-3.5 py-1.5 text-[12.5px] font-extrabold text-white transition group-hover:brightness-110">
          {{ vue.cta }} <font-awesome-icon icon="fa-solid fa-arrow-right" />
        </span>
      </span>
    </div>
  </NuxtLink>
</template>

<script setup lang="ts">
import type { CarteJeuAPI } from '~/composables/useJeuFil'

const props = defineProps<{ carte: CarteJeuAPI }>()

interface Vue {
  vers: string
  type: string
  icone: string
  titre: string
  sousTitre: string
  temps: string
  cta: string
  images: string[]
  fond: string
  enDirect: boolean
}

/** « encore 3 h », « dans 2 j » : l'ordre de grandeur suffit sur une carte. */
const duree = (iso: string | null | undefined) => {
  if (!iso) return ''
  const ms = new Date(iso).getTime() - Date.now()
  const min = Math.round(Math.abs(ms) / 60000)
  const texte = min < 60 ? `${Math.max(min, 1)} min` : min < 2880 ? `${Math.round(min / 60)} h` : `${Math.round(min / 1440)} j`
  return ms >= 0 ? texte : ''
}
const reste = (iso: string | null | undefined, sinon = 'En cours') => {
  const d = duree(iso)
  return d ? `Encore ${d}` : sinon
}
const dans = (iso: string | null | undefined) => {
  const d = duree(iso)
  return d ? `Dans ${d}` : 'Maintenant'
}
const drapeau = (iso: string | null | undefined) => (iso ? `/medias-jeu/drapeaux/${iso.toLowerCase()}.svg` : null)
const media = (url: string | null | undefined) => (url ? urlMedia(url) ?? null : null)
const sans = (l: (string | null)[]) => l.filter((x): x is string => !!x)

const vue = computed<Vue>(() => {
  const c = props.carte
  const base = { images: [] as string[], fond: 'bg-af-chocolat', enDirect: false }
  switch (c.type) {
    case 'journee_pays':
      return {
        ...base,
        vers: `/activites/journees/${c.journee.id}`,
        type: 'Journée',
        icone: 'fa-solid fa-calendar-day',
        titre: c.journee.titre,
        sousTitre: `${c.journee.pays} · points ×${c.journee.multiplicateur}`,
        temps: c.phase === 'aujourdhui' ? 'Aujourd\'hui' : c.phase === 'a_venir' ? `Le ${new Date(c.journee.jour).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' })}` : 'Terminée',
        cta: 'Jouer',
        images: sans([drapeau(c.journee.code_iso2)]),
        fond: 'bg-af-vert',
        enDirect: c.phase === 'aujourdhui',
      }
    case 'fresque':
      return {
        ...base,
        vers: `/activites/fresques/${c.fresque.id}`,
        type: 'Fresque',
        icone: 'fa-solid fa-palette',
        titre: c.fresque.titre,
        sousTitre: `${c.participants} participant${c.participants > 1 ? 's' : ''}`,
        temps: c.phase === 'a_venir' ? dans(c.fresque.debut_at) : reste(c.fin_at),
        cta: 'Peindre',
        fond: 'bg-af-orange',
        enDirect: c.phase === 'ouverte',
      }
    case 'direct': {
      const { match, etat } = c
      const enCours = etat.phase === 'en_cours' || etat.phase === 'sprint'
      return {
        ...base,
        vers: `/activites/directs/${match.id}`,
        type: enCours ? 'En direct' : 'Match',
        icone: 'fa-solid fa-tower-broadcast',
        titre: `${match.pays_a.nom} contre ${match.pays_b.nom}`,
        sousTitre: match.titre,
        temps: enCours ? reste(match.fin_at) : dans(match.debut_at),
        cta: 'Soutenir',
        images: sans([drapeau(match.pays_a.code_iso2), drapeau(match.pays_b.code_iso2)]),
        fond: 'bg-af-encre',
        enDirect: enCours,
      }
    }
    case 'grand_quiz': {
      const enCours = c.phase === 'question' || c.phase === 'revelation'
      return {
        ...base,
        vers: `/activites/quiz/${c.quiz.id}`,
        type: enCours ? 'En direct' : 'Grand Quiz',
        icone: 'fa-solid fa-bolt',
        titre: c.quiz.titre,
        sousTitre: `${c.quiz.nombre_questions} questions · ${c.inscrits} inscrit${c.inscrits > 1 ? 's' : ''}`,
        temps: enCours ? 'En cours' : dans(c.quiz.debut_at),
        cta: 'S\'inscrire',
        fond: 'bg-af-encre',
        enDirect: enCours,
      }
    }
    case 'match_tournoi':
      return {
        ...base,
        vers: `/activites/concours/${c.concours.id}`,
        type: 'Tournoi',
        icone: 'fa-solid fa-sitemap',
        titre: c.concours.titre,
        sousTitre: c.tour_libelle,
        temps: reste(c.match.echeance_at),
        cta: 'Voter',
        images: sans([media(c.match.a?.vignette_url ?? c.match.a?.media_url), media(c.match.b?.vignette_url ?? c.match.b?.media_url)]),
      }
    case 'bataille':
      return {
        ...base,
        vers: `/activites/batailles/${c.bataille.id}`,
        type: 'Qui l\'emporte ?',
        icone: 'fa-solid fa-fire',
        titre: c.bataille.question || c.bataille.titre,
        sousTitre: `Manche ${c.manche.numero} · ${c.manche.voix_total} voix`,
        temps: reste(c.manche.echeance_at),
        cta: c.mon_vote ? 'Voir' : 'Voter',
        images: sans([media(c.manche.tenant.vignette_url), media(c.manche.challenger.vignette_url)]),
      }
    case 'joute':
      return {
        ...base,
        vers: `/activites/joutes/${c.joute.id}`,
        type: 'Joute',
        icone: 'fa-solid fa-feather',
        titre: `${c.joute.peuples[0]} contre ${c.joute.peuples[1]}`,
        sousTitre: `Manche ${c.manche.numero} · ${c.score.a} – ${c.score.b}`,
        temps: reste(c.manche.echeance_at),
        cta: 'Répliquer',
        fond: 'bg-af-vert',
      }
    default:
      return { ...base, vers: '/activites', type: 'Activité', icone: 'fa-solid fa-gamepad', titre: 'Activité', sousTitre: '', temps: '', cta: 'Voir' }
  }
})
</script>
