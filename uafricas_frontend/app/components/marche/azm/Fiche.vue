<script setup lang="ts">
/**
 * La fiche d'une organisation de l'annuaire : joindre, situer, et dire d'où
 * viennent ces informations. Une fiche publique peut être reprise par
 * l'organisation (« C'est mon organisation »).
 */
import type { ActeurAPI } from '~/composables/useZlecaf'
import { ICONE_ACTEUR } from '~/marche/metiers'

const props = defineProps<{ acteur: ActeurAPI }>()
const { x, nom, nomFiliere, formaterDateCourte, media, sigle } = useMarche()
const a = computed(() => props.acteur)
const iso = computed(() => a.value.pays?.code_iso2.toLowerCase())
const zone = computed(() => (a.value.zone === 'afrique' ? x('commun.toute_afrique') : a.value.zone === 'region' ? sigle(a.value.union_code ?? '') : ''))
const signaler = ref(false)
const site = computed(() => (/^https?:\/\//i.test(a.value.site_web ?? '') ? a.value.site_web! : a.value.site_web ? `https://${a.value.site_web}` : ''))
</script>

<template>
  <div class="form">
    <div class="rang"><img v-if="a.logo_url" :src="media(a.logo_url)" alt="" style="height: 52px; width: auto"><span v-else class="rond"><MarcheAzmIcone :nom="ICONE_ACTEUR[a.type_acteur] ?? 'building'" /></span>
      <span><b>{{ a.metier_libre || x(`metiers.${a.type_acteur}`) }}</b><small style="display: block"><template v-if="iso"><MarcheAzmDrapeau :pays="iso" style="display: inline" /> {{ nom(iso) }}</template>{{ a.ville ? `, ${a.ville}` : '' }}{{ zone ? ` · ${zone}` : '' }}</small></span>
      <MarcheAzmNiveau v-if="a.origine === 'inscription'" class="fin" :niveau="a.niveau" type="com" />
    </div>
    <p style="white-space: pre-line">{{ a.description }}</p>
    <p v-if="a.filieres.length || a.produits_libres?.length" class="nt">{{ [...a.filieres.map(f => nomFiliere(f.slug)), ...(a.produits_libres ?? [])].join(', ') }}</p>
    <div v-if="a.routes?.length" class="form" style="gap: .5rem"><MarcheAzmPetiteRoute v-for="(r, i) in a.routes" :key="i" :de="r[0]" :vers="r[1]" /></div>
    <p v-if="a.modes?.length" class="nt">{{ a.modes.map(m => x(`modes.${m}`)).join(', ') }}</p>
    <p v-if="a.licence" class="nt">{{ x('annuaire.licence_dite', { licence: a.licence }) }}</p>
    <ul class="lg">
      <li v-if="a.telephone"><MarcheAzmIcone nom="phone" /><a class="l" :href="`tel:${a.telephone.replace(/[^+\d]/g, '')}`">{{ a.telephone }}</a></li>
      <li v-if="a.email"><MarcheAzmIcone nom="mail" /><a class="l" :href="`mailto:${a.email}`">{{ a.email }}</a></li>
      <li v-if="site"><MarcheAzmIcone nom="world" /><a class="l" :href="site" target="_blank" rel="noopener nofollow">{{ a.site_web }}</a></li>
      <li v-if="a.adresse"><MarcheAzmIcone nom="map-pin" /><span>{{ a.adresse }}</span></li>
    </ul>
    <p v-if="a.origine === 'publique'" class="nt">{{ x('annuaire.fiche_publique') }} <a v-if="a.source_url" class="l" :href="a.source_url" target="_blank" rel="noopener">{{ x('commun.source') }}</a><template v-if="a.valide_at"> · {{ x('annuaire.verifiee_le', { date: formaterDateCourte(a.valide_at) }) }}</template></p>
    <MarcheZlecafRevendiquer v-if="a.origine === 'publique'" :acteur="a" />
    <div v-else class="rang"><NuxtLink v-if="a.membre_id" class="b" :to="`/profil/${a.membre_id}`"><MarcheAzmIcone nom="message" />{{ x('annuaire.lui_ecrire') }}</NuxtLink><button v-if="a.membre_id" type="button" class="l" @click="signaler = true"><MarcheAzmIcone nom="flag" />{{ x('commun.signaler') }}</button></div>
    <MarcheAzmSignaler v-if="signaler && a.membre_id" :membre="{ id: a.membre_id, nom: a.nom }" @fermer="signaler = false" />
  </div>
</template>
