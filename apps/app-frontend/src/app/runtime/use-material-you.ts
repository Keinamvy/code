import {
	argbFromHex,
	argbFromRgb,
	blueFromArgb,
	Contrast,
	greenFromArgb,
	Hct,
	hexFromArgb,
	MaterialDynamicColors,
	QuantizerCelebi,
	redFromArgb,
	SchemeTonalSpot,
	Score,
} from '@material/material-color-utilities'
import { computed, type MaybeRefOrGetter, readonly, ref, toValue, watch } from 'vue'

import {
	type ActiveTheme,
	prefersReducedTransparency,
	syncFrostedDocumentClasses,
	useTheme,
} from '@/composables/use-theme'

export const BRAND_DARK_HEX = '#1bd96a'
export const BRAND_LIGHT_HEX = '#00af5c'

export type MaterialMode = 'light' | 'dark' | 'oled'

export type M3PaletteCssVars = Record<
	| '--md-sys-color-primary'
	| '--md-sys-color-on-primary'
	| '--md-sys-color-primary-container'
	| '--md-sys-color-on-primary-container'
	| '--md-sys-color-secondary'
	| '--md-sys-color-on-secondary'
	| '--md-sys-color-secondary-container'
	| '--md-sys-color-on-secondary-container'
	| '--md-sys-color-tertiary'
	| '--md-sys-color-on-tertiary'
	| '--md-sys-color-tertiary-container'
	| '--md-sys-color-on-tertiary-container'
	| '--md-sys-color-error'
	| '--md-sys-color-on-error'
	| '--md-sys-color-error-container'
	| '--md-sys-color-on-error-container'
	| '--md-sys-color-surface'
	| '--md-sys-color-surface-dim'
	| '--md-sys-color-surface-bright'
	| '--md-sys-color-surface-container-lowest'
	| '--md-sys-color-surface-container-low'
	| '--md-sys-color-surface-container'
	| '--md-sys-color-surface-container-high'
	| '--md-sys-color-surface-container-highest'
	| '--md-sys-color-on-surface'
	| '--md-sys-color-on-surface-variant'
	| '--md-sys-color-outline'
	| '--md-sys-color-outline-variant'
	| '--md-sys-color-scrim'
	| '--md-sys-color-inverse-surface'
	| '--md-sys-color-inverse-on-surface'
	| '--surface-1'
	| '--surface-1-5'
	| '--surface-2'
	| '--surface-2-5'
	| '--surface-3'
	| '--surface-4'
	| '--surface-5'
	| '--color-bg'
	| '--color-raised-bg'
	| '--color-super-raised-bg'
	| '--color-button-bg'
	| '--color-button-border'
	| '--color-divider'
	| '--color-divider-dark'
	| '--color-text-primary'
	| '--color-text-default'
	| '--color-text-tertiary'
	| '--color-brand'
	| '--color-brand-highlight'
	| '--color-brand-shadow'
	| '--color-button-bg-selected'
	| '--color-button-text-selected'
	| '--color-accent-contrast'
	| '--brand-gradient-bg'
	| '--brand-gradient-strong-bg'
	| '--brand-gradient-button'
	| '--brand-gradient-border'
	| '--brand-gradient-fade-out-color'
	| '--glass-tint-rgb'
	| '--glass-border'
	| '--glass-specular',
	string
>

export interface MaterialYouSyncOptions {
	activeTheme: ActiveTheme
	advancedRendering?: boolean
	reducedTransparency?: boolean
	seedColor?: string | number | null
	glassBlurPx?: number
	glassOpacity?: number
	bgScrimOpacity?: number
}

export interface UseMaterialYouOptions {
	seedColor?: MaybeRefOrGetter<string | number | null | undefined>
	seedImageUrl?: MaybeRefOrGetter<string | null | undefined>
	glassBlurPx?: MaybeRefOrGetter<number | undefined>
	glassOpacity?: MaybeRefOrGetter<number | undefined>
	bgScrimOpacity?: MaybeRefOrGetter<number | undefined>
}

const DEFAULT_GLASS_BLUR_PX = 20
const DEFAULT_GLASS_OPACITY = 0.72
const DEFAULT_BG_SCRIM_OPACITY = 0.45
const MAX_EXTRACT_DIMENSION = 128
const HEX_COLOR_PATTERN = /^#?([0-9a-f]{3}|[0-9a-f]{6}|[0-9a-f]{8})$/i

const GLASS_CSS_VARS = ['--glass-blur', '--glass-opacity', '--bg-scrim-opacity'] as const

const PALETTE_CSS_VARS: readonly (keyof M3PaletteCssVars)[] = [
	'--md-sys-color-primary',
	'--md-sys-color-on-primary',
	'--md-sys-color-primary-container',
	'--md-sys-color-on-primary-container',
	'--md-sys-color-secondary',
	'--md-sys-color-on-secondary',
	'--md-sys-color-secondary-container',
	'--md-sys-color-on-secondary-container',
	'--md-sys-color-tertiary',
	'--md-sys-color-on-tertiary',
	'--md-sys-color-tertiary-container',
	'--md-sys-color-on-tertiary-container',
	'--md-sys-color-error',
	'--md-sys-color-on-error',
	'--md-sys-color-error-container',
	'--md-sys-color-on-error-container',
	'--md-sys-color-surface',
	'--md-sys-color-surface-dim',
	'--md-sys-color-surface-bright',
	'--md-sys-color-surface-container-lowest',
	'--md-sys-color-surface-container-low',
	'--md-sys-color-surface-container',
	'--md-sys-color-surface-container-high',
	'--md-sys-color-surface-container-highest',
	'--md-sys-color-on-surface',
	'--md-sys-color-on-surface-variant',
	'--md-sys-color-outline',
	'--md-sys-color-outline-variant',
	'--md-sys-color-scrim',
	'--md-sys-color-inverse-surface',
	'--md-sys-color-inverse-on-surface',
	'--surface-1',
	'--surface-1-5',
	'--surface-2',
	'--surface-2-5',
	'--surface-3',
	'--surface-4',
	'--surface-5',
	'--color-bg',
	'--color-raised-bg',
	'--color-super-raised-bg',
	'--color-button-bg',
	'--color-button-border',
	'--color-divider',
	'--color-divider-dark',
	'--color-text-primary',
	'--color-text-default',
	'--color-text-tertiary',
	'--color-brand',
	'--color-brand-highlight',
	'--color-brand-shadow',
	'--color-button-bg-selected',
	'--color-button-text-selected',
	'--color-accent-contrast',
	'--brand-gradient-bg',
	'--brand-gradient-strong-bg',
	'--brand-gradient-button',
	'--brand-gradient-border',
	'--brand-gradient-fade-out-color',
	'--glass-tint-rgb',
	'--glass-border',
	'--glass-specular',
]

function clamp(value: number, min: number, max: number): number {
	return Math.min(max, Math.max(min, value))
}

function rgbaFromArgb(argb: number, alpha: number): string {
	return `rgba(${redFromArgb(argb)}, ${greenFromArgb(argb)}, ${blueFromArgb(argb)}, ${alpha})`
}

export function getBrandSeedArgb(mode: MaterialMode | ActiveTheme = 'dark'): number {
	return argbFromHex(mode === 'light' ? BRAND_LIGHT_HEX : BRAND_DARK_HEX)
}

function resolveSeedArgb(
	seedColor: string | number | null | undefined,
	mode: MaterialMode,
): number {
	if (typeof seedColor === 'number' && Number.isFinite(seedColor)) {
		return Math.trunc(seedColor)
	}
	if (typeof seedColor === 'string') {
		const trimmed = seedColor.trim()
		if (HEX_COLOR_PATTERN.test(trimmed)) {
			try {
				return argbFromHex(trimmed)
			} catch {
				return getBrandSeedArgb(mode)
			}
		}
	}
	return getBrandSeedArgb(mode)
}

function loadImageElement(imageUrl: string): Promise<HTMLImageElement> {
	return new Promise((resolve, reject) => {
		const img = new Image()
		img.crossOrigin = 'anonymous'

		const cleanup = () => {
			img.onload = null
			img.onerror = null
		}

		img.onload = () => {
			cleanup()
			resolve(img)
		}
		img.onerror = () => {
			cleanup()
			reject(new Error('Failed to load seed image'))
		}

		img.src = imageUrl

		if (img.complete && img.naturalWidth > 0) {
			cleanup()
			resolve(img)
		}
	})
}

/**
 * Extracts a representative Material You seed ARGB color from an image URL using
 * an offscreen canvas (capped at 128x128), QuantizerCelebi, and Score.
 * Falls back to Modrinth brand green on load, CORS, or decode errors.
 */
export async function extractSeedColorFromImage(
	imageUrl: string,
	fallbackColorArgb = getBrandSeedArgb('dark'),
): Promise<number> {
	if (!imageUrl || typeof document === 'undefined' || typeof Image === 'undefined') {
		return fallbackColorArgb
	}

	try {
		const img = await loadImageElement(imageUrl)
		const naturalWidth = img.naturalWidth || img.width
		const naturalHeight = img.naturalHeight || img.height
		if (!naturalWidth || !naturalHeight) {
			return fallbackColorArgb
		}

		const scale = Math.min(1, MAX_EXTRACT_DIMENSION / Math.max(naturalWidth, naturalHeight))
		const width = Math.max(1, Math.round(naturalWidth * scale))
		const height = Math.max(1, Math.round(naturalHeight * scale))

		const canvas = document.createElement('canvas')
		canvas.width = width
		canvas.height = height
		const context = canvas.getContext('2d', { willReadFrequently: true })
		if (!context) {
			return fallbackColorArgb
		}

		context.drawImage(img, 0, 0, width, height)
		const { data } = context.getImageData(0, 0, width, height)

		const pixels: number[] = []
		for (let i = 0; i < data.length; i += 4) {
			const alpha = data[i + 3]
			if (alpha < 128) continue
			pixels.push(argbFromRgb(data[i], data[i + 1], data[i + 2]))
		}

		if (pixels.length === 0) {
			return fallbackColorArgb
		}

		const quantized = QuantizerCelebi.quantize(pixels, 128)
		const ranked = Score.score(quantized, {
			desired: 1,
			fallbackColorARGB: fallbackColorArgb,
			filter: true,
		})
		return ranked[0] ?? fallbackColorArgb
	} catch {
		return fallbackColorArgb
	}
}

/**
 * Generates Material 3 semantic tokens and derived Modrinth surface/brand CSS
 * variables from a seed ARGB color for light, dark, or OLED mode.
 */
export function generateM3Palette(seedArgb: number, mode: MaterialMode): M3PaletteCssVars {
	const isDark = mode !== 'light'
	const sourceHct = Hct.fromInt(seedArgb)
	const scheme = new SchemeTonalSpot(sourceHct, isDark, 0.0)
	const colors = new MaterialDynamicColors()

	const primaryArgb = scheme.getArgb(colors.primary())
	const onPrimaryArgb = scheme.getArgb(colors.onPrimary())
	const primaryContainerArgb = scheme.getArgb(colors.primaryContainer())
	const onPrimaryContainerArgb = scheme.getArgb(colors.onPrimaryContainer())

	const secondaryArgb = scheme.getArgb(colors.secondary())
	const onSecondaryArgb = scheme.getArgb(colors.onSecondary())
	const secondaryContainerArgb = scheme.getArgb(colors.secondaryContainer())
	const onSecondaryContainerArgb = scheme.getArgb(colors.onSecondaryContainer())

	const tertiaryArgb = scheme.getArgb(colors.tertiary())
	const onTertiaryArgb = scheme.getArgb(colors.onTertiary())
	const tertiaryContainerArgb = scheme.getArgb(colors.tertiaryContainer())
	const onTertiaryContainerArgb = scheme.getArgb(colors.onTertiaryContainer())

	const scrimArgb = scheme.getArgb(colors.scrim())
	const inverseSurfaceArgb = scheme.getArgb(colors.inverseSurface())
	const inverseOnSurfaceArgb = scheme.getArgb(colors.inverseOnSurface())

	let surfaceArgb: number
	let surfaceDimArgb: number
	let surfaceBrightArgb: number
	let surfaceContainerLowestArgb: number
	let surfaceContainerLowArgb: number
	let surfaceContainerArgb: number
	let surfaceContainerHighArgb: number
	let surfaceContainerHighestArgb: number
	let onSurfaceArgb: number
	let onSurfaceVariantArgb: number
	let outlineArgb: number
	let outlineVariantArgb: number
	let textDefaultArgb: number
	let surface1: string
	let surface15: string
	let surface2: string
	let surface25: string
	let surface3: string
	let surface4: string
	let surface5: string

	if (mode === 'oled') {
		const oledOnSurfaceTone = Math.max(94, Contrast.lighterUnsafe(15, 7.0))
		const oledOnSurfaceVariantTone = Math.max(78, Contrast.lighterUnsafe(15, 4.5))

		surfaceArgb = 0xff000000
		surfaceDimArgb = 0xff000000
		surfaceBrightArgb = scheme.neutralPalette.tone(18)
		surfaceContainerLowestArgb = 0xff000000
		surfaceContainerLowArgb = scheme.neutralPalette.tone(4)
		surfaceContainerArgb = scheme.neutralPalette.tone(7)
		surfaceContainerHighArgb = scheme.neutralPalette.tone(11)
		surfaceContainerHighestArgb = scheme.neutralPalette.tone(15)
		onSurfaceArgb = scheme.neutralPalette.tone(oledOnSurfaceTone)
		onSurfaceVariantArgb = scheme.neutralVariantPalette.tone(oledOnSurfaceVariantTone)
		outlineArgb = scheme.neutralVariantPalette.tone(55)
		outlineVariantArgb = scheme.neutralVariantPalette.tone(24)
		textDefaultArgb = scheme.neutralPalette.tone(86)

		surface1 = '#000000'
		surface15 = hexFromArgb(surfaceContainerLowArgb)
		surface2 = hexFromArgb(surfaceContainerArgb)
		surface25 = hexFromArgb(scheme.neutralPalette.tone(9))
		surface3 = hexFromArgb(surfaceContainerHighArgb)
		surface4 = hexFromArgb(surfaceContainerHighestArgb)
		surface5 = hexFromArgb(outlineVariantArgb)
	} else {
		surfaceArgb = scheme.getArgb(colors.surface())
		surfaceDimArgb = scheme.getArgb(colors.surfaceDim())
		surfaceBrightArgb = scheme.getArgb(colors.surfaceBright())
		surfaceContainerLowestArgb = scheme.getArgb(colors.surfaceContainerLowest())
		surfaceContainerLowArgb = scheme.getArgb(colors.surfaceContainerLow())
		surfaceContainerArgb = scheme.getArgb(colors.surfaceContainer())
		surfaceContainerHighArgb = scheme.getArgb(colors.surfaceContainerHigh())
		surfaceContainerHighestArgb = scheme.getArgb(colors.surfaceContainerHighest())
		onSurfaceArgb = scheme.getArgb(colors.onSurface())
		onSurfaceVariantArgb = scheme.getArgb(colors.onSurfaceVariant())
		outlineArgb = scheme.getArgb(colors.outline())
		outlineVariantArgb = scheme.getArgb(colors.outlineVariant())

		if (mode === 'light') {
			textDefaultArgb = scheme.neutralVariantPalette.tone(20)
			surface1 = hexFromArgb(surfaceContainerArgb)
			surface15 = hexFromArgb(scheme.neutralPalette.tone(95))
			surface2 = hexFromArgb(surfaceContainerLowArgb)
			surface25 = hexFromArgb(scheme.neutralPalette.tone(97))
			surface3 = hexFromArgb(surfaceArgb)
			surface4 = hexFromArgb(surfaceContainerLowestArgb)
			surface5 = hexFromArgb(outlineVariantArgb)
		} else {
			textDefaultArgb = scheme.neutralPalette.tone(85)
			surface1 = hexFromArgb(surfaceArgb)
			surface15 = hexFromArgb(surfaceContainerLowArgb)
			surface2 = hexFromArgb(surfaceContainerArgb)
			surface25 = hexFromArgb(scheme.neutralPalette.tone(15))
			surface3 = hexFromArgb(surfaceContainerHighArgb)
			surface4 = hexFromArgb(surfaceContainerHighestArgb)
			surface5 = hexFromArgb(outlineVariantArgb)
		}
	}

	const surfaceContainerLowHex = hexFromArgb(surfaceContainerLowArgb)
	const surfaceContainerHex = hexFromArgb(surfaceContainerArgb)
	const primaryHex = hexFromArgb(primaryArgb)
	const onPrimaryHex = hexFromArgb(onPrimaryArgb)
	const primaryContainerHex = hexFromArgb(primaryContainerArgb)
	const onPrimaryContainerHex = hexFromArgb(onPrimaryContainerArgb)
	const onSurfaceHex = hexFromArgb(onSurfaceArgb)
	const onSurfaceVariantHex = hexFromArgb(onSurfaceVariantArgb)
	const outlineHex = hexFromArgb(outlineArgb)
	const outlineVariantHex = hexFromArgb(outlineVariantArgb)

	return {
		'--md-sys-color-primary': primaryHex,
		'--md-sys-color-on-primary': onPrimaryHex,
		'--md-sys-color-primary-container': primaryContainerHex,
		'--md-sys-color-on-primary-container': onPrimaryContainerHex,
		'--md-sys-color-secondary': hexFromArgb(secondaryArgb),
		'--md-sys-color-on-secondary': hexFromArgb(onSecondaryArgb),
		'--md-sys-color-secondary-container': hexFromArgb(secondaryContainerArgb),
		'--md-sys-color-on-secondary-container': hexFromArgb(onSecondaryContainerArgb),
		'--md-sys-color-tertiary': hexFromArgb(tertiaryArgb),
		'--md-sys-color-on-tertiary': hexFromArgb(onTertiaryArgb),
		'--md-sys-color-tertiary-container': hexFromArgb(tertiaryContainerArgb),
		'--md-sys-color-on-tertiary-container': hexFromArgb(onTertiaryContainerArgb),
		'--md-sys-color-error': isDark ? '#ffb4ab' : '#ba1a1a',
		'--md-sys-color-on-error': isDark ? '#690005' : '#ffffff',
		'--md-sys-color-error-container': isDark ? '#93000a' : '#ffdad6',
		'--md-sys-color-on-error-container': isDark ? '#ffdad6' : '#410002',
		'--md-sys-color-surface': hexFromArgb(surfaceArgb),
		'--md-sys-color-surface-dim': hexFromArgb(surfaceDimArgb),
		'--md-sys-color-surface-bright': hexFromArgb(surfaceBrightArgb),
		'--md-sys-color-surface-container-lowest': hexFromArgb(surfaceContainerLowestArgb),
		'--md-sys-color-surface-container-low': surfaceContainerLowHex,
		'--md-sys-color-surface-container': surfaceContainerHex,
		'--md-sys-color-surface-container-high': hexFromArgb(surfaceContainerHighArgb),
		'--md-sys-color-surface-container-highest': hexFromArgb(surfaceContainerHighestArgb),
		'--md-sys-color-on-surface': onSurfaceHex,
		'--md-sys-color-on-surface-variant': onSurfaceVariantHex,
		'--md-sys-color-outline': outlineHex,
		'--md-sys-color-outline-variant': outlineVariantHex,
		'--md-sys-color-scrim': hexFromArgb(scrimArgb),
		'--md-sys-color-inverse-surface': hexFromArgb(inverseSurfaceArgb),
		'--md-sys-color-inverse-on-surface': hexFromArgb(inverseOnSurfaceArgb),

		'--surface-1': surface1,
		'--surface-1-5': surface15,
		'--surface-2': surface2,
		'--surface-2-5': surface25,
		'--surface-3': surface3,
		'--surface-4': surface4,
		'--surface-5': surface5,

		'--color-bg': surface1,
		'--color-raised-bg': surface3,
		'--color-super-raised-bg': surface4,
		'--color-button-bg': surface4,
		'--color-button-border': rgbaFromArgb(outlineArgb, 0.3),
		'--color-divider': outlineVariantHex,
		'--color-divider-dark': outlineHex,

		'--color-text-primary': onSurfaceHex,
		'--color-text-default': hexFromArgb(textDefaultArgb),
		'--color-text-tertiary': onSurfaceVariantHex,

		'--color-brand': primaryHex,
		'--color-brand-highlight': rgbaFromArgb(primaryArgb, 0.22),
		'--color-brand-shadow': rgbaFromArgb(primaryArgb, 0.65),
		'--color-button-bg-selected': primaryContainerHex,
		'--color-button-text-selected': onPrimaryContainerHex,
		'--color-accent-contrast': onPrimaryHex,

		'--brand-gradient-bg': `linear-gradient(0deg, ${rgbaFromArgb(primaryContainerArgb, isDark ? 0.24 : 0.28)} 0%, ${rgbaFromArgb(tertiaryContainerArgb, isDark ? 0.16 : 0.2)} 100%)`,
		'--brand-gradient-strong-bg': `linear-gradient(270deg, color-mix(in srgb, ${surfaceContainerLowHex} 92%, ${primaryHex} 8%) 0%, color-mix(in srgb, ${surfaceContainerHex} 86%, ${primaryHex} 14%) 100%)`,
		'--brand-gradient-button': isDark ? 'rgba(255, 255, 255, 0.08)' : 'rgba(255, 255, 255, 0.55)',
		'--brand-gradient-border': rgbaFromArgb(outlineVariantArgb, 0.55),
		'--brand-gradient-fade-out-color': `linear-gradient(to bottom, ${rgbaFromArgb(surfaceContainerLowArgb, 0)}, ${surfaceContainerLowHex} 75%)`,

		'--glass-tint-rgb': isDark ? '0, 0, 0' : '255, 255, 255',
		'--glass-border':
			mode === 'oled'
				? 'rgba(255, 255, 255, 0.08)'
				: isDark
					? 'rgba(255, 255, 255, 0.1)'
					: 'rgba(24, 29, 24, 0.1)',
		'--glass-specular':
			mode === 'oled'
				? 'inset 0 1px 0 rgba(255, 255, 255, 0.09)'
				: isDark
					? 'inset 0 1px 0 rgba(255, 255, 255, 0.12)'
					: 'inset 0 1px 0 rgba(255, 255, 255, 0.65)',
	}
}

function clearManagedCssVars(root: HTMLElement): void {
	for (const key of PALETTE_CSS_VARS) {
		root.style.removeProperty(key)
	}
	for (const key of GLASS_CSS_VARS) {
		root.style.removeProperty(key)
	}
}

/**
 * Synchronizes M3 dynamic palette tokens, glass CSS variables, and frosted
 * root classes on document.documentElement. Clears all overrides in retro mode.
 */
export function syncMaterialYouTheme(options: MaterialYouSyncOptions): M3PaletteCssVars | null {
	const {
		activeTheme,
		advancedRendering = true,
		reducedTransparency = prefersReducedTransparency.value,
		seedColor = null,
		glassBlurPx = DEFAULT_GLASS_BLUR_PX,
		glassOpacity = DEFAULT_GLASS_OPACITY,
		bgScrimOpacity = DEFAULT_BG_SCRIM_OPACITY,
	} = options

	syncFrostedDocumentClasses(activeTheme, advancedRendering, reducedTransparency)

	if (typeof document === 'undefined') {
		return activeTheme === 'retro'
			? null
			: generateM3Palette(resolveSeedArgb(seedColor, activeTheme), activeTheme)
	}

	const root = document.documentElement
	if (activeTheme === 'retro') {
		clearManagedCssVars(root)
		return null
	}

	const resolvedSeedArgb = resolveSeedArgb(seedColor, activeTheme)
	const palette = generateM3Palette(resolvedSeedArgb, activeTheme)

	for (const [key, value] of Object.entries(palette)) {
		root.style.setProperty(key, value)
	}

	const isOpaque = !advancedRendering || reducedTransparency
	const resolvedBlur = isOpaque
		? 0
		: clamp(Number.isFinite(glassBlurPx) ? glassBlurPx : DEFAULT_GLASS_BLUR_PX, 0, 40)
	const resolvedOpacity = isOpaque
		? 1
		: clamp(Number.isFinite(glassOpacity) ? glassOpacity : DEFAULT_GLASS_OPACITY, 0.4, 0.95)
	const resolvedScrimOpacity = clamp(
		Number.isFinite(bgScrimOpacity) ? bgScrimOpacity : DEFAULT_BG_SCRIM_OPACITY,
		0,
		0.8,
	)

	root.style.setProperty('--glass-blur', `${resolvedBlur}px`)
	root.style.setProperty('--glass-opacity', `${resolvedOpacity}`)
	root.style.setProperty('--bg-scrim-opacity', `${resolvedScrimOpacity}`)

	return palette
}

/**
 * Coordinates app-wide Material You palette generation, wallpaper seed extraction,
 * and frosted glass CSS tokens with the active theme and accessibility state.
 */
export function useMaterialYou(options: UseMaterialYouOptions = {}) {
	const theme = useTheme()
	const extractedSeedArgb = ref<number | null>(null)
	const manualSeedArgb = ref<number | null>(null)
	const isExtracting = ref(false)
	const currentPalette = ref<M3PaletteCssVars | null>(null)
	let extractToken = 0

	const effectiveSeedArgb = computed(() => {
		const mode: MaterialMode = theme.active === 'retro' ? 'dark' : theme.active
		const optionSeed = toValue(options.seedColor)
		if (optionSeed != null) {
			return resolveSeedArgb(optionSeed, mode)
		}
		if (manualSeedArgb.value != null) {
			return manualSeedArgb.value
		}
		if (extractedSeedArgb.value != null) {
			return extractedSeedArgb.value
		}
		return getBrandSeedArgb(mode)
	})

	async function setSeedFromImage(imageUrl: string | null | undefined): Promise<number> {
		const requestId = ++extractToken
		const fallbackMode: MaterialMode = theme.active === 'retro' ? 'dark' : theme.active
		const fallbackArgb = getBrandSeedArgb(fallbackMode)

		if (!imageUrl) {
			extractedSeedArgb.value = null
			isExtracting.value = false
			return fallbackArgb
		}

		isExtracting.value = true
		const extracted = await extractSeedColorFromImage(imageUrl, fallbackArgb)
		if (requestId === extractToken) {
			extractedSeedArgb.value = extracted
			isExtracting.value = false
		}
		return extracted
	}

	function setSeedColor(seedColor: string | number | null): void {
		if (seedColor == null) {
			manualSeedArgb.value = null
			return
		}
		const mode: MaterialMode = theme.active === 'retro' ? 'dark' : theme.active
		manualSeedArgb.value = resolveSeedArgb(seedColor, mode)
	}

	function resetSeedColor(): void {
		++extractToken
		manualSeedArgb.value = null
		extractedSeedArgb.value = null
		isExtracting.value = false
	}

	function syncNow(): M3PaletteCssVars | null {
		const palette = syncMaterialYouTheme({
			activeTheme: theme.active,
			advancedRendering: theme.advancedRendering,
			reducedTransparency: prefersReducedTransparency.value,
			seedColor: effectiveSeedArgb.value,
			glassBlurPx: toValue(options.glassBlurPx),
			glassOpacity: toValue(options.glassOpacity),
			bgScrimOpacity: toValue(options.bgScrimOpacity),
		})
		currentPalette.value = palette
		return palette
	}

	if (options.seedImageUrl !== undefined) {
		watch(
			() => toValue(options.seedImageUrl),
			(url) => {
				void setSeedFromImage(url)
			},
			{ immediate: true },
		)
	}

	watch(
		[
			() => theme.active,
			() => theme.advancedRendering,
			prefersReducedTransparency,
			effectiveSeedArgb,
			() => toValue(options.glassBlurPx),
			() => toValue(options.glassOpacity),
			() => toValue(options.bgScrimOpacity),
		],
		() => {
			syncNow()
		},
		{ immediate: true },
	)

	return {
		seedArgb: readonly(effectiveSeedArgb),
		seedHex: computed(() => hexFromArgb(effectiveSeedArgb.value)),
		palette: readonly(currentPalette),
		isExtracting: readonly(isExtracting),
		setSeedFromImage,
		setSeedColor,
		resetSeedColor,
		sync: syncNow,
	}
}
