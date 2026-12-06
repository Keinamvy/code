<script setup lang="ts">
import { computed, ref, watch } from 'vue'

import { useAppSettings } from '@/composables/use-app-settings'
import { prefersReducedTransparency, useTheme } from '@/composables/use-theme'

import { resolveBackdropImageSrc } from './resolve-backdrop-src'

const appSettings = useAppSettings()
const appTheme = useTheme()

const isFrosted = computed(() => appTheme.active !== 'retro')
const isOpaque = computed(() => !appTheme.advancedRendering || prefersReducedTransparency.value)
const resolvedImageSrc = computed(() =>
	isFrosted.value && !isOpaque.value
		? resolveBackdropImageSrc(appSettings.appearance.background_image_path)
		: null,
)

const failedImageSrc = ref<string | null>(null)
const loadedImageSrc = ref<string | null>(null)

watch(resolvedImageSrc, (nextSrc) => {
	if (nextSrc !== failedImageSrc.value) {
		failedImageSrc.value = null
	}
	if (!nextSrc) {
		loadedImageSrc.value = null
	}
})

const activeImageSrc = computed(() =>
	resolvedImageSrc.value && resolvedImageSrc.value !== failedImageSrc.value
		? resolvedImageSrc.value
		: null,
)
const hasLoadedImage = computed(
	() => !!activeImageSrc.value && loadedImageSrc.value === activeImageSrc.value,
)

function onImageLoad(src: string) {
	if (activeImageSrc.value === src) {
		loadedImageSrc.value = src
	}
}

function onImageError(src: string) {
	if (resolvedImageSrc.value === src) {
		failedImageSrc.value = src
	}
}
</script>

<template>
	<div
		v-if="isFrosted"
		class="app-backdrop pointer-events-none fixed inset-0 z-0 overflow-hidden"
		:class="{ 'app-backdrop--has-image': hasLoadedImage }"
		aria-hidden="true"
	>
		<div class="app-backdrop__tonal absolute inset-0" />
		<Transition name="app-backdrop-fade">
			<img
				v-if="activeImageSrc"
				:key="activeImageSrc"
				:src="activeImageSrc"
				alt=""
				draggable="false"
				class="app-backdrop__image absolute inset-0 h-full w-full select-none object-cover"
				:class="{ 'is-loaded': loadedImageSrc === activeImageSrc }"
				@load="onImageLoad(activeImageSrc)"
				@error="onImageError(activeImageSrc)"
			/>
		</Transition>
		<div class="app-backdrop__scrim absolute inset-0" />
	</div>
</template>

<style scoped lang="scss">
.app-backdrop {
	background-color: var(--md-sys-color-surface);
	isolation: isolate;
}

.app-backdrop__tonal {
	background-color: var(--md-sys-color-surface);
	background-image:
		radial-gradient(
			ellipse 76% 64% at 14% 12%,
			color-mix(in srgb, var(--md-sys-color-primary) 16%, transparent) 0%,
			transparent 70%
		),
		radial-gradient(
			ellipse 72% 60% at 86% 84%,
			color-mix(in srgb, var(--md-sys-color-tertiary) 14%, transparent) 0%,
			transparent 72%
		),
		radial-gradient(
			ellipse 58% 48% at 52% 48%,
			color-mix(in srgb, var(--md-sys-color-primary-container) 10%, transparent) 0%,
			transparent 74%
		);
}

html.oled-mode .app-backdrop__tonal {
	background-image:
		radial-gradient(
			ellipse 74% 62% at 14% 12%,
			color-mix(in srgb, var(--md-sys-color-primary) 11%, transparent) 0%,
			transparent 70%
		),
		radial-gradient(
			ellipse 70% 58% at 86% 84%,
			color-mix(in srgb, var(--md-sys-color-tertiary) 9%, transparent) 0%,
			transparent 72%
		);
}

.app-backdrop__image {
	opacity: 0;
	transition: opacity 0.35s var(--ease-out-expo);

	&.is-loaded {
		opacity: 1;
	}
}

.app-backdrop__scrim {
	background-color: var(--md-sys-color-scrim);
	opacity: 0;
	transition: opacity 0.35s var(--ease-out-expo);
}

.app-backdrop--has-image .app-backdrop__scrim {
	opacity: var(--bg-scrim-opacity, 0.45);
}

.app-backdrop-fade-enter-active,
.app-backdrop-fade-leave-active {
	transition: opacity 0.35s var(--ease-out-expo);
}

.app-backdrop-fade-enter-from,
.app-backdrop-fade-leave-to {
	opacity: 0 !important;
}

html.retro-mode .app-backdrop {
	display: none;
}

html.app-frosted-opaque .app-backdrop__image,
html.app-frosted-opaque .app-backdrop__scrim,
html.app-frosted-opaque .app-backdrop-fade-enter-active,
html.app-frosted-opaque .app-backdrop-fade-leave-active {
	transition: none;
}

html.app-frosted-opaque .app-backdrop__image,
html.app-frosted-opaque .app-backdrop__tonal,
html.app-frosted-opaque .app-backdrop__scrim {
	filter: none;
	backdrop-filter: none;
	-webkit-backdrop-filter: none;
}

html.app-frosted-opaque .app-backdrop__image,
html.app-frosted-opaque .app-backdrop__scrim {
	display: none;
}

@media (prefers-reduced-transparency: reduce) {
	.app-backdrop__tonal {
		background-image: none;
	}

	.app-backdrop__image,
	.app-backdrop__scrim {
		display: none;
	}
}

@media (prefers-reduced-motion: reduce) {
	.app-backdrop__image,
	.app-backdrop__scrim,
	.app-backdrop-fade-enter-active,
	.app-backdrop-fade-leave-active {
		transition: none !important;
	}
}
</style>
