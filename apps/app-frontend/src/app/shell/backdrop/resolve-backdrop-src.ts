import { convertFileSrc } from '@tauri-apps/api/core'

const PASSTHROUGH_URL_PATTERN = /^(https?:|data:|blob:|asset:|tauri:)/i

export function resolveBackdropImageSrc(path: string | null | undefined): string | null {
	const trimmed = path?.trim()
	if (!trimmed) return null
	if (PASSTHROUGH_URL_PATTERN.test(trimmed)) {
		return trimmed
	}
	return convertFileSrc(trimmed)
}
