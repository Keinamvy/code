<template>
	<Teleport to="body">
		<section
			v-if="showControls"
			ref="controlsEl"
			class="window-controls pointer-events-auto fixed top-0 right-0 z-[10001] flex h-12 items-center gap-2 rounded-bl-2xl px-1.5"
			:class="appTheme.active !== 'retro' ? 'm3-glass-chrome' : 'bg-bg-raised'"
			data-tauri-drag-region-exclude
		>
			<IconButton
				type="quiet"
				label="Minimize window"
				class="window-control-button relative before:absolute before:-inset-y-[9px] before:-inset-x-[6px] before:content-['']"
				@click="getCurrentWindow().minimize()"
			>
				<MinimizeIcon />
			</IconButton>
			<IconButton
				type="quiet"
				label="Toggle maximize window"
				class="window-control-button relative before:absolute before:-inset-y-[9px] before:-inset-x-[6px] before:content-['']"
				@click="getCurrentWindow().toggleMaximize()"
			>
				<RestoreIcon v-if="isMaximized" />
				<MaximizeIcon v-else />
			</IconButton>
			<IconButton
				type="quiet"
				label="Close window"
				class="close-button relative before:absolute before:-inset-y-[9px] before:-left-[6px] before:-right-[9px] before:content-[''] hover:!bg-red focus-visible:!bg-red"
				@click="handleClose"
			>
				<XIcon />
			</IconButton>
		</section>
	</Teleport>
</template>

<script setup>
import { MaximizeIcon, MinimizeIcon, RestoreIcon, XIcon } from '@modrinth/assets'
import { IconButton } from '@modrinth/ui'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { saveWindowState, StateFlags } from '@tauri-apps/plugin-window-state'
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'

import { useAppSettings } from '@/composables/use-app-settings.ts'
import { useTheme } from '@/composables/use-theme.ts'
import { get as getSettings } from '@/helpers/settings.ts'
import { getOS } from '@/helpers/utils.js'

const appSettings = useAppSettings()
const appTheme = useTheme()

const nativeDecorations = ref(true)
const isMaximized = ref(false)
const os = ref('')
const controlsEl = ref(null)

const alwaysShowAppControls = computed(() => appSettings.getFeatureFlag('always_show_app_controls'))

const showControls = computed(
	() =>
		alwaysShowAppControls.value ||
		(!nativeDecorations.value && (os.value === 'Windows' || os.value === 'Linux')),
)

watch(
	[os, nativeDecorations, () => appSettings.nativeDecorations, isMaximized],
	([currentOs, localNative, settingsNative, maximized]) => {
		const useNative = settingsNative ?? localNative
		const rounded = currentOs === 'Linux' && !useNative && !maximized
		document.documentElement.classList.toggle('app-linux-rounded', rounded)
	},
	{ immediate: true },
)

function setWindowControlsWidth(width) {
	document.documentElement.style.setProperty('--window-controls-width', `${width}px`)
}

let resizeObserver
watch(controlsEl, (el) => {
	resizeObserver?.disconnect()
	resizeObserver = undefined
	if (!el) {
		setWindowControlsWidth(0)
		return
	}

	resizeObserver = new ResizeObserver(() => {
		setWindowControlsWidth(el.getBoundingClientRect().width)
	})
	resizeObserver.observe(el)
	setWindowControlsWidth(el.getBoundingClientRect().width)
})

onMounted(async () => {
	os.value = await getOS()

	const settings = await getSettings()
	nativeDecorations.value = settings.native_decorations

	if (os.value !== 'MacOS') {
		await getCurrentWindow().setDecorations(nativeDecorations.value)
	}

	isMaximized.value = await getCurrentWindow().isMaximized()

	const unlisten = await getCurrentWindow().onResized(async () => {
		isMaximized.value = await getCurrentWindow().isMaximized()
	})

	onUnmounted(() => {
		unlisten()
	})
})

onUnmounted(() => {
	resizeObserver?.disconnect()
	document.documentElement.style.removeProperty('--window-controls-width')
	document.documentElement.classList.remove('app-linux-rounded')
})

const handleClose = async () => {
	await saveWindowState(StateFlags.ALL)
	await getCurrentWindow().close()
}
</script>
<style scoped>
html.app-frosted:not(.retro-mode) .window-controls {
	border-width: 0 0 1px 1px;
	border-style: solid;
	border-color: var(--glass-border);
}

html.app-frosted:not(.retro-mode) .window-control-button:not(:disabled):hover,
html.app-frosted:not(.retro-mode) .window-control-button:not(:disabled):focus-visible {
	background-color: color-mix(in srgb, var(--md-sys-color-on-surface) 10%, transparent);
}

.close-button:hover,
.close-button:focus-visible {
	color: var(--color-accent-contrast) !important;
}
</style>
