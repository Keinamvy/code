<template>
	<div
		v-bind="$attrs"
		class="m3-input-frame group/input min-w-0 touch-manipulation border border-solid font-medium text-primary shadow-none transition-[background-color,border-color,box-shadow,color] focus-within:text-contrast focus-within:ring-4 focus-within:ring-brand-shadow"
		:class="[
			multiline ? 'flex w-full items-start gap-2 rounded-xl px-3 py-2' : sizeClass,
			appearanceClass,
			disabled ? 'cursor-not-allowed opacity-50' : '',
		]"
		:data-appearance="appearance"
		:data-disabled="disabled || undefined"
		:data-invalid="invalid || undefined"
	>
		<slot name="leading" />
		<slot />
		<slot name="trailing" />
	</div>
</template>

<script setup lang="ts">
import { computed } from 'vue'

import type { InputAppearance, InputSize } from './types'

defineOptions({ inheritAttrs: false })

const props = withDefaults(
	defineProps<{
		appearance?: InputAppearance
		disabled?: boolean
		invalid?: boolean
		multiline?: boolean
		size?: InputSize
	}>(),
	{
		appearance: 'surface',
		disabled: false,
		invalid: false,
		multiline: false,
		size: 'standard',
	},
)

const sizeClass = computed(
	() =>
		({
			small: 'inline-flex h-8 items-center gap-1.5 rounded-xl px-3',
			standard: 'inline-flex h-9 items-center gap-2 rounded-xl px-3',
			medium: 'inline-flex h-10 items-center gap-2 rounded-[14px] px-4',
			large: 'inline-flex h-12 items-center gap-2 rounded-[14px] px-4',
		})[props.size],
)

const appearanceClass = computed(() => {
	if (props.invalid) return 'border-red bg-highlight-red'
	if (props.appearance === 'transparent') return 'border-transparent bg-transparent'
	if (props.appearance === 'button') return 'border-transparent bg-button-bg'
	return 'border-surface-5 bg-surface-4'
})
</script>
<style scoped>
:deep(input) {
	border-radius: 0;
}

html.app-frosted:not(.retro-mode) .m3-input-frame {
	border-radius: var(--md-sys-shape-corner-medium, 0.75rem);
	background-color: var(--md-sys-color-surface-container-high);
	border-color: var(--md-sys-color-outline-variant);
	color: var(--md-sys-color-on-surface);
}

html.app-frosted:not(.retro-mode)
	.m3-input-frame[data-appearance='transparent']:not([data-invalid='true']) {
	background-color: transparent;
	border-color: transparent;
}

html.app-frosted:not(.retro-mode)
	.m3-input-frame[data-appearance='button']:not([data-invalid='true']) {
	background-color: var(--md-sys-color-surface-container-highest);
	border-color: var(--md-sys-color-outline-variant);
}

html.app-frosted:not(.retro-mode)
	.m3-input-frame:hover:not([data-disabled='true']):not([data-invalid='true']):not(
		[data-appearance='transparent']
	) {
	border-color: var(--md-sys-color-outline);
}

html.app-frosted:not(.retro-mode)
	.m3-input-frame:focus-within:not([data-disabled='true']):not([data-invalid='true']) {
	border-color: var(--md-sys-color-primary);
	box-shadow: 0 0 0 2px color-mix(in srgb, var(--md-sys-color-primary) 26%, transparent);
	--tw-ring-shadow: 0 0 #0000;
	color: var(--md-sys-color-on-surface);
}

html.app-frosted:not(.retro-mode) .m3-input-frame[data-invalid='true'] {
	background-color: var(--md-sys-color-error-container);
	border-color: var(--md-sys-color-error);
	color: var(--md-sys-color-on-error-container);
}

html.app-frosted:not(.retro-mode) .m3-input-frame[data-invalid='true']:focus-within {
	box-shadow: 0 0 0 2px color-mix(in srgb, var(--md-sys-color-error) 28%, transparent);
	--tw-ring-shadow: 0 0 #0000;
}

html.app-frosted:not(.retro-mode) .m3-input-frame :deep(input),
html.app-frosted:not(.retro-mode) .m3-input-frame :deep(textarea) {
	color: var(--md-sys-color-on-surface);
}

html.app-frosted:not(.retro-mode) .m3-input-frame :deep(input::placeholder),
html.app-frosted:not(.retro-mode) .m3-input-frame :deep(textarea::placeholder) {
	opacity: 1 !important;
	color: var(--md-sys-color-on-surface-variant) !important;
}

html.app-frosted:not(.retro-mode) .m3-input-frame[data-invalid='true'] :deep(input::placeholder),
html.app-frosted:not(.retro-mode)
	.m3-input-frame[data-invalid='true']
	:deep(textarea::placeholder) {
	opacity: 1 !important;
	color: color-mix(in srgb, var(--md-sys-color-on-error-container) 82%, transparent) !important;
}

@media (prefers-reduced-motion: reduce) {
	.m3-input-frame {
		transition: none !important;
	}
}
</style>
