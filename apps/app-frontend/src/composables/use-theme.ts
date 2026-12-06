import { prepareThemeColorTransition } from '@modrinth/ui'
import { computed, reactive, readonly, ref, watch } from 'vue'

export const THEME_OPTIONS = ['dark', 'light', 'oled', 'retro', 'system'] as const
export const DARK_THEMES = ['dark', 'oled', 'retro'] as const

export type ColorTheme = (typeof THEME_OPTIONS)[number]
export type DarkTheme = (typeof DARK_THEMES)[number]
export type ActiveTheme = Exclude<ColorTheme, 'system'>
type NativeTheme = 'light' | 'dark'

const PREFERRED_THEME_KEY = 'modrinth-theme'
const PREFERRED_DARK_THEME_KEY = 'modrinth-preferred-dark-theme'

export function isDarkTheme(theme: string): theme is DarkTheme {
	return (DARK_THEMES as readonly string[]).includes(theme)
}

function loadPreferredTheme(): ColorTheme {
	try {
		const stored = window.localStorage.getItem(PREFERRED_THEME_KEY)
		if (stored && (THEME_OPTIONS as readonly string[]).includes(stored)) {
			return stored as ColorTheme
		}
	} catch {
		// storage blocked or full
	}

	for (const option of THEME_OPTIONS) {
		if (option !== 'system' && document.documentElement.classList.contains(`${option}-mode`)) {
			return option
		}
	}

	return 'dark'
}

function loadPreferredDarkTheme(): DarkTheme {
	try {
		const stored = window.localStorage.getItem(PREFERRED_DARK_THEME_KEY)
		if (stored && isDarkTheme(stored)) {
			return stored
		}
	} catch {
		// storage blocked or full
	}

	return 'dark'
}

const preferred = ref<ColorTheme>(loadPreferredTheme())
const preferredDark = ref<DarkTheme>(loadPreferredDarkTheme())
const advancedRendering = ref(true)
const syncAcrossDevices = ref(false)
const nativeThemeQuery = window.matchMedia('(prefers-color-scheme: dark)')
const reducedTransparencyQuery = window.matchMedia('(prefers-reduced-transparency: reduce)')
const reducedMotionQuery = window.matchMedia('(prefers-reduced-motion: reduce)')
const native = ref<NativeTheme>(nativeThemeQuery.matches ? 'dark' : 'light')
const reducedTransparency = ref(reducedTransparencyQuery.matches)
const active = computed<ActiveTheme>(() => {
	if (preferred.value !== 'system') {
		return preferred.value
	}

	return native.value === 'light' ? 'light' : preferredDark.value
})

nativeThemeQuery.addEventListener('change', (event) => {
	native.value = event.matches ? 'dark' : 'light'
})

reducedTransparencyQuery.addEventListener('change', (event) => {
	reducedTransparency.value = event.matches
})

export function syncFrostedDocumentClasses(
	currentTheme: ActiveTheme,
	isAdvancedRendering: boolean,
	isReducedTransparency: boolean,
): void {
	if (typeof document === 'undefined') return

	const html = document.documentElement
	const isFrosted = currentTheme !== 'retro'
	const isOpaque = isFrosted && (!isAdvancedRendering || isReducedTransparency)

	html.classList.toggle('app-frosted', isFrosted)
	html.classList.toggle('app-frosted-opaque', isOpaque)
}

export const prefersReducedTransparency = readonly(reducedTransparency)

watch(preferred, (selectedTheme) => {
	if (isDarkTheme(selectedTheme)) {
		preferredDark.value = selectedTheme
	}
})

watch(
	preferred,
	(theme) => {
		try {
			window.localStorage.setItem(PREFERRED_THEME_KEY, theme)
		} catch {
			// storage blocked or full
		}
	},
	{ immediate: true },
)

watch(preferredDark, (theme) => {
	try {
		window.localStorage.setItem(PREFERRED_DARK_THEME_KEY, theme)
	} catch {
		// storage blocked or full
	}
})

watch(
	active,
	(theme, previousTheme) => {
		if (previousTheme && previousTheme !== theme && !reducedMotionQuery.matches) {
			prepareThemeColorTransition()
		}

		const html = document.documentElement
		for (const option of THEME_OPTIONS) {
			html.classList.remove(`${option}-mode`)
		}
		html.classList.add(`${theme}-mode`)
	},
	{ immediate: true },
)

watch(
	[active, advancedRendering, reducedTransparency],
	([currentTheme, isAdvancedRendering, isReducedTransparency]) => {
		syncFrostedDocumentClasses(currentTheme, isAdvancedRendering, isReducedTransparency)
	},
	{ immediate: true },
)

function applyAccountAppearance(appearance: { auto: boolean; theme: string }): void {
	if (isDarkTheme(appearance.theme)) {
		preferredDark.value = appearance.theme
	}

	if (appearance.auto) {
		preferred.value = 'system'
		return
	}

	if ((THEME_OPTIONS as readonly string[]).includes(appearance.theme)) {
		preferred.value = appearance.theme as ColorTheme
	}
}

const theme = reactive({
	preferred,
	preferredDark,
	active,
	native,
	syncAcrossDevices,
	advancedRendering,
	options: THEME_OPTIONS,
	applyAccountAppearance,
})

export function useTheme() {
	return theme
}
