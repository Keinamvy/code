<template>
	<button
		role="radio"
		:aria-checked="selected"
		:aria-disabled="disabled"
		class="m3-radio-option px-4 py-3 text-left border-0 font-medium border-2 border-button-bg border-solid flex gap-2 transition-all cursor-pointer rounded-xl"
		:class="
			(selected
				? 'm3-radio-option--selected text-contrast bg-button-bg'
				: 'text-primary bg-transparent') +
			(disabled
				? ' opacity-50'
				: ' active:scale-[0.98] hover:bg-button-bg hover:brightness-[--hover-brightness]')
		"
		:disabled="disabled"
		@click="emit('select')"
	>
		<RadioButtonCheckedIcon
			v-if="selected"
			class="m3-radio-option-check text-brand h-5 w-5 shrink-0"
			aria-hidden="true"
		/>
		<RadioButtonIcon v-else class="h-5 w-5 shrink-0" aria-hidden="true" />
		<slot />
	</button>
</template>
<script setup lang="ts" generic="T">
import { RadioButtonCheckedIcon, RadioButtonIcon } from '@modrinth/assets'

const emit = defineEmits<{
	(e: 'select'): void
}>()

withDefaults(
	defineProps<{
		selected: boolean
		disabled?: boolean
	}>(),
	{
		disabled: false,
	},
)
</script>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-radio-option {
	border-radius: var(--md-sys-shape-corner-medium, 0.75rem);
	border-width: 1px;
	border-color: var(--md-sys-color-outline-variant);
	color: var(--md-sys-color-on-surface);
}

html.app-frosted:not(.retro-mode)
	.m3-radio-option:not(:disabled):not(.m3-radio-option--selected):hover {
	background-color: var(--md-sys-color-surface-container-high);
	filter: none;
}

html.app-frosted:not(.retro-mode) .m3-radio-option.m3-radio-option--selected {
	background-color: var(--md-sys-color-primary-container);
	border-color: transparent;
	color: var(--md-sys-color-on-primary-container);
}

html.app-frosted:not(.retro-mode) .m3-radio-option-check {
	color: var(--md-sys-color-on-primary-container);
}

html.app-frosted:not(.retro-mode) .m3-radio-option:focus-visible {
	outline: 2px solid var(--md-sys-color-primary);
	outline-offset: 2px;
}

@media (prefers-reduced-motion: reduce) {
	.m3-radio-option {
		transition: none !important;
		transform: none !important;
	}
}
</style>
