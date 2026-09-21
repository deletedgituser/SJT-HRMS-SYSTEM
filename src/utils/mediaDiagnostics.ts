export function mediaDebug(event: string): void {
  if (import.meta.env.DEV) console.debug(`[media-debug] ${event}`)
}
