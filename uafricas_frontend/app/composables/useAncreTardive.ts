/**
 * Garde la page calée sur une section tant que le contenu placé au-dessus
 * d'elle se charge (cartes, images). Sans cela, l'ancre est atteinte puis
 * repoussée plus bas par ce qui arrive après. Le moindre geste du visiteur
 * (molette, doigt, clic, clavier) rend la main.
 */
export const useAncreTardive = (id: string) => {
  const GESTES = ['wheel', 'touchstart', 'pointerdown', 'keydown'] as const
  let observateur: ResizeObserver | null = null
  let minuterie: ReturnType<typeof setTimeout> | undefined

  const relacher = () => {
    observateur?.disconnect()
    observateur = null
    clearTimeout(minuterie)
    for (const geste of GESTES) window.removeEventListener(geste, relacher)
  }

  const caler = () => {
    relacher()
    const section = document.getElementById(id)
    if (!section) return
    // Appelé d'emblée, puis à chaque changement de hauteur de la page.
    observateur = new ResizeObserver(() => section.scrollIntoView({ block: 'start', behavior: 'instant' }))
    observateur.observe(document.body)
    for (const geste of GESTES) window.addEventListener(geste, relacher, { passive: true })
  }

  /** Rend la main après un délai : les dernières images ont le temps d'arriver. */
  const relacherDans = (ms: number) => {
    clearTimeout(minuterie)
    if (observateur) minuterie = setTimeout(relacher, ms)
  }

  onBeforeUnmount(relacher)

  return { caler, relacher, relacherDans }
}
