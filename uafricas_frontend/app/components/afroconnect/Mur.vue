<script setup lang="ts">
/** Le mur des rencontres ou des mercis : des mots, un lieu, et la barre réagir, taguer, partager. */
const props = defineProps<{ lien: 'rencontres' | 'bienfaiteurs' }>()
const { x, appel, ouQuand, parQui, decorDe, lienAvis } = useAfroconnect()
const merci = computed(() => props.lien === 'bienfaiteurs')
const { data } = await useAsyncData<AvisCarte[]>(`afc-mur-${props.lien}`, () => appel<{ avis: AvisCarte[] }>('GET', `/public/rechercher?par_page=24&lien=${props.lien}`).then(r => r.avis), { default: () => [] })
const resumes = useReactionsAvis(() => data.value)
</script>

<template>
  <div class="mur">
    <article v-for="a in data" :key="a.id" class="moment" :class="{ merci }">
      <AfroconnectScene v-if="!merci" :nom="decorDe(a)" />
      <div class="co">
        <small>{{ ouQuand(a) || a.lieu }}</small>
        <h3><NuxtLink :to="lienAvis(a)">{{ a.nom }}</NuxtLink></h3>
        <p v-if="a.mots" :class="{ dit: merci }">{{ merci ? x('commun.cite', { texte: a.mots }) : a.mots }}</p>
        <p v-if="merci"><b>{{ parQui(a) }}</b></p>
        <span class="suite">{{ x(merci ? 'merci.je_sais' : 'rencontres.moi') }}<MarcheAzmIcone nom="arrow-right" class="sens" /></span>
      </div>
      <AfroconnectBarre :avis="a" :resume="resumes[a.id]" />
    </article>
    <p v-if="!data.length" class="vide">{{ x(merci ? 'merci.vide' : 'rencontres.vide') }}</p>
  </div>
</template>
