<script setup lang="ts">
import { argbFromHex, hexFromArgb } from '@material/material-color-utilities'
import {
	AppearanceSettingsLayout,
	type DynamicColorMode,
	injectAuth,
	injectNotificationManager,
	injectUserPreferences,
	type MaterialYouPalettePreview,
	provideAppearanceSettings,
} from '@modrinth/ui'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { open } from '@tauri-apps/plugin-dialog'
import { platform } from '@tauri-apps/plugin-os'
import { useDebounceFn } from '@vueuse/core'
import { computed, onBeforeUnmount, ref, watch } from 'vue'

import {
	extractSeedColorFromImage,
	generateM3Palette,
	getBrandSeedArgb,
	type MaterialMode,
} from '@/app/runtime/use-material-you'
import { resolveBackdropImageSrc } from '@/app/shell/backdrop/resolve-backdrop-src'
import { useAppSettings } from '@/composables/use-app-settings.ts'
import {
	type ColorTheme,
	type DarkTheme,
	isDarkTheme,
	prefersReducedTransparency,
	useTheme,
} from '@/composables/use-theme.ts'
import {
	type AppAppearanceSettings,
	type AppSettings,
	appSettingsKeys,
	appSettingsQueryOptions,
	clearBackgroundImage,
	get,
	set,
	setBackgroundImage,
} from '@/helpers/settings.ts'

const theme = useTheme()
const appSettings = useAppSettings()
const auth = injectAuth()
const { handleError } = injectNotificationManager()
const { updatePreferences } = injectUserPreferences()
const queryClient = useQueryClient()
const os = platform()

type AppearanceSettingKey =
	| 'theme'
	| 'sync_theme_across_devices'
	| 'advanced_rendering'
	| 'native_decorations'

type TopLevelAppearanceSettings = Pick<AppSettings, AppearanceSettingKey>
type SubAppearancePatch = Partial<Omit<AppAppearanceSettings, 'background_image_path'>>

interface SettingsMutationInput {
	topLevel?: Partial<TopLevelAppearanceSettings>
	appearance?: SubAppearancePatch
	baselineAppearance?: AppAppearanceSettings
}

const settingsQuery = useQuery(appSettingsQueryOptions())

let pendingSubAppearancePatch: SubAppearancePatch | null = null
let pendingSubAppearanceBaseline: AppAppearanceSettings | null = null

function hasPendingAppearancePatch(): boolean {
	return pendingSubAppearancePatch !== null
}

watch(
	() => settingsQuery.data.value?.appearance,
	(loadedAppearance) => {
		if (
			loadedAppearance &&
			!hasPendingAppearancePatch() &&
			queryClient.isMutating({ mutationKey: appSettingsKeys.update }) === 0
		) {
			Object.assign(appSettings.appearance, loadedAppearance)
		}
	},
	{ immediate: true },
)

function readTopLevelAppearanceSettings(): TopLevelAppearanceSettings {
	return {
		theme: theme.preferred,
		sync_theme_across_devices: theme.syncAcrossDevices,
		advanced_rendering: theme.advancedRendering,
		native_decorations: appSettings.nativeDecorations,
	}
}

function applyTopLevelAppearanceSettings(
	value: TopLevelAppearanceSettings,
	preferredDark?: DarkTheme,
): void {
	if (preferredDark) {
		theme.preferredDark = preferredDark
	} else if (isDarkTheme(value.theme)) {
		theme.preferredDark = value.theme
	}
	theme.preferred = value.theme
	theme.syncAcrossDevices = value.sync_theme_across_devices
	theme.advancedRendering = value.advanced_rendering
	appSettings.nativeDecorations = value.native_decorations
}

const settingsMutation = useMutation({
	mutationKey: appSettingsKeys.update,
	scope: { id: 'app-settings' },
	networkMode: 'always',
	mutationFn: async ({ topLevel, appearance }: SettingsMutationInput) => {
		const current = await get()
		await set({
			...current,
			...topLevel,
			appearance: appearance ? { ...current.appearance, ...appearance } : current.appearance,
		})
	},
	onMutate: async ({ topLevel, appearance, baselineAppearance }) => {
		const previousTopLevel = readTopLevelAppearanceSettings()
		const previousPreferredDark = theme.preferredDark
		const previousSubAppearance = baselineAppearance ?? { ...appSettings.appearance }

		if (topLevel) {
			applyTopLevelAppearanceSettings({ ...previousTopLevel, ...topLevel })
		}
		if (appearance) {
			Object.assign(appSettings.appearance, appearance)
		}

		await queryClient.cancelQueries({ queryKey: appSettingsKeys.all })
		const previousSettings = queryClient.getQueryData<AppSettings>(appSettingsKeys.all)
		if (previousSettings) {
			queryClient.setQueryData(appSettingsKeys.all, {
				...previousSettings,
				...topLevel,
				appearance: appearance
					? { ...previousSettings.appearance, ...appearance }
					: previousSettings.appearance,
			})
		}

		return {
			previousTopLevel,
			previousPreferredDark,
			previousSubAppearance,
			previousSettings,
			hadTopLevel: Boolean(topLevel),
			hadAppearance: Boolean(appearance),
		}
	},
	onError: (error, _variables, context) => {
		if (context) {
			if (context.hadTopLevel) {
				applyTopLevelAppearanceSettings(context.previousTopLevel, context.previousPreferredDark)
			}
			if (context.hadAppearance && !hasPendingAppearancePatch()) {
				Object.assign(appSettings.appearance, context.previousSubAppearance)
			}
			if (context.previousSettings) {
				queryClient.setQueryData(appSettingsKeys.all, context.previousSettings)
			}
		}
		handleError(error)
	},
	onSettled: async () => {
		if (queryClient.isMutating({ mutationKey: appSettingsKeys.update }) === 1) {
			await queryClient.invalidateQueries({ queryKey: appSettingsKeys.all })
		}
	},
})

type BackgroundImageAction = { action: 'set'; sourcePath: string } | { action: 'clear' }

const backgroundImageMutation = useMutation({
	mutationKey: appSettingsKeys.update,
	scope: { id: 'app-settings' },
	networkMode: 'always',
	mutationFn: async (input: BackgroundImageAction): Promise<string | null> => {
		if (input.action === 'set') {
			return await setBackgroundImage(input.sourcePath)
		}
		await clearBackgroundImage()
		return null
	},
	onMutate: async (input) => {
		const previousPath = appSettings.appearance.background_image_path
		await queryClient.cancelQueries({ queryKey: appSettingsKeys.all })
		const previousSettings = queryClient.getQueryData<AppSettings>(appSettingsKeys.all)

		if (input.action === 'clear') {
			appSettings.appearance.background_image_path = null
			if (previousSettings) {
				queryClient.setQueryData(appSettingsKeys.all, {
					...previousSettings,
					appearance: { ...previousSettings.appearance, background_image_path: null },
				})
			}
		}

		return { previousPath, previousSettings }
	},
	onSuccess: (savedPath) => {
		appSettings.appearance.background_image_path = savedPath
		const cached = queryClient.getQueryData<AppSettings>(appSettingsKeys.all)
		if (cached) {
			queryClient.setQueryData(appSettingsKeys.all, {
				...cached,
				appearance: { ...cached.appearance, background_image_path: savedPath },
			})
		}
	},
	onError: (error, _input, context) => {
		if (context) {
			appSettings.appearance.background_image_path = context.previousPath
			if (context.previousSettings) {
				queryClient.setQueryData(appSettingsKeys.all, context.previousSettings)
			}
		}
		handleError(error)
	},
	onSettled: async () => {
		if (queryClient.isMutating({ mutationKey: appSettingsKeys.update }) === 1) {
			await queryClient.invalidateQueries({ queryKey: appSettingsKeys.all })
		}
	},
})

function flushPendingAppearancePatch(): void {
	appSettings.hasPendingAppearanceEdit = false
	if (!pendingSubAppearancePatch) return
	const patch = pendingSubAppearancePatch
	const baselineAppearance = pendingSubAppearanceBaseline ?? undefined
	pendingSubAppearancePatch = null
	pendingSubAppearanceBaseline = null
	settingsMutation.mutate({
		appearance: patch,
		baselineAppearance,
	})
}

const scheduleAppearanceFlush = useDebounceFn(flushPendingAppearancePatch, 250)

function stageAppearancePatch(patch: SubAppearancePatch): void {
	if (!pendingSubAppearanceBaseline) {
		pendingSubAppearanceBaseline = { ...appSettings.appearance }
	}
	Object.assign(appSettings.appearance, patch)
	pendingSubAppearancePatch = {
		...pendingSubAppearancePatch,
		...patch,
	}
	appSettings.hasPendingAppearanceEdit = true
	scheduleAppearanceFlush()
}

function commitAppearancePatch(patch: SubAppearancePatch): Promise<void> {
	appSettings.hasPendingAppearanceEdit = false
	const baselineAppearance = pendingSubAppearanceBaseline ?? { ...appSettings.appearance }
	const mergedPatch = pendingSubAppearancePatch ? { ...pendingSubAppearancePatch, ...patch } : patch
	pendingSubAppearancePatch = null
	pendingSubAppearanceBaseline = null
	Object.assign(appSettings.appearance, mergedPatch)
	return settingsMutation.mutateAsync({
		appearance: mergedPatch,
		baselineAppearance,
	})
}

onBeforeUnmount(flushPendingAppearancePatch)

const themeOptions = computed(() =>
	theme.options.filter(
		(option) => option !== 'retro' || appSettings.devMode || theme.preferred === 'retro',
	),
)

const preferredDarkTheme = computed(() => theme.preferredDark)
const materialMode = computed<MaterialMode>(() =>
	theme.active === 'retro' ? 'dark' : theme.active,
)
const brandSeedHex = computed(() => hexFromArgb(getBrandSeedArgb(materialMode.value)))

const imagePath = computed(() => appSettings.appearance.background_image_path)
const previewUrl = computed(() => resolveBackdropImageSrc(imagePath.value))

function normalizeHexOrNull(hex: string | null | undefined): string | null {
	if (!hex) return null
	const trimmed = hex.trim()
	if (!/^#?([0-9a-f]{3}|[0-9a-f]{6}|[0-9a-f]{8})$/i.test(trimmed)) return null
	try {
		return hexFromArgb(argbFromHex(trimmed))
	} catch {
		return null
	}
}

const extractedSeedHex = ref<string | null>(null)
let extractToken = 0

watch(
	[previewUrl, materialMode],
	async ([url, mode]) => {
		const requestId = ++extractToken
		if (!url) {
			extractedSeedHex.value = null
			return
		}
		const fallbackArgb = getBrandSeedArgb(mode)
		const extractedArgb = await extractSeedColorFromImage(url, fallbackArgb)
		if (requestId === extractToken) {
			extractedSeedHex.value = hexFromArgb(extractedArgb)
		}
	},
	{ immediate: true },
)

const activeSeedHex = computed(() => {
	const mode = appSettings.appearance.dynamic_color_mode
	if (mode === 'brand') {
		return brandSeedHex.value
	}
	if (mode === 'custom') {
		return normalizeHexOrNull(appSettings.appearance.custom_accent_color) ?? brandSeedHex.value
	}
	return extractedSeedHex.value ?? brandSeedHex.value
})

const palettePreview = computed<MaterialYouPalettePreview>(() => {
	const vars = generateM3Palette(argbFromHex(activeSeedHex.value), materialMode.value)
	return {
		primary: vars['--md-sys-color-primary'],
		primaryContainer: vars['--md-sys-color-primary-container'],
		secondary: vars['--md-sys-color-secondary'],
		tertiary: vars['--md-sys-color-tertiary'],
		surfaceContainer: vars['--md-sys-color-surface-container'],
	}
})

function setTheme(value: ColorTheme): Promise<void> {
	return settingsMutation.mutateAsync({ topLevel: { theme: value } })
}

function setSyncAcrossDevices(enabled: boolean): Promise<void> {
	return settingsMutation.mutateAsync({ topLevel: { sync_theme_across_devices: enabled } })
}

function setAdvancedRendering(enabled: boolean): Promise<void> {
	return settingsMutation.mutateAsync({ topLevel: { advanced_rendering: enabled } })
}

function setNativeDecorations(enabled: boolean): Promise<void> {
	return settingsMutation.mutateAsync({ topLevel: { native_decorations: enabled } })
}

function setBackgroundBlur(blur: number): void {
	const clamped = Math.min(40, Math.max(0, Math.round(blur)))
	stageAppearancePatch({ background_blur: clamped })
}

function setGlassOpacity(opacity: number): void {
	const clamped = Number(Math.min(0.95, Math.max(0.4, opacity)).toFixed(2))
	stageAppearancePatch({ glass_opacity: clamped })
}

function setBackgroundDim(dim: number): void {
	const clamped = Number(Math.min(0.8, Math.max(0, dim)).toFixed(2))
	stageAppearancePatch({ background_dim: clamped })
}

async function pickBackgroundImage(): Promise<void> {
	let selected: string | string[] | null
	try {
		selected = await open({
			multiple: false,
			directory: false,
			filters: [{ name: 'Image', extensions: ['png', 'jpg', 'jpeg', 'webp', 'gif'] }],
		})
	} catch (err) {
		handleError(err)
		return
	}
	if (typeof selected !== 'string' || !selected) return
	flushPendingAppearancePatch()
	try {
		await backgroundImageMutation.mutateAsync({ action: 'set', sourcePath: selected })
	} catch {
		// Mutation errors are surfaced via onError -> handleError
	}
}

async function resetBackgroundImage(): Promise<void> {
	try {
		flushPendingAppearancePatch()
		await backgroundImageMutation.mutateAsync({ action: 'clear' })
	} catch {
		// Mutation errors are surfaced via onError -> handleError
	}
}

function setDynamicColorMode(mode: DynamicColorMode): Promise<void> {
	return commitAppearancePatch({ dynamic_color_mode: mode })
}

function setCustomAccentColor(color: string): void {
	const normalized = normalizeHexOrNull(color)
	if (!normalized) return
	stageAppearancePatch({ custom_accent_color: normalized })
}

provideAppearanceSettings({
	theme: {
		current: computed(() => theme.preferred),
		options: themeOptions,
		system: computed(() => (theme.native === 'light' ? 'light' : preferredDarkTheme.value)),
		preferredDark: preferredDarkTheme,
		set: setTheme,
		syncAcrossDevices: {
			value: computed(() => theme.syncAcrossDevices),
			set: setSyncAcrossDevices,
		},
		syncDisabled: computed(() => !auth.user.value),
	},
	advancedRendering: {
		value: computed(() => theme.advancedRendering),
		set: setAdvancedRendering,
	},
	nativeDecorations:
		os !== 'macos'
			? {
					value: computed(() => appSettings.nativeDecorations),
					set: setNativeDecorations,
				}
			: undefined,
	background: {
		imagePath,
		previewUrl,
		blur: {
			value: computed(() => appSettings.appearance.background_blur),
			set: setBackgroundBlur,
		},
		glassOpacity: {
			value: computed(() => appSettings.appearance.glass_opacity),
			set: setGlassOpacity,
		},
		dim: {
			value: computed(() => appSettings.appearance.background_dim),
			set: setBackgroundDim,
		},
		reducedTransparency: prefersReducedTransparency,
		pickImage: pickBackgroundImage,
		clearImage: resetBackgroundImage,
	},
	dynamicColor: {
		mode: {
			value: computed(() => appSettings.appearance.dynamic_color_mode),
			set: setDynamicColorMode,
		},
		customColor: {
			value: computed(() => appSettings.appearance.custom_accent_color ?? brandSeedHex.value),
			set: setCustomAccentColor,
		},
		activeSeedHex,
		palettePreview,
	},
	updatePreferences,
})
</script>

<template>
	<AppearanceSettingsLayout />
</template>
