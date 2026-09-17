export interface MediaRecord { id: string; assessmentId: string; originalFilename: string; internalFilename: string; relativePath: string; mediaType: 'VIDEO' | 'AUDIO'; durationSeconds: number | null; fileSizeBytes: number; thumbnailRelativePath: string | null }
export interface MediaCandidate { sourcePath: string; originalFilename: string; mediaType: 'VIDEO' | 'AUDIO'; fileSizeBytes: number }
