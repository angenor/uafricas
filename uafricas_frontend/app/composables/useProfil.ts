// Composable pour la gestion du profil utilisateur
import { useUserStore } from '~/stores/user'

/** Reponse API standardisee */
interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

/** Profil complet de l'utilisateur */
export interface Profil {
  id: string
  nom: string
  prenom: string
  email: string
  slug: string | null
  photo_url: string | null
  telephone: string | null
  genre: string
  date_naissance: string | null
  fonction: string | null
  localite: string | null
  ville: string | null
  biographie: string | null
  langue_preferee: string
  pays_origine_id: string | null
  pays_residence_id: string | null
  /** `resident_afrique`, `diaspora`, `afrodescendant`, `ami_afrique` ; null = non renseigné */
  lien_afrique: string | null
  pays_naissance_id: string | null
  etat: string
  email_verifie: boolean
  roles: string[]
  derniere_connexion: string | null
  created_at: string
}

/** Donnees pour modifier le profil */
export interface ModifierProfilForm {
  nom?: string
  prenom?: string
  telephone?: string
  genre?: string
  date_naissance?: string | null
  fonction?: string
  localite?: string
  ville?: string
  biographie?: string
  langue_preferee?: string
  pays_residence_id?: string
  pays_origine_id?: string
  /** Envoyé avec `pays_naissance_id` quand il vaut `afrodescendant` */
  lien_afrique?: string
  pays_naissance_id?: string
}

/** Donnees pour changer le mot de passe */
export interface ChangerMotDePasseForm {
  ancien_mot_de_passe: string
  nouveau_mot_de_passe: string
  confirmation_mot_de_passe: string
}

export const useProfil = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { t } = useI18n()

  const profil = ref<Profil | null>(null)
  const loading = ref(false)
  const error = ref<string | null>(null)
  const success = ref<string | null>(null)

  /** Headers avec token d'authentification */
  const authHeaders = computed(() => ({
    Authorization: `Bearer ${userStore.accessToken}`,
  }))

  /** Charger le profil complet depuis le backend */
  const chargerProfil = async () => {
    loading.value = true
    error.value = null

    try {
      const reponse = await $fetch<ApiResponse<Profil>>(
        `${apiBase}/api/auth/moi`,
        { headers: authHeaders.value },
      )

      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || t('profil.compte.erreur_chargement'))
      }

      profil.value = reponse.data
      return reponse.data
    }
    catch (e: any) {
      error.value = e?.data?.error || e?.message || t('profil.compte.erreur_reseau')
      throw e
    }
    finally {
      loading.value = false
    }
  }

  /** Modifier le profil */
  const modifierProfil = async (data: ModifierProfilForm) => {
    loading.value = true
    error.value = null
    success.value = null

    try {
      const reponse = await $fetch<ApiResponse<Profil>>(
        `${apiBase}/api/auth/profil`,
        {
          method: 'PUT',
          headers: authHeaders.value,
          body: data,
        },
      )

      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || t('profil.compte.erreur_modification'))
      }

      profil.value = reponse.data

      // Mettre a jour le store Pinia avec les nouvelles infos basiques
      if (userStore.user) {
        userStore.user.nom = reponse.data.nom
        userStore.user.prenom = reponse.data.prenom
        userStore.user.photo_url = reponse.data.photo_url
      }

      success.value = t('profil.compte.profil_modifie')
      return reponse.data
    }
    catch (e: any) {
      error.value = e?.data?.error || e?.message || t('profil.compte.erreur_reseau')
      throw e
    }
    finally {
      loading.value = false
    }
  }

/** Envoyer la couverture du profil, déjà recadrée à 960 × 320 (fil v2, étape 9). */
  const changerCouverture = async (image: Blob): Promise<string> => {
    const formData = new FormData()
    formData.append('couverture', image, 'couverture.jpg')
    const reponse = await $fetch<ApiResponse<{ couverture_url: string }>>(`${apiBase}/api/auth/profil/couverture`, {
      method: 'POST',
      headers: authHeaders.value,
      body: formData,
    })
    if (!reponse.success || !reponse.data) throw new Error(reponse.error || t('profil.recadrer.erreur'))
    return reponse.data.couverture_url
  }

  /** Uploader une photo de profil */
  const changerPhoto = async (fichier: Blob) => {
    loading.value = true
    error.value = null
    success.value = null

    try {
      const formData = new FormData()
      formData.append('photo', fichier, fichier instanceof File ? fichier.name : 'photo.jpg')

      const reponse = await $fetch<ApiResponse<{ photo_url: string }>>(
        `${apiBase}/api/auth/profil/photo`,
        {
          method: 'POST',
          headers: authHeaders.value,
          body: formData,
        },
      )

      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || t('profil.compte.erreur_photo'))
      }

      // Mettre a jour la photo dans le profil et le store
      if (profil.value) {
        profil.value.photo_url = reponse.data.photo_url
      }
      if (userStore.user) {
        userStore.user.photo_url = reponse.data.photo_url
      }

      success.value = t('profil.compte.photo_modifiee')
      return reponse.data.photo_url
    }
    catch (e: any) {
      error.value = e?.data?.error || e?.message || t('profil.compte.erreur_reseau')
      throw e
    }
    finally {
      loading.value = false
    }
  }

  /** Changer le mot de passe */
  const changerMotDePasse = async (data: ChangerMotDePasseForm) => {
    loading.value = true
    error.value = null
    success.value = null

    try {
      const reponse = await $fetch<ApiResponse<{ message: string }>>(
        `${apiBase}/api/auth/changer-mot-de-passe`,
        {
          method: 'POST',
          headers: authHeaders.value,
          body: data,
        },
      )

      if (!reponse.success) {
        throw new Error(reponse.error || t('profil.compte.erreur_mot_de_passe'))
      }

      success.value = reponse.data?.message || t('profil.compte.mot_de_passe_modifie')
      return true
    }
    catch (e: any) {
      error.value = e?.data?.error || e?.message || t('profil.compte.erreur_reseau')
      throw e
    }
    finally {
      loading.value = false
    }
  }

  /** Effacer les messages */
  const effacerMessages = () => {
    error.value = null
    success.value = null
  }

  return {
    profil: readonly(profil),
    loading: readonly(loading),
    error: readonly(error),
    success: readonly(success),
    chargerProfil,
    modifierProfil,
    changerCouverture,
    changerPhoto,
    changerMotDePasse,
    effacerMessages,
  }
}
