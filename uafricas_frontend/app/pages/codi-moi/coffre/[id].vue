<script setup lang="ts">
/**
 * Un coffre familial : ses documents (ouverts dans la visionneuse, jamais par
 * une adresse publique), ses membres et, pour le propriétaire, le journal.
 */
import {
  useCoffre, coffreFerme, messageErreurCoffre, tailleLisible, LIBELLES_ROLE, LIBELLES_JOURNAL,
  type CoffreDetail, type DocumentCoffre, type EntreeJournal, type AmiInvitable, type PersonneRattachable,
} from '~/composables/useCoffre'
import { useUserStore } from '~/stores/user'

definePageMeta({ middleware: 'auth', layout: false })

const route = useRoute()
const id = computed(() => String(route.params.id))
const userStore = useUserStore()
const moi = computed(() => userStore.user?.id)

const api = useCoffre()
const coffre = ref<CoffreDetail | null>(null)
const docs = ref<DocumentCoffre[]>([])
const journal = ref<EntreeJournal[]>([])
const amis = ref<AmiInvitable[]>([])
const personnes = ref<PersonneRattachable[]>([])
const chargement = ref(true)
const erreur = ref<string | null>(null)
const message = ref<string | null>(null)

useHead(() => ({ title: `${coffre.value?.nom ?? 'Coffre'} | Coffre familial | AfricanS` }))

const proprietaire = computed(() => coffre.value?.role === 'proprietaire')
const peutDeposer = computed(() => coffre.value?.role === 'proprietaire' || coffre.value?.role === 'contributeur')
const peutRetirer = (d: DocumentCoffre) => proprietaire.value || d.depose_par === moi.value
const remplissage = computed(() => coffre.value ? Math.min(100, (coffre.value.octets_utilises / coffre.value.quota_octets) * 100) : 0)

const charger = async () => {
  try {
    const [c, d] = await Promise.all([api.obtenirCoffre(id.value), api.documents(id.value)])
    coffre.value = c
    docs.value = d
    if (c.role === 'proprietaire') {
      const [j, a] = await Promise.all([api.journal(id.value), api.amisInvitables(id.value)])
      journal.value = j
      amis.value = a
    }
  }
  catch (e) {
    // Fermé à clé : le code se demande sur l'écran du coffre.
    if (coffreFerme(e)) return navigateTo('/codi-moi/coffre')
    erreur.value = messageErreurCoffre(e)
  }
  finally {
    chargement.value = false
  }
}
onMounted(async () => {
  await charger()
  if (peutDeposer.value) personnes.value = await api.personnesRattachables().catch(() => [])
})

const signaler = (m: string) => {
  message.value = m
  erreur.value = null
}
const echec = (e: unknown) => {
  erreur.value = messageErreurCoffre(e)
  message.value = null
}

// ─── Documents ─────────────────────────────────────────────────────────
const depot = ref(false)
const ouvert = ref<DocumentCoffre | null>(null)
const aRetirer = ref<DocumentCoffre | null>(null)
const retraitEnCours = ref(false)

const confirmerRetrait = async () => {
  if (!aRetirer.value) return
  retraitEnCours.value = true
  try {
    await api.supprimerDocument(id.value, aRetirer.value.id)
    signaler(`« ${aRetirer.value.titre} » est à la corbeille pour 30 jours.`)
    aRetirer.value = null
    await charger()
  }
  catch (e) {
    echec(e)
  }
  finally {
    retraitEnCours.value = false
  }
}
const retraitOuvert = computed({ get: () => aRetirer.value !== null, set: (v) => { if (!v) aRetirer.value = null } })

// ─── Membres ───────────────────────────────────────────────────────────
const invite = ref('')
const roleInvite = ref<'lecteur' | 'contributeur'>('lecteur')
const inviter = async () => {
  if (!invite.value) return
  try {
    await api.inviter(id.value, invite.value, roleInvite.value)
    invite.value = ''
    signaler('Invitation faite : votre proche est prévenu et voit désormais le coffre.')
    await charger()
  }
  catch (e) {
    echec(e)
  }
}
const changerRole = async (uid: string, role: string) => {
  try {
    await api.changerRole(id.value, uid, role as 'lecteur' | 'contributeur')
    await charger()
  }
  catch (e) {
    echec(e)
  }
}
const retirer = async (uid: string) => {
  try {
    await api.retirerMembre(id.value, uid)
    if (uid === moi.value) return navigateTo('/codi-moi/coffre')
    await charger()
  }
  catch (e) {
    echec(e)
  }
}

// ─── Suppression du coffre ─────────────────────────────────────────────
const suppression = ref(false)
const supprimer = async () => {
  try {
    await api.supprimerCoffre(id.value)
    await navigateTo('/codi-moi/coffre')
  }
  catch (e) {
    suppression.value = false
    echec(e)
  }
}

const journalComplet = ref(false)
const journalAffiche = computed(() => journalComplet.value ? journal.value : journal.value.slice(0, 8))
const date = (iso: string) => new Date(iso).toLocaleDateString('fr-FR', { day: 'numeric', month: 'short', year: 'numeric' })
const heure = (iso: string) => new Date(iso).toLocaleString('fr-FR', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' })
const nomMembre = (m: { prenom: string | null, nom: string | null }) => [m.prenom, m.nom].filter(Boolean).join(' ') || 'Membre'
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Codimoi', vers: '/codi-moi' }, { libelle: 'Coffre familial', vers: '/codi-moi/coffre' }, { libelle: coffre?.nom ?? '…' }]">
        <template v-if="peutDeposer" #action>
          <AfricansBouton icone="fa-solid fa-cloud-arrow-up" @click="depot = true">Déposer</AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-8">
      <div v-if="chargement" class="h-48 animate-pulse rounded-lg bg-af-bordure" />

      <div v-else-if="!coffre" class="rounded-lg border border-af-bordure bg-af-surface p-10 text-center">
        <p class="text-[16px]/[1.4] font-semibold text-af-encre">Coffre introuvable</p>
        <p class="mt-2 text-[14px]/[1.5] text-af-corps">Il n’existe pas, ou vous n’en êtes pas membre.</p>
        <AfricansBouton class="mt-6" variante="secondaire" vers="/codi-moi/coffre">Mes coffres</AfricansBouton>
      </div>

      <template v-else>
        <header class="flex flex-col gap-4">
          <div class="max-w-prose">
            <p class="text-[13px]/[1.4] font-semibold text-af-chocolat">
              <font-awesome-icon icon="fa-solid fa-lock" class="mr-1 size-3" />
              Privé · {{ LIBELLES_ROLE[coffre.role] }}<template v-if="!proprietaire"> · coffre de {{ coffre.proprietaire_nom }}</template>
            </p>
            <h1 class="mt-2 text-[32px]/[1.15] text-af-encre">{{ coffre.nom }}</h1>
            <p v-if="coffre.description" class="mt-3 text-[16px]/[1.5] text-af-corps">{{ coffre.description }}</p>
          </div>
          <div class="max-w-md">
            <div class="h-2 overflow-hidden rounded-full bg-af-bordure" role="progressbar" :aria-valuenow="Math.round(remplissage)" aria-valuemin="0" aria-valuemax="100" aria-label="Espace utilisé">
              <div class="h-full bg-af-chocolat" :style="{ width: `${remplissage}%` }" />
            </div>
            <p class="mt-1.5 text-[13px]/[1.4] text-af-atone tabular-nums">
              {{ tailleLisible(coffre.octets_utilises) }} sur {{ tailleLisible(coffre.quota_octets) }} · {{ docs.length }} document{{ docs.length > 1 ? 's' : '' }}
            </p>
          </div>
        </header>

        <p v-if="erreur" role="alert" class="text-[14px]/[1.4] text-af-faux">{{ erreur }}</p>
        <p v-if="message" role="status" class="flex items-center gap-2 text-[14px]/[1.4] text-af-vert">
          <font-awesome-icon icon="fa-solid fa-circle-check" />{{ message }}
        </p>

        <div v-if="!docs.length" class="rounded-lg border border-af-bordure bg-af-surface p-10 text-center">
          <p class="text-[16px]/[1.4] font-semibold text-af-encre">Le coffre est vide</p>
          <p class="mx-auto mt-2 max-w-prose text-[14px]/[1.5] text-af-corps">
            <template v-if="peutDeposer">Photographiez ou scannez un document de famille, puis déposez-le ici.</template>
            <template v-else>Les documents déposés par la famille apparaîtront ici.</template>
          </p>
          <AfricansBouton v-if="peutDeposer" class="mt-6" icone="fa-solid fa-cloud-arrow-up" @click="depot = true">Déposer un document</AfricansBouton>
        </div>

        <ul v-else class="flex flex-col divide-y divide-af-bordure rounded-lg border border-af-bordure bg-af-surface">
          <li v-for="d in docs" :key="d.id" class="flex items-center gap-4 p-4">
            <button type="button" class="flex min-w-0 flex-1 items-center gap-4 text-left" @click="ouvert = d">
              <span class="grid size-11 shrink-0 place-items-center rounded bg-af-fond text-af-chocolat">
                <font-awesome-icon :icon="d.type_mime === 'application/pdf' ? 'fa-solid fa-file-pdf' : 'fa-solid fa-image'" class="size-5" />
              </span>
              <span class="min-w-0">
                <span class="block truncate text-[16px]/[1.35] font-semibold text-af-encre hover:underline">{{ d.titre }}</span>
                <span class="block truncate text-[13px]/[1.4] text-af-atone">
                  <template v-if="d.annee">{{ d.annee }} · </template>
                  <template v-if="d.personne_nom"><font-awesome-icon icon="fa-solid fa-user" class="size-2.5" /> {{ d.personne_nom }} · </template>
                  {{ tailleLisible(d.taille) }} · {{ d.depose_par_nom || 'membre' }}, {{ date(d.created_at) }}
                </span>
              </span>
            </button>
            <button
              v-if="peutRetirer(d)"
              type="button"
              class="grid size-9 shrink-0 place-items-center rounded text-af-atone hover:bg-af-fond hover:text-af-faux"
              :aria-label="`Retirer ${d.titre}`"
              @click="aRetirer = d"
            >
              <font-awesome-icon icon="fa-solid fa-trash" class="size-4" />
            </button>
          </li>
        </ul>

        <div v-if="proprietaire" class="border-t border-af-bordure pt-6">
          <button type="button" class="text-[14px] font-semibold text-af-faux hover:underline" @click="suppression = true">
            Supprimer ce coffre
          </button>
        </div>
      </template>
    </div>

    <template #rail>
      <AfricansPanneau v-if="coffre" titre="Membres" icone="fa-solid fa-users">
        <ul class="flex flex-col divide-y divide-af-bordure">
          <li v-for="m in coffre.membres" :key="m.utilisateur_id" class="flex items-center gap-3 py-3 first:pt-0">
            <img v-if="m.photo_url" :src="m.photo_url" alt="" class="size-9 shrink-0 rounded-full object-cover">
            <span v-else class="grid size-9 shrink-0 place-items-center rounded-full bg-af-fond text-[13px] font-semibold text-af-chocolat">
              {{ (m.prenom ?? '?').charAt(0) }}{{ (m.nom ?? '').charAt(0) }}
            </span>
            <div class="min-w-0 flex-1">
              <p class="truncate text-[14px]/[1.3] font-semibold text-af-encre">{{ nomMembre(m) }}<template v-if="m.utilisateur_id === moi"> (vous)</template></p>
              <select
                v-if="proprietaire && m.role !== 'proprietaire'"
                :value="m.role"
                class="mt-0.5 rounded-sm border border-af-bordure bg-af-surface px-1.5 py-0.5 text-[12px] text-af-corps"
                :aria-label="`Rôle de ${nomMembre(m)}`"
                @change="changerRole(m.utilisateur_id, ($event.target as HTMLSelectElement).value)"
              >
                <option value="lecteur">Lecteur</option>
                <option value="contributeur">Contributeur</option>
              </select>
              <p v-else class="text-[12px]/[1.3] text-af-atone">{{ LIBELLES_ROLE[m.role] }}</p>
            </div>
            <button
              v-if="m.role !== 'proprietaire' && (proprietaire || m.utilisateur_id === moi)"
              type="button"
              class="grid size-8 shrink-0 place-items-center rounded text-af-atone hover:bg-af-fond hover:text-af-faux"
              :aria-label="m.utilisateur_id === moi ? 'Quitter le coffre' : `Retirer ${nomMembre(m)}`"
              :title="m.utilisateur_id === moi ? 'Quitter le coffre' : 'Retirer du coffre'"
              @click="retirer(m.utilisateur_id)"
            >
              <font-awesome-icon :icon="m.utilisateur_id === moi ? 'fa-solid fa-arrow-right-from-bracket' : 'fa-solid fa-xmark'" class="size-3.5" />
            </button>
          </li>
        </ul>

        <form v-if="proprietaire" class="mt-4 flex flex-col gap-3 border-t border-af-bordure pt-4" @submit.prevent="inviter">
          <p class="text-[13px]/[1.4] text-af-atone">Inviter un proche parmi vos amis :</p>
          <select v-model="invite" class="rounded border border-af-bordure bg-af-surface px-3 py-2 text-[14px] text-af-encre" aria-label="Ami à inviter">
            <option value="">{{ amis.length ? 'Choisir un ami' : 'Aucun ami à inviter' }}</option>
            <option v-for="a in amis" :key="a.utilisateur_id" :value="a.utilisateur_id">{{ nomMembre(a) }}</option>
          </select>
          <div class="flex gap-2">
            <select v-model="roleInvite" class="flex-1 rounded border border-af-bordure bg-af-surface px-3 py-2 text-[14px] text-af-encre" aria-label="Rôle">
              <option value="lecteur">Lecteur</option>
              <option value="contributeur">Contributeur</option>
            </select>
            <AfricansBouton type="submit" icone="fa-solid fa-user-plus" :desactive="!invite">Inviter</AfricansBouton>
          </div>
          <p class="text-[12px]/[1.4] text-af-atone">Le lecteur consulte ; le contributeur dépose aussi.</p>
        </form>
      </AfricansPanneau>

      <AfricansPanneau v-if="proprietaire && journal.length" titre="Journal" icone="fa-solid fa-clock-rotate-left">
        <ol class="flex flex-col gap-3">
          <li v-for="e in journalAffiche" :key="e.id" class="text-[13px]/[1.45] text-af-corps">
            <span class="font-semibold text-af-encre">{{ e.utilisateur_nom || 'Un membre' }}</span>
            {{ LIBELLES_JOURNAL[e.action] }}
            <template v-if="e.detail">« {{ e.detail }} »</template>
            <span class="block text-[12px] text-af-atone">{{ heure(e.created_at) }}</span>
          </li>
        </ol>
        <button v-if="journal.length > 8" type="button" class="mt-3 text-[13px] font-semibold text-af-chocolat hover:underline" @click="journalComplet = !journalComplet">
          {{ journalComplet ? 'Réduire' : `Tout afficher (${journal.length})` }}
        </button>
      </AfricansPanneau>

      <CoffreProtection />
    </template>

    <CoffreVisionneuse :document="ouvert" @fermer="ouvert = null" />
    <CoffreFormulaireDepot v-if="coffre" v-model="depot" :coffre-id="coffre.id" :personnes="personnes" @depose="signaler('Document déposé et chiffré.'); charger()" />

    <AfricansModale v-model="retraitOuvert" titre="Mettre à la corbeille ?" :sous-titre="aRetirer?.titre" icone="fa-solid fa-trash" ton="chocolat">
      <p class="text-[15px]/[1.5] text-af-corps">Le document quitte le coffre. Il se reprend pendant 30 jours depuis la corbeille, puis son fichier est effacé.</p>
      <template #actions>
        <AfricansBouton variante="secondaire" @click="aRetirer = null">Garder</AfricansBouton>
        <AfricansBouton icone="fa-solid fa-trash" :desactive="retraitEnCours" :tourne="retraitEnCours" @click="confirmerRetrait">Mettre à la corbeille</AfricansBouton>
      </template>
    </AfricansModale>

    <AfricansModale v-model="suppression" titre="Supprimer ce coffre ?" :sous-titre="coffre?.nom" icone="fa-solid fa-trash" ton="chocolat">
      <p class="text-[15px]/[1.5] text-af-corps">
        Les {{ docs.length }} document{{ docs.length > 1 ? 's' : '' }} du coffre seront effacés du serveur et ses membres n’y auront plus accès.
        Cette suppression est définitive.
      </p>
      <template #actions>
        <AfricansBouton variante="secondaire" @click="suppression = false">Garder le coffre</AfricansBouton>
        <AfricansBouton icone="fa-solid fa-trash" @click="supprimer">Supprimer</AfricansBouton>
      </template>
    </AfricansModale>
  </NuxtLayout>
</template>
