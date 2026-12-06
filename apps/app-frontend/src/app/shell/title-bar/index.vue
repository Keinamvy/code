<script setup lang="ts">
import { ChevronLeftIcon, ChevronRightIcon, RightArrowIcon } from '@modrinth/assets'
import { defineMessages, IconButton, TextLogo, useVIntl } from '@modrinth/ui'
import { useRouter } from 'vue-router'

import { useTheme } from '@/composables/use-theme'

import AppActionBar from './action-bar.vue'
import Breadcrumbs from './breadcrumbs.vue'
import WindowControls from './window-controls.vue'

defineProps<{
	canNavigateBack: boolean
	canNavigateForward: boolean
	showSidebarToggle: boolean
	sidebarToggled: boolean
}>()

const emit = defineEmits<{
	'toggle-sidebar': []
}>()

const router = useRouter()
const appTheme = useTheme()
const { formatMessage } = useVIntl()
const messages = defineMessages({
	goBack: { id: 'app.navigation.go-back', defaultMessage: 'Go back' },
	goForward: { id: 'app.navigation.go-forward', defaultMessage: 'Go forward' },
	nextImage: { id: 'app.navigation.next-image', defaultMessage: 'Next image' },
})
</script>

<template>
	<div
		data-tauri-drag-region
		class="app-title-bar relative z-[2] flex bg-bg-raised pl-1 [grid-area:status] [.mac-traffic-lights_&]:pl-20"
		:class="{ 'm3-glass-chrome': appTheme.active !== 'retro' }"
	>
		<div data-tauri-drag-region class="flex min-w-0 flex-1 items-center overflow-hidden p-2">
			<TextLogo class="h-7 w-auto shrink-0 text-contrast pointer-events-none" />
			<div data-tauri-drag-region class="ml-2 flex shrink-0 items-center gap-1.5">
				<IconButton
					type="outlined"
					:label="formatMessage(messages.goBack)"
					class="titlebar-nav-button !h-7 !min-w-7 !w-7 !border !border-surface-4 !p-0 !opacity-100"
					:disabled="!canNavigateBack"
					@click="router.back()"
				>
					<ChevronLeftIcon
						class="!size-4 !text-primary"
						:class="{ 'opacity-20': !canNavigateBack }"
					/>
				</IconButton>
				<IconButton
					type="outlined"
					:label="formatMessage(messages.goForward)"
					class="titlebar-nav-button !h-7 !min-w-7 !w-7 !border !border-surface-4 !p-0 !opacity-100"
					:disabled="!canNavigateForward"
					@click="router.forward()"
				>
					<ChevronRightIcon
						class="!size-4 !text-primary"
						:class="{ 'opacity-20': !canNavigateForward }"
					/>
				</IconButton>
			</div>
			<Breadcrumbs />
		</div>
		<section data-tauri-drag-region class="flex shrink-0 ml-auto items-center">
			<IconButton
				v-if="showSidebarToggle"
				:type="sidebarToggled ? 'base' : 'quiet'"
				:label="formatMessage(messages.nextImage)"
				class="titlebar-sidebar-toggle mr-3 transition-transform motion-reduce:transition-none"
				:class="{ 'rotate-180': !sidebarToggled }"
				@click="emit('toggle-sidebar')"
			>
				<RightArrowIcon />
			</IconButton>
			<div class="flex mr-3">
				<Suspense>
					<AppActionBar />
				</Suspense>
			</div>
			<WindowControls />
		</section>
	</div>
</template>

<style scoped>
.app-title-bar {
	height: var(--top-bar-height);
	padding-right: var(--window-controls-width, 0px);
}

html.app-frosted:not(.retro-mode) .app-title-bar {
	border-width: 0 0 1px 0;
	border-style: solid;
	border-color: var(--glass-border);
}

html.app-frosted:not(.retro-mode) .titlebar-nav-button {
	background-color: color-mix(
		in srgb,
		var(--md-sys-color-surface-container-high) 65%,
		transparent
	) !important;
	border-color: var(--glass-border) !important;
	box-shadow: none !important;
}

html.app-frosted:not(.retro-mode) .titlebar-nav-button:not(:disabled):hover,
html.app-frosted:not(.retro-mode) .titlebar-nav-button:not(:disabled):focus-visible {
	background-color: color-mix(
		in srgb,
		var(--md-sys-color-surface-container-highest) 90%,
		transparent
	) !important;
	border-color: color-mix(in srgb, var(--md-sys-color-outline) 45%, transparent) !important;
}

html.app-frosted:not(.retro-mode) .titlebar-nav-button:disabled {
	background-color: transparent !important;
	border-color: color-mix(in srgb, var(--glass-border) 50%, transparent) !important;
}

html.app-frosted:not(.retro-mode) .titlebar-sidebar-toggle {
	border: 1px solid transparent;
	box-shadow: none;
}

html.app-frosted:not(.retro-mode) .titlebar-sidebar-toggle.button-frame--base {
	background-color: color-mix(in srgb, var(--md-sys-color-secondary-container) 82%, transparent);
	color: var(--md-sys-color-on-secondary-container);
	border-color: var(--glass-border);
}

html.app-frosted:not(.retro-mode) .titlebar-sidebar-toggle.button-frame--base :deep(svg) {
	color: var(--md-sys-color-on-secondary-container);
}
</style>
